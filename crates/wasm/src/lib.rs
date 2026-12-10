//! Browser binding of the SystemiMundi engine.
//!
//! Every function takes text and returns text (TOML in, JSON out), so the JavaScript side needs
//! no knowledge of Rust types. The functions call exactly the same engine code as the command
//! line tool; `crates/wasm/check.mjs` verifies that both produce byte-identical output.
//!
//! Each function exists twice: a plain Rust version (`*_json`, usable in native tests) and a thin
//! `#[wasm_bindgen]` wrapper that only converts errors into JavaScript exceptions.
//!
//! Data packs: the page calls `load_packs` once with all packs and then the `*_loaded` functions,
//! so the 6 MB of pack texts are not copied and parsed again for every calculation. The versions
//! that take `packs` as text stay for the comparison with the command line (`check.mjs`); both
//! kinds call the same `*_in` function with a `Catalog`.
//!
//! Model files: the page calls `load_models` once with the files of `models/`; scenarios that
//! include model files (`include = [...]`) need them, in every function.
//!
//! `overrides` is a TOML text with the same shape as the scenario file, e.g.
//! `seed = 7` or `[modules.water_allocation.params]\nmean = 90`. Empty text means no changes.

use std::cell::RefCell;
use std::collections::BTreeMap;

use systemimundi_core::borders::BordersOfTheTime;
use systemimundi_core::history::HistoricalStates;
use systemimundi_core::{Catalog, Models, ModuleRegistry, Profile, Scenario};
use systemimundi_water_allocation as water;
use wasm_bindgen::prelude::*;

/// All modules shipped with the browser build. Keep in sync with `registry()` in the CLI.
fn registry() -> ModuleRegistry {
    let mut registry = ModuleRegistry::new();
    registry.register(systemimundi_inputs::MODULE_ID, systemimundi_inputs::factory);
    registry.register(systemimundi_population::MODULE_ID, systemimundi_population::factory);
    registry.register(systemimundi_population::ages::MODULE_ID, systemimundi_population::ages::factory);
    registry.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    registry.register(water::MODULE_ID, water::factory);
    registry
}

fn load(scenario: &str, overrides: &str) -> Result<Scenario, String> {
    let overrides: toml::Table = toml::from_str(overrides).map_err(|e| format!("overrides: {e}"))?;
    MODELS
        .with(|models| Scenario::from_toml_with_models(scenario, &overrides, &models.borrow()))
        .map_err(|e| e.to_string())
}

thread_local! {
    /// The model files given to `load_models` (docs/model_files.md); every function that reads a
    /// scenario puts them in where it says `include = [...]`.
    static MODELS: RefCell<Models> = const { RefCell::new(Models::new()) };
}

/// Keeps the model files scenarios include. `models` is a JSON text `{ "<name>": "<text>", ... }`
/// with the files of `models/` (name without `.toml`), the same the command line reads with
/// `--models`. Calling it again replaces them. Returns the number of model files.
pub fn load_models_json(models: &str) -> Result<u32, String> {
    let models: Models = serde_json::from_str(models).map_err(|e| format!("models: {e}"))?;
    let count = models.len() as u32;
    MODELS.with(|slot| *slot.borrow_mut() = models);
    Ok(count)
}

/// Same formatting as the command line tool (`serde_json` pretty printer).
fn to_json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

/// The data packs built into the page. `packs` is a JSON text
/// `{ "<pack id>": { "<file name>": "<text>", ... }, ... }` with the same files the command line reads
/// from `data/` (read by `web/packs.mjs`); both sides build the catalog with `Catalog::from_texts`.
fn catalog(packs: &str) -> Result<Catalog, String> {
    let folders: BTreeMap<String, BTreeMap<String, String>> =
        serde_json::from_str(packs).map_err(|e| format!("packs: {e}"))?;
    Catalog::from_texts(folders).map_err(|e| e.to_string())
}

thread_local! {
    /// The packs given to `load_packs`. The browser runs this code in one thread, so one slot.
    static LOADED: RefCell<Option<Catalog>> = const { RefCell::new(None) };
}

/// Builds the catalog from `packs` (as for [`catalog`]) and keeps it for the `*_loaded` functions.
/// Calling it again replaces the packs. Returns the number of packs.
pub fn load_packs_json(packs: &str) -> Result<u32, String> {
    let catalog = catalog(packs)?;
    let count = catalog.packs().count() as u32;
    LOADED.with(|slot| *slot.borrow_mut() = Some(catalog));
    Ok(count)
}

/// Builds the packs of `packs` (as for [`catalog`]) and adds them to the kept ones: the web site
/// loads the packs of a topic only when the topic is opened. A pack loaded before is an error.
/// Returns the number of packs kept in all.
pub fn add_packs_json(packs: &str) -> Result<u32, String> {
    let more = catalog(packs)?;
    LOADED.with(|slot| {
        let mut slot = slot.borrow_mut();
        let kept = slot.get_or_insert_with(Catalog::new);
        kept.merge(more).map_err(|e| e.to_string())?;
        Ok(kept.packs().count() as u32)
    })
}

/// Calls `f` with the packs given to `load_packs`; an error if there are none yet.
fn with_loaded<T>(f: impl FnOnce(&Catalog) -> Result<T, String>) -> Result<T, String> {
    LOADED.with(|slot| match slot.borrow().as_ref() {
        Some(catalog) => f(catalog),
        None => Err("no data packs loaded (call load_packs first)".to_string()),
    })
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

/// Runs the scenario with data packs. Same JSON as `systemimundi run --format json` with the
/// packs in `--data`.
pub fn run_with_data_json(scenario: &str, overrides: &str, packs: &str) -> Result<String, String> {
    run_in(scenario, overrides, &catalog(packs)?)
}

/// [`run_with_data_json`] with the packs given to `load_packs`.
pub fn run_loaded_json(scenario: &str, overrides: &str) -> Result<String, String> {
    with_loaded(|catalog| run_in(scenario, overrides, catalog))
}

fn run_in(scenario: &str, overrides: &str, catalog: &Catalog) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    to_json(&scenario.run_report_with_data(&registry(), catalog).map_err(|e| e.to_string())?)
}

/// One CSV file of a pack as `{ "header": [...], "rows": [[...], ...] }`, read with the engine's
/// CSV reader. Only for display (e.g. country names); the open profile is used.
pub fn data_table_json(packs: &str, pack: &str, file: &str) -> Result<String, String> {
    data_table_in(&catalog(packs)?, pack, file)
}

/// [`data_table_json`] with the packs given to `load_packs`.
pub fn data_table_loaded_json(pack: &str, file: &str) -> Result<String, String> {
    with_loaded(|catalog| data_table_in(catalog, pack, file))
}

fn data_table_in(catalog: &Catalog, pack: &str, file: &str) -> Result<String, String> {
    let table = catalog.get(pack, Profile::Open).and_then(|p| p.table(file)).map_err(|e| e.to_string())?;
    to_json(&*table)
}

/// Water allocation with real data: groups and water of one country (pack `wdi_water_sectors_2026`).
/// Same JSON as `systemimundi water-sectors --region <id> --year <year>`.
pub fn water_sectors_json(packs: &str, region: &str, year: i32) -> Result<String, String> {
    water_sectors_in(&catalog(packs)?, region, year)
}

/// [`water_sectors_json`] with the packs given to `load_packs`.
pub fn water_sectors_loaded_json(region: &str, year: i32) -> Result<String, String> {
    with_loaded(|catalog| water_sectors_in(catalog, region, year))
}

fn water_sectors_in(catalog: &Catalog, region: &str, year: i32) -> Result<String, String> {
    let pack = catalog.get(water::SECTOR_PACK, Profile::Open).map_err(|e| e.to_string())?;
    to_json(&water::sector_setup(pack, region, year).map_err(|e| e.to_string())?)
}

/// The table of historical states (pack `historical_states`, `states.toml`), checked.
pub fn historical_states_json(packs: &str) -> Result<String, String> {
    historical_states_in(&catalog(packs)?)
}

/// [`historical_states_json`] with the packs given to `load_packs`.
pub fn historical_states_loaded_json() -> Result<String, String> {
    with_loaded(historical_states_in)
}

fn historical_states_in(catalog: &Catalog) -> Result<String, String> {
    let pack = catalog.get("historical_states", Profile::Open).map_err(|e| e.to_string())?;
    to_json(&HistoricalStates::from_pack(pack).map_err(|e| e.to_string())?)
}

/// Units to show for `year` – historical states and present-day units – with the sum of a
/// per-region value over their members. `regions` and `values` are JSON lists of equal length.
pub fn historical_sums_json(packs: &str, year: i32, regions: &str, values: &str) -> Result<String, String> {
    historical_sums_in(&catalog(packs)?, year, regions, values)
}

/// [`historical_sums_json`] with the packs given to `load_packs`.
pub fn historical_sums_loaded_json(year: i32, regions: &str, values: &str) -> Result<String, String> {
    with_loaded(|catalog| historical_sums_in(catalog, year, regions, values))
}

fn historical_sums_in(catalog: &Catalog, year: i32, regions: &str, values: &str) -> Result<String, String> {
    let pack = catalog.get("historical_states", Profile::Open).map_err(|e| e.to_string())?;
    let table = HistoricalStates::from_pack(pack).map_err(|e| e.to_string())?;
    let regions: Vec<String> = serde_json::from_str(regions).map_err(|e| format!("regions: {e}"))?;
    let values: Vec<f64> = serde_json::from_str(values).map_err(|e| format!("values: {e}"))?;
    to_json(&table.sums_in(year, &regions, &values).map_err(|e| e.to_string())?)
}

/// Units to show for a `year` before 1990 – states and dependencies of the time (pack `cshapes_2_0`,
/// non-commercial, so the open profile) and present-day units outside them – with the sum of a
/// per-region value over their members. `regions` and `values` are JSON lists of equal length.
pub fn borders_sums_json(packs: &str, year: i32, regions: &str, values: &str) -> Result<String, String> {
    borders_sums_in(&catalog(packs)?, year, regions, values)
}

/// [`borders_sums_json`] with the packs given to `load_packs`.
pub fn borders_sums_loaded_json(year: i32, regions: &str, values: &str) -> Result<String, String> {
    with_loaded(|catalog| borders_sums_in(catalog, year, regions, values))
}

fn borders_sums_in(catalog: &Catalog, year: i32, regions: &str, values: &str) -> Result<String, String> {
    let pack = catalog.get("cshapes_2_0", Profile::Open).map_err(|e| e.to_string())?;
    let borders = BordersOfTheTime::from_pack(pack).map_err(|e| e.to_string())?;
    let regions: Vec<String> = serde_json::from_str(regions).map_err(|e| format!("regions: {e}"))?;
    let values: Vec<f64> = serde_json::from_str(values).map_err(|e| format!("values: {e}"))?;
    to_json(&borders.sums_in(year, &regions, &values).map_err(|e| e.to_string())?)
}

/// Backtest of a scenario with a `[backtest]` section. Same JSON as
/// `systemimundi backtest --format json` with the packs in `--data`.
pub fn backtest_json(scenario: &str, overrides: &str, packs: &str) -> Result<String, String> {
    backtest_in(scenario, overrides, &catalog(packs)?)
}

/// [`backtest_json`] with the packs given to `load_packs`.
pub fn backtest_loaded_json(scenario: &str, overrides: &str) -> Result<String, String> {
    with_loaded(|catalog| backtest_in(scenario, overrides, catalog))
}

fn backtest_in(scenario: &str, overrides: &str, catalog: &Catalog) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    to_json(&scenario.backtest_report(&registry(), catalog).map_err(|e| e.to_string())?)
}

/// All assumptions with value, unit, range and source. Same JSON as
/// `systemimundi assumptions --format json`.
pub fn assumptions_json(scenario: &str, overrides: &str) -> Result<String, String> {
    let scenario = load(scenario, overrides)?;
    let engine = scenario.build_engine(&registry()).map_err(|e| e.to_string())?;
    to_json(&engine.assumptions())
}

/// The same with the packs given to `load_packs` / `add_packs`, for scenarios that read data (their
/// learned values are assumptions too). Same JSON as `systemimundi assumptions --format json`.
pub fn assumptions_loaded_json(scenario: &str, overrides: &str) -> Result<String, String> {
    with_loaded(|catalog| {
        let scenario = load(scenario, overrides)?;
        let engine = scenario.build_engine_with_data(&registry(), catalog).map_err(|e| e.to_string())?;
        to_json(&engine.assumptions())
    })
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
pub fn run_with_data(scenario: &str, overrides: &str, packs: &str) -> Result<String, JsError> {
    run_with_data_json(scenario, overrides, packs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn data_table(packs: &str, pack: &str, file: &str) -> Result<String, JsError> {
    data_table_json(packs, pack, file).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn historical_states(packs: &str) -> Result<String, JsError> {
    historical_states_json(packs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn historical_sums(packs: &str, year: i32, regions: &str, values: &str) -> Result<String, JsError> {
    historical_sums_json(packs, year, regions, values).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn borders_sums(packs: &str, year: i32, regions: &str, values: &str) -> Result<String, JsError> {
    borders_sums_json(packs, year, regions, values).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn backtest(scenario: &str, overrides: &str, packs: &str) -> Result<String, JsError> {
    backtest_json(scenario, overrides, packs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn load_packs(packs: &str) -> Result<u32, JsError> {
    load_packs_json(packs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn add_packs(packs: &str) -> Result<u32, JsError> {
    add_packs_json(packs).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn load_models(models: &str) -> Result<u32, JsError> {
    load_models_json(models).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn run_loaded(scenario: &str, overrides: &str) -> Result<String, JsError> {
    run_loaded_json(scenario, overrides).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn data_table_loaded(pack: &str, file: &str) -> Result<String, JsError> {
    data_table_loaded_json(pack, file).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn water_sectors(packs: &str, region: &str, year: i32) -> Result<String, JsError> {
    water_sectors_json(packs, region, year).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn water_sectors_loaded(region: &str, year: i32) -> Result<String, JsError> {
    water_sectors_loaded_json(region, year).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn historical_states_loaded() -> Result<String, JsError> {
    historical_states_loaded_json().map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn historical_sums_loaded(year: i32, regions: &str, values: &str) -> Result<String, JsError> {
    historical_sums_loaded_json(year, regions, values).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn borders_sums_loaded(year: i32, regions: &str, values: &str) -> Result<String, JsError> {
    borders_sums_loaded_json(year, regions, values).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn backtest_loaded(scenario: &str, overrides: &str) -> Result<String, JsError> {
    backtest_loaded_json(scenario, overrides).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn assumptions(scenario: &str, overrides: &str) -> Result<String, JsError> {
    assumptions_json(scenario, overrides).map_err(|e| JsError::new(&e))
}

#[wasm_bindgen]
pub fn assumptions_loaded(scenario: &str, overrides: &str) -> Result<String, JsError> {
    assumptions_loaded_json(scenario, overrides).map_err(|e| JsError::new(&e))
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

    /// The packs of `data/` as the page gets them.
    fn packs() -> String {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        serde_json::to_string(&systemimundi_core::data::read_dir_texts(&dir).unwrap()).unwrap()
    }

    #[test]
    fn runs_with_built_in_packs() {
        let scenario = include_str!("../../../scenarios/population_un_wpp.toml");
        let packs = packs();
        let text = run_with_data_json(scenario, "start_year = 1950\nyears = 151", &packs).unwrap();
        assert!(text.contains("\"un_wpp_2024_population\""));
        assert!(run_with_data_json(scenario, "", "{}").is_err()); // no packs
        assert!(run_with_data_json(scenario, "", "not json").is_err());
        let table = data_table_json(&packs, "countries", "regions.csv").unwrap();
        assert!(table.contains("\"DEU\""));
        assert!(historical_states_json(&packs).unwrap().contains("\"SUN\""));
        let sums = historical_sums_json(&packs, 1990, "[\"RUS\",\"UKR\",\"DEU\"]", "[3,2,1]").unwrap();
        assert!(sums.contains("\"SUN\"") && sums.contains("\"value\": 5.0"));
        assert!(historical_sums_json(&packs, 1989, "[\"RUS\"]", "[1]").is_err()); // before the table
        let sums = borders_sums_json(&packs, 1980, "[\"RUS\",\"UKR\",\"DEU\"]", "[3,2,1]").unwrap();
        assert!(sums.contains("\"Russia (Soviet Union)\"") && sums.contains("\"value\": 5.0"));
        assert!(sums.contains("\"value\": null")); // the GDR: no separate data
        assert!(borders_sums_json(&packs, 1990, "[\"RUS\"]", "[1]").is_err()); // after the pack's years
    }

    #[test]
    fn loaded_packs_give_the_same_text() {
        let scenario = include_str!("../../../scenarios/population_un_wpp.toml");
        let packs = packs();
        assert!(run_loaded_json(scenario, "").is_err()); // nothing loaded yet in this thread
        assert_eq!(
            load_packs_json(&packs).unwrap() as usize,
            std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"))
                .unwrap()
                .filter(|e| e.as_ref().unwrap().path().join("pack.toml").is_file())
                .count()
        );
        let overrides = "start_year = 1950\nyears = 151";
        assert_eq!(
            run_loaded_json(scenario, overrides).unwrap(),
            run_with_data_json(scenario, overrides, &packs).unwrap()
        );
        // A second run on the same loaded packs (tables now parsed) gives the same text again.
        assert_eq!(
            run_loaded_json(scenario, overrides).unwrap(),
            run_with_data_json(scenario, overrides, &packs).unwrap()
        );
        assert_eq!(
            data_table_loaded_json("countries", "regions.csv").unwrap(),
            data_table_json(&packs, "countries", "regions.csv").unwrap()
        );
        assert_eq!(historical_states_loaded_json().unwrap(), historical_states_json(&packs).unwrap());
        let (r, v) = ("[\"RUS\",\"UKR\"]", "[3,2]");
        assert_eq!(historical_sums_loaded_json(1990, r, v).unwrap(), historical_sums_json(&packs, 1990, r, v).unwrap());
        assert_eq!(borders_sums_loaded_json(1980, r, v).unwrap(), borders_sums_json(&packs, 1980, r, v).unwrap());
        let bt = include_str!("../../../scenarios/population_backtest.toml");
        assert_eq!(backtest_loaded_json(bt, "").unwrap(), backtest_json(bt, "", &packs).unwrap());
        assert!(load_packs_json("not json").is_err());
    }

    /// Packs added topic by topic give the same run as all packs loaded at once.
    #[test]
    fn added_packs_give_the_same_text() {
        let all: BTreeMap<String, BTreeMap<String, String>> = serde_json::from_str(&packs()).unwrap();
        let part = |ids: &[&str]| {
            let some: BTreeMap<_, _> = all.iter().filter(|(id, _)| ids.contains(&id.as_str())).collect();
            serde_json::to_string(&some).unwrap()
        };
        let scenario = include_str!("../../../scenarios/population_un_wpp.toml");
        let overrides = "start_year = 1950
years = 151";
        assert_eq!(add_packs_json(&part(&["countries"])).unwrap(), 1);
        assert!(run_loaded_json(scenario, overrides).is_err()); // the UN pack is not there yet
        assert_eq!(add_packs_json(&part(&["un_wpp_2024_population", "historical_states"])).unwrap(), 3);
        assert_eq!(
            run_loaded_json(scenario, overrides).unwrap(),
            run_with_data_json(scenario, overrides, &packs()).unwrap()
        );
        assert!(add_packs_json(&part(&["countries"])).is_err()); // loaded before
        assert_eq!(add_packs_json("{}").unwrap(), 3);
    }

    #[test]
    fn lists_modules_and_assumptions() {
        assert_eq!(
            modules_json().unwrap(),
            "[\n  \"inputs\",\n  \"population\",\n  \"population_ages\",\n  \"stock_flow\",\n  \"water_allocation\"\n]"
        );
        let list = assumptions_json(SCENARIO, "[modules.water_allocation.params]\nmean = 90").unwrap();
        assert!(list.contains("90"));
    }
}
