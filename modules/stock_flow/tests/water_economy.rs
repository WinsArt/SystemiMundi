//! Economy, climate and water coupled (docs/water_economy.md): the GDP of the growth model drives the CO2 and
//! the industrial water withdrawal. The region set is right; the CO2 model and through it the water model take
//! the GDP of the growth model of the same year bit for bit; the rests outside the 131 countries agree with the
//! packs; faster productivity growth means more withdrawal and more water stress.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/water_economy.toml");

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

fn run(overrides: &str) -> Record {
    let mut engine = load(COUPLED, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn ids() -> Vec<String> {
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect()
}

/// Countries of the CO2 pack that are not in this scenario.
fn left_out(catalog: &Catalog) -> Vec<String> {
    let ids = ids();
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    co2.into_iter().filter(|id| !ids.contains(id)).collect()
}

const WATER: &str = include_str!("../../../scenarios/water_climate.toml");

#[test]
fn the_regions_are_the_water_countries_of_the_growth_model() {
    let catalog = catalog();
    let pwt = catalog.region_set("pwt_11_0", Profile::Open).unwrap();
    let scenario: toml::Table = toml::from_str(WATER).unwrap();
    let water: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    let expected: Vec<String> = water.into_iter().filter(|id| pwt.contains(id)).collect();
    assert_eq!(expected.len(), 131);
    assert_eq!(ids(), expected);
    assert_eq!(left_out(&catalog).len(), 46);
}

#[test]
fn the_rests_hold_the_countries_left_out() {
    // The rests of the scenario are those of the model files (world minus the 177 countries of gcb_co2_2026)
    // plus the countries left out here, rounded to three digits.
    let catalog = catalog();
    let out = left_out(&catalog);
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let constants = &scenario["modules"]["stock_flow"]["co2"]["constants"];
    let value = |name: &str| constants[name]["value"].as_float().unwrap();
    // Mean of a series over the countries left out and the years given, summed over the countries.
    let mean = |pack: &str, series: &str, years: std::ops::RangeInclusive<i32>| {
        let s = catalog.get(pack, Profile::Open).unwrap().series(series).unwrap();
        let n = years.clone().count() as f64;
        let per_country: Vec<f64> =
            out.iter().map(|r| sum(&years.clone().map(|y| s.get(r, y).unwrap()).collect::<Vec<_>>()) / n).collect();
        sum(&per_country)
    };
    let land_use = (mean("gcb_land_use_2026", "luc_blue", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_oscar", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_luce", 2020..=2024))
        / 3.0;
    let expected = [
        ("other_fossil", 1.725e9 + mean("gcb_co2_2026", "co2", 2015..=2024)),
        ("land_use_rest", 3.3e7 + land_use),
        ("ch4_rest", 7.55e6 + mean("primap_gases_2024", "ch4", 2019..=2023)),
        ("n2o_rest", 2.69e5 + mean("primap_gases_2024", "n2o", 2019..=2023)),
        ("fgases_rest", 3.26e7 + mean("primap_gases_2024", "fgases", 2019..=2023)),
        ("so2_rest", 5.55e6 + mean("ceds_so2_2025", "so2", 2023..=2023)),
    ];
    for (name, x) in expected {
        // Rounded to three significant digits: within half a unit of the third digit.
        assert!((value(name) - x).abs() <= 0.005 * x, "{name}: {} against {x}", value(name));
    }
}

#[test]
fn the_co2_and_water_models_take_the_gdp_of_the_growth_model() {
    let record = run("");
    for f in &record.frames {
        let model: Vec<u64> = f.values["economy.gdp"].iter().map(|x| x.to_bits()).collect();
        let used: Vec<u64> = f.values["co2.gdp"].iter().map(|x| x.to_bits()).collect();
        assert_eq!(used, model, "{}", f.year);
        for i in 0..model.len() {
            let gdp = f.values["economy.gdp"][i];
            let per_person = gdp / f.values["population_ages.total"][i];
            assert_eq!(f.values["co2.gdp_per_person"][i].to_bits(), per_person.to_bits(), "{}", f.year);
            let co2 = gdp * f.values["co2.intensity"][i];
            assert_eq!(f.values["co2.co2"][i].to_bits(), co2.to_bits(), "{}", f.year);
        }
    }
}

#[test]
fn faster_productivity_means_more_withdrawal_and_more_water_stress() {
    let base = run("");
    let fast = run("[modules.stock_flow.economy.constants.tfp_extra]\nvalue = 0.005\n");
    let (b, f) = (base.frames.last().unwrap(), fast.frames.last().unwrap());
    assert_eq!(b.year, 2050);
    assert!(sum(&f.values["economy.gdp"]) > sum(&b.values["economy.gdp"]));
    assert!(sum(&f.values["co2.co2"]) > sum(&b.values["co2.co2"]));
    assert!(f.values["co2.warming"][0] > b.values["co2.warming"][0]);
    // Industry withdraws more with more GDP, in every country with industry; the water stress rises in sum
    // (in single countries the extra warming may bring more rain).
    for (x, y) in f.values["freshwater.withdrawal_factor"].iter().zip(&b.values["freshwater.withdrawal_factor"]) {
        assert!(x >= y, "{x} {y}");
    }
    assert!(sum(&f.values["freshwater.water_stress"]) > sum(&b.values["freshwater.water_stress"]));
}
