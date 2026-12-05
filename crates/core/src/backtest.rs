//! Backtest: compares a simulated variable with what really happened (docs/backtest.md).
//!
//! A scenario names the comparison in its `[backtest]` section:
//!
//! ```toml
//! [backtest]
//! variable = "population_ages.total"     # simulated, one value per region and year
//! pack = "un_wpp_2024_population"        # data pack with the observed values
//! series = "population"
//! ```
//!
//! The model of the scenario must only use data from before `start_year` (for the age-group model:
//! `calibration_years`); the observed values of the simulated years are read here, after the run,
//! and never reach a module.
//!
//! For every region and year: `error = 100 × (simulated − observed) / observed` in percent. Regions
//! with an observed value of 0 or less are left out and counted. As a yardstick, the same is computed
//! for a "naive" forecast in which the value stays as it was at the end of the year before the start.

use serde::{Deserialize, Serialize};

use crate::data::{Catalog, PackMeta, Profile};
use crate::engine::Engine;
use crate::error::EngineError;
use crate::num::sum;

/// `[backtest]` of a scenario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BacktestSpec {
    /// Simulated variable (per region).
    pub variable: String,
    /// Data pack and series with the observed values (same unit as the variable).
    pub pack: String,
    pub series: String,
}

/// Result for one region over the whole test period.
#[derive(Debug, Clone, Serialize)]
pub struct RegionResult {
    pub region: String,
    /// Values in the last year.
    pub simulated: f64,
    pub observed: f64,
    /// Error in the last year, percent of the observed value.
    pub error_percent: f64,
    /// Mean of the absolute errors over all years of the test period, percent.
    pub mean_abs_error_percent: f64,
    /// Error of the naive forecast (no change) in the last year, percent.
    pub naive_error_percent: f64,
}

/// Sum over all compared regions in one year.
#[derive(Debug, Clone, Serialize)]
pub struct YearResult {
    pub year: i32,
    pub simulated: f64,
    pub observed: f64,
    pub error_percent: f64,
    pub naive_error_percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Backtest {
    pub variable: String,
    /// `pack/series` of the observed values.
    pub observed: String,
    pub unit: String,
    /// Test period: first and last simulated year.
    pub first_year: i32,
    pub last_year: i32,
    /// Regions compared, and regions left out (observed value 0 or less in some year).
    pub regions_compared: usize,
    pub regions_left_out: Vec<String>,
    /// Median over the regions of the absolute error in the last year, percent; model and naive.
    pub median_abs_error_percent: f64,
    pub naive_median_abs_error_percent: f64,
    /// Regions whose error in the last year is at most 5 % / 10 % (absolute).
    pub within_5_percent: usize,
    pub within_10_percent: usize,
    /// Regions where the model is closer than the naive forecast in the last year.
    pub better_than_naive: usize,
    /// Sum of all compared regions at the end of the year before the start: the naive forecast.
    pub start_total: f64,
    /// Sum of all compared regions, every year.
    pub total: Vec<YearResult>,
    /// Every compared region, in the order of the scenario.
    pub regions: Vec<RegionResult>,
}

fn error(message: String) -> EngineError {
    EngineError::Scenario(format!("[backtest]: {message}"))
}

fn percent(simulated: f64, observed: f64) -> f64 {
    100.0 * (simulated - observed) / observed
}

/// Median of the values (mean of the two middle ones for an even count); 0 for no values.
fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match n {
        0 => 0.0,
        _ if n % 2 == 1 => v[n / 2],
        _ => (v[n / 2 - 1] + v[n / 2]) / 2.0,
    }
}

/// Compares the finished run in `engine` with the observed series. Returns the result and the pack
/// read for it (its licence and attribution belong into the output).
pub fn compare(
    engine: &Engine,
    spec: &BacktestSpec,
    catalog: &Catalog,
    profile: Profile,
) -> Result<(Backtest, PackMeta), EngineError> {
    let record = engine.record();
    let meta = record
        .variables
        .iter()
        .find(|v| v.id == spec.variable)
        .ok_or_else(|| error(format!("the run has no variable '{}'", spec.variable)))?;
    let pack = catalog.get(&spec.pack, profile)?;
    let series = pack.series(&spec.series)?;
    if series.unit != meta.unit {
        return Err(error(format!(
            "'{}' is in '{}', the series '{}' in '{}'",
            spec.variable, meta.unit, spec.series, series.unit
        )));
    }
    let frames = &record.frames;
    let (first, last) = match (frames.first(), frames.last()) {
        (Some(a), Some(b)) => (a.year, b.year),
        _ => return Err(error("the run has no years".into())),
    };

    // Observed values: the year before the start (naive forecast) and every simulated year.
    let mut compared = Vec::new(); // (index in the variable, region, observed per year, start value)
    let mut left_out = Vec::new();
    for (i, region) in meta.labels.iter().enumerate() {
        let start = series.get(region, first - 1)?;
        let observed: Vec<f64> = frames.iter().map(|f| series.get(region, f.year)).collect::<Result<_, _>>()?;
        if start > 0.0 && observed.iter().all(|v| *v > 0.0) {
            compared.push((i, region.clone(), observed, start));
        } else {
            left_out.push(region.clone());
        }
    }

    let mut regions = Vec::new();
    for (i, region, observed, start) in &compared {
        let simulated: Vec<f64> = frames.iter().map(|f| f.values[&spec.variable][*i]).collect();
        let abs: Vec<f64> = simulated.iter().zip(observed).map(|(s, o)| percent(*s, *o).abs()).collect();
        let n = observed.len() - 1;
        regions.push(RegionResult {
            region: region.clone(),
            simulated: simulated[n],
            observed: observed[n],
            error_percent: percent(simulated[n], observed[n]),
            mean_abs_error_percent: sum(&abs) / abs.len() as f64,
            naive_error_percent: percent(*start, observed[n]),
        });
    }

    let start_total = sum(&compared.iter().map(|c| c.3).collect::<Vec<f64>>());
    let total = frames
        .iter()
        .enumerate()
        .map(|(k, f)| {
            let simulated = sum(&compared.iter().map(|c| f.values[&spec.variable][c.0]).collect::<Vec<f64>>());
            let observed = sum(&compared.iter().map(|c| c.2[k]).collect::<Vec<f64>>());
            YearResult {
                year: f.year,
                simulated,
                observed,
                error_percent: percent(simulated, observed),
                naive_error_percent: percent(start_total, observed),
            }
        })
        .collect();

    let model_abs: Vec<f64> = regions.iter().map(|r| r.error_percent.abs()).collect();
    let naive_abs: Vec<f64> = regions.iter().map(|r| r.naive_error_percent.abs()).collect();
    let result = Backtest {
        variable: spec.variable.clone(),
        observed: format!("{}/{}", spec.pack, spec.series),
        unit: meta.unit.clone(),
        first_year: first,
        last_year: last,
        regions_compared: regions.len(),
        regions_left_out: left_out,
        median_abs_error_percent: median(&model_abs),
        naive_median_abs_error_percent: median(&naive_abs),
        within_5_percent: model_abs.iter().filter(|e| **e <= 5.0).count(),
        within_10_percent: model_abs.iter().filter(|e| **e <= 10.0).count(),
        better_than_naive: model_abs.iter().zip(&naive_abs).filter(|(m, n)| m < n).count(),
        start_total,
        total,
        regions,
    };
    Ok((result, pack.meta.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_of_odd_even_and_empty() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), 2.5);
        assert_eq!(median(&[]), 0.0);
    }

    #[test]
    fn percent_error() {
        assert_eq!(percent(110.0, 100.0), 10.0);
        assert_eq!(percent(90.0, 100.0), -10.0);
    }
}
