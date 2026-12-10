//! Inequality and health (docs/poverty_health.md): the median income of the poverty model against the median at
//! the starting spread moves child mortality and life expectancy. The region set is the poverty countries with
//! health data; with `spread_factor = 1` the gap is exactly 0 and every value is that of the same scenario without
//! the coupling, bit for bit; less inequality gives lower child mortality and longer lives in every country, more
//! inequality the opposite.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/poverty_health.toml");
const COUPLINGS: [&str; 2] = [" + mortality_income * income_gap", " + life_income * income_gap"];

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

fn spread(value: f64) -> String {
    format!("[modules.stock_flow.poverty.constants.spread_factor]\nvalue = {value:?}\n")
}

fn child_deaths(r: &Record) -> f64 {
    sum(&r.frames.iter().map(|f| sum(&f.values["health.child_deaths"])).collect::<Vec<_>>())
}

#[test]
fn the_regions_are_the_poverty_countries_with_health_data() {
    let catalog = catalog();
    let health = catalog.region_set("wdi_health_2026", Profile::Open).unwrap();
    let expected: Vec<String> = catalog
        .region_set("wb_pip_2026", Profile::Open)
        .unwrap()
        .into_iter()
        .filter(|id| health.contains(id))
        .collect();
    assert_eq!(expected.len(), 118);
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let ids: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert_eq!(ids, expected);
}

#[test]
fn with_the_starting_spread_the_coupling_changes_nothing() {
    let mut plain = COUPLED.to_string();
    for coupling in COUPLINGS {
        assert_eq!(plain.matches(coupling).count(), 1);
        plain = plain.replace(coupling, "");
    }
    let (mine, theirs) = (run(COUPLED, ""), run(&plain, ""));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert!(a.values["health.income_gap"].iter().all(|x| *x == 0.0), "{}", a.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn less_inequality_means_fewer_child_deaths() {
    let (base, equal, unequal) = (run(COUPLED, ""), run(COUPLED, &spread(0.8)), run(COUPLED, &spread(1.2)));
    let last = |r: &Record, id: &str| r.frames.last().unwrap().values[id].clone();
    let (m0, m1, m2) = (
        last(&base, "health.child_mortality"),
        last(&equal, "health.child_mortality"),
        last(&unequal, "health.child_mortality"),
    );
    let (l0, l1, l2) = (
        last(&base, "health.life_expectancy"),
        last(&equal, "health.life_expectancy"),
        last(&unequal, "health.life_expectancy"),
    );
    for i in 0..m0.len() {
        assert!(m1[i] < m0[i] && m0[i] < m2[i], "{i}");
        assert!(l1[i] > l0[i] && l0[i] > l2[i], "{i}");
    }
    assert!(child_deaths(&equal) < child_deaths(&base));
    assert!(child_deaths(&base) < child_deaths(&unequal));
}
