//! Education and health coupled (docs/education_health.md): the education path changes births, skills and child
//! mortality; child mortality changes the deaths aged 0-14. On the middle path every value is that of
//! scenarios/health_population.toml bit for bit; the change of child mortality is recalculated bit for bit from the
//! pack; child mortality is that without schooling times 1 + the change; nothing changes before 2026; faster
//! schooling gives fewer child deaths, stalled more, and the mortality link adds to the effect of births and income.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/education_health.toml");
const HEALTH: &str = include_str!("../../../scenarios/health_population.toml");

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

fn education(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.education.constants.{name}]\nvalue = {value:?}\n")
}

fn child_deaths(r: &Record) -> f64 {
    sum(&r.frames.iter().map(|f| sum(&f.values["health.child_deaths"])).collect::<Vec<_>>())
}

#[test]
fn on_the_middle_path_everything_is_health_population() {
    let (mine, theirs) = (run(COUPLED, ""), run(HEALTH, ""));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert_eq!(a.year, b.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn child_mortality_changes_with_the_schooling_of_young_women() {
    let catalog = catalog();
    let pack = catalog.get("wic_education_2023", Profile::Open).unwrap();
    let (gap1, gap3) =
        (pack.series("upper_secondary_gap_ssp1").unwrap(), pack.series("upper_secondary_gap_ssp3").unwrap());
    let ssp2 = pack.series("women_upper_secondary_ssp2").unwrap();
    let (fast, slow) =
        (run(COUPLED, &education("education_path", 1.0)), run(COUPLED, &education("education_path", -1.0)));
    let off = run(COUPLED, &(education("education_path", 1.0) + &education("mortality_schooling", 0.0)));
    let labels = &fast.variables.iter().find(|v| v.id == "education.mortality_change").unwrap().labels;
    let (causal, per_point) = (0.5f64, -0.00693f64);
    for ((f, s), o) in fast.frames.iter().zip(&slow.frames).zip(&off.frames) {
        for (i, r) in labels.iter().enumerate() {
            // Same operations as models/education_births.toml and models/education_mortality.toml.
            let (women_fast, women_slow) =
                (f.values["education.women_upper_secondary"][i], s.values["education.women_upper_secondary"][i]);
            let ssp2_fast = ssp2.get(r, f.year).unwrap();
            assert_eq!(
                women_fast.to_bits(),
                (ssp2_fast + 1.0 * gap1.get(r, f.year).unwrap() + 0.0 * gap3.get(r, f.year).unwrap()).to_bits()
            );
            let up = libm::exp(causal * per_point * (women_fast - ssp2_fast)) - 1.0;
            assert_eq!(f.values["education.mortality_change"][i].to_bits(), up.to_bits(), "{r} {}", f.year);
            let ssp2_slow = ssp2.get(r, s.year).unwrap();
            let down = libm::exp(causal * per_point * (women_slow - ssp2_slow)) - 1.0;
            assert_eq!(s.values["education.mortality_change"][i].to_bits(), down.to_bits(), "{r} {}", s.year);
            // Child mortality: that without the schooling link times 1 + the change, while births and income are
            // still the same (to 2026: the deaths change the population from the year after).
            if f.year <= 2026 {
                let expected = o.values["health.child_mortality"][i] * (1.0 + up);
                assert_eq!(f.values["health.child_mortality"][i].to_bits(), expected.to_bits(), "{r} {}", f.year);
            }
        }
    }
    // Up to 2025 the paths are the same (the WIC scenarios part in 2020, the gaps start five years later).
    for f in &fast.frames[..2] {
        assert!(f.values["education.mortality_change"].iter().all(|x| *x == 0.0), "{}", f.year);
    }
}

#[test]
fn more_schooling_fewer_child_deaths() {
    let middle = run(COUPLED, "");
    let fast = run(COUPLED, &education("education_path", 1.0));
    let slow = run(COUPLED, &education("education_path", -1.0));
    let off = run(COUPLED, &(education("education_path", 1.0) + &education("mortality_schooling", 0.0)));
    assert!(child_deaths(&fast) < child_deaths(&off));
    assert!(child_deaths(&off) < child_deaths(&middle));
    assert!(child_deaths(&middle) < child_deaths(&slow));
}
