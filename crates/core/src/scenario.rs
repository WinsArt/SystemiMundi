//! Scenario files and the module registry.
//!
//! A scenario is a TOML file that says which modules run, with which parameters, for how long
//! and with which seed. Data, assumptions and scenarios stay separate from code.
//!
//! ```toml
//! format_version = 1
//! name = "Water reference"
//! seed = 1
//! years = 30
//!
//! [modules.water_allocation]
//! rule = "council"
//! ```

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::backtest::{self, BacktestSpec};
use crate::data::{Catalog, Profile};
use crate::engine::{Engine, EngineBuilder};
use crate::error::EngineError;
use crate::models::{self, Models};
use crate::module::Module;

/// Scenario file format understood by this version of the engine.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub format_version: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub seed: u64,
    pub years: u32,
    #[serde(default = "default_start_year")]
    pub start_year: i32,
    /// Regions of this scenario (docs/coupling.md). Optional: the water model needs none.
    #[serde(default)]
    pub regions: Option<Regions>,
    /// Which data packs may be used: `open` (default) or `commercial` (docs/data.md).
    #[serde(default)]
    pub profile: Profile,
    /// Module id -> module configuration (module-specific keys).
    pub modules: BTreeMap<String, toml::Table>,
    /// What to compare the run with in a backtest (docs/backtest.md). Optional.
    #[serde(default)]
    pub backtest: Option<BacktestSpec>,
}

fn default_start_year() -> i32 {
    1
}

/// `[regions]` section of a scenario.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regions {
    /// Region ids in the order used for all per-region values, e.g. `["DEU", "FRA"]`.
    #[serde(default)]
    pub ids: Vec<String>,
    /// Id of a data pack whose `regions.csv` lists the regions, e.g. `countries`.
    /// Use either `set` or `ids`.
    #[serde(default)]
    pub set: Option<String>,
}

impl Scenario {
    pub fn from_toml(text: &str) -> Result<Scenario, EngineError> {
        Scenario::from_toml_with_overrides(text, &toml::Table::new())
    }

    /// Reads a scenario and then replaces single values with `overrides` before checking it.
    ///
    /// `overrides` has the same shape as the scenario file. Tables are merged key by key, every
    /// other value replaces the one in the file. Example: `seed = 7` together with
    /// `[modules.water_allocation.params]` `mean = 90` changes only these two values.
    /// The command line (`--seed`, `--rule`, `--set`) and the browser use this same function,
    /// so both see exactly the same scenario.
    pub fn from_toml_with_overrides(text: &str, overrides: &toml::Table) -> Result<Scenario, EngineError> {
        Scenario::from_toml_with_models(text, overrides, &Models::new())
    }

    /// Like [`Scenario::from_toml_with_overrides`], for scenarios that include model files
    /// (`include = [...]` in a module section, see [`crate::models`]). The included files are put in
    /// first, then the overrides, so `--set` also changes included values.
    pub fn from_toml_with_models(
        text: &str,
        overrides: &toml::Table,
        models: &Models,
    ) -> Result<Scenario, EngineError> {
        let mut table: toml::Table = toml::from_str(text).map_err(|e| EngineError::Scenario(e.to_string()))?;
        if let Some(toml::Value::Table(modules)) = table.get_mut("modules") {
            models::expand(modules, models)?;
        }
        merge(&mut table, overrides);
        let scenario: Scenario =
            toml::Value::Table(table).try_into().map_err(|e: toml::de::Error| EngineError::Scenario(e.to_string()))?;
        if scenario.format_version != FORMAT_VERSION {
            return Err(EngineError::Scenario(format!(
                "format_version {} not supported (expected {FORMAT_VERSION})",
                scenario.format_version
            )));
        }
        if scenario.modules.is_empty() {
            return Err(EngineError::Scenario("no modules configured".into()));
        }
        Ok(scenario)
    }

    /// Instantiates all modules through the registry and builds the engine (no data packs).
    pub fn build_engine(&self, registry: &ModuleRegistry) -> Result<Engine, EngineError> {
        self.build_engine_with_data(registry, &Catalog::new())
    }

    /// Like [`Scenario::build_engine`], with data packs from `catalog` under the scenario's profile.
    pub fn build_engine_with_data(&self, registry: &ModuleRegistry, catalog: &Catalog) -> Result<Engine, EngineError> {
        let mut builder = EngineBuilder::new(self.seed, self.years).start_year(self.start_year);
        let mut used = Vec::new();
        if let Some(regions) = &self.regions {
            let ids = match (&regions.set, regions.ids.is_empty()) {
                (Some(set), true) => {
                    let ids = catalog.region_set(set, self.profile)?;
                    used.push(catalog.get(set, self.profile)?.meta.clone());
                    ids
                }
                (None, false) => regions.ids.clone(),
                _ => return Err(EngineError::Scenario("[regions]: give either `set` or `ids`".into())),
            };
            builder = builder.regions(ids);
        }
        builder = builder.data_sources(used).data(catalog.clone(), self.profile);
        for (id, config) in &self.modules {
            builder = builder.add_boxed(registry.create(id, config)?);
        }
        builder.build()
    }

    /// Runs the scenario to the end and returns the full report: name, seed, module order,
    /// summaries and the time series of all variables. The command line (`run --format json`)
    /// and the browser print exactly this, which lets us compare them byte for byte.
    pub fn run_report(&self, registry: &ModuleRegistry) -> Result<serde_json::Value, EngineError> {
        self.run_report_with_data(registry, &Catalog::new())
    }

    /// Like [`Scenario::run_report`], with data packs. The report lists every pack used with
    /// its licence and attribution (`data`).
    pub fn run_report_with_data(
        &self,
        registry: &ModuleRegistry,
        catalog: &Catalog,
    ) -> Result<serde_json::Value, EngineError> {
        let mut engine = self.build_engine_with_data(registry, catalog)?;
        engine.run_to_end()?;
        Ok(serde_json::json!({
            "scenario": self.name,
            "seed": self.seed,
            "modules": engine.module_ids(),
            "data": engine.data_sources(),
            "summary": engine.summaries(),
            "record": engine.record(),
        }))
    }

    /// Runs the scenario and compares it with the observed values named in `[backtest]`
    /// (`systemimundi backtest`, and the same in the browser). Without the time series of the run.
    pub fn backtest_report(
        &self,
        registry: &ModuleRegistry,
        catalog: &Catalog,
    ) -> Result<serde_json::Value, EngineError> {
        let spec = self
            .backtest
            .as_ref()
            .ok_or_else(|| EngineError::Scenario("the scenario has no [backtest] section".into()))?;
        let mut engine = self.build_engine_with_data(registry, catalog)?;
        engine.run_to_end()?;
        let (result, observed) = backtest::compare(&engine, spec, catalog, self.profile)?;
        let mut data = engine.data_sources().to_vec();
        if !data.iter().any(|m| m.id == observed.id) {
            data.push(observed);
        }
        Ok(serde_json::json!({
            "scenario": self.name,
            "modules": engine.module_ids(),
            "data": data,
            "summary": engine.summaries(),
            "assumptions": engine.assumptions(),
            "backtest": result,
        }))
    }
}

/// Copies every value of `overrides` into `base`. Nested tables are merged, all other values
/// (numbers, text, lists) are replaced as a whole.
pub fn merge(base: &mut toml::Table, overrides: &toml::Table) {
    for (key, value) in overrides {
        match (base.get_mut(key), value) {
            (Some(toml::Value::Table(inner)), toml::Value::Table(over)) => merge(inner, over),
            _ => {
                base.insert(key.clone(), value.clone());
            }
        }
    }
}

/// Turns `modules.water_allocation.params.mean=90` into an override table.
///
/// The part after `=` is read as a TOML value (`90`, `0.6`, `"veto"`, `true`); text without
/// quotes is taken as plain text, so `rule=veto` also works.
pub fn override_from_assignment(assignment: &str) -> Result<toml::Table, EngineError> {
    let (path, raw) = assignment
        .split_once('=')
        .ok_or_else(|| EngineError::Scenario(format!("expected key=value, got '{assignment}'")))?;
    let path = path.trim();
    if path.is_empty() || path.split('.').any(|part| part.trim().is_empty()) {
        return Err(EngineError::Scenario(format!("invalid key '{path}'")));
    }
    let raw = raw.trim();
    // Parse the value through a one-line TOML document so all TOML value forms work.
    let value = match toml::from_str::<toml::Table>(&format!("v = {raw}")) {
        Ok(mut t) => t.remove("v").unwrap_or_else(|| toml::Value::String(raw.to_string())),
        Err(_) => toml::Value::String(raw.to_string()),
    };
    let mut table = toml::Table::new();
    let parts: Vec<&str> = path.split('.').map(str::trim).collect();
    let mut current = &mut table;
    for part in &parts[..parts.len() - 1] {
        current = current
            .entry(part.to_string())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()))
            .as_table_mut()
            .expect("just inserted a table");
    }
    current.insert(parts[parts.len() - 1].to_string(), value);
    Ok(table)
}

/// Creates a module from its scenario configuration.
pub type ModuleFactory = fn(&toml::Table) -> Result<Box<dyn Module>, EngineError>;

/// Known modules by id. Applications (CLI, web, game) register the modules they ship with.
#[derive(Default)]
pub struct ModuleRegistry {
    factories: BTreeMap<String, ModuleFactory>,
}

impl ModuleRegistry {
    pub fn new() -> Self {
        ModuleRegistry::default()
    }

    pub fn register(&mut self, id: &str, factory: ModuleFactory) {
        self.factories.insert(id.to_string(), factory);
    }

    pub fn ids(&self) -> Vec<&str> {
        self.factories.keys().map(String::as_str).collect()
    }

    pub fn create(&self, id: &str, config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
        let factory = self
            .factories
            .get(id)
            .ok_or_else(|| EngineError::Scenario(format!("unknown module '{id}' (known: {:?})", self.ids())))?;
        factory(config)
    }
}

/// Helper for module factories: turns the TOML table into a typed config struct.
pub fn parse_config<T: DeserializeOwned>(module_id: &str, config: &toml::Table) -> Result<T, EngineError> {
    toml::Value::Table(config.clone())
        .try_into()
        .map_err(|e: toml::de::Error| EngineError::module(module_id, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wrong_version_and_unknown_fields() {
        assert!(Scenario::from_toml("format_version = 2\nname='x'\nseed=1\nyears=1\n[modules.a]\n").is_err());
        assert!(Scenario::from_toml("format_version = 1\nname='x'\nseed=1\nyears=1\ntypo=1\n[modules.a]\n").is_err());
        let ok = Scenario::from_toml("format_version = 1\nname='x'\nseed=1\nyears=1\n[modules.a]\nk=1\n").unwrap();
        assert_eq!(ok.start_year, 1);
        assert!(ok.build_engine(&ModuleRegistry::new()).is_err());
    }

    #[test]
    fn overrides_merge_tables_and_replace_values() {
        let text =
            "format_version = 1\nname='x'\nseed=1\nyears=5\n[modules.a]\nrule='m'\n[modules.a.params]\nx=1\ny=2\n";
        let mut overrides = override_from_assignment("seed=9").unwrap();
        merge(&mut overrides, &override_from_assignment("modules.a.params.y = 3.5").unwrap());
        merge(&mut overrides, &override_from_assignment("modules.a.rule=veto").unwrap());
        let s = Scenario::from_toml_with_overrides(text, &overrides).unwrap();
        assert_eq!(s.seed, 9);
        let a = &s.modules["a"];
        assert_eq!(a["rule"].as_str(), Some("veto"));
        assert_eq!(a["params"]["x"].as_integer(), Some(1));
        assert_eq!(a["params"]["y"].as_float(), Some(3.5));
        // Overrides are checked like the file itself.
        assert!(Scenario::from_toml_with_overrides(text, &override_from_assignment("typo=1").unwrap()).is_err());
        assert!(override_from_assignment("noequals").is_err());
        assert!(override_from_assignment("a..b=1").is_err());
    }
}
