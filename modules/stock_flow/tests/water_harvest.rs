//! Water and harvest coupled (docs/water_harvest.md): the cereal model file reads the water the group
//! "Agriculture" of the water model receives and lowers the yield of the year with the FAO yield
//! response. The formulas are recalculated here by hand, bit for bit.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Scenario};

const EGYPT: &str = include_str!("../../../scenarios/water_harvest_egypt.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::Table::new(), &models)
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r.register(systemimundi_water_allocation::MODULE_ID, systemimundi_water_allocation::factory);
    r
}

fn catalog() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn run(text: &str) -> systemimundi_core::Record {
    let scenario = load(text).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

#[test]
fn the_yield_follows_the_water_agriculture_gets() {
    let record = run(EGYPT);
    assert_eq!(record.frames.len(), 27);
    // Irrigated share: Egypt's areas in 2023, the last calibration year (pack fao_land_use_2026).
    let pack = catalog();
    let land = pack.get("fao_land_use_2026", Profile::Open).unwrap();
    let cropland = land.series("cropland").unwrap().get("EGY", 2023).unwrap();
    let equipped = land.series("irrigation_equipped").unwrap().get("EGY", 2023).unwrap();
    assert_eq!((cropland, equipped), (4118000.0, 4013710.0));
    let irrigated = (equipped / cropland).min(1.0);
    let ky = 1.0;
    let mut short_years = 0;
    for frame in &record.frames {
        let v = |id: &str| frame.values[id][0];
        // Group order of the scenario: Agriculture first.
        let water = frame.values["water.supply_ratio"][0];
        let factor = (1.0 - ky * irrigated * (1.0 - water).max(0.0)).max(0.0);
        assert_eq!(v("cereals.irrigated").to_bits(), irrigated.to_bits());
        assert_eq!(v("cereals.water_factor").to_bits(), factor.to_bits(), "{}", frame.year);
        assert_eq!(v("cereals.yield").to_bits(), (v("cereals.yield_trend") * factor).to_bits());
        assert!(v("cereals.production") <= v("cereals.production_trend"));
        if water < 1.0 {
            short_years += 1;
        }
    }
    // Egypt's renewable water is 71 % of its withdrawal: agriculture is short in most years.
    assert!(short_years > 20, "{short_years}");
}

#[test]
fn with_enough_water_the_harvest_is_the_trend() {
    // Ten times Egypt's withdrawal: every group gets all it needs, even in drought years.
    let text = EGYPT.replace("mean = 70.83870968738248\nspread", "mean = 1000.0\nspread");
    assert_ne!(text, EGYPT);
    let record = run(&text);
    for frame in &record.frames {
        let v = |id: &str| frame.values[id][0];
        assert_eq!(frame.values["water.supply_ratio"][0], 1.0);
        assert_eq!(v("cereals.water_factor"), 1.0);
        assert_eq!(v("cereals.production").to_bits(), v("cereals.production_trend").to_bits());
    }
}

#[test]
fn an_unknown_group_is_an_error_that_names_the_groups() {
    let text = EGYPT.replace("element = \"Agriculture\"", "element = \"Farmers\"");
    let scenario = load(&text).unwrap();
    // The first values are read when the engine is built (initial state), so building fails.
    let message = scenario.build_engine_with_data(&registry(), &catalog()).err().unwrap().to_string();
    assert!(message.contains("'water.supply_ratio' has no element 'Farmers'"), "{message}");
    assert!(message.contains("Agriculture, Industry, Households"), "{message}");
}
