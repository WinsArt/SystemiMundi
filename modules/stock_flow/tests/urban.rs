//! Urbanization (docs/urban.md): the urban share of every country with the urban-rural growth difference
//! of the ten years before the first. The regions are those of the urban pack; share, urban and rural
//! people are recalculated bit for bit from the learned slope; the share always lies between 0 and 1 and
//! moves with the speed factor; the backtest learns nothing after 2013.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const URBAN: &str = include_str!("../../../scenarios/urban_population.toml");
const BACKTEST: &str = include_str!("../../../scenarios/urban_backtest.toml");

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

fn logit(catalog: &Catalog, region: &str, year: i32) -> f64 {
    catalog.get("wdi_urban_2026", Profile::Open).unwrap().series("urban_logit").unwrap().get(region, year).unwrap()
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

#[test]
fn the_regions_are_the_countries_of_the_urban_pack() {
    let catalog = catalog();
    let file = catalog.get("wdi_urban_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 204);
    let record = run(URBAN, "");
    assert_eq!(labels(&record, "urban.urban_share"), ids.as_slice());
}

#[test]
fn urban_share_and_people_bit_for_bit() {
    let factor = 1.5;
    let record = run(
        URBAN,
        "[modules.stock_flow.urban.constants.speed_factor]
value = 1.5
",
    );
    let catalog = catalog();
    let regions = labels(&record, "urban.urban_share");
    for (i, r) in regions.iter().enumerate() {
        let ys: Vec<f64> = (2015..=2024).map(|y| logit(&catalog, r, y)).collect();
        // Same operations and order as models/urban_share.toml.
        let change = slope(&ys) * factor;
        let mut level = logit(&catalog, r, 2024);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let ratio = libm::exp(level + change * 1.0);
            let share = ratio / (1.0 + ratio);
            let people = v("population_ages.total");
            assert!(share > 0.0 && share < 1.0, "{r} {}", f.year);
            assert_eq!(v("urban.urban_share").to_bits(), share.to_bits(), "{r} {}", f.year);
            assert_eq!(v("urban.urban_percent").to_bits(), (share * 100.0).to_bits(), "{r} {}", f.year);
            assert_eq!(v("urban.urban_people").to_bits(), (share * people).to_bits(), "{r} {}", f.year);
            assert_eq!(v("urban.rural_people").to_bits(), (people - share * people).to_bits(), "{r} {}", f.year);
            level += change;
        }
    }
}

#[test]
fn the_speed_factor_moves_the_share_and_the_backtest_learns_only_until_2013() {
    let (base, still, fast) = (
        run(URBAN, ""),
        run(
            URBAN,
            "[modules.stock_flow.urban.constants.speed_factor]
value = 0.0
",
        ),
        run(
            URBAN,
            "[modules.stock_flow.urban.constants.speed_factor]
value = 2.0
",
        ),
    );
    let catalog = catalog();
    let regions = labels(&base, "urban.urban_share");
    let id = "urban.urban_share";
    let (b, s, f) = (base.frames.last().unwrap(), still.frames.last().unwrap(), fast.frames.last().unwrap());
    for (i, r) in regions.iter().enumerate() {
        // Without the growth difference the share stays at that of 2024.
        let u = libm::exp(logit(&catalog, r, 2024));
        assert_eq!(s.values[id][i].to_bits(), (u / (1.0 + u)).to_bits(), "{r}");
        // Faster: further in the same direction.
        let (d_base, d_fast) = (b.values[id][i] - s.values[id][i], f.values[id][i] - s.values[id][i]);
        assert!(d_base * d_fast >= 0.0 && d_fast.abs() >= d_base.abs(), "{r}");
    }
    // The backtest learns 2004-2013: its first year is the one after the value of 2013.
    let back = run(BACKTEST, "");
    assert_eq!(back.frames[0].year, 2014);
    for (i, r) in labels(&back, id).iter().enumerate() {
        let ys: Vec<f64> = (2004..=2013).map(|y| logit(&catalog, r, y)).collect();
        let ratio = libm::exp(logit(&catalog, r, 2013) + slope(&ys) * 1.0 * 1.0);
        assert_eq!(back.frames[0].values[id][i].to_bits(), (ratio / (1.0 + ratio)).to_bits(), "{r}");
    }
}
