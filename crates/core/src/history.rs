//! Historical states on top of present-day units (docs/coupling.md, "Borders").
//!
//! The engine always calculates in present-day countries, because the statistics are published
//! that way. For display and summaries, the data pack `historical_states` says which states existed
//! in a year and which present-day units they consisted of. [`HistoricalStates::units_in`] turns the
//! regions of a scenario into the units of a chosen year: present-day units that belonged to a
//! historical state are grouped under it, all others stay as they are.
//!
//! End-of-year rule: a year counts for the state that existed at the end of that year (like
//! end-of-year stocks). `to` is the last year at whose end the state still existed: the Soviet Union
//! was dissolved on 26 Dec 1991, so `to = 1990`.
//!
//! This module only groups ids; it does no arithmetic, so it cannot affect any result number.

use serde::{Deserialize, Serialize};

use crate::data::DataPack;
use crate::error::EngineError;
use crate::num::sum;

/// One historical state, as written in `states.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    /// Short id, e.g. `SUN` or `SDN_SSD`. Must not collide with a present-day unit id.
    pub id: String,
    pub name: String,
    /// First year at whose end the state existed (for information; may lie before `first_year`).
    pub from: i32,
    /// Last year at whose end the state existed.
    pub to: i32,
    /// Present-day units it consisted of.
    pub members: Vec<String>,
    /// `true`: the state is exactly the union of the members. `false`: it is only part of them
    /// (or borders moved inside a member), so values shown for it may deviate.
    pub exact: bool,
    /// Where the dates and members are documented.
    pub source: String,
    /// Have `to` and `members` been compared with the work named in `source`?
    /// `false` = written from general knowledge, not yet compared.
    pub checked: bool,
    /// Anything a reader should know, e.g. disputed status or how the data source counts a territory.
    #[serde(default)]
    pub note: String,
}

/// Contents of `states.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoricalStates {
    /// The table is complete from this year on. Earlier years are refused, never guessed.
    pub first_year: i32,
    #[serde(rename = "state")]
    pub states: Vec<State>,
}

/// One unit to show for a year: a historical state or a present-day unit on its own.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DisplayUnit {
    pub id: String,
    pub name: String,
    /// Present-day units of the scenario that are summed up for this unit, in scenario order.
    pub members: Vec<String>,
    /// Is the shown value as good as the data? `false` if the state is only part of its members,
    /// or if some members are not in the scenario.
    pub exact: bool,
    /// Why it may deviate (empty if `exact`).
    pub note: String,
}

/// A display unit with the sum of a per-region value over its members.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnitValue {
    #[serde(flatten)]
    pub unit: DisplayUnit,
    pub value: f64,
}

/// Notice shown wherever a unit is not exact.
pub const DEVIATION_NOTICE: &str =
    "Results for this state may deviate because the data is only available for present-day borders.";

fn error(message: String) -> EngineError {
    EngineError::Data(format!("historical_states: {message}"))
}

impl HistoricalStates {
    /// Reads `states.toml` of a pack and checks it.
    pub fn from_pack(pack: &DataPack) -> Result<HistoricalStates, EngineError> {
        Self::from_toml(pack.file("states.toml")?)
    }

    /// Reads and checks the text of `states.toml`:
    /// ids unique, `from <= to`, members not empty and unique,
    /// and no present-day unit in two states at the end of the same year.
    pub fn from_toml(text: &str) -> Result<HistoricalStates, EngineError> {
        let table: HistoricalStates = toml::from_str(text).map_err(|e| error(e.to_string()))?;
        let mut ids: Vec<&str> = Vec::new();
        for s in &table.states {
            if s.id.is_empty() || !s.id.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
                return Err(error(format!("id '{}' must be upper-case letters, digits and _", s.id)));
            }
            if ids.contains(&s.id.as_str()) {
                return Err(error(format!("state '{}' is listed twice", s.id)));
            }
            ids.push(&s.id);
            if s.from > s.to {
                return Err(error(format!("state '{}': from {} is after to {}", s.id, s.from, s.to)));
            }
            if s.members.is_empty() {
                return Err(error(format!("state '{}' has no members", s.id)));
            }
            for (i, m) in s.members.iter().enumerate() {
                if s.members[..i].contains(m) {
                    return Err(error(format!("state '{}' lists member '{m}' twice", s.id)));
                }
            }
            if s.name.trim().is_empty() || s.source.trim().is_empty() {
                return Err(error(format!("state '{}' needs a name and a source", s.id)));
            }
            if !s.exact && s.note.trim().is_empty() {
                return Err(error(format!("state '{}' is not exact and needs a note why", s.id)));
            }
        }
        // A present-day unit belongs to at most one state at the end of any year.
        for (i, a) in table.states.iter().enumerate() {
            for b in &table.states[i + 1..] {
                let overlap = a.from.max(b.from) <= a.to.min(b.to);
                if let Some(m) = a.members.iter().find(|m| overlap && b.members.contains(m)) {
                    return Err(error(format!("'{m}' is in both '{}' and '{}' at the same time", a.id, b.id)));
                }
            }
        }
        Ok(table)
    }

    /// States that existed at the end of `year`, in file order.
    pub fn active_in(&self, year: i32) -> Result<Vec<&State>, EngineError> {
        if year < self.first_year {
            return Err(error(format!("the table starts in {}; no data for {year}", self.first_year)));
        }
        Ok(self.states.iter().filter(|s| s.from <= year && year <= s.to).collect())
    }

    /// The units to show for `year`, given the present-day regions of a scenario (in its order).
    /// A historical state takes the place of its first member that is in the scenario; its other
    /// members disappear. States with no member in the scenario are left out.
    pub fn units_in(&self, year: i32, regions: &[String]) -> Result<Vec<DisplayUnit>, EngineError> {
        let active = self.active_in(year)?;
        if let Some(s) = active.iter().find(|s| regions.contains(&s.id)) {
            return Err(error(format!("state id '{}' is also a region id of the scenario", s.id)));
        }
        let mut units: Vec<DisplayUnit> = Vec::new();
        for region in regions {
            match active.iter().find(|s| s.members.contains(region)) {
                None => units.push(DisplayUnit {
                    id: region.clone(),
                    name: region.clone(),
                    members: vec![region.clone()],
                    exact: true,
                    note: String::new(),
                }),
                Some(state) => {
                    if let Some(unit) = units.iter_mut().find(|u| u.id == state.id) {
                        unit.members.push(region.clone());
                        continue;
                    }
                    let members: Vec<String> = regions.iter().filter(|r| state.members.contains(r)).cloned().collect();
                    let complete = members.len() == state.members.len();
                    let mut note = Vec::new();
                    if !state.exact {
                        note.push(DEVIATION_NOTICE.to_string());
                        note.push(state.note.clone());
                    }
                    if !complete {
                        let missing: Vec<&str> =
                            state.members.iter().filter(|m| !regions.contains(m)).map(String::as_str).collect();
                        note.push(format!("Members missing from the scenario: {}.", missing.join(", ")));
                    }
                    units.push(DisplayUnit {
                        id: state.id.clone(),
                        name: state.name.clone(),
                        // Further members are added in scenario order as the loop reaches them.
                        members: vec![region.clone()],
                        exact: state.exact && complete,
                        note: note.join(" "),
                    });
                }
            }
        }
        Ok(units)
    }

    /// Like [`HistoricalStates::units_in`], with the sum of `values` (one per region, in region
    /// order) over the members of each unit – e.g. the population of the Soviet Union in 1990 as the
    /// sum of its 15 present-day members. Summed with `num::sum`, in scenario order.
    pub fn sums_in(&self, year: i32, regions: &[String], values: &[f64]) -> Result<Vec<UnitValue>, EngineError> {
        if values.len() != regions.len() {
            return Err(error(format!("{} values for {} regions", values.len(), regions.len())));
        }
        let units = self.units_in(year, regions)?;
        Ok(units
            .into_iter()
            .map(|unit| {
                let member_values: Vec<f64> = unit
                    .members
                    .iter()
                    .map(|m| values[regions.iter().position(|r| r == m).expect("members come from regions")])
                    .collect();
                UnitValue { value: sum(&member_values), unit }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = r#"
first_year = 1990

[[state]]
id = "SUN"
name = "Soviet Union"
from = 1922
to = 1990
members = ["RUS", "UKR", "BLR"]
exact = true
source = "test"
checked = false

[[state]]
id = "AAA"
name = "Part of something"
from = 1990
to = 1995
members = ["DEU"]
exact = false
source = "test"
checked = false
note = "Only part of DEU."
"#;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn end_of_year_rule_and_grouping() {
        let t = HistoricalStates::from_toml(TABLE).unwrap();
        let regions = ids(&["FRA", "UKR", "RUS", "DEU"]);
        let units = t.units_in(1990, &regions).unwrap();
        let shown: Vec<(&str, Vec<String>, bool)> =
            units.iter().map(|u| (u.id.as_str(), u.members.clone(), u.exact)).collect();
        assert_eq!(
            shown,
            vec![("FRA", ids(&["FRA"]), true), ("SUN", ids(&["UKR", "RUS"]), false), ("AAA", ids(&["DEU"]), false)]
        );
        assert!(units[1].note.contains("BLR"));
        assert!(units[2].note.contains(DEVIATION_NOTICE));
        // 1991: the Soviet Union no longer existed at the end of the year.
        let units = t.units_in(1991, &regions).unwrap();
        assert_eq!(units.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), vec!["FRA", "UKR", "RUS", "AAA"]);
        assert!(t.units_in(1989, &regions).is_err());
    }

    #[test]
    fn sums_follow_the_units() {
        let t = HistoricalStates::from_toml(TABLE).unwrap();
        let regions = ids(&["FRA", "UKR", "RUS"]);
        let sums = t.sums_in(1990, &regions, &[1.0, 2.0, 4.0]).unwrap();
        let shown: Vec<(&str, f64)> = sums.iter().map(|u| (u.unit.id.as_str(), u.value)).collect();
        assert_eq!(shown, vec![("FRA", 1.0), ("SUN", 6.0)]);
        assert_eq!(t.sums_in(1991, &regions, &[1.0, 2.0, 4.0]).unwrap().len(), 3);
        assert!(t.sums_in(1990, &regions, &[1.0]).is_err());
    }

    #[test]
    fn table_errors() {
        let bad = |from: &str, to: &str| HistoricalStates::from_toml(&TABLE.replace(from, to)).is_err();
        assert!(bad("to = 1995", "to = 1985")); // from after to
        assert!(bad("id = \"AAA\"", "id = \"SUN\"")); // id twice
        assert!(bad("[\"DEU\"]", "[\"RUS\"]")); // RUS in two states in 1990
        assert!(bad("note = \"Only part of DEU.\"", "")); // not exact without a note
        assert!(bad("[\"DEU\"]", "[]")); // no members
        assert!(bad("id = \"AAA\"", "id = \"aaa\"")); // lower case
        assert!(bad("checked = false\nnote", "note")); // missing field
        assert!(!bad("to = 1995", "to = 1996"));
    }
}
