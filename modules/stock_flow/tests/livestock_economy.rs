//! Economy and meat coupled (docs/livestock_economy.md): the GDP per person of the growth model drives the meat
//! eaten per person. The region set is right; the meat model takes the GDP per person of the growth model of the
//! same year bit for bit; the harvest is that of scenarios/food_livestock.toml; faster productivity growth means
//! more meat and more feed.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/food_livestock_economy.toml");
const LIVESTOCK: &str = include_str!("../../../scenarios/food_livestock.toml");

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

#[test]
fn the_regions_are_the_meat_countries_of_the_growth_model() {
    let catalog = catalog();
    let pwt = catalog.region_set("pwt_11_0", Profile::Open).unwrap();
    let expected: Vec<String> =
        catalog.region_set("fao_meat_2026", Profile::Open).unwrap().into_iter().filter(|id| pwt.contains(id)).collect();
    assert_eq!(expected.len(), 108);
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let ids: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert_eq!(ids, expected);
}

#[test]
fn the_meat_model_takes_the_income_of_the_growth_model_and_the_harvest_stays() {
    let record = run(COUPLED, "");
    for f in &record.frames {
        for i in 0..f.values["economy.gdp"].len() {
            let per_person = f.values["economy.gdp"][i] / f.values["population_ages.total"][i];
            assert_eq!(f.values["livestock.gdp_per_person"][i].to_bits(), per_person.to_bits(), "{}", f.year);
        }
    }
    // The harvest does not depend on the income: the same as in food_livestock.toml.
    let alone = run(LIVESTOCK, "");
    let (all, regions) = (labels(&alone, "cereals.production"), labels(&record, "cereals.production"));
    for (a, b) in alone.frames.iter().zip(&record.frames) {
        for (i, r) in regions.iter().enumerate() {
            let j = all.iter().position(|x| x == r).unwrap();
            let (x, y) = (a.values["cereals.production"][j], b.values["cereals.production"][i]);
            assert_eq!(x.to_bits(), y.to_bits(), "{r} {}", a.year);
        }
    }
}

#[test]
fn faster_productivity_means_more_meat_and_feed() {
    let base = run(COUPLED, "");
    let fast = run(COUPLED, "[modules.stock_flow.economy.constants.tfp_extra]\nvalue = 0.005\n");
    let (b, f) = (base.frames.last().unwrap(), fast.frames.last().unwrap());
    assert_eq!(b.year, 2050);
    assert!(sum(&f.values["livestock.meat_per_person"]) > sum(&b.values["livestock.meat_per_person"]));
    assert!(sum(&f.values["cereals.feed"]) > sum(&b.values["cereals.feed"]));
    assert!(sum(&f.values["cereals.food"]) < sum(&b.values["cereals.food"]));
}
