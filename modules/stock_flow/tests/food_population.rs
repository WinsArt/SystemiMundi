//! Population and food coupled (docs/food_population.md): the cereal model file reads the population
//! of the age-group model instead of the UN series. With all factors 1 the age-group model gives the
//! UN projection exactly, so cereals per person must equal the UN-based forecast bit for bit.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/food_population.toml");
const FORECAST: &str = include_str!("../../../scenarios/food_cereals.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::Table::new(), &models)
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r.register(systemimundi_population::ages::MODULE_ID, systemimundi_population::ages::factory);
    r
}

fn run(text: &str) -> Record {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
    let scenario = load(text).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), &catalog).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn with_all_factors_one_it_is_the_un_forecast() {
    let (coupled, forecast) = (run(COUPLED), run(FORECAST));
    assert_eq!(coupled.frames.len(), 27);
    for (c, f) in coupled.frames.iter().zip(&forecast.frames) {
        for id in ["cereals.production", "cereals.per_person"] {
            assert_eq!(bits(&c.values[id]), bits(&f.values[id]), "{id} in {}", c.year);
        }
        // Recalculated: production × 1000 kg/t / population of the age-group model, per country.
        let (p, n, pp) =
            (&c.values["cereals.production"], &c.values["population_ages.total"], &c.values["cereals.per_person"]);
        for i in 0..p.len() {
            assert_eq!((p[i] * 1000.0 / n[i]).to_bits(), pp[i].to_bits(), "country {i} in {}", c.year);
        }
    }
}

#[test]
fn fewer_births_more_cereals_per_person() {
    let base = run(COUPLED);
    let fewer = run(&COUPLED.replace("birth_rate_factor = 1.0", "birth_rate_factor = 0.8"));
    let (b, f) = (base.frames.last().unwrap(), fewer.frames.last().unwrap());
    assert_eq!(b.year, 2050);
    // The harvest does not depend on the population; the people and the share per person do.
    assert_eq!(bits(&b.values["cereals.production"]), bits(&f.values["cereals.production"]));
    let n = b.values["population_ages.total"].len();
    assert_eq!(n, 141);
    for i in 0..n {
        assert!(f.values["population_ages.total"][i] < b.values["population_ages.total"][i], "country {i}");
        assert!(f.values["cereals.per_person"][i] >= b.values["cereals.per_person"][i], "country {i}");
    }
}
