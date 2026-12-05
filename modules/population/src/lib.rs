//! Population: a stock with flows, per country (docs/formulas/population.md).
//!
//! Every year, for every region:
//!
//! ```text
//! population(Y) = population(Y-1) + births(Y) - deaths(Y) + net_migration(Y) + adjustment(Y)
//! ```
//!
//! Births and deaths are the UN numbers, scaled to the simulated population and multiplied by a
//! factor of the scenario:
//!
//! ```text
//! scale(Y)  = population(Y-1) / population_UN(Y-1)
//! births(Y) = birth_rate_factor × births_UN(Y) × scale(Y)
//! deaths(Y) = death_rate_factor × deaths_UN(Y) × scale(Y)
//! net_migration(Y) = migration_factor × net_migration_UN(Y)      (not scaled: people, not a rate)
//! adjustment(Y)    = adjustment_UN(Y)                            (closes the UN's rounding gap)
//! ```
//!
//! With all factors 1 the simulated population equals the UN numbers exactly (scale is exactly 1,
//! and all values are whole numbers below 2^53, so every sum is exact). With other factors it shows
//! "what if births were 20 % fewer from year X" – without age structure, so effects that need ages
//! (an ageing population, echo effects of a baby boom) are missing. This is stated wherever results
//! appear.
//!
//! A population that would become negative (strong emigration with high death factors) is set to 0;
//! the number of such region-years is in the summary.

pub mod ages;
pub mod trends;

use serde::Deserialize;
use systemimundi_core::num::{js_max, sum};
use systemimundi_core::scenario::parse_config;
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, Series, VarMeta};

pub const MODULE_ID: &str = "population";

pub const TOTAL: &str = "population.total";
pub const BIRTHS: &str = "population.births";
pub const DEATHS: &str = "population.deaths";
pub const NET_MIGRATION: &str = "population.net_migration";
pub const ADJUSTMENT: &str = "population.adjustment";

/// `[modules.population]` of a scenario.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopulationConfig {
    /// Data pack with the series population, births, deaths, net_migration, adjustment.
    #[serde(default = "default_pack")]
    pub pack: String,
    /// Births per person relative to the UN data (1 = as in the data).
    #[serde(default = "one")]
    pub birth_rate_factor: f64,
    /// Deaths per person relative to the UN data (1 = as in the data).
    #[serde(default = "one")]
    pub death_rate_factor: f64,
    /// Net migration relative to the UN data (1 = as in the data, 0 = no migration).
    #[serde(default = "one")]
    pub migration_factor: f64,
}

fn default_pack() -> String {
    "un_wpp_2024_population".into()
}
fn one() -> f64 {
    1.0
}

/// The UN data of one year, in region order.
struct YearData {
    /// UN population at the end of the previous year.
    previous_un: Vec<f64>,
    births: Vec<f64>,
    deaths: Vec<f64>,
    net_migration: Vec<f64>,
    adjustment: Vec<f64>,
}

pub struct Population {
    config: PopulationConfig,
    /// One entry per simulated year, filled in `init`.
    years: Vec<YearData>,
    /// Simulated population at the end of the last computed year, in region order.
    stock: Vec<f64>,
    /// World population: at the start (end of the year before the first), simulated and UN at the end.
    world_start: f64,
    world_un_end: f64,
    /// Region-years in which the population would have become negative and was set to 0.
    clamped: u32,
}

fn error(message: String) -> EngineError {
    EngineError::module(MODULE_ID, message)
}

impl Population {
    pub fn new(config: PopulationConfig) -> Result<Self, EngineError> {
        for (name, v, lo, hi) in [
            ("birth_rate_factor", config.birth_rate_factor, 0.0, 3.0),
            ("death_rate_factor", config.death_rate_factor, 0.0, 3.0),
            ("migration_factor", config.migration_factor, -3.0, 3.0),
        ] {
            if !v.is_finite() || v < lo || v > hi {
                return Err(error(format!("`{name}` must be between {lo} and {hi}, got {v}")));
            }
        }
        Ok(Population { config, years: Vec::new(), stock: Vec::new(), world_start: 0.0, world_un_end: 0.0, clamped: 0 })
    }
}

/// Values of a series for all regions in one year.
fn row(series: &Series, regions: &[String], year: i32, name: &str) -> Result<Vec<f64>, EngineError> {
    regions.iter().map(|r| series.get(r, year).map_err(|e| error(format!("series '{name}': {e}")))).collect()
}

impl Module for Population {
    fn id(&self) -> &str {
        MODULE_ID
    }

    fn declare(&self) -> Declaration {
        Declaration {
            writes: vec![
                VarMeta::per_region(TOTAL, "people", "Population at the end of the year"),
                VarMeta::per_region(BIRTHS, "people/year", "Births during the year"),
                VarMeta::per_region(DEATHS, "people/year", "Deaths during the year"),
                VarMeta::per_region(NET_MIGRATION, "people/year", "Immigrants minus emigrants during the year"),
                VarMeta::per_region(ADJUSTMENT, "people/year", "UN rounding gap between flows and stock"),
            ],
            ..Default::default()
        }
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        let pack = ctx.data(&self.config.pack)?;
        let load = |name: &str| -> Result<std::sync::Arc<Series>, EngineError> {
            let series = pack.series(name)?;
            let unit = if name == "population" { "people" } else { "people/year" };
            if series.unit != unit {
                return Err(error(format!("series '{name}' is in '{}', expected '{unit}'", series.unit)));
            }
            Ok(series)
        };
        let population = load("population")?;
        let births = load("births")?;
        let deaths = load("deaths")?;
        let net_migration = load("net_migration")?;
        let adjustment = load("adjustment")?;

        let first = ctx.year();
        let last = first + ctx.steps() as i32 - 1;
        // The start is the UN population at the end of the year before the first simulated year.
        self.stock = row(&population, &regions, first - 1, "population")
            .map_err(|e| error(format!("the simulation needs the population at the end of {}: {e}", first - 1)))?;
        self.world_start = sum(&self.stock);
        self.world_un_end = sum(&row(&population, &regions, last, "population")?);
        self.years.clear();
        for year in first..=last {
            self.years.push(YearData {
                previous_un: row(&population, &regions, year - 1, "population")?,
                births: row(&births, &regions, year, "births")?,
                deaths: row(&deaths, &regions, year, "deaths")?,
                net_migration: row(&net_migration, &regions, year, "net_migration")?,
                adjustment: row(&adjustment, &regions, year, "adjustment")?,
            });
        }
        // Before the first year: the starting stock; no flows yet.
        let zeros = vec![0.0; regions.len()];
        ctx.write(TOTAL, &self.stock)?;
        for id in [BIRTHS, DEATHS, NET_MIGRATION, ADJUSTMENT] {
            ctx.write(id, &zeros)?;
        }
        Ok(())
    }

    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let data = &self.years[ctx.step() as usize];
        let c = &self.config;
        let n = self.stock.len();
        let (mut births, mut deaths, mut migration) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            // Births and deaths per person as in the UN data: scale them to the simulated population.
            let scale = if data.previous_un[i] > 0.0 { self.stock[i] / data.previous_un[i] } else { 1.0 };
            births[i] = c.birth_rate_factor * data.births[i] * scale;
            deaths[i] = c.death_rate_factor * data.deaths[i] * scale;
            migration[i] = c.migration_factor * data.net_migration[i];
            // The balance, always in this order: stock + births - deaths + migration + adjustment.
            let next = self.stock[i] + births[i] - deaths[i] + migration[i] + data.adjustment[i];
            if next < 0.0 {
                self.clamped += 1;
            }
            self.stock[i] = js_max(0.0, next);
        }
        ctx.write(TOTAL, &self.stock)?;
        ctx.write(BIRTHS, &births)?;
        ctx.write(DEATHS, &deaths)?;
        ctx.write(NET_MIGRATION, &migration)?;
        ctx.write(ADJUSTMENT, &data.adjustment)
    }

    fn assumptions(&self) -> Vec<Assumption> {
        let c = &self.config;
        let source = "scenario choice; 1 = as in the UN data (UN WPP 2024)";
        vec![
            Assumption::new(
                "population.birth_rate_factor",
                c.birth_rate_factor,
                "1",
                Some((0.5, 1.5)),
                source,
                "Births per person relative to the UN data",
            ),
            Assumption::new(
                "population.death_rate_factor",
                c.death_rate_factor,
                "1",
                Some((0.5, 1.5)),
                source,
                "Deaths per person relative to the UN data",
            ),
            Assumption::new(
                "population.migration_factor",
                c.migration_factor,
                "1",
                Some((0.0, 2.0)),
                source,
                "Net migration relative to the UN data (0 = none)",
            ),
        ]
    }

    fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "world_start": self.world_start,
            "world_end": sum(&self.stock),
            "world_end_un": self.world_un_end,
            "clamped_region_years": self.clamped,
        })
    }
}

/// Creates the module from `[modules.population]` (registered under [`MODULE_ID`]).
pub fn factory(config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
    let config: PopulationConfig = parse_config(MODULE_ID, config)?;
    Ok(Box::new(Population::new(config)?))
}
