//! Land use per country (docs/climate_co2.md, "Land use"): the model file models/co2_land_use.toml with
//! the pack gcb_land_use_2026. Every country starts at the mean of the three bookkeeping models over
//! 2020-2024 and changes by `land_use_change` a year, bit for bit; the world adds up to the Global Carbon
//! Budget's estimate, and the warming of models/co2_warming.toml takes the land use of the countries.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const FORECAST: &str = include_str!("../../../scenarios/climate_co2.toml");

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

/// The start value of every country, recalculated by hand from the pack: the mean of each model over
/// the five years before 2025, then the mean of the three models (same operations as the model file).
fn start_values(labels: &[String]) -> Vec<f64> {
    let catalog = catalog();
    let pack = catalog.get("gcb_land_use_2026", Profile::Commercial).unwrap();
    let mean = |series: &str, region: &str| {
        let s = pack.series(series).unwrap();
        let ys: Vec<f64> = (2020..2025).map(|y| s.get(region, y).unwrap()).collect();
        systemimundi_core::num::sum(&ys) / 5.0
    };
    labels.iter().map(|r| (mean("luc_blue", r) + mean("luc_oscar", r) + mean("luc_luce", r)) / 3.0).collect()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn land_use_starts_at_the_mean_of_the_three_models_and_changes_by_its_share() {
    for change in [0.0, -0.05] {
        let record = run(&format!("[modules.stock_flow.co2.constants.land_use_change]\nvalue = {change:?}\n"));
        let labels = &record.variables.iter().find(|v| v.id == "co2.land_use").unwrap().labels;
        assert_eq!(labels.len(), 177);
        let mut level = start_values(labels);
        for f in &record.frames {
            let trend: Vec<f64> = level.iter().map(|l| change * l).collect();
            let land_use: Vec<f64> = level.iter().zip(&trend).map(|(l, t)| l + t * 1.0).collect();
            assert_eq!(bits(&f.values["co2.land_use"]), bits(&land_use), "change {change} in {}", f.year);
            level = land_use;
        }
    }
}

#[test]
fn the_world_adds_up_to_the_global_carbon_budget_and_goes_into_the_warming() {
    let record = run("");
    let first = &record.frames[0];
    // Global Carbon Budget 2026 v0.1, mean of the three models 2020-2024: 4.447 Gt CO2 a year; the 177
    // countries 4.414 Gt, the rest is land_use_rest (0.033 Gt).
    let countries = systemimundi_core::num::sum(&first.values["co2.land_use"]);
    assert!((4.40e9..4.43e9).contains(&countries), "{countries}");
    // Brazil clears most, China grows back more than it clears.
    let labels = &record.variables.iter().find(|v| v.id == "co2.land_use").unwrap().labels;
    let of = |id: &str| first.values["co2.land_use"][labels.iter().position(|l| l == id).unwrap()];
    assert!(of("BRA") > 1.0e9 && of("CHN") < 0.0, "{} {}", of("BRA"), of("CHN"));
    // co2_warming: total(co2) + other_fossil + total(land_use) + land_use_rest, in this order.
    for f in &record.frames {
        let emitted = systemimundi_core::num::sum(&f.values["co2.co2"])
            + 1.73e9
            + systemimundi_core::num::sum(&f.values["co2.land_use"])
            + 3.3e7;
        assert_eq!(f.values["co2.world_co2"][0].to_bits(), emitted.to_bits(), "{}", f.year);
    }
    // Less clearing (5 % a year) lowers the warming of 2050.
    let less = run("[modules.stock_flow.co2.constants.land_use_change]\nvalue = -0.05\n");
    let warming = |r: &Record| r.frames.last().unwrap().values["co2.warming"][0];
    assert!(warming(&less) < warming(&record), "{} vs {}", warming(&less), warming(&record));
}

#[test]
fn every_country_of_the_climate_region_sets_has_land_use_data() {
    // Aruba, Bermuda, Hong Kong and Macao are not in the source; the pack writes them as 0
    // (data/gcb_land_use_2026/README.md), so all three climate scenarios can learn their start values.
    let catalog = catalog();
    let pack = catalog.get("gcb_land_use_2026", Profile::Commercial).unwrap();
    for id in ["ABW", "BMU", "HKG", "MAC"] {
        for series in ["luc_blue", "luc_oscar", "luc_luce"] {
            assert_eq!(pack.series(series).unwrap().get(id, 2024).unwrap(), 0.0, "{id} {series}");
        }
    }
    for text in
        [include_str!("../../../scenarios/climate_energy.toml"), include_str!("../../../scenarios/food_climate.toml")]
    {
        let mut engine = load(text, "").unwrap().build_engine_with_data(&registry(), &catalog).unwrap();
        engine.run_to_end().unwrap();
        assert!(engine.record().frames[0].values.contains_key("co2.land_use"));
    }
}
