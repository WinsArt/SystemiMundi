//! Fisheries and aquaculture (docs/fishery.md): the wild catch of every country as in the year before the
//! first, aquaculture with the trend of the ten years before, and fish per person with the people of the
//! population model. The regions are those of the fish pack; catch, aquaculture, shares and fish per person
//! are recalculated bit for bit; without change aquaculture stays; the backtest learns nothing after 2013.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const FISH: &str = include_str!("../../../scenarios/fish_production.toml");
const BACKTEST: &str = include_str!("../../../scenarios/fish_backtest.toml");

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

fn series(catalog: &Catalog, name: &str, region: &str, year: i32) -> f64 {
    catalog.get("wdi_fish_2026", Profile::Open).unwrap().series(name).unwrap().get(region, year).unwrap()
}

/// The least-squares slope of the values of consecutive years, as `learned` with `method = "slope"`
/// computes it (modules/stock_flow/src/lib.rs, `learn_value`): years numbered 0, 1, ..., sums left to right.
fn slope(ys: &[f64]) -> f64 {
    let k = ys.len();
    let mean = sum(ys) / k as f64;
    let x_mean = (k - 1) as f64 / 2.0;
    let dx: Vec<f64> = (0..k).map(|j| j as f64 - x_mean).collect();
    let top: Vec<f64> = dx.iter().zip(ys).map(|(d, y)| d * (y - mean)).collect();
    let bottom: Vec<f64> = dx.iter().map(|d| d * d).collect();
    sum(&top) / sum(&bottom)
}

/// Recalculates every country and year with the same operations and order as models/fish_production.toml,
/// with the people the population model wrote.
fn check_bit_for_bit(record: &Record, first: i32, catch_factor: f64, farm_factor: f64) {
    let catalog = catalog();
    for (i, r) in labels(record, "fish.fish").iter().enumerate() {
        let ys: Vec<f64> = (first - 10..first).map(|y| series(&catalog, "aquaculture", r, y)).collect();
        let gain = slope(&ys);
        let capture = series(&catalog, "capture", r, first - 1) * catch_factor;
        let mut level = series(&catalog, "aquaculture", r, first - 1);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let change = (0.0 - level / 1.0).max(gain * farm_factor);
            let farm = level + change * 1.0;
            let fish = capture + farm;
            let share = farm / 0.001f64.max(fish) * 100.0;
            let per_person = fish * 1000.0 / v("population_ages.total");
            assert_eq!(v("fish.capture").to_bits(), capture.to_bits(), "{r} {}", f.year);
            assert_eq!(v("fish.aquaculture").to_bits(), farm.to_bits(), "{r} {}", f.year);
            assert_eq!(v("fish.fish").to_bits(), fish.to_bits(), "{r} {}", f.year);
            assert_eq!(v("fish.farm_share").to_bits(), share.to_bits(), "{r} {}", f.year);
            assert_eq!(v("fish.fish_per_person").to_bits(), per_person.to_bits(), "{r} {}", f.year);
            assert!(farm >= 0.0, "{r} {}", f.year);
            level = 0.0f64.max(level + change * 1.0);
        }
    }
}

#[test]
fn the_regions_are_the_countries_of_the_fish_pack() {
    let catalog = catalog();
    let file = catalog.get("wdi_fish_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 204);
    let record = run(FISH, "");
    assert_eq!(labels(&record, "fish.fish"), ids.as_slice());
    assert_eq!(record.frames[0].year, 2025);
}

#[test]
fn catch_aquaculture_and_fish_per_person_bit_for_bit() {
    let record = run(
        FISH,
        "[modules.stock_flow.fish.constants.catch_factor]
value = 0.8
[modules.stock_flow.fish.constants.farm_factor]
value = 1.5
",
    );
    check_bit_for_bit(&record, 2025, 0.8, 1.5);
}

#[test]
fn without_change_aquaculture_stays_and_the_backtest_learns_only_until_2013() {
    let record = run(
        FISH,
        "[modules.stock_flow.fish.constants.farm_factor]
value = 0.0
",
    );
    let catalog = catalog();
    for (i, r) in labels(&record, "fish.fish").iter().enumerate() {
        for f in &record.frames {
            let farm = series(&catalog, "aquaculture", r, 2024);
            assert_eq!(f.values["fish.aquaculture"][i].to_bits(), farm.to_bits(), "{r}");
        }
    }
    let back = run(BACKTEST, "");
    assert_eq!(back.frames[0].year, 2014);
    check_bit_for_bit(&back, 2014, 1.0, 1.0);
}
