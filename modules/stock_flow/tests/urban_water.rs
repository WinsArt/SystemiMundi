//! Urbanization and household water (docs/urban_water.md): the household water grows with the people weighted by
//! the urban share. The region set is the 149 countries of water_climate that have urbanization data; the rests
//! outside them agree with the packs; with `urban_water_ratio = 1` every value is that of the same scenario without
//! the coupling, bit for bit; with a ratio above 1 the household water of a country rises where its urban share rose
//! since 2022 and falls where it fell; faster urbanization gives more household water.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/urban_water.toml");
const WATER: &str = include_str!("../../../scenarios/water_climate.toml");
const COUPLING: &str = "people * domestic_scale / people_data";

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

fn ratio(value: f64) -> String {
    format!("[modules.stock_flow.freshwater.constants.urban_water_ratio]\nvalue = {value:?}\n")
}

fn ids(text: &str) -> Vec<String> {
    let scenario: toml::Table = toml::from_str(text).unwrap();
    scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect()
}

/// Countries of the CO2 pack that are not in this scenario.
fn left_out(catalog: &Catalog) -> Vec<String> {
    let ids = ids(COUPLED);
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    co2.into_iter().filter(|id| !ids.contains(id)).collect()
}

#[test]
fn the_regions_are_the_water_countries_with_urbanization_data() {
    let catalog = catalog();
    let urban = catalog.region_set("wdi_urban_2026", Profile::Open).unwrap();
    let expected: Vec<String> = ids(WATER).into_iter().filter(|id| urban.contains(id)).collect();
    assert_eq!(expected.len(), 149);
    assert_eq!(ids(COUPLED), expected);
    assert_eq!(left_out(&catalog).len(), 28);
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
        assert!((value(name) - x).abs() <= 0.005 * x, "{name}: {} against {x}", value(name));
    }
}

#[test]
fn with_ratio_1_the_coupling_changes_nothing() {
    // The same scenario with the household water grown with the people alone, as in water_climate.
    assert_eq!(COUPLED.matches(COUPLING).count(), 1);
    let plain = COUPLED.replace(COUPLING, "people / people_data");
    let (mine, theirs) = (run(COUPLED, &ratio(1.0)), run(&plain, &ratio(1.0)));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert!(a.values["freshwater.domestic_scale"].iter().all(|x| *x == 1.0), "{}", a.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn towns_use_more_household_water() {
    let (one, two) = (run(COUPLED, &ratio(1.0)), run(COUPLED, &ratio(2.0)));
    let (a, b) = (one.frames.last().unwrap(), two.frames.last().unwrap());
    let scale = &b.values["freshwater.domestic_scale"];
    let (before, after) = (&a.values["freshwater.water_stress"], &b.values["freshwater.water_stress"]);
    for i in 0..scale.len() {
        // A higher urban share than in 2022 means more household water, a lower one less.
        if scale[i] > 1.0 {
            assert!(after[i] >= before[i], "{i}");
        } else {
            assert!(after[i] <= before[i], "{i}");
        }
    }
    assert!(scale.iter().filter(|x| **x > 1.0).count() > 100);
    // Faster urbanization: more household water in all countries together.
    let speed = run(COUPLED, "[modules.stock_flow.urban.constants.speed_factor]\nvalue = 2.0\n");
    let fast = &speed.frames.last().unwrap().values["freshwater.domestic_scale"];
    assert!(sum(fast) > sum(scale));
}
