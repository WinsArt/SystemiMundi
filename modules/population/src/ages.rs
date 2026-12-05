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
//! deaths_g(Y)       = death_rate_factor × deaths_g,UN(Y) × scale_g(Y)
//! ageing_out_g(Y)   = ageing_g,UN(Y) × scale_g(Y)
//! net_migration_g(Y) = migration_factor × net_migration_g,UN(Y)          (people, not a rate)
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
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, Series, VarMeta};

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

pub struct PopulationByAge {
    config: AgesConfig,
    years: Vec<YearData>,
    /// Simulated population `[group][region]` at the end of the last computed year.
    stock: Vec<Vec<f64>>,
    world_start: f64,
    world_un_end: f64,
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
        Ok(PopulationByAge {
            config,
            years: Vec::new(),
            stock: Vec::new(),
            world_start: 0.0,
            world_un_end: 0.0,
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
        Declaration { writes, ..Default::default() }
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        let ages = ctx.data(&self.config.age_pack)?;
        let load = |name: &str, unit: &str| -> Result<Series, EngineError> {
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
        self.world_un_end = sum(&totals(&groups_in(last)?));
        self.years.clear();
        let zeros = vec![0.0; regions.len()];
        for year in first..=last {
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
            self.years.push(YearData {
                previous_un,
                births: births_un,
                deaths: deaths_un,
                ageing: ageing_un,
                net_migration,
            });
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
        let data = &self.years[ctx.step() as usize];
        let c = &self.config;
        let n = self.stock[0].len();
        let scale = |stock: &[Vec<f64>], g: usize, i: usize| {
            if data.previous_un[g][i] > 0.0 { stock[g][i] / data.previous_un[g][i] } else { 1.0 }
        };
        let mut births = vec![0.0; n];
        let mut deaths = vec![vec![0.0; n]; GROUPS.len()];
        let mut ageing = vec![vec![0.0; n]; GROUPS.len()];
        let mut migration = vec![vec![0.0; n]; GROUPS.len()];
        // Stocks at the start of the year, for the rates below.
        let total_before = totals(&self.stock);
        let mothers_before = self.stock[MOTHERS].clone();
        // All flows are computed from the stocks at the start of the year, before any group changes.
        for i in 0..n {
            births[i] = c.birth_rate_factor * data.births[i] * scale(&self.stock, MOTHERS, i);
            for g in 0..GROUPS.len() {
                let s = scale(&self.stock, g, i);
                deaths[g][i] = c.death_rate_factor * data.deaths[g][i] * s;
                ageing[g][i] = data.ageing[g][i] * s;
                migration[g][i] = c.migration_factor * data.net_migration[g][i];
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
        vec![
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
        ]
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
