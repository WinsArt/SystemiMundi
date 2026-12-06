//! The cereal model file with the FAOSTAT pack (docs/food.md): it reads no data after 1990 in the
//! backtest, compares all 141 countries, and refuses learned values in the wrong unit.

use std::collections::BTreeMap;
use std::path::Path;

use systemimundi_core::data::read_dir_texts;
use systemimundi_core::{Catalog, ModuleRegistry, Scenario};

const BACKTEST: &str = include_str!("../../../scenarios/food_cereals_backtest.toml");
const FORECAST: &str = include_str!("../../../scenarios/food_cereals.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::Table::new(), &models)
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r
}

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// The shipped packs with every row of the cereal pack after `last` removed.
fn packs_until(last: i32) -> Catalog {
    let mut folders: BTreeMap<String, BTreeMap<String, String>> = read_dir_texts(&data_dir()).unwrap();
    let file = folders.get_mut("fao_cereals_2025").unwrap().get_mut("cereals.csv").unwrap();
    let kept: String = file
        .lines()
        .filter(|l| l.split(',').nth(1).and_then(|y| y.parse::<i32>().ok()).is_none_or(|y| y <= last))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(kept.len() < file.len());
    *file = kept;
    Catalog::from_texts(folders).unwrap()
}

#[test]
fn the_backtest_reads_no_data_after_1990() {
    let full = Catalog::load_dir(&data_dir()).unwrap();
    let scenario = load(BACKTEST).unwrap();
    let run = |catalog: &Catalog| {
        let mut engine = scenario.build_engine_with_data(&registry(), catalog).unwrap();
        engine.run_to_end().unwrap();
        engine
    };
    let (full_run, cut_run) = (run(&full), run(&packs_until(1990)));
    let (a, b) = (full_run.record(), cut_run.record());
    assert_eq!(a.frames.len(), 33);
    for (fa, fb) in a.frames.iter().zip(&b.frames) {
        for (id, va) in &fa.values {
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
            assert_eq!(bits(va), bits(&fb.values[id]), "{id} in {}", fa.year);
        }
    }
    // Only the pack it learns from: no population data in the backtest.
    let ids: Vec<&str> = full_run.data_sources().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["fao_cereals_2025"]);
}

#[test]
fn comparison_covers_all_141_countries() {
    let catalog = Catalog::load_dir(&data_dir()).unwrap();
    let report = load(BACKTEST).unwrap().backtest_report(&registry(), &catalog).unwrap();
    let b = &report["backtest"];
    assert_eq!(b["regions_compared"], 141);
    assert_eq!((b["first_year"].as_i64(), b["last_year"].as_i64()), (Some(1991), Some(2023)));
    // The world total in 2023 is within 10 % of FAO's number, far closer than the naive forecast
    // (results and their limits: docs/food.md).
    let last = b["total"].as_array().unwrap().last().unwrap();
    let (error, naive) = (last["error_percent"].as_f64().unwrap(), last["naive_error_percent"].as_f64().unwrap());
    assert!(error.abs() < 10.0 && naive.abs() > 30.0, "{error} {naive}");
}

#[test]
fn the_forecast_runs_to_2050_with_cereals_per_person() {
    let catalog = Catalog::load_dir(&data_dir()).unwrap();
    let mut engine = load(FORECAST).unwrap().build_engine_with_data(&registry(), &catalog).unwrap();
    engine.run_to_end().unwrap();
    let last = engine.record().frames.last().unwrap();
    assert_eq!(last.year, 2050);
    assert!(last.values["cereals.per_person"].iter().all(|v| v.is_finite() && *v >= 0.0));
}

#[test]
fn learned_values_must_have_the_right_unit() {
    let catalog = Catalog::load_dir(&data_dir()).unwrap();
    // An extra learned value that no formula uses, so only the learning step can find the mistake.
    let extra = "[modules.stock_flow.cereals.learned]
";
    let wrong = BACKTEST.replace(
        extra,
        &format!("{extra}extra = {{ pack = \"fao_cereals_2025\", series = \"cereal_yield\", unit = \"t/ha\", method = \"slope\", years = 10 }}
"),
    );
    assert_ne!(wrong, BACKTEST);
    let scenario = load(&wrong).unwrap();
    let message = match scenario.build_engine_with_data(&registry(), &catalog) {
        Ok(mut engine) => engine.run_to_end().unwrap_err().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(message.contains("gives t/ha/year, but the unit is t/ha"), "{message}");
}
