//! The world model (docs/world_model.md): nine models in one run. The region set is the countries with data for every
//! part; the rests outside them agree with the packs; without climate damage and on the middle education path the
//! parts give what their own scenarios give; the loops (warming -> GDP, child mortality -> people) act a year later.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/world_model.toml");
const WATER: &str = include_str!("../../../scenarios/food_water_climate.toml");
const ECONOMY: &str = include_str!("../../../scenarios/climate_economy.toml");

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

/// Every number of variable `name` in the frame, as bits.
fn bits(r: &Record, frame: usize, name: &str) -> Vec<u64> {
    r.frames[frame].values[name].iter().map(|x| x.to_bits()).collect()
}

fn set(table: &str, name: &str, value: f64) -> String {
    format!("[modules.stock_flow.{table}.constants.{name}]\nvalue = {value:?}\n")
}

/// Sum of all countries in the last year.
fn total(r: &Record, name: &str) -> f64 {
    sum(&r.frames.last().unwrap().values[name])
}

#[test]
fn the_regions_are_the_countries_with_data_for_every_part() {
    let catalog = catalog();
    let water: toml::Table = toml::from_str(WATER).unwrap();
    let water: Vec<&str> = water["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let packs = [
        "pwt_11_0",
        "wdi_health_2026",
        "wb_pip_2026",
        "imf_weo_fiscal_2026",
        "fao_food_balances_2026",
        "wic_education_2023",
    ];
    let sets: Vec<Vec<String>> = packs.iter().map(|p| catalog.region_set(p, Profile::Open).unwrap()).collect();
    let expected: Vec<String> = catalog
        .region_set("gcb_co2_2026", Profile::Open)
        .unwrap()
        .into_iter()
        .filter(|id| water.contains(&id.as_str()) && sets.iter().all(|s| s.contains(id)))
        .collect();
    assert_eq!(expected.len(), 87);
    assert_eq!(ids(), expected);
    assert_eq!(left_out(&catalog).len(), 90);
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
fn without_damage_the_people_are_those_of_the_un_projection_and_the_gdp_that_of_the_growth_model() {
    let world = run(&set("economy", "damage_coefficient", 0.0));
    let engine = load(ECONOMY, "").build_engine_with_data(&registry(), &catalog());
    let mut engine = engine.unwrap();
    engine.run_to_end().unwrap();
    let alone = engine.record();
    let labels = &alone.variables.iter().find(|v| v.id == "economy.gdp").unwrap().labels;
    let at: Vec<usize> = ids().iter().map(|id| labels.iter().position(|l| l == id).unwrap()).collect();
    for frame in 0..world.frames.len() {
        assert!(world.frames[frame].values["health.child_death_change"].iter().all(|x| *x == 0.0));
        for name in ["economy.gdp", "population_ages.total"] {
            let all = bits(alone, frame, name);
            let own: Vec<u64> = at.iter().map(|i| all[*i]).collect();
            assert_eq!(bits(&world, frame, name), own, "{name} in frame {frame}");
        }
    }
}

#[test]
fn the_loops_act_a_year_later() {
    let (none, file) = (run(&set("economy", "damage_coefficient", 0.0)), run(""));
    // Warming -> GDP: the first year is the same, the second has a damage in every country.
    assert_eq!(bits(&none, 0, "economy.gdp"), bits(&file, 0, "economy.gdp"));
    for (a, b) in none.frames[1].values["economy.gdp"].iter().zip(&file.frames[1].values["economy.gdp"]) {
        assert!(b < a);
    }
    // GDP -> child mortality in the same year -> people the year after.
    assert_eq!(bits(&none, 1, "population_ages.total"), bits(&file, 1, "population_ages.total"));
    assert!(
        sum(&file.frames[2].values["population_ages.total"]) < sum(&none.frames[2].values["population_ages.total"])
    );
}

#[test]
fn one_setting_reaches_the_other_parts() {
    let file = run("");
    // Schooling: fewer children die, fewer people are poor, more GDP, but also more CO2.
    let school = run(&set("education", "education_path", 1.0));
    assert!(total(&school, "health.child_mortality") < total(&file, "health.child_mortality"));
    assert!(total(&school, "poverty.poor_people") < total(&file, "poverty.poor_people"));
    assert!(total(&school, "economy.gdp") > total(&file, "economy.gdp"));
    assert!(total(&school, "co2.co2") > total(&file, "co2.co2"));
    // Less CO2 per dollar: less warming, more grain, less poverty.
    let clean = run(&set("co2", "intensity_extra", -0.03));
    let warming = |r: &Record| r.frames.last().unwrap().values["co2.warming"][0];
    assert!(warming(&clean) < warming(&file));
    assert!(total(&clean, "cereals.production") > total(&file, "cereals.production"));
    assert!(total(&clean, "poverty.poor_people") < total(&file, "poverty.poor_people"));
    // More equal incomes: fewer children die, so there are more people.
    let equal = run(&set("poverty", "spread_factor", 0.8));
    assert!(total(&equal, "health.child_mortality") < total(&file, "health.child_mortality"));
    assert!(total(&equal, "population_ages.total") > total(&file, "population_ages.total"));
}
