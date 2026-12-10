//! Refugees and population coupled (docs/conflict_population.md): flight and returns beyond those of 2015-2024
//! change the net migration of the population model. With all factors 1 the change is exactly 0 and every value is
//! that of scenarios/conflict_displacement.toml bit for bit; in the first year nothing changes; in the second year
//! the people of every country differ by the change of the year before; peace gives the countries at war more
//! people and the host countries fewer, more war the opposite.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/conflict_population.toml");
const CONFLICT: &str = include_str!("../../../scenarios/conflict_displacement.toml");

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

fn conflict(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.conflict.constants.{name}]\nvalue = {value:?}\n")
}

fn people(r: &Record, id: &str) -> f64 {
    let labels = &r.variables.iter().find(|v| v.id == "population_ages.total").unwrap().labels;
    r.frames.last().unwrap().values["population_ages.total"][labels.iter().position(|l| l == id).unwrap()]
}

#[test]
fn with_all_factors_1_everything_is_conflict_displacement() {
    let (mine, theirs) = (run(COUPLED, ""), run(CONFLICT, ""));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert_eq!(a.year, b.year);
        assert!(a.values["conflict.migration_change"].iter().all(|x| *x == 0.0), "{}", a.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn the_people_change_by_the_migration_of_the_year_before() {
    let (base, peace) = (run(COUPLED, ""), run(COUPLED, &conflict("war_factor", 0.0)));
    // First year: the population model reads the change of the year before, 0.
    for (x, y) in
        base.frames[0].values["population_ages.total"].iter().zip(&peace.frames[0].values["population_ages.total"])
    {
        assert_eq!(x.to_bits(), y.to_bits());
    }
    // Second year: births, deaths and ageing come from the same people, so the people differ by the change of 2025.
    let change = &peace.frames[0].values["conflict.migration_change"];
    let (a, b) = (&base.frames[1].values["population_ages.total"], &peace.frames[1].values["population_ages.total"]);
    for i in 0..change.len() {
        let difference = b[i] - a[i];
        assert!((difference - change[i]).abs() <= 1e-6 * (1.0 + a[i]), "{i}: {difference} against {}", change[i]);
    }
    assert!(sum(change).abs() < 0.5 * sum(&change.iter().map(|x| x.abs()).collect::<Vec<_>>()));
}

#[test]
fn peace_brings_people_home_and_war_drives_them_away() {
    let (base, peace, war) =
        (run(COUPLED, ""), run(COUPLED, &conflict("war_factor", 0.0)), run(COUPLED, &conflict("war_factor", 2.0)));
    for country in ["UKR", "SYR", "AFG", "SDN"] {
        assert!(people(&peace, country) > people(&base, country), "{country}");
        assert!(people(&war, country) < people(&base, country), "{country}");
    }
    for host in ["DEU", "USA"] {
        assert!(people(&peace, host) < people(&base, host), "{host}");
        assert!(people(&war, host) > people(&base, host), "{host}");
    }
}
