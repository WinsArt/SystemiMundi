//! Population by age group: four stocks per country with flows between them
//! (docs/formulas/population_ages.md).
//!
//! Age groups: 0–14, 15–49, 50–64, 65 and older. Every year, for every region and group g:
//!
//! ```text
//! population_g(Y) = population_g(Y-1) + inflow_g(Y) - deaths_g(Y) - ageing_out_g(Y) + net_migration_g(Y)
//!
//! inflow of 0–14      = births
//! inflow of the others = ageing out of the group below (people turning 15, 50, 65)
//! ```
//!
//! The UN numbers are scaled to the simulated group and multiplied by the factors of the scenario:
//!
//! ```text
//! scale_g(Y)        = population_g(Y-1) / population_g,UN(Y-1)          (1 if the UN value is 0)
//! births(Y)         = birth_rate_factor × births_UN(Y) × scale_15-49(Y)  (mothers are mostly 15–49)
//!                     × (1 + birth_change(Y)) if `birth_change` names a variable of another module
//! deaths_g(Y)       = death_rate_factor × deaths_g,UN(Y) × scale_g(Y)
//!                     × (1 + child_death_change(Y-1)) for the group 0–14 if `child_death_change` names a
//!                     variable of another module (its value of the year before: no loop within a year)
//! ageing_out_g(Y)   = ageing_g,UN(Y) × scale_g(Y)
//! net_migration_g(Y) = migration_factor × net_migration_g,UN(Y)          (people, not a rate)
//!                     + migration_change(Y-1) × population_g(Y-1) / population(Y-1) if `migration_change`
//!                     names a variable of another module (extra people per year, shared by the age groups;
//!                     its value of the year before: no loop within a year)
//! ```
//!
//! The UN publishes no migration by age. `net_migration_g,UN` is therefore computed from the balance
//! of the UN numbers (what the published stocks, births, deaths and ageing do not explain); it also
//! holds rounding and the approximation of the ageing flows. With all factors 1 the simulated groups
//! equal the UN numbers exactly: every scale is exactly 1, and all values are whole or half numbers
//! below 2^52, so every sum is exact.
//!
//! What the groups add over the total model: births follow the number of people aged 15–49, so fewer
//! births today mean fewer parents in 15 to 35 years (echo), and fewer deaths make the group 65+
//! grow (ageing). Groups are still coarse: within a group everyone counts the same.
//!
//! A group that would become negative is set to 0; the number of such cases is in the summary.
//!
//! Calibrated rates (backtest, `calibration_years = k`): instead of following the UN flows year by
//! year, the model learns fixed rates from the k years before `start_year` and reads no data after
//! them. For every region and group, summed over the calibration years C:
//!
//! ```text
//! b    = Σ births / Σ population_15-49(Y-1)        births per person aged 15–49
//! d_g  = Σ deaths_g / Σ population_g(Y-1)         and likewise ageing_out_g and net_migration_g
//! births(Y) = birth_rate_factor × b × population_15-49(Y-1), deaths_g(Y) = death_rate_factor × d_g × population_g(Y-1), ...
//! ```
//!
//! Comparing such a run with what really happened is the backtest (docs/backtest.md).
//! Three further options let the rates change over time, learned only from data before the start
//! (`mortality`, `migration`, `fertility`; formulas in docs/formulas/population_ages.md, curves in
//! `trends.rs`).
//!
//! Rates of the year (shown by the historical mode of the web page), per 1000 people:
//!
//! ```text
//! mean(Y)          = (population(Y-1) + population(Y)) / 2      (stand-in for the mid-year population)
//! birth_rate(Y)    = 1000 × births(Y) / mean(Y)                 (0 if mean is 0; likewise below)
//! death_rate(Y)    = 1000 × deaths(Y) / mean(Y)
//! migration_rate(Y) = 1000 × net_migration(Y) / mean(Y)
//! births_per_15_49(Y) = 1000 × births(Y) / mean of the group 15–49
//! ```

use serde::Deserialize;
use systemimundi_core::num::{js_max, sum};
use systemimundi_core::scenario::parse_config;
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, Read, Series, VarMeta};

use crate::trends::{
    FERTILITY_BANDS, FERTILITY_ONSET_DROP, MIN_CASES, MORTALITY_BANDS, TransitionCurve, falling_slope,
};

pub const MODULE_ID: &str = "population_ages";

/// Age groups, youngest first. Suffix of the series and variable names.
pub const GROUPS: [&str; 4] = ["0_14", "15_49", "50_64", "65_plus"];
/// Ages at which people move into the next group (15, 50, 65), one per border between groups.
pub const BORDERS: [u32; 3] = [15, 50, 65];
/// Index of the group whose size scales the births (15–49).
const MOTHERS: usize = 1;

pub const TOTAL: &str = "population_ages.total";
pub const BIRTHS: &str = "population_ages.births";
pub const DEATHS: &str = "population_ages.deaths";
pub const NET_MIGRATION: &str = "population_ages.net_migration";
pub const BIRTH_RATE: &str = "population_ages.birth_rate";
pub const DEATH_RATE: &str = "population_ages.death_rate";
pub const MIGRATION_RATE: &str = "population_ages.migration_rate";
pub const BIRTHS_PER_15_49: &str = "population_ages.births_per_15_49";

/// Variable of one age group, e.g. `population_ages.age_15_49`.
pub fn group_var(group: &str) -> String {
    format!("{MODULE_ID}.age_{group}")
}

/// `[modules.population_ages]` of a scenario.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgesConfig {
    /// Pack with the age series (population_*, deaths_*, ageing_*).
    #[serde(default = "default_age_pack")]
    pub age_pack: String,
    /// Pack with the series `births`.
    #[serde(default = "default_pack")]
    pub pack: String,
    #[serde(default = "one")]
    pub birth_rate_factor: f64,
    #[serde(default = "one")]
    pub death_rate_factor: f64,
    #[serde(default = "one")]
    pub migration_factor: f64,
    /// Backtest: learn fixed rates from this many years before `start_year` and read no data after
    /// them. Not set = follow the UN flows of every simulated year.
    #[serde(default)]
    pub calibration_years: Option<u32>,
    /// Backtest only: "fixed" (death rates as in the calibration years, default), "trend" (each
    /// country's falling trend of the calibration years continues) or "transition" (death rates fall
    /// as they fell in all countries at the same level up to the start).
    #[serde(default = "default_fixed")]
    pub mortality: String,
    /// Backtest only: "rate" (net migration per person, default) or "people" (the mean number of
    /// people per year of the calibration years).
    #[serde(default = "default_migration")]
    pub migration: String,
    /// Backtest only: "fixed" (births per person aged 15–49 as in the calibration years, default) or
    /// "transition" (children per woman change as in the demographic transition learned from all
    /// countries up to the start; series `fertility` of `pack`).
    #[serde(default = "default_fixed")]
    pub fertility: String,
    /// Optional: a per-country variable of another module, read in the same year, by which the births
    /// change (0 = none, -0.1 = 10 % fewer), e.g. "education.birth_change" (docs/education.md):
    /// births × (1 + change). Not set = no change.
    #[serde(default)]
    pub birth_change: Option<String>,
    /// Which year of `birth_change` is read: "current" (default, the same year; the other module runs first) or
    /// "previous" (the year before, 0 in the first year), for scenarios where the other module itself needs this
    /// model in the same year, e.g. a growth model that reads the workers (docs/education_economy.md).
    #[serde(default = "default_current")]
    pub birth_change_year: String,
    /// Optional: a per-country variable of another module, read with its value of the year before, by which
    /// the deaths of the group 0–14 change (0 = none, -0.1 = 10 % fewer), e.g. "health.child_death_change"
    /// (docs/health_population.md): deaths × (1 + change). The year before, because the other module may
    /// itself read this model in the same year (births, people); in the first year the value is 0.
    #[serde(default)]
    pub child_death_change: Option<String>,
    /// Optional: a per-country variable of another module in people per year, read with its value of the year
    /// before, added to the net migration (+ more people arrive, − more leave), e.g. "conflict.migration_change"
    /// (docs/conflict_population.md). It is shared by the age groups as the people at the start of the year. The
    /// year before, because the other module may itself read this model in the same year; in the first year it is 0.
    #[serde(default)]
    pub migration_change: Option<String>,
}

fn default_migration() -> String {
    "rate".into()
}
fn default_current() -> String {
    "current".into()
}
fn default_fixed() -> String {
    "fixed".into()
}

fn default_age_pack() -> String {
    "un_wpp_2024_ages".into()
}
fn default_pack() -> String {
    "un_wpp_2024_population".into()
}
fn one() -> f64 {
    1.0
}

/// The UN numbers of one year, per group and region: `[group][region]`.
struct YearData {
    /// UN population of each group at the end of the previous year.
    previous_un: Vec<Vec<f64>>,
    births: Vec<f64>,
    deaths: Vec<Vec<f64>>,
    /// People leaving each group into the next one (the last group has none: zeros).
    ageing: Vec<Vec<f64>>,
    /// Net migration per group, computed from the balance of the UN numbers.
    net_migration: Vec<Vec<f64>>,
}

/// Fixed rates per person, learned from the calibration years: `[group][region]` or `[region]`.
struct Rates {
    /// Births per person aged 15–49.
    births: Vec<f64>,
    deaths: Vec<Vec<f64>>,
    ageing: Vec<Vec<f64>>,
    net_migration: Vec<Vec<f64>>,
    /// Yearly trend of each death rate (`mortality = "trend"`; otherwise 0), and the middle of the
    /// calibration years, where the trend factor is 1.
    death_slope: Vec<Vec<f64>>,
    centre: f64,
    /// Mean net migration in people per year (`migration = "people"`).
    migration_people: Option<Vec<Vec<f64>>>,
    /// Children per woman following the transition curve (`fertility = "transition"`).
    transition: Option<Transition>,
    /// Death rates following the mortality curves (`mortality = "transition"`).
    mortality: Option<MortalityTransition>,
}

/// Death rates per group and region following one transition curve per group.
struct MortalityTransition {
    /// Natural logarithm of the death rate in the current year, `[group][region]`.
    level: Vec<Vec<f64>>,
    curves: Vec<TransitionCurve>,
}

/// State of the fertility transition per region.
struct Transition {
    /// Births per person aged 15–49 per child per woman, from the calibration years.
    ratio: Vec<f64>,
    /// Children per woman in the current year.
    level: Vec<f64>,
    curve: TransitionCurve,
}

pub struct PopulationByAge {
    config: AgesConfig,
    /// UN numbers of every simulated year (following the UN flows).
    years: Vec<YearData>,
    /// Fixed rates (backtest with `calibration_years`); then `years` stays empty.
    rates: Option<Rates>,
    /// Simulated population `[group][region]` at the end of the last computed year.
    stock: Vec<Vec<f64>>,
    world_start: f64,
    /// UN population of the last year; unknown (None) to a backtest.
    world_un_end: Option<f64>,
    /// Group-region-years that would have become negative and were set to 0.
    clamped: u32,
}

fn error(message: String) -> EngineError {
    EngineError::module(MODULE_ID, message)
}

/// Values of a series for all regions in one year.
fn row(series: &Series, regions: &[String], year: i32, name: &str) -> Result<Vec<f64>, EngineError> {
    regions.iter().map(|r| series.get(r, year).map_err(|e| error(format!("series '{name}': {e}")))).collect()
}

/// Sum over the groups for every region: `[group][region]` -> `[region]`.
fn totals(groups: &[Vec<f64>]) -> Vec<f64> {
    (0..groups[0].len()).map(|i| sum(&groups.iter().map(|g| g[i]).collect::<Vec<f64>>())).collect()
}

/// Fixed rates per person from the calibration years: for every region (and group)
/// `Σ flow / Σ stock at the start of the year`, 0 where the stock sum is 0.
fn calibrate(years: &[YearData], n: usize) -> Rates {
    let ratio = |flow: &dyn Fn(&YearData, usize) -> f64, stock: &dyn Fn(&YearData, usize) -> f64| -> Vec<f64> {
        (0..n)
            .map(|i| {
                let f = sum(&years.iter().map(|y| flow(y, i)).collect::<Vec<f64>>());
                let s = sum(&years.iter().map(|y| stock(y, i)).collect::<Vec<f64>>());
                if s > 0.0 { f / s } else { 0.0 }
            })
            .collect()
    };
    let per_group = |flow: fn(&YearData) -> &Vec<Vec<f64>>| -> Vec<Vec<f64>> {
        (0..GROUPS.len()).map(|g| ratio(&|y, i| flow(y)[g][i], &|y, i| y.previous_un[g][i])).collect()
    };
    Rates {
        births: ratio(&|y, i| y.births[i], &|y, i| y.previous_un[MOTHERS][i]),
        deaths: per_group(|y| &y.deaths),
        ageing: per_group(|y| &y.ageing),
        net_migration: per_group(|y| &y.net_migration),
        death_slope: vec![vec![0.0; n]; GROUPS.len()],
        centre: 0.0,
        migration_people: None,
        transition: None,
        mortality: None,
    }
}

/// Falling trend of the death rate of every group and region over the calibration years
/// (`deaths_g(Y) / population_g(Y-1)` per year, see [`falling_slope`]).
fn death_trends(years: &[YearData], calendar: &[i32], n: usize) -> Vec<Vec<f64>> {
    let x: Vec<f64> = calendar.iter().map(|y| *y as f64).collect();
    (0..GROUPS.len())
        .map(|g| {
            (0..n)
                .map(|i| {
                    let rates: Vec<f64> = years
                        .iter()
                        .map(|y| if y.previous_un[g][i] > 0.0 { y.deaths[g][i] / y.previous_un[g][i] } else { 0.0 })
                        .collect();
                    falling_slope(&x, &rates)
                })
                .collect()
        })
        .collect()
}

/// `1000 × flow / people` for every region; 0 where there are no people.
fn per_thousand(flow: &[f64], people: &[f64]) -> Vec<f64> {
    flow.iter().zip(people).map(|(f, p)| if *p > 0.0 { 1000.0 * f / p } else { 0.0 }).collect()
}

impl PopulationByAge {
    pub fn new(config: AgesConfig) -> Result<Self, EngineError> {
        for (name, v, lo, hi) in [
            ("birth_rate_factor", config.birth_rate_factor, 0.0, 3.0),
            ("death_rate_factor", config.death_rate_factor, 0.0, 3.0),
            ("migration_factor", config.migration_factor, -3.0, 3.0),
        ] {
            if !v.is_finite() || v < lo || v > hi {
                return Err(error(format!("`{name}` must be between {lo} and {hi}, got {v}")));
            }
        }
        if let Some(k) = config.calibration_years
            && !(1..=50).contains(&k)
        {
            return Err(error(format!("`calibration_years` must be between 1 and 50, got {k}")));
        }
        if !["rate", "people"].contains(&config.migration.as_str()) {
            return Err(error(format!("`migration` must be \"rate\" or \"people\", got \"{}\"", config.migration)));
        }
        if !["fixed", "trend", "transition"].contains(&config.mortality.as_str()) {
            return Err(error(format!(
                "`mortality` must be \"fixed\", \"trend\" or \"transition\", got \"{}\"",
                config.mortality
            )));
        }
        if !["fixed", "transition"].contains(&config.fertility.as_str()) {
            return Err(error(format!(
                "`fertility` must be \"fixed\" or \"transition\", got \"{}\"",
                config.fertility
            )));
        }
        if !["current", "previous"].contains(&config.birth_change_year.as_str()) {
            return Err(error(format!(
                "`birth_change_year` must be \"current\" or \"previous\", got \"{}\"",
                config.birth_change_year
            )));
        }
        let trends = config.mortality != "fixed" || config.migration != "rate" || config.fertility != "fixed";
        if trends && config.calibration_years.is_none() {
            return Err(error("`mortality`, `migration` and `fertility` need `calibration_years` (backtest)".into()));
        }
        Ok(PopulationByAge {
            config,
            years: Vec::new(),
            rates: None,
            stock: Vec::new(),
            world_start: 0.0,
            world_un_end: None,
            clamped: 0,
        })
    }
}

impl Module for PopulationByAge {
    fn id(&self) -> &str {
        MODULE_ID
    }

    fn declare(&self) -> Declaration {
        let mut writes = vec![
            VarMeta::per_region(TOTAL, "people", "Population at the end of the year (sum of the age groups)"),
            VarMeta::per_region(BIRTHS, "people/year", "Births during the year"),
            VarMeta::per_region(DEATHS, "people/year", "Deaths during the year, all ages"),
            VarMeta::per_region(NET_MIGRATION, "people/year", "Net migration during the year, all ages"),
            VarMeta::per_region(BIRTH_RATE, "per1000/year", "Births per 1000 people (mean of the year)"),
            VarMeta::per_region(DEATH_RATE, "per1000/year", "Deaths per 1000 people (mean of the year)"),
            VarMeta::per_region(MIGRATION_RATE, "per1000/year", "Net migration per 1000 people (mean of the year)"),
            VarMeta::per_region(
                BIRTHS_PER_15_49,
                "per1000/year",
                "Births per 1000 people aged 15–49 (mean of the year)",
            ),
        ];
        for (g, group) in GROUPS.iter().enumerate() {
            let label = match g {
                0 => "Population aged 0–14 at the end of the year",
                1 => "Population aged 15–49 at the end of the year",
                2 => "Population aged 50–64 at the end of the year",
                _ => "Population aged 65 and older at the end of the year",
            };
            writes.push(VarMeta::per_region(&group_var(group), "people", label));
        }
        let mut reads = Vec::new();
        let mut reads_previous = Vec::new();
        if let Some(id) = &self.config.birth_change {
            if self.config.birth_change_year == "previous" {
                reads_previous.push(Read::new(id, "1"));
            } else {
                reads.push(Read::new(id, "1"));
            }
        }
        if let Some(id) = &self.config.child_death_change {
            reads_previous.push(Read::new(id, "1"));
        }
        if let Some(id) = &self.config.migration_change {
            reads_previous.push(Read::new(id, "people/year"));
        }
        Declaration { writes, reads, reads_previous }
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        let ages = ctx.data(&self.config.age_pack)?;
        let load = |name: &str, unit: &str| -> Result<std::sync::Arc<Series>, EngineError> {
            let series = ages.series(name)?;
            if series.unit != unit {
                return Err(error(format!("series '{name}' is in '{}', expected '{unit}'", series.unit)));
            }
            Ok(series)
        };
        let mut population = Vec::new();
        let mut deaths = Vec::new();
        for group in GROUPS {
            population.push(load(&format!("population_{group}"), "people")?);
            deaths.push(load(&format!("deaths_{group}"), "people/year")?);
        }
        let mut ageing = Vec::new();
        for age in BORDERS {
            ageing.push(load(&format!("ageing_{age}"), "people/year")?);
        }
        let births = ctx.data(&self.config.pack)?.series("births")?;
        if births.unit != "people/year" {
            return Err(error(format!("series 'births' is in '{}', expected 'people/year'", births.unit)));
        }

        let first = ctx.year();
        let last = first + ctx.steps() as i32 - 1;
        let groups_in = |year: i32| -> Result<Vec<Vec<f64>>, EngineError> {
            GROUPS.iter().zip(&population).map(|(g, s)| row(s, &regions, year, &format!("population_{g}"))).collect()
        };
        self.stock = groups_in(first - 1)
            .map_err(|e| error(format!("the simulation needs the population at the end of {}: {e}", first - 1)))?;
        self.world_start = sum(&totals(&self.stock));
        let zeros = vec![0.0; regions.len()];
        // The UN numbers of one year, with the net migration per group implied by the balance.
        let year_data = |year: i32| -> Result<YearData, EngineError> {
            let previous_un = groups_in(year - 1)?;
            let now_un = groups_in(year)?;
            let births_un = row(&births, &regions, year, "births")?;
            let deaths_un: Vec<Vec<f64>> = GROUPS
                .iter()
                .zip(&deaths)
                .map(|(g, s)| row(s, &regions, year, &format!("deaths_{g}")))
                .collect::<Result<_, _>>()?;
            let mut ageing_un: Vec<Vec<f64>> = BORDERS
                .iter()
                .zip(&ageing)
                .map(|(a, s)| row(s, &regions, year, &format!("ageing_{a}")))
                .collect::<Result<_, _>>()?;
            ageing_un.push(zeros.clone()); // nobody leaves the oldest group by ageing
            // Net migration per group: what the UN numbers of the group do not explain otherwise.
            // Written in the same order as the balance in `step`, so that replaying it is exact.
            let mut net_migration = Vec::new();
            for g in 0..GROUPS.len() {
                let inflow = if g == 0 { &births_un } else { &ageing_un[g - 1] };
                net_migration.push(
                    (0..regions.len())
                        .map(|i| now_un[g][i] - (previous_un[g][i] + inflow[i] - deaths_un[g][i] - ageing_un[g][i]))
                        .collect(),
                );
            }
            Ok(YearData { previous_un, births: births_un, deaths: deaths_un, ageing: ageing_un, net_migration })
        };
        self.years.clear();
        self.rates = None;
        match self.config.calibration_years {
            None => {
                self.world_un_end = Some(sum(&totals(&groups_in(last)?)));
                for year in first..=last {
                    self.years.push(year_data(year)?);
                }
            }
            Some(k) => {
                // Only the calibration years first-k ..= first-1 are read; nothing after them.
                let calibration: Vec<YearData> = (first - k as i32..first)
                    .map(|y| year_data(y).map_err(|e| error(format!("calibration year {y}: {e}"))))
                    .collect::<Result<_, _>>()?;
                self.world_un_end = None; // a backtest must not know it
                let mut rates = calibrate(&calibration, regions.len());
                let years: Vec<i32> = (first - k as i32..first).collect();
                rates.centre = sum(&years.iter().map(|y| *y as f64).collect::<Vec<f64>>()) / k as f64;
                if self.config.mortality == "trend" {
                    rates.death_slope = death_trends(&calibration, &years, regions.len());
                }
                if self.config.mortality == "transition" {
                    // Every country's death rate per group from 1950 to the end of the calibration,
                    // as logarithms (−∞ where nobody died or nobody lived: a gap for the curve).
                    let mut level = Vec::new();
                    let mut curves = Vec::new();
                    for (g, group) in GROUPS.iter().enumerate() {
                        let mut history = Vec::new();
                        for r in &regions {
                            let mut logs = Vec::new();
                            for y in 1950..first {
                                let d =
                                    deaths[g].get(r, y).map_err(|e| error(format!("series 'deaths_{group}': {e}")))?;
                                let p = population[g]
                                    .get(r, y - 1)
                                    .map_err(|e| error(format!("series 'population_{group}': {e}")))?;
                                logs.push(if d > 0.0 && p > 0.0 { libm::log(d / p) } else { f64::NEG_INFINITY });
                            }
                            history.push(logs);
                        }
                        // Start: the death rate of the last calibration year (or of the calibration
                        // years together if that year had none).
                        level.push(
                            (0..regions.len())
                                .map(|i| match history[i].last() {
                                    Some(l) if l.is_finite() => *l,
                                    _ if rates.deaths[g][i] > 0.0 => libm::log(rates.deaths[g][i]),
                                    _ => f64::NEG_INFINITY,
                                })
                                .collect(),
                        );
                        curves.push(TransitionCurve::learn(&history, MORTALITY_BANDS));
                    }
                    rates.mortality = Some(MortalityTransition { level, curves });
                }
                if self.config.migration == "people" {
                    rates.migration_people = Some(
                        (0..GROUPS.len())
                            .map(|g| {
                                (0..regions.len())
                                    .map(|i| {
                                        sum(&calibration.iter().map(|y| y.net_migration[g][i]).collect::<Vec<f64>>())
                                            / k as f64
                                    })
                                    .collect()
                            })
                            .collect(),
                    );
                }
                if self.config.fertility == "transition" {
                    let fertility = ctx.data(&self.config.pack)?.series("fertility")?;
                    if fertility.unit != "children/woman" {
                        return Err(error(format!(
                            "series 'fertility' is in '{}', expected 'children/woman'",
                            fertility.unit
                        )));
                    }
                    // Every country's children per woman from 1950 to the end of the calibration.
                    let history: Vec<Vec<f64>> = regions
                        .iter()
                        .map(|r| (1950..first).map(|y| fertility.get(r, y)).collect::<Result<Vec<f64>, _>>())
                        .collect::<Result<_, _>>()
                        .map_err(|e| error(format!("series 'fertility': {e}")))?;
                    // Births per person aged 15–49 per child per woman in the calibration years.
                    let ratio = (0..regions.len())
                        .map(|i| {
                            let b = sum(&calibration.iter().map(|y| y.births[i]).collect::<Vec<f64>>());
                            let per = sum(&calibration
                                .iter()
                                .zip(&years)
                                .map(|(y, year)| history[i][(year - 1950) as usize] * y.previous_un[MOTHERS][i])
                                .collect::<Vec<f64>>());
                            if per > 0.0 { b / per } else { 0.0 }
                        })
                        .collect();
                    let level = history.iter().map(|h| h.last().copied().unwrap_or(0.0)).collect();
                    rates.transition = Some(Transition {
                        ratio,
                        level,
                        curve: TransitionCurve::learn_in_decline(&history, FERTILITY_BANDS, FERTILITY_ONSET_DROP),
                    });
                }
                self.rates = Some(rates);
            }
        }
        ctx.write(TOTAL, &totals(&self.stock))?;
        for id in [BIRTHS, DEATHS, NET_MIGRATION, BIRTH_RATE, DEATH_RATE, MIGRATION_RATE, BIRTHS_PER_15_49] {
            ctx.write(id, &zeros)?;
        }
        for (g, group) in GROUPS.iter().enumerate() {
            ctx.write(&group_var(group), &self.stock[g])?;
        }
        Ok(())
    }

    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let c = &self.config;
        let n = self.stock[0].len();
        let mut births = vec![0.0; n];
        let mut deaths = vec![vec![0.0; n]; GROUPS.len()];
        let mut ageing = vec![vec![0.0; n]; GROUPS.len()];
        let mut migration = vec![vec![0.0; n]; GROUPS.len()];
        // Stocks at the start of the year, for the rates below.
        let total_before = totals(&self.stock);
        let mothers_before = self.stock[MOTHERS].clone();
        // Change of the births from another module (same year), 1 + change per region; none = 1.
        let birth_multiplier: Option<Vec<f64>> = match &c.birth_change {
            Some(id) => {
                let change = if c.birth_change_year == "previous" { ctx.read_previous(id)? } else { ctx.read(id)? };
                if change.len() != n {
                    return Err(error(format!("`{id}` has {} values, expected one per region ({n})", change.len())));
                }
                Some(change.iter().map(|x| 1.0 + x).collect())
            }
            None => None,
        };
        // Change of the child deaths from another module (year before), 1 + change per region; none = 1.
        let child_death_multiplier: Option<Vec<f64>> = match &c.child_death_change {
            Some(id) => {
                let change = ctx.read_previous(id)?;
                if change.len() != n {
                    return Err(error(format!("`{id}` has {} values, expected one per region ({n})", change.len())));
                }
                Some(change.iter().map(|x| js_max(0.0, 1.0 + x)).collect())
            }
            None => None,
        };
        // Extra net migration from another module (year before), people per year per region; none = no change.
        let migration_extra: Option<Vec<f64>> = match &c.migration_change {
            Some(id) => {
                let extra = ctx.read_previous(id)?;
                if extra.len() != n {
                    return Err(error(format!("`{id}` has {} values, expected one per region ({n})", extra.len())));
                }
                Some(extra.to_vec())
            }
            None => None,
        };
        // All flows are computed from the stocks at the start of the year, before any group changes.
        if let Some(rates) = &mut self.rates {
            // Backtest: rates per person times the simulated stocks (docs/backtest.md).
            let since_centre = ctx.year() as f64 - rates.centre;
            if let Some(t) = &mut rates.transition {
                for i in 0..n {
                    t.level[i] = js_max(0.0, t.level[i] + t.curve.change_at(t.level[i]));
                }
            }
            if let Some(m) = &mut rates.mortality {
                for (level, curve) in m.level.iter_mut().zip(&m.curves) {
                    for l in level.iter_mut() {
                        if l.is_finite() {
                            *l += curve.change_at(*l);
                        }
                    }
                }
            }
            for i in 0..n {
                let per_person = match &rates.transition {
                    Some(t) => t.ratio[i] * t.level[i],
                    None => rates.births[i],
                };
                births[i] = c.birth_rate_factor * per_person * self.stock[MOTHERS][i];
                if let Some(m) = &birth_multiplier {
                    births[i] = js_max(0.0, births[i] * m[i]);
                }
                for g in 0..GROUPS.len() {
                    let p = self.stock[g][i];
                    let rate = match &rates.mortality {
                        // exp(−∞) = 0: no deaths where the group had none.
                        Some(m) => libm::exp(m.level[g][i]),
                        None => rates.deaths[g][i] * libm::exp(rates.death_slope[g][i] * since_centre),
                    };
                    deaths[g][i] = c.death_rate_factor * rate * p;
                    if let (0, Some(m)) = (g, &child_death_multiplier) {
                        deaths[g][i] *= m[i];
                    }
                    ageing[g][i] = rates.ageing[g][i] * p;
                    migration[g][i] = match &rates.migration_people {
                        Some(people) => c.migration_factor * people[g][i],
                        None => c.migration_factor * rates.net_migration[g][i] * p,
                    };
                }
            }
        } else {
            let data = &self.years[ctx.step() as usize];
            let scale = |stock: &[Vec<f64>], g: usize, i: usize| {
                if data.previous_un[g][i] > 0.0 { stock[g][i] / data.previous_un[g][i] } else { 1.0 }
            };
            for i in 0..n {
                births[i] = c.birth_rate_factor * data.births[i] * scale(&self.stock, MOTHERS, i);
                if let Some(m) = &birth_multiplier {
                    births[i] = js_max(0.0, births[i] * m[i]);
                }
                for g in 0..GROUPS.len() {
                    let s = scale(&self.stock, g, i);
                    deaths[g][i] = c.death_rate_factor * data.deaths[g][i] * s;
                    if let (0, Some(m)) = (g, &child_death_multiplier) {
                        deaths[g][i] *= m[i];
                    }
                    ageing[g][i] = data.ageing[g][i] * s;
                    migration[g][i] = c.migration_factor * data.net_migration[g][i];
                }
            }
        }
        // The extra migration, shared by the age groups as the people at the start of the year.
        if let Some(extra) = &migration_extra {
            for i in 0..n {
                if total_before[i] > 0.0 {
                    for g in 0..GROUPS.len() {
                        migration[g][i] += extra[i] * (self.stock[g][i] / total_before[i]);
                    }
                }
            }
        }
        for i in 0..n {
            for g in 0..GROUPS.len() {
                let inflow = if g == 0 { births[i] } else { ageing[g - 1][i] };
                // The balance, always in this order: stock + inflow - deaths - ageing out, then migration.
                let next = self.stock[g][i] + inflow - deaths[g][i] - ageing[g][i] + migration[g][i];
                if next < 0.0 {
                    self.clamped += 1;
                }
                self.stock[g][i] = js_max(0.0, next);
            }
        }
        let total = totals(&self.stock);
        let deaths = totals(&deaths);
        let migration = totals(&migration);
        let mean = |before: &[f64], after: &[f64]| -> Vec<f64> {
            before.iter().zip(after).map(|(b, a)| (b + a) / 2.0).collect()
        };
        let mean_total = mean(&total_before, &total);
        let mean_mothers = mean(&mothers_before, &self.stock[MOTHERS]);
        ctx.write(BIRTH_RATE, &per_thousand(&births, &mean_total))?;
        ctx.write(DEATH_RATE, &per_thousand(&deaths, &mean_total))?;
        ctx.write(MIGRATION_RATE, &per_thousand(&migration, &mean_total))?;
        ctx.write(BIRTHS_PER_15_49, &per_thousand(&births, &mean_mothers))?;
        ctx.write(TOTAL, &total)?;
        ctx.write(BIRTHS, &births)?;
        ctx.write(DEATHS, &deaths)?;
        ctx.write(NET_MIGRATION, &migration)?;
        for (g, group) in GROUPS.iter().enumerate() {
            ctx.write(&group_var(group), &self.stock[g])?;
        }
        Ok(())
    }

    fn assumptions(&self) -> Vec<Assumption> {
        let c = &self.config;
        let source = "scenario choice; 1 = as in the UN data (UN WPP 2024)";
        let mut list = vec![
            Assumption::new(
                "population_ages.birth_rate_factor",
                c.birth_rate_factor,
                "1",
                Some((0.5, 1.5)),
                source,
                "Births per person aged 15–49 relative to the UN data",
            ),
            Assumption::new(
                "population_ages.death_rate_factor",
                c.death_rate_factor,
                "1",
                Some((0.5, 1.5)),
                source,
                "Deaths per person of each age group relative to the UN data",
            ),
            Assumption::new(
                "population_ages.migration_factor",
                c.migration_factor,
                "1",
                Some((0.0, 2.0)),
                source,
                "Net migration of each age group relative to the UN data (0 = none)",
            ),
        ];
        if let Some(k) = c.calibration_years {
            list.push(Assumption::new(
                "population_ages.calibration_years",
                k as f64,
                "years",
                Some((5.0, 20.0)),
                "method choice of the backtest (docs/backtest.md)",
                "Years before the start from which fixed rates per person are learned",
            ));
        }
        let fixed = "fixed setting of the backtest, not fitted (docs/backtest.md)";
        if c.fertility == "transition" {
            list.push(Assumption::new(
                "population_ages.fertility_band",
                FERTILITY_BANDS.width,
                "children/woman",
                None,
                fixed,
                "Width of the level bands of the fertility transition curve",
            ));
            list.push(Assumption::new(
                "population_ages.fertility_onset_drop",
                FERTILITY_ONSET_DROP,
                "children/woman",
                None,
                "usual definition of the onset of the fertility decline (Alkema et al. 2011)",
                "A country counts as in decline once this far below its highest children per woman so far",
            ));
        }
        if c.mortality == "transition" {
            list.push(Assumption::new(
                "population_ages.mortality_band",
                MORTALITY_BANDS.width,
                "1",
                None,
                fixed,
                "Width of the level bands of the mortality curves, in the natural logarithm of the death rate",
            ));
        }
        if c.fertility == "transition" || c.mortality == "transition" {
            list.push(Assumption::new(
                "population_ages.curve_min_cases",
                MIN_CASES as f64,
                "country-years",
                None,
                fixed,
                "A band of a transition curve needs at least this many cases, otherwise its change is 0",
            ));
        }
        list
    }

    fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "world_start": self.world_start,
            "world_end": sum(&totals(&self.stock)),
            "world_end_un": self.world_un_end,
            "clamped_group_region_years": self.clamped,
        })
    }
}

/// Creates the module from `[modules.population_ages]` (registered under [`MODULE_ID`]).
pub fn factory(config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
    let config: AgesConfig = parse_config(MODULE_ID, config)?;
    Ok(Box::new(PopulationByAge::new(config)?))
}
