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

use crate::engine::{Engine, EngineBuilder};
use crate::error::EngineError;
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
    /// Module id -> module configuration (module-specific keys).
    pub modules: BTreeMap<String, toml::Table>,
}

fn default_start_year() -> i32 {
    1
}

impl Scenario {
    pub fn from_toml(text: &str) -> Result<Scenario, EngineError> {
        let scenario: Scenario = toml::from_str(text).map_err(|e| EngineError::Scenario(e.to_string()))?;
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

    /// Instantiates all modules through the registry and builds the engine.
    pub fn build_engine(&self, registry: &ModuleRegistry) -> Result<Engine, EngineError> {
        let mut builder = EngineBuilder::new(self.seed, self.years).start_year(self.start_year);
        for (id, config) in &self.modules {
            builder = builder.add_boxed(registry.create(id, config)?);
        }
        builder.build()
    }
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
}
