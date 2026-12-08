//! Natural disasters (docs/disasters.md): the expected new displacements by disasters of every country from the
//! mean share of the people displaced in the ten years before the first, the people of the population model,
//! protection and the warming of the climate model. The regions are those of the climate model; the
//! displacements are recalculated bit for bit; without the warming term they follow the people only, and the
//! climate stays untouched; the backtest learns nothing after 2017.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const DISASTER: &str = include_str!("../../../scenarios/disaster_climate.toml");
const BACKTEST: &str = include_str!("../../../scenarios/disaster_backtest.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Scenario {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models).unwrap()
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

fn run(text: &str, overrides: &str) -> Record {
    let mut engine = load(text, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

/// The mean share of the people displaced a year over the ten years up to `last`, as `learned` with
/// `method = "mean"` and `per` computes it (modules/stock_flow/src/lib.rs): year by year divided, then summed
/// left to right.
fn rate(catalog: &Catalog, region: &str, last: i32) -> f64 {
    let displaced = catalog.get("wdi_disaster_2026", Profile::Open).unwrap().series("displaced_all").unwrap();
    let people = catalog.get("un_wpp_2024_population", Profile::Open).unwrap().series("population").unwrap();
    let ys: Vec<f64> =
        (last - 9..=last).map(|y| displaced.get(region, y).unwrap() / people.get(region, y).unwrap()).collect();
    sum(&ys) / 10.0
}

#[test]
fn the_regions_are_those_of_the_climate_model() {
    let record = run(DISASTER, "");
    assert_eq!(labels(&record, "disaster.displaced"), labels(&record, "co2.warming"));
    assert_eq!(labels(&record, "disaster.displaced").len(), 177);
    assert_eq!(record.frames[0].year, 2025);
}

#[test]
fn displacements_bit_for_bit() {
    let record = run(
        DISASTER,
        "[modules.stock_flow.disaster.constants.protection]
value = 0.25
[modules.stock_flow.disaster.constants.weather_per_kelvin]
value = 0.1
",
    );
    let catalog = catalog();
    for (i, r) in labels(&record, "disaster.displaced").iter().enumerate() {
        let rate = rate(&catalog, r, 2023);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            // Same operations and order as models/disaster_displacement.toml and models/disaster_climate.toml.
            let same = rate * v("population_ages.total") * (1.0 - 0.25);
            let displaced = same * (1.0 + 0.1 * (v("co2.warming") - 1.2));
            assert_eq!(v("disaster.displaced_same_climate").to_bits(), same.to_bits(), "{r} {}", f.year);
            assert_eq!(v("disaster.displaced").to_bits(), displaced.to_bits(), "{r} {}", f.year);
            let per_1000 = displaced / v("population_ages.total") * 1000.0;
            assert_eq!(v("disaster.displaced_per_1000").to_bits(), per_1000.to_bits(), "{r} {}", f.year);
            assert_eq!(v("disaster.climate_extra").to_bits(), (displaced - same).to_bits(), "{r} {}", f.year);
        }
    }
}

#[test]
fn without_the_warming_term_only_people_count_and_the_backtest_learns_only_until_2017() {
    let (base, still) = (
        run(DISASTER, ""),
        run(
            DISASTER,
            "[modules.stock_flow.disaster.constants.weather_per_kelvin]
value = 0.0
",
        ),
    );
    for (b, s) in base.frames.iter().zip(&still.frames) {
        assert_eq!(b.values["co2.warming"], s.values["co2.warming"]);
        assert_eq!(s.values["disaster.displaced"], s.values["disaster.displaced_same_climate"]);
        // The world warms above the warming of 2014-2023, so every country has at least as many as without it.
        for (x, y) in b.values["disaster.displaced"].iter().zip(&s.values["disaster.displaced"]) {
            assert!(x >= y);
        }
    }
    let back = run(BACKTEST, "");
    assert_eq!(back.frames[0].year, 2018);
    let catalog = catalog();
    for (i, r) in labels(&back, "disaster.displaced_same_climate").iter().enumerate() {
        let rate = rate(&catalog, r, 2017);
        for f in &back.frames {
            let same = rate * f.values["population_ages.total"][i] * (1.0 - 0.0);
            assert_eq!(f.values["disaster.displaced_same_climate"][i].to_bits(), same.to_bits(), "{r} {}", f.year);
        }
    }
}
