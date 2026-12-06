//! Climate, water and harvest coupled (docs/climate_water_harvest.md): the cereal yield of every country falls
//! with the heat, with irrigation water that the renewable water of the year no longer covers, and with
//! more frequent drought years. The region set is right; the three factors and the yield are recalculated
//! bit for bit from the values of the same year; without the water and drought losses only the heat is
//! left.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/food_water_climate.toml");
const HARVEST: &str = include_str!("../../../scenarios/food_climate.toml");
const WATER: &str = include_str!("../../../scenarios/water_climate.toml");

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
    let mut engine = load(COUPLED, overrides).unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn ids(text: &str) -> Vec<String> {
    let scenario: toml::Table = toml::from_str(text).unwrap();
    scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect()
}

#[test]
fn the_regions_are_the_harvest_and_water_countries_with_irrigation_data() {
    let catalog = catalog();
    let land = catalog.get("fao_land_use_2026", Profile::Open).unwrap();
    let (cropland, equipped) = (land.series("cropland").unwrap(), land.series("irrigation_equipped").unwrap());
    let water = ids(WATER);
    let expected: Vec<String> = ids(HARVEST)
        .into_iter()
        .filter(|id| water.contains(id))
        .filter(|id| {
            (2014..=2024).all(|y| matches!((cropland.get(id, y), equipped.get(id, y)), (Ok(c), Ok(_)) if c > 0.0))
        })
        .collect();
    let ids = ids(COUPLED);
    assert_eq!(ids.len(), 140);
    assert_eq!(ids, expected);
}

#[test]
fn heat_water_and_droughts_lower_the_yield_of_the_same_year() {
    let record = run("");
    let catalog = catalog();
    let land = catalog.get("fao_land_use_2026", Profile::Open).unwrap();
    let (cropland, equipped) = (land.series("cropland").unwrap(), land.series("irrigation_equipped").unwrap());
    let stress = catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap().series("water_stress").unwrap();
    let labels = &record.variables.iter().find(|v| v.id == "cereals.yield").unwrap().labels;
    assert_eq!(labels.len(), 140);
    for f in &record.frames {
        for (i, r) in labels.iter().enumerate() {
            // Share of cropland equipped for irrigation in 2024 (at most 1).
            let irrigated = f64::min(1.0, equipped.get(r, 2024).unwrap() / cropland.get(r, 2024).unwrap());
            assert_eq!(f.values["cereals.irrigated"][i].to_bits(), irrigated.to_bits(), "{r}");
            // Share of the withdrawal the renewable water covers, against that of 2022.
            let now = f64::min(1.0, 100.0 / f.values["freshwater.water_stress"][i]);
            let start = f64::min(1.0, 100.0 / stress.get(r, 2022).unwrap());
            let supply = f64::min(1.0, now / start);
            assert_eq!(f.values["cereals.irrigation_supply"][i].to_bits(), supply.to_bits(), "{r} {}", f.year);
            let irrigation = f64::max(0.0, 1.0 - 1.0 * irrigated * (1.0 - supply));
            assert_eq!(f.values["cereals.irrigation_factor"][i].to_bits(), irrigation.to_bits(), "{r} {}", f.year);
            // 10 % of the harvest lost in a drought year, times the change of the chance since 2024.
            let drought = f64::max(0.0, 1.0 - 0.1 * f.values["freshwater.drought_change"][i]);
            assert_eq!(f.values["cereals.drought_factor"][i].to_bits(), drought.to_bits(), "{r} {}", f.year);
            let y = f.values["cereals.yield_trend"][i] * f.values["cereals.heat_factor"][i] * irrigation * drought;
            assert_eq!(f.values["cereals.yield"][i].to_bits(), y.to_bits(), "{r} {}", f.year);
        }
    }
    // In 2050 Egypt lacks irrigation water and loses more than the heat alone; India gets wetter and
    // loses only by the heat; the world harvest falls by 3-6 %.
    let last = record.frames.last().unwrap();
    let at = |id: &str, v: &str| last.values[v][labels.iter().position(|l| l == id).unwrap()];
    assert!(at("EGY", "cereals.irrigation_factor") < 0.99 && at("EGY", "cereals.drought_factor") < 0.99);
    assert_eq!(at("IND", "cereals.irrigation_factor"), 1.0);
    let sum = |v: &str| systemimundi_core::num::sum(&last.values[v]);
    let loss = 1.0 - sum("cereals.production") / sum("cereals.production_trend");
    assert!((0.03..0.06).contains(&loss), "{loss}");
}

#[test]
fn without_water_and_drought_losses_only_the_heat_is_left() {
    let none = "[modules.stock_flow.cereals.constants.ky]\nvalue = 0.0\n\
                [modules.stock_flow.cereals.constants.drought_loss]\nvalue = 0.0\n";
    let record = run(none);
    for f in &record.frames {
        let (trend, heat) = (&f.values["cereals.yield_trend"], &f.values["cereals.heat_factor"]);
        let y: Vec<u64> = trend.iter().zip(heat).map(|(t, h)| (t * h * 1.0 * 1.0).to_bits()).collect();
        let got: Vec<u64> = f.values["cereals.yield"].iter().map(|x| x.to_bits()).collect();
        assert_eq!(got, y, "{}", f.year);
    }
}
