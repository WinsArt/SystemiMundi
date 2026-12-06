//! Climate and water coupled (docs/climate_water.md): the water model reads the warming of the CO2 model
//! of the same year; every degree above 2024 changes the renewable water of a country through its
//! precipitation (CMIP6 pattern per degree) and the evaporation of its own warming, and the water stress
//! of 2022 follows. The region set is right, the water factor and the stress are recalculated bit for bit
//! from the packs, and without any sensitivity the stress stays that of the data.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/water_climate.toml");
const CLIMATE: &str = include_str!("../../../scenarios/climate_co2.toml");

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

fn run(text: &str, overrides: &str) -> Record {
    let mut engine = load(text, overrides).unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn ids(file: &str) -> Vec<String> {
    file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect()
}

#[test]
fn the_regions_are_the_co2_countries_with_water_data() {
    let catalog = catalog();
    let water = ids(catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let climate = ids(catalog.get("cckp_cmip6_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let co2 = ids(catalog.get("gcb_co2_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let expected: Vec<String> = co2.into_iter().filter(|id| water.contains(id) && climate.contains(id)).collect();
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let ids: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert_eq!(ids.len(), 152);
    assert_eq!(ids, expected);
}

#[test]
fn the_water_changes_with_the_warming_of_the_same_year() {
    let record = run(COUPLED, "");
    let catalog = catalog();
    let stress = catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap().series("water_stress").unwrap();
    let pattern = catalog.get("cckp_cmip6_2026", Profile::Open).unwrap();
    let (rain, local) = (pattern.series("pr_per_k").unwrap(), pattern.series("tas_per_k").unwrap());
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.water_factor").unwrap().labels;
    assert_eq!(labels.len(), 152);
    // Per degree: 2 x the precipitation change - 4 % x the country's own warming (same order as the file).
    let per_k: Vec<f64> =
        labels.iter().map(|r| 2.0 * rain.get(r, 2014).unwrap() + -0.04 * local.get(r, 2014).unwrap()).collect();
    for f in &record.frames {
        let warming = f.values["co2.warming"][0];
        for (i, r) in labels.iter().enumerate() {
            let factor = f64::max(0.0, 1.0 + per_k[i] * (warming - 1.36));
            assert_eq!(f.values["freshwater.water_factor"][i].to_bits(), factor.to_bits(), "{r} {}", f.year);
            let s = stress.get(r, 2022).unwrap() / factor;
            assert_eq!(f.values["freshwater.water_stress"][i].to_bits(), s.to_bits(), "{r} {}", f.year);
        }
    }
    // Spain and Morocco get drier, India wetter; most countries lose water.
    let last = record.frames.last().unwrap();
    let of = |id: &str| last.values["freshwater.water_factor"][labels.iter().position(|l| l == id).unwrap()];
    assert!(of("ESP") < 0.95 && of("MAR") < 0.95 && of("IND") > 1.0, "{} {} {}", of("ESP"), of("MAR"), of("IND"));
    let drier = last.values["freshwater.water_factor"].iter().filter(|x| **x < 1.0).count();
    assert!(drier > 76, "{drier}");
    // The warming is close to that of the climate scenario with all 177 countries.
    let climate = run(CLIMATE, "");
    let (a, b) = (last.values["co2.warming"][0], climate.frames.last().unwrap().values["co2.warming"][0]);
    assert!((a - b).abs() < 0.01, "{a} vs {b}");
}

#[test]
fn without_any_sensitivity_the_water_stress_is_that_of_the_data() {
    let none = "[modules.stock_flow.freshwater.constants.runoff_elasticity]\nvalue = 0.0\n\
                [modules.stock_flow.freshwater.constants.runoff_heat]\nvalue = 0.0\n";
    let record = run(COUPLED, none);
    let stress = catalog().get("wdi_water_sectors_2026", Profile::Open).unwrap().series("water_stress").unwrap();
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.water_stress").unwrap().labels;
    for f in &record.frames {
        for (i, r) in labels.iter().enumerate() {
            assert_eq!(f.values["freshwater.water_stress"][i].to_bits(), stress.get(r, 2022).unwrap().to_bits());
        }
    }
}
