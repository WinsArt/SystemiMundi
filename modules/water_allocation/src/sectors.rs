//! Groups and water of a real country from data (pack `wdi_water_sectors_2026`).
//!
//! The teaching model shares water between groups. Here the groups are the three sectors that
//! withdraw water in national statistics, and the water is what a country has, measured against what
//! it withdraws. Formulas: `docs/formulas/water_sectors.md`, assumptions:
//! `docs/assumptions/water_sectors.md`. For a country `c` and year `y`:
//!
//! ```text
//! need(sector)  = 100 × withdrawal share(sector) / (sum of the three withdrawal shares)
//! pop(sector)   = employment share(sector)            (households: employment in services)
//! mean          = 100 × 100 / water stress            (water units; total withdrawal = 100 units)
//! spread        = SPREAD_SHARE × mean
//! ```
//!
//! The result is a plain set of scenario values (groups, `params.mean`, `params.spread` and the table
//! `sectors` that names the source). Every rule, comparison and sweep then works unchanged with them.

use serde::Serialize;
use systemimundi_core::num::sum;
use systemimundi_core::{DataPack, EngineError};

use crate::model::Group;
use crate::module::{MODULE_ID, SectorSource};

/// The pack the setup reads.
pub const SECTOR_PACK: &str = "wdi_water_sectors_2026";
/// The year used when none is given: the last year with values for most countries.
pub const SECTOR_YEAR: i32 = 2022;
/// Year-to-year fluctuation of the water as a share of the mean (invented; the reference scenario has
/// 25 / 85 ≈ 0.29). No data source for this yet.
pub const SPREAD_SHARE: f64 = 0.3;
/// A water value counts as old when it was last reported this many years or more before the year
/// asked for (only a label for readers; the model does not use it). Chosen by the owner: "older than
/// about 10 years" (docs/water_sectors.md, Limits).
pub const OLD_AFTER_YEARS: i32 = 10;

/// The three groups: name, withdrawal series, employment series.
const SECTORS: [(&str, &str, &str); 3] = [
    ("Agriculture", "water_agriculture", "jobs_agriculture"),
    ("Industry", "water_industry", "jobs_industry"),
    ("Households", "water_domestic", "jobs_services"),
];

/// Scenario values of one country and year, and the data they come from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SectorSetup {
    pub region: String,
    pub year: i32,
    /// Groups for `[modules.water_allocation] groups`.
    pub groups: Vec<Group>,
    /// `params.mean`: water per year in water units (the country's withdrawal = 100 units).
    pub mean: f64,
    /// `params.spread`: random deviation +/- in water units.
    pub spread: f64,
    /// The published values, in percent: withdrawal shares, water stress, employment shares.
    pub withdrawal_percent: Vec<f64>,
    pub water_stress_percent: f64,
    pub employment_percent: Vec<f64>,
    /// Roughly when the water values were last reported: the first year of the run of unchanged values
    /// that ends in `year`. The World Bank repeats the latest AQUASTAT value until a country reports a
    /// new one, so a value "of 2022" may be much older. `*_or_earlier` is true when the run reaches the
    /// first year the pack has for the country: the value may be older still.
    pub withdrawal_since: i32,
    pub withdrawal_since_or_earlier: bool,
    pub water_stress_since: i32,
    pub water_stress_since_or_earlier: bool,
    /// True when `year - *_since` is at least [`OLD_AFTER_YEARS`]: the value is old.
    pub withdrawal_old: bool,
    pub water_stress_old: bool,
    /// [`OLD_AFTER_YEARS`], so that readers of the JSON (the web page) use the same limit.
    pub old_after_years: i32,
    /// The table `[modules.water_allocation.sectors]`.
    pub sectors: SectorSource,
    /// All of it as override text for a scenario (same values, TOML).
    pub overrides: String,
}

fn error(message: String) -> EngineError {
    EngineError::module(MODULE_ID, message)
}

/// Reads the values of `region` in `year` from the pack and turns them into scenario values.
pub fn sector_setup(pack: &DataPack, region: &str, year: i32) -> Result<SectorSetup, EngineError> {
    let value = |series: &str| -> Result<f64, EngineError> {
        pack.series(series)?.get(region, year).map_err(|e| error(format!("{SECTOR_PACK}: {series}: {e}")))
    };
    let mut withdrawal = Vec::new();
    let mut employment = Vec::new();
    for (_, water, jobs) in SECTORS {
        withdrawal.push(value(water)?);
        employment.push(value(jobs)?);
    }
    let stress = value("water_stress")?;
    let total = sum(&withdrawal);
    if total.is_nan() || total <= 0.0 {
        return Err(error(format!("{region} {year}: the withdrawal shares add up to {total}")));
    }
    if stress.is_nan() || stress <= 0.0 {
        return Err(error(format!("{region} {year}: water stress {stress} %; a positive value is needed")));
    }
    let water_series: Vec<&str> = SECTORS.iter().map(|(_, water, _)| *water).collect();
    let (withdrawal_since, withdrawal_since_or_earlier) = unchanged_since(pack, &water_series, region, year)?;
    let (water_stress_since, water_stress_since_or_earlier) = unchanged_since(pack, &["water_stress"], region, year)?;
    let groups: Vec<Group> = SECTORS
        .iter()
        .zip(withdrawal.iter().zip(&employment))
        .map(|((name, _, _), (&w, &e))| Group { name: (*name).to_string(), pop: e, need: 100.0 * w / total })
        .collect();
    let mean = 100.0 * 100.0 / stress;
    let spread = SPREAD_SHARE * mean;
    let sectors = SectorSource { region: region.to_string(), year, mean, source: pack.meta.attribution.clone() };
    let overrides = overrides_text(&groups, mean, spread, &sectors);
    Ok(SectorSetup {
        region: region.to_string(),
        year,
        groups,
        mean,
        spread,
        withdrawal_percent: withdrawal,
        water_stress_percent: stress,
        employment_percent: employment,
        withdrawal_since,
        withdrawal_since_or_earlier,
        water_stress_since,
        water_stress_since_or_earlier,
        withdrawal_old: year - withdrawal_since >= OLD_AFTER_YEARS,
        water_stress_old: year - water_stress_since >= OLD_AFTER_YEARS,
        old_after_years: OLD_AFTER_YEARS,
        sectors,
        overrides,
    })
}

/// Goes back from `year` while all `series` keep exactly the values they have in `year`. Returns the
/// earliest such year, and whether the search stopped because the pack has no earlier values.
fn unchanged_since(pack: &DataPack, series: &[&str], region: &str, year: i32) -> Result<(i32, bool), EngineError> {
    let mut wanted = Vec::new();
    for name in series {
        wanted.push(pack.series(name)?.get(region, year).map_err(|e| error(format!("{SECTOR_PACK}: {name}: {e}")))?);
    }
    let mut since = year;
    loop {
        let earlier = since - 1;
        let mut same = true;
        for (name, want) in series.iter().zip(&wanted) {
            match pack.series(name)?.get(region, earlier) {
                // Exactly the same number: the pack copies the published text, so a repeated value
                // reads back bit for bit.
                Ok(v) => same = same && v == *want,
                // No earlier value: the run reaches the start of the data.
                Err(_) => return Ok((since, true)),
            }
        }
        if !same {
            return Ok((since, false));
        }
        since = earlier;
    }
}

/// TOML text with the values, to put over a water scenario. Numbers are written in Rust's shortest
/// form that reads back as the same number.
fn overrides_text(groups: &[Group], mean: f64, spread: f64, sectors: &SectorSource) -> String {
    let quote = |s: &str| toml::Value::String(s.to_string()).to_string();
    let items: Vec<String> = groups
        .iter()
        .map(|g| format!("{{ name = {}, pop = {:?}, need = {:?} }}", quote(&g.name), g.pop, g.need))
        .collect();
    format!(
        "[modules.{MODULE_ID}]\ngroups = [{}]\n\n[modules.{MODULE_ID}.params]\nmean = {mean:?}\nspread = {spread:?}\n\n\
         [modules.{MODULE_ID}.sectors]\nregion = {}\nyear = {}\nmean = {:?}\nsource = {}\n",
        items.join(", "),
        quote(&sectors.region),
        sectors.year,
        sectors.mean,
        quote(&sectors.source),
    )
}
