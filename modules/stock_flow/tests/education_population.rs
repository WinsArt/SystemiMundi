//! Education and population coupled (docs/education.md): the education model writes the change of the
//! births caused by the schooling of young women, and the population model of the same year uses it.
//! The regions are the countries of the Wittgenstein Centre pack, the middle path (SSP2) leaves the
//! population of the UN projection bit for bit, and on the other paths the education and the change of
//! the births are recalculated bit for bit from the pack.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/education_population.toml");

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

fn path(value: f64) -> String {
    format!("[modules.stock_flow.education.constants.education_path]\nvalue = {value:?}\n")
}

fn world(record: &Record, year: i32) -> f64 {
    let frame = record.frames.iter().find(|f| f.year == year).unwrap();
    frame.values["population_ages.total"].iter().sum()
}

#[test]
fn the_regions_are_the_200_countries_of_the_wittgenstein_centre() {
    let catalog = catalog();
    let file = catalog.get("wic_education_2023", Profile::Commercial).unwrap().file("regions.csv").unwrap();
    let ids: Vec<&str> = file.lines().skip(1).map(|l| l.split(',').next().unwrap()).collect();
    assert_eq!(ids.len(), 200);
    let record = run(COUPLED, "");
    let labels = &record.variables.iter().find(|v| v.id == "education.birth_change").unwrap().labels;
    assert_eq!(labels.iter().map(|s| s.as_str()).collect::<Vec<&str>>(), ids);
}

#[test]
fn on_the_middle_path_the_population_is_that_of_the_un_projection() {
    let coupled = run(COUPLED, "");
    // The same scenario without the education model.
    let alone = COUPLED
        .replace("birth_change = \"education.birth_change\"\n", "")
        .split("[modules.stock_flow.education]")
        .next()
        .unwrap()
        .to_string();
    let alone = run(&alone, "");
    assert_eq!(coupled.frames.len(), alone.frames.len());
    for (a, b) in coupled.frames.iter().zip(&alone.frames) {
        assert!(a.values["education.birth_change"].iter().all(|x| *x == 0.0), "{}", a.year);
        for id in ["population_ages.total", "population_ages.births", "population_ages.age_0_14"] {
            let (x, y) = (&a.values[id], &b.values[id]);
            assert!(x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits()), "{id} {}", a.year);
        }
    }
}

#[test]
fn faster_schooling_lowers_the_births_and_stalled_schooling_raises_them() {
    let catalog = catalog();
    let pack = catalog.get("wic_education_2023", Profile::Commercial).unwrap();
    let series = |name: &str| pack.series(name).unwrap();
    let (upper, index) = (series("women_upper_secondary_ssp2"), series("fertility_index_ssp2"));
    let (upper1, upper3) = (series("upper_secondary_gap_ssp1"), series("upper_secondary_gap_ssp3"));
    let (index1, index3) = (series("fertility_gap_ssp1"), series("fertility_gap_ssp3"));
    let middle = run(COUPLED, "");
    for p in [1.0, -1.0, 0.5] {
        let record = run(COUPLED, &path(p));
        let labels = &record.variables.iter().find(|v| v.id == "education.birth_change").unwrap().labels;
        let (up, down) = (f64::max(0.0, p), f64::max(0.0, 0.0 - p));
        for f in &record.frames {
            for (i, r) in labels.iter().enumerate() {
                let y = f.year;
                // Same order as the formulas of models/education_births.toml.
                let u = upper.get(r, y).unwrap() + up * upper1.get(r, y).unwrap() + down * upper3.get(r, y).unwrap();
                assert_eq!(f.values["education.women_upper_secondary"][i].to_bits(), u.to_bits(), "{r} {y}");
                let x = index.get(r, y).unwrap() + up * index1.get(r, y).unwrap() + down * index3.get(r, y).unwrap();
                assert_eq!(f.values["education.fertility_index"][i].to_bits(), x.to_bits(), "{r} {y}");
                let change = 0.5 * (x / index.get(r, y).unwrap() - 1.0);
                assert_eq!(f.values["education.birth_change"][i].to_bits(), change.to_bits(), "{r} {y}");
            }
        }
        // The paths start together: no change in 2025.
        assert_eq!(world(&record, 2025).to_bits(), world(&middle, 2025).to_bits(), "{p}");
    }
    // Faster schooling (SSP1): fewer people; stalled (SSP3): more; in 2050 and in 2100.
    let (fast, slow) = (run(COUPLED, &path(1.0)), run(COUPLED, &path(-1.0)));
    for year in [2050, 2100] {
        let (a, b, c) = (world(&fast, year), world(&middle, year), world(&slow, year));
        assert!(a < b && b < c, "{year}: {a} {b} {c}");
    }
    let (a, b, c) = (world(&fast, 2100), world(&middle, 2100), world(&slow, 2100));
    assert!(b - a > 2e8 && c - b > 4e8, "{a} {b} {c}");
}

#[test]
fn without_any_causal_effect_the_education_changes_nothing() {
    let none = "[modules.stock_flow.education.constants.causal_share]\nvalue = 0.0\n";
    let (middle, stalled) = (run(COUPLED, ""), run(COUPLED, &format!("{none}{}", path(-1.0))));
    for (a, b) in middle.frames.iter().zip(&stalled.frames) {
        let (x, y) = (&a.values["population_ages.total"], &b.values["population_ages.total"]);
        assert!(x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits()), "{}", a.year);
    }
}
