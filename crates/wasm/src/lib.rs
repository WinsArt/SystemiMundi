//! Browser binding of the SystemiMundi engine.
//!
//! Every function takes text and returns text (TOML in, JSON out), so the JavaScript side needs
//! no knowledge of Rust types. The functions call exactly the same engine code as the command
//! line tool; `crates/wasm/check.mjs` verifies that both produce byte-identical output.
//!
//! Each function exists twice: a plain Rust version (`*_json`, usable in native tests) and a thin
//! `#[wasm_bindgen]` wrapper that only converts errors into JavaScript exceptions.
//!
//! `overrides` is a TOML text with the same shape as the scenario file, e.g.
//! `seed = 7` or `[modules.water_allocation.params]\nmean = 90`. Empty text means no changes.

use systemimundi_core::{ModuleRegistry, Scenario};
use systemimundi_water_allocation as water;
use wasm_bindgen::prelude::*;

/// All modules shipped with the browser build. Keep in sync with `registry()` in the CLI.
fn registry() -> ModuleRegistry {
    let mut registry = ModuleRegistry::new();
    registry.register(systemimundi_inputs::MODULE_ID, systemimundi_inputs::factory);
    registry.register(water::MODULE_ID, water::factory);
    registry
}

fn load(scenario: &str, overrides: &str) -> Result<Scenario, String> {
    let overrides: toml::Table = toml::from_str(overrides).map_err(|e| format!("overrides: {e}"))?;
    Scenario::from_toml_with_overrides(scenario, &overrides).map_err(|e| e.to_string())
}

/// Same formatting as the command line tool (`serde_json` pretty printer).
fn to_json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

/// Version of this build, e.g. "0.1.0".
pub fn version_text() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Module ids as a JSON list.
pub fn modules_json() -> Result<String, String> {
    to_json(&registry().ids())
}

/// Runs the scenario to the end. Same JSON as `systemimundi run --format json`.
pub fn run_json(scenario: &str, overrides: &str) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    to_json(&scenario.run_report(&registry()).map_err(|e| e.to_string())?)
}

/// All assumptions with value, unit, range and source. Same JSON as
/// `systemimundi assumptions --format json`.
pub fn assumptions_json(scenario: &str, overrides: &str) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    let engine = scenario.build_engine(&registry()).map_err(|e| e.to_string())?;
    to_json(&engine.assumptions())
}

/// Water allocation: all rules over seeds 1..=runs. Same JSON as
/// `systemimundi compare --format json`.
pub fn compare_water_json(scenario: &str, overrides: &str, runs: u32) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    let config = scenario.modules.get(water::MODULE_ID).ok_or("scenario has no water_allocation module")?;
    let config: water::WaterConfig =
        systemimundi_core::scenario::parse_config(water::MODULE_ID, config).map_err(|e| e.to_string())?;
    to_json(&water::compare(&config.params, &config.groups, scenario.years, runs))
}

/// Water allocation: varies one parameter across its range and ranks the rules at every step.
/// Same JSON as `systemimundi sweep --param <name> --format json`.
pub fn sweep_water_json(
    scenario: &str,
    overrides: &str,
    param: &str,
    steps: u32,
    runs: u32,
    metric: &str,
    tie: f64,
) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    let config = scenario.modules.get(water::MODULE_ID).ok_or("scenario has no water_allocation module")?;
    let config: water::WaterConfig =
        systemimundi_core::scenario::parse_config(water::MODULE_ID, config).map_err(|e| e.to_string())?;
    let metric =
        water::Metric::parse(metric).ok_or_else(|| format!("unknown metric '{metric}' (peace, worst, lost)"))?;
    let result = water::sweep(&config, scenario.years, runs, param, steps, metric, tie).map_err(|e| e.to_string())?;
    to_json(&result)
}

// ---- JavaScript interface -------------------------------------------------------------------
// Errors become JavaScript exceptions (`Error` with the message text).

#[wasm_bindgen]
pub fn version() -> String {
    version_text()
}

#[wasm_bindgen]
pub fn modules() -> Result<String, JsError> {
    modules_json().map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn run(scenario: &str, overrides: &str) -> Result<String, JsError> {
    run_json(scenario, overrides).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn assumptions(scenario: &str, overrides: &str) -> Result<String, JsError> {
    assumptions_json(scenario, overrides).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn compare_water(scenario: &str, overrides: &str, runs: u32) -> Result<String, JsError> {
    compare_water_json(scenario, overrides, runs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn sweep_water(
    scenario: &str,
    overrides: &str,
    param: &str,
    steps: u32,
    runs: u32,
    metric: &str,
    tie: f64,
) -> Result<String, JsError> {
    sweep_water_json(scenario, overrides, param, steps, runs, metric, tie).map_err(|e| JsError::new(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCENARIO: &str = include_str!("../../../scenarios/water_reference.toml");

    #[test]
    fn overrides_change_the_run() {
        let base = run_json(SCENARIO, "").unwrap();
        let other = run_json(SCENARIO, "seed = 2").unwrap();
        assert_ne!(base, other);
        assert!(other.contains("\"seed\": 2"));
        assert!(run_json(SCENARIO, "[modules.water_allocation]\nrule = \"nonsense\"").is_err());
        assert!(run_json(SCENARIO, "not toml").is_err());
    }

    #[test]
    fn sweep_returns_points_and_rejects_bad_input() {
        let text = sweep_water_json(SCENARIO, "", "mean", 3, 5, "peace", 0.1).unwrap();
        assert!(text.contains("\"param\": \"mean\""));
        assert!(sweep_water_json(SCENARIO, "", "mean", 3, 5, "nonsense", 0.1).is_err());
        assert!(sweep_water_json(SCENARIO, "", "nonsense", 3, 5, "peace", 0.1).is_err());
    }

    #[test]
    fn lists_modules_and_assumptions() {
        assert_eq!(modules_json().unwrap(), "[\n  \"inputs\",\n  \"water_allocation\"\n]");
        let list = assumptions_json(SCENARIO, "[modules.water_allocation.params]\nmean = 90").unwrap();
        assert!(list.contains("90"));
    }
}
