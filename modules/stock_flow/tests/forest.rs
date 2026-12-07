//! Forests and biodiversity (docs/forest.md): the forest area of every country with the trend of the ten years
//! before the first, and the share of the forest species of 1993 at risk (species-area relationship). The
//! regions are those of the forest pack; forest, shares and species at risk are recalculated bit for bit; the
//! forest stays between 0 and the land area; without change it stays; the backtest learns nothing after 2013.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const FOREST: &str = include_str!("../../../scenarios/forest_species.toml");
const BACKTEST: &str = include_str!("../../../scenarios/forest_backtest.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Scenario {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models).unwrap()
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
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
    catalog.get("wdi_forest_2026", Profile::Open).unwrap().series(name).unwrap().get(region, year).unwrap()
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

/// Recalculates every country and year with the same operations and order as models/forest_species.toml.
fn check_bit_for_bit(record: &Record, first: i32, factor: f64, planting: f64) {
    let catalog = catalog();
    for (i, r) in labels(record, "forest.forest").iter().enumerate() {
        let ys: Vec<f64> = (first - 10..first).map(|y| series(&catalog, "forest", r, y)).collect();
        let gain = slope(&ys);
        let land = series(&catalog, "land", r, first - 1);
        let reference = series(&catalog, "forest", r, 1993);
        let mut level = series(&catalog, "forest", r, first - 1);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let change = (0.0 - level / 1.0).max(((land - level) / 1.0).min(gain * factor + planting * land));
            let forest = level + change * 1.0;
            let risk = 0.0f64.max(1.0 - libm::exp(0.25 * libm::log(0.000001f64.max(forest / reference))));
            assert_eq!(v("forest.forest").to_bits(), forest.to_bits(), "{r} {}", f.year);
            assert_eq!(v("forest.forest_share").to_bits(), (forest / land * 100.0).to_bits(), "{r} {}", f.year);
            assert_eq!(v("forest.forest_vs_1993").to_bits(), (forest / reference).to_bits(), "{r} {}", f.year);
            assert_eq!(v("forest.species_at_risk").to_bits(), risk.to_bits(), "{r} {}", f.year);
            assert!(forest >= 0.0 && forest <= land, "{r} {}", f.year);
            level = 0.0f64.max(level + change * 1.0);
        }
    }
}

#[test]
fn the_regions_are_the_countries_of_the_forest_pack() {
    let catalog = catalog();
    let file = catalog.get("wdi_forest_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 201);
    let record = run(FOREST, "");
    assert_eq!(labels(&record, "forest.forest"), ids.as_slice());
    assert_eq!(record.frames[0].year, 2024);
}

#[test]
fn forest_and_species_bit_for_bit() {
    let record = run(
        FOREST,
        "[modules.stock_flow.forest.constants.change_factor]
value = 1.5
[modules.stock_flow.forest.constants.planting]
value = 0.001
",
    );
    check_bit_for_bit(&record, 2024, 1.5, 0.001);
}

#[test]
fn without_change_the_forest_stays_and_the_backtest_learns_only_until_2013() {
    let record = run(
        FOREST,
        "[modules.stock_flow.forest.constants.change_factor]
value = 0.0
",
    );
    let catalog = catalog();
    for (i, r) in labels(&record, "forest.forest").iter().enumerate() {
        for f in &record.frames {
            assert_eq!(f.values["forest.forest"][i].to_bits(), series(&catalog, "forest", r, 2023).to_bits(), "{r}");
        }
    }
    let back = run(BACKTEST, "");
    assert_eq!(back.frames[0].year, 2014);
    check_bit_for_bit(&back, 2014, 1.0, 0.0);
}
