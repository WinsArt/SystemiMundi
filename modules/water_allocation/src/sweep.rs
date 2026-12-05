//! Sensitivity analysis: how does the ranking of the rules change when one assumption varies?
//!
//! `sweep` moves one parameter in equal steps across its plausible range (from the assumption
//! register) and runs the rule comparison at every step. All other values stay as configured.
//! The result shows, per step, the key figures of every rule, the ranking of the rules, and the
//! places where the ranking flips. Explanation: `docs/sensitivity.md`.
//!
//! Every step uses the same seeds 1..=runs, so all steps and rules see the same weather.
//! Differences between steps therefore come from the parameter, not from different random draws.

use serde::Serialize;
use systemimundi_core::{EngineError, Module};

use crate::model::{CompareRow, Params, Rule, compare};
use crate::module::{MODULE_ID, WaterAllocation, WaterConfig};

/// The key figure by which rules are ranked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Metric {
    /// Share of runs without any split wish (higher is better).
    Peace,
    /// Supply of the worst-off group (higher is better).
    Worst,
    /// Usable water lost (lower is better).
    Lost,
}

impl Metric {
    pub const ALL: [Metric; 3] = [Metric::Peace, Metric::Worst, Metric::Lost];

    pub fn key(self) -> &'static str {
        match self {
            Metric::Peace => "peace",
            Metric::Worst => "worst",
            Metric::Lost => "lost",
        }
    }

    pub fn parse(key: &str) -> Option<Metric> {
        Metric::ALL.into_iter().find(|m| m.key() == key)
    }

    pub fn higher_is_better(self) -> bool {
        !matches!(self, Metric::Lost)
    }

    /// The value of this key figure in a comparison row (percent).
    pub fn of(self, row: &CompareRow) -> f64 {
        match self {
            Metric::Peace => row.peace,
            Metric::Worst => row.worst,
            Metric::Lost => row.lost,
        }
    }
}

/// Rules from best to worst. Rules with exactly the same value share a place (inner list).
pub type Ranking = Vec<Vec<Rule>>;

/// One step of the sweep.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SweepPoint {
    /// Value of the varied parameter at this step.
    pub value: f64,
    /// Key figures of every rule (same as `compare`).
    pub rows: Vec<CompareRow>,
    pub ranking: Ranking,
}

/// A place where the ranking changes between two neighbouring steps.
///
/// Many changes only create or dissolve a tie (e.g. two rules both reach 100 %). A real reversal
/// is when one rule was strictly ahead of another and afterwards strictly behind it; those pairs
/// are listed in `overtakes`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Flip {
    /// The ranking changes somewhere between these two parameter values.
    pub between: (f64, f64),
    pub before: Ranking,
    pub after: Ranking,
    /// Pairs `(a, b)`: rule `a` was strictly behind `b` before and is strictly ahead after.
    pub overtakes: Vec<(Rule, Rule)>,
}

/// Place of `rule` in `ranking` (0 = best).
fn place(ranking: &Ranking, rule: Rule) -> usize {
    ranking.iter().position(|p| p.contains(&rule)).unwrap_or(usize::MAX)
}

/// All pairs (a, b) where `a` passes `b` strictly between `before` and `after`.
pub fn overtakes(before: &Ranking, after: &Ranking) -> Vec<(Rule, Rule)> {
    let mut pairs = Vec::new();
    for a in Rule::ALL {
        for b in Rule::ALL {
            if place(before, a) > place(before, b) && place(after, a) < place(after, b) {
                pairs.push((a, b));
            }
        }
    }
    pairs
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SweepResult {
    /// Parameter name as in the scenario file, e.g. `mean`.
    pub param: String,
    pub unit: String,
    pub range: (f64, f64),
    /// Value configured in the scenario (with all overrides).
    pub current: f64,
    pub metric: Metric,
    /// Tie margin in percentage points used for the rankings (see `rank`).
    pub tie: f64,
    pub runs: u32,
    pub years: u32,
    /// Ranking at the configured value.
    pub ranking_at_current: Ranking,
    pub points: Vec<SweepPoint>,
    pub flips: Vec<Flip>,
}

/// A parameter that can be swept: an assumption of the module that has a range.
#[derive(Debug, Clone, PartialEq)]
pub struct Sweepable {
    /// Name as in the scenario file, e.g. `mean`.
    pub name: String,
    pub unit: String,
    pub range: (f64, f64),
    /// Value configured in the scenario.
    pub current: f64,
}

/// All parameters that can be swept, in the order of the assumption register.
pub fn sweepable(config: &WaterConfig) -> Result<Vec<Sweepable>, EngineError> {
    let module = WaterAllocation::new(config.clone())?;
    let prefix = format!("{MODULE_ID}.");
    Ok(module
        .assumptions()
        .into_iter()
        .filter_map(|a| {
            let name = a.id.strip_prefix(&prefix)?.to_string();
            let range = a.range?;
            Some(Sweepable { name, unit: a.unit, range, current: a.value })
        })
        .collect())
}

/// Default tie margin in percentage points (see `rank`).
pub const DEFAULT_TIE: f64 = 0.1;

/// Ranks the rules by `metric`, best first.
///
/// Values that differ by at most `tie` percentage points share a place. This is deliberate and
/// visible (`--tie`, field `tie` in the result): summing allocations leaves rounding residues of
/// about 1e-16, so "no water lost" can come out as -1e-16 or +5e-16. Without a margin these
/// residues would show up as rules overtaking each other. A place starts with its best value; a
/// rule joins it while it is within `tie` of that first value. The order inside a place and
/// between rules is fully deterministic (rule order of `Rule::ALL` as tie-break).
pub fn rank(rows: &[CompareRow], metric: Metric, tie: f64) -> Ranking {
    let mut sorted: Vec<&CompareRow> = rows.iter().collect();
    // `sort_by` is stable, so equal values keep the order of `rows` (Rule::ALL).
    sorted.sort_by(|a, b| {
        let (x, y) = (metric.of(a), metric.of(b));
        if metric.higher_is_better() { y.total_cmp(&x) } else { x.total_cmp(&y) }
    });
    let mut ranking: Ranking = Vec::new();
    // Value of the first (best) rule of the current place.
    let mut first: Option<f64> = None;
    for row in sorted {
        let value = metric.of(row);
        match (first, ranking.last_mut()) {
            (Some(f), Some(place)) if (value - f).abs() <= tie => place.push(row.rule),
            _ => {
                ranking.push(vec![row.rule]);
                first = Some(value);
            }
        }
    }
    ranking
}

/// Returns a copy of `params` with one parameter set to `value`.
/// Integer parameters (e.g. `split_years`) are rounded to the nearest whole number.
pub fn with_param(params: &Params, name: &str, value: f64) -> Result<Params, EngineError> {
    let mut json = serde_json::to_value(params).map_err(|e| EngineError::module(MODULE_ID, e.to_string()))?;
    let fields = json.as_object_mut().expect("Params serializes to an object");
    let old = fields.get(name).ok_or_else(|| {
        let known: Vec<&String> = fields.keys().collect();
        EngineError::module(MODULE_ID, format!("unknown parameter '{name}' (known: {known:?})"))
    })?;
    let new = if old.is_u64() {
        // Rounding is exact (not a transcendental function), so it is identical on every platform.
        serde_json::Value::from(value.round().max(0.0) as u64)
    } else {
        serde_json::Value::from(value)
    };
    fields.insert(name.to_string(), new);
    serde_json::from_value(json).map_err(|e| EngineError::module(MODULE_ID, format!("parameter '{name}': {e}")))
}

/// Varies parameter `name` in `steps` equal steps from the lower to the upper end of its range
/// and compares all rules at every step over seeds 1..=runs. Rules within `tie` percentage points
/// share a place in the ranking (see `rank`; `DEFAULT_TIE` is 0.1).
pub fn sweep(
    config: &WaterConfig,
    years: u32,
    runs: u32,
    name: &str,
    steps: u32,
    metric: Metric,
    tie: f64,
) -> Result<SweepResult, EngineError> {
    if !(tie >= 0.0 && tie.is_finite()) {
        return Err(EngineError::module(MODULE_ID, "tie margin must be a number >= 0"));
    }
    if steps < 2 {
        return Err(EngineError::module(MODULE_ID, "sweep needs at least 2 steps"));
    }
    if runs == 0 {
        return Err(EngineError::module(MODULE_ID, "sweep needs at least 1 run"));
    }
    let all = sweepable(config)?;
    let Some(Sweepable { unit, range: (lo, hi), current, .. }) = all.iter().find(|p| p.name == name).cloned() else {
        let names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
        return Err(EngineError::module(
            MODULE_ID,
            format!("parameter '{name}' has no range to sweep (sweepable: {names:?})"),
        ));
    };

    let mut points: Vec<SweepPoint> = Vec::new();
    for i in 0..steps {
        // Same formula for every platform: lo + (hi - lo) * i / (steps - 1).
        let raw = lo + (hi - lo) * f64::from(i) / f64::from(steps - 1);
        let params = with_param(&config.params, name, raw)?;
        // The value actually used (rounded for integer parameters).
        let value = serde_json::to_value(&params)
            .ok()
            .and_then(|v| v.get(name).and_then(serde_json::Value::as_f64))
            .unwrap_or(raw);
        if points.last().is_some_and(|p| p.value.to_bits() == value.to_bits()) {
            continue; // integer parameters: several steps can round to the same value
        }
        let rows = compare(&params, &config.groups, years, runs);
        let ranking = rank(&rows, metric, tie);
        points.push(SweepPoint { value, rows, ranking });
    }

    let flips = points
        .windows(2)
        .filter(|w| w[0].ranking != w[1].ranking)
        .map(|w| Flip {
            between: (w[0].value, w[1].value),
            before: w[0].ranking.clone(),
            after: w[1].ranking.clone(),
            overtakes: overtakes(&w[0].ranking, &w[1].ranking),
        })
        .collect();
    let ranking_at_current = rank(&compare(&config.params, &config.groups, years, runs), metric, tie);

    Ok(SweepResult {
        param: name.to_string(),
        unit,
        range: (lo, hi),
        current,
        metric,
        tie,
        runs,
        years,
        ranking_at_current,
        points,
        flips,
    })
}

/// Short text form of a ranking, e.g. `council > veto > lottery = majority`.
pub fn ranking_text(ranking: &Ranking) -> String {
    ranking
        .iter()
        .map(|place| place.iter().map(|r| r.key()).collect::<Vec<_>>().join(" = "))
        .collect::<Vec<_>>()
        .join(" > ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Group;

    fn config() -> WaterConfig {
        WaterConfig { rule: Rule::Council, groups: Group::reference(), params: Params::default(), sectors: None }
    }

    fn row(rule: Rule, peace: f64, lost: f64) -> CompareRow {
        CompareRow { rule, name: String::new(), peace, worst: 0.0, lost }
    }

    #[test]
    fn ranking_orders_best_first_and_groups_ties() {
        let rows = vec![
            row(Rule::Majority, 10.0, 0.0),
            row(Rule::Veto, 50.0, 5.0),
            row(Rule::Lottery, 10.0, 0.0),
            row(Rule::Council, 70.0, 3.0),
        ];
        assert_eq!(ranking_text(&rank(&rows, Metric::Peace, 0.0)), "council > veto > majority = lottery");
        // Lower is better for lost water.
        assert_eq!(ranking_text(&rank(&rows, Metric::Lost, 0.0)), "majority = lottery > council > veto");
    }

    #[test]
    fn tie_margin_absorbs_rounding_residues() {
        let rows = vec![
            row(Rule::Majority, 0.0, -1.0e-16),
            row(Rule::Veto, 0.0, 12.7),
            row(Rule::Lottery, 0.0, 0.0),
            row(Rule::Council, 0.0, 3.0),
        ];
        // Without a margin the residue decides; with the default margin both share first place.
        assert_eq!(ranking_text(&rank(&rows, Metric::Lost, 0.0)), "majority > lottery > council > veto");
        assert_eq!(ranking_text(&rank(&rows, Metric::Lost, DEFAULT_TIE)), "majority = lottery > council > veto");
        // A place is measured from its first value: 0, 0.08, 0.16 with margin 0.1 -> two places.
        let rows = vec![row(Rule::Majority, 0.0, 0.0), row(Rule::Veto, 0.0, 0.08), row(Rule::Lottery, 0.0, 0.16)];
        assert_eq!(ranking_text(&rank(&rows, Metric::Lost, 0.1)), "majority = veto > lottery");
    }

    #[test]
    fn overtakes_ignores_ties_and_finds_reversals() {
        let r = |v: Vec<Vec<Rule>>| v;
        use Rule::*;
        // Only a tie forms: no reversal.
        assert!(overtakes(&r(vec![vec![Council], vec![Veto]]), &r(vec![vec![Council, Veto]])).is_empty());
        // Veto passes council.
        assert_eq!(
            overtakes(&r(vec![vec![Council], vec![Veto]]), &r(vec![vec![Veto], vec![Council]])),
            vec![(Veto, Council)]
        );
    }

    #[test]
    fn with_param_sets_floats_and_rounds_integers() {
        let p = with_param(&Params::default(), "mean", 97.5).unwrap();
        assert_eq!(p.mean, 97.5);
        let p = with_param(&Params::default(), "split_years", 4.5).unwrap();
        assert_eq!(p.split_years, 5);
        assert!(with_param(&Params::default(), "nonsense", 1.0).is_err());
    }

    #[test]
    fn sweep_covers_the_range_and_reports_flips() {
        let r = sweep(&config(), 30, 20, "mean", 5, Metric::Peace, DEFAULT_TIE).unwrap();
        let values: Vec<f64> = r.points.iter().map(|p| p.value).collect();
        assert_eq!(values, vec![50.0, 70.0, 90.0, 110.0, 130.0]);
        assert_eq!(r.range, (50.0, 130.0));
        assert_eq!(r.current, 85.0);
        // Every flip lies between two neighbouring steps whose rankings differ.
        for f in &r.flips {
            assert_ne!(f.before, f.after);
        }
        // At the configured value the ranking equals a plain comparison.
        let plain = rank(&compare(&Params::default(), &Group::reference(), 30, 20), Metric::Peace, DEFAULT_TIE);
        assert_eq!(r.ranking_at_current, plain);
    }

    #[test]
    fn integer_parameters_are_not_repeated() {
        let r = sweep(&config(), 10, 5, "split_years", 21, Metric::Peace, DEFAULT_TIE).unwrap();
        let values: Vec<f64> = r.points.iter().map(|p| p.value).collect();
        assert_eq!(values, (1..=10).map(f64::from).collect::<Vec<_>>());
    }

    #[test]
    fn rejects_unknown_parameters_and_bad_steps() {
        let t = DEFAULT_TIE;
        assert!(sweep(&config(), 10, 5, "nonsense", 5, Metric::Peace, t).is_err());
        assert!(sweep(&config(), 10, 5, "mean", 1, Metric::Peace, t).is_err());
        assert!(sweep(&config(), 10, 0, "mean", 5, Metric::Peace, t).is_err());
        assert!(sweep(&config(), 10, 5, "mean", 5, Metric::Peace, -1.0).is_err());
        assert!(sweep(&config(), 10, 5, "mean", 5, Metric::Peace, f64::NAN).is_err());
        // Groups have no range and cannot be swept.
        assert!(sweep(&config(), 10, 5, "group.Farmers.need", 5, Metric::Peace, t).is_err());
    }

    #[test]
    fn sweep_is_deterministic() {
        let a = sweep(&config(), 30, 10, "voice", 6, Metric::Worst, DEFAULT_TIE).unwrap();
        let b = sweep(&config(), 30, 10, "voice", 6, Metric::Worst, DEFAULT_TIE).unwrap();
        assert_eq!(a, b);
    }
}
