//! CO2 with the Kaya identity including energy (docs/climate_co2.md, "With energy"): the model file
//! models/co2_kaya_energy.toml with the pack eia_energy_2026. The written factors fit together bit for
//! bit, cleaner energy changes CO2 but not the energy, more efficiency changes both, and the backtest
//! from 2010 is closer than the naive forecast for the world.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const FORECAST: &str = include_str!("../../../scenarios/climate_energy.toml");
const BACKTEST: &str = include_str!("../../../scenarios/climate_energy_backtest.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models)
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r.register(systemimundi_population::ages::MODULE_ID, systemimundi_population::ages::factory);
    r
}

fn catalog() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn run(overrides: &str) -> Record {
    let mut engine = load(FORECAST, overrides).unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn world(record: &Record, id: &str, year: i32) -> f64 {
    let frame = record.frames.iter().find(|f| f.year == year).unwrap();
    systemimundi_core::num::sum(&frame.values[id])
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn the_written_factors_fit_together_in_every_country_and_year() {
    let record = run("");
    assert_eq!((record.frames[0].year, record.frames[25].year), (2025, 2050));
    for f in &record.frames {
        let v = |id: &str| &f.values[id];
        let people = v("population_ages.total");
        assert_eq!(people.len(), 175);
        for (i, &n) in people.iter().enumerate() {
            // Recalculated with the same operations as the model file.
            assert_eq!((v("co2.gdp_per_person")[i] * n).to_bits(), v("co2.gdp")[i].to_bits());
            assert_eq!((v("co2.co2")[i] / n).to_bits(), v("co2.co2_per_person")[i].to_bits());
            assert_eq!((v("co2.co2")[i] / v("co2.gdp")[i]).to_bits(), v("co2.intensity")[i].to_bits());
            assert_eq!((v("co2.energy")[i] * 1e9 / n).to_bits(), v("co2.energy_per_person")[i].to_bits());
            assert!(v("co2.energy")[i] > 0.0 && v("co2.co2")[i] > 0.0, "country {i} in {}", f.year);
        }
    }
    // The first year is close to what the Global Carbon Budget recorded for 2024 for these 175 countries
    // (36.87 Gt for 177; Andorra and Tuvalu emit 0.0005 Gt).
    let first = world(&record, "co2.co2", 2025);
    assert!((first - 36.87e9).abs() < 0.05 * 36.87e9, "{first}");
}

#[test]
fn cleaner_energy_changes_co2_but_not_energy_and_efficiency_changes_both() {
    let base = run("");
    let cleaner = run("[modules.stock_flow.co2.constants.carbon_extra]\nvalue = -0.03\n");
    let efficient = run("[modules.stock_flow.co2.constants.efficiency_extra]\nvalue = -0.02\n");
    let (b, c, e) = (base.frames.last().unwrap(), cleaner.frames.last().unwrap(), efficient.frames.last().unwrap());
    assert_eq!(bits(&b.values["co2.energy"]), bits(&c.values["co2.energy"]));
    assert_eq!(bits(&b.values["co2.carbon_intensity"]), bits(&e.values["co2.carbon_intensity"]));
    for i in 0..b.values["co2.co2"].len() {
        assert!(c.values["co2.co2"][i] < b.values["co2.co2"][i], "country {i}");
        assert!(e.values["co2.co2"][i] < b.values["co2.co2"][i], "country {i}");
        assert!(e.values["co2.energy"][i] < b.values["co2.energy"][i], "country {i}");
    }
    let warming = |f: &systemimundi_core::record::Frame| f.values["co2.warming"][0];
    assert!(warming(c) < warming(b) && warming(e) < warming(b));
}

#[test]
fn the_backtest_from_2010_is_closer_than_the_naive_forecast_for_the_world() {
    let report = load(BACKTEST, "").unwrap().backtest_report(&registry(), &catalog()).unwrap();
    let b = &report["backtest"];
    assert_eq!(b["regions_compared"], 175);
    assert_eq!((b["first_year"].as_i64(), b["last_year"].as_i64()), (Some(2010), Some(2024)));
    let last = b["total"].as_array().unwrap().last().unwrap();
    let (model, naive) = (last["error_percent"].as_f64().unwrap(), last["naive_error_percent"].as_f64().unwrap());
    assert!(model.abs() < naive.abs(), "world: {model} vs naive {naive}");
    // The median country is not better than the naive forecast (docs/climate_co2.md): two shares carried
    // on instead of one add up their errors. Kept here so a change shows up.
    let (median, naive_median) =
        (b["median_abs_error_percent"].as_f64().unwrap(), b["naive_median_abs_error_percent"].as_f64().unwrap());
    assert!(median > 30.0 && naive_median > 30.0, "{median} {naive_median}");
}
