//! Health and population coupled (docs/health_population.md): the under-five mortality of the health model
//! changes the deaths aged 0-14 of the population model, against a reference path, with a delay of one year.
//! With the file values the population is the UN projection bit for bit; the change is recalculated bit for
//! bit; the reference path does not move when the scenario does; in the second year the children aged 0-14
//! differ by exactly the deaths the change of the first year adds or saves; better sanitation means more
//! people, none means fewer.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/health_population.toml");
const HEALTH: &str = include_str!("../../../scenarios/health_economy.toml");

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

fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|x| x.to_bits()).collect()
}

const SANITATION_3: &str = "[modules.stock_flow.health.constants.sanitation_factor]\nvalue = 3.0\n";
const SANITATION_0: &str = "[modules.stock_flow.health.constants.sanitation_factor]\nvalue = 0.0\n";

#[test]
fn with_the_file_values_nothing_changes() {
    let (coupled, alone) = (run(COUPLED, ""), run(HEALTH, ""));
    assert_eq!(coupled.frames.len(), alone.frames.len());
    for (a, b) in coupled.frames.iter().zip(&alone.frames) {
        assert!(a.values["health.child_death_change"].iter().all(|x| x.to_bits() == 0.0f64.to_bits()), "{}", a.year);
        for v in ["population_ages.total", "population_ages.age_0_14", "health.child_mortality", "economy.gdp"] {
            assert_eq!(bits(&a.values[v]), bits(&b.values[v]), "{v} {}", a.year);
        }
        // The reference path equals the scenario path.
        let (g, r) = (&a.values["economy.gdp_per_person"], &a.values["economy_reference.gdp_per_person"]);
        assert_eq!(bits(g), bits(r), "{}", a.year);
    }
}

#[test]
fn the_change_is_child_mortality_against_the_reference() {
    let (base, better) = (run(COUPLED, ""), run(COUPLED, SANITATION_3));
    for (a, b) in base.frames.iter().zip(&better.frames) {
        // The reference does not move with the scenario.
        let (r, s) = (&a.values["health.mortality_reference"], &b.values["health.mortality_reference"]);
        assert_eq!(bits(r), bits(s), "{}", a.year);
        assert_eq!(bits(&a.values["health.child_mortality"]), bits(r), "{}", a.year);
        let change: Vec<f64> = b.values["health.child_mortality"].iter().zip(s).map(|(m, r)| m / r - 1.0).collect();
        assert_eq!(bits(&b.values["health.child_death_change"]), bits(&change), "{}", b.year);
    }
    // Faster sanitation: much lower mortality where sanitation spreads faster. Where both paths have reached
    // 100 % (Malawi in 2050), the children saved before lower the GDP per person a little, and the mortality is
    // up to a tenth of a per cent higher than on the reference path: the loop at work.
    let last = better.frames.last().unwrap();
    assert!(
        last.values["health.child_death_change"].iter().all(|&x| x < 0.001),
        "{:?}",
        last.values["health.child_death_change"]
    );
    assert!(last.values["health.child_death_change"].iter().any(|&x| x < -0.1));
}

#[test]
fn the_deaths_change_one_year_later() {
    let catalog = catalog();
    let deaths = catalog.get("un_wpp_2024_ages", Profile::Open).unwrap().series("deaths_0_14").unwrap();
    let (base, better) = (run(COUPLED, ""), run(COUPLED, SANITATION_3));
    let labels = &base.variables.iter().find(|v| v.id == "population_ages.age_0_14").unwrap().labels;
    // 2024: the population model read the value 0 of the year before the first; nothing changes yet.
    assert_eq!(base.frames[0].year, 2024);
    assert_eq!(
        bits(&base.frames[0].values["population_ages.total"]),
        bits(&better.frames[0].values["population_ages.total"])
    );
    // 2025: the stocks at the start are the same, so the children aged 0-14 differ by the deaths saved:
    // UN deaths aged 0-14 (scale 1) x change of 2024.
    let change = &better.frames[0].values["health.child_death_change"];
    let (a, b) =
        (&base.frames[1].values["population_ages.age_0_14"], &better.frames[1].values["population_ages.age_0_14"]);
    for (i, r) in labels.iter().enumerate() {
        let saved = -deaths.get(r, 2025).unwrap() * change[i];
        // The stocks are sums of several flows; the difference is exact up to the rounding of the sum,
        // a millionth of a person.
        assert!((b[i] - a[i] - saved).abs() <= 1e-6 * a[i].max(1.0), "{r}: {} against {saved}", b[i] - a[i]);
    }
}

#[test]
fn sanitation_changes_the_population() {
    let (base, better, worse) = (run(COUPLED, ""), run(COUPLED, SANITATION_3), run(COUPLED, SANITATION_0));
    let total = |r: &Record| sum(&r.frames.last().unwrap().values["population_ages.total"]);
    assert!(total(&better) > total(&base) && total(&base) > total(&worse));
    let child_deaths =
        |r: &Record| sum(&r.frames.iter().map(|f| sum(&f.values["health.child_deaths"])).collect::<Vec<_>>());
    assert!(child_deaths(&better) < child_deaths(&base) && child_deaths(&base) < child_deaths(&worse));
}
