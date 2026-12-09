//! Education and economy coupled (docs/education_economy.md): the education path changes the births and the
//! human capital per worker of the growth model. On the middle path GDP and population are those of
//! scenarios/economy_growth.toml bit for bit; the change of the skills is recalculated bit for bit from the pack;
//! the skills of the growth model are those of the middle path times 1 + the change; a faster path gives more GDP
//! per person, a stalled one less; a wrong `birth_change_year` is refused.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/education_economy.toml");
const GROWTH: &str = include_str!("../../../scenarios/economy_growth.toml");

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

fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|x| x.to_bits()).collect()
}

fn gdp_per_person(r: &Record) -> f64 {
    let last = r.frames.last().unwrap();
    sum(&last.values["economy.gdp"]) / sum(&last.values["population_ages.total"])
}

#[test]
fn on_the_middle_path_the_economy_is_that_of_the_growth_model() {
    let (coupled, alone) = (run(COUPLED, ""), run(GROWTH, ""));
    assert_eq!(coupled.frames.len(), alone.frames.len());
    for (a, b) in coupled.frames.iter().zip(&alone.frames) {
        assert!(a.values["education.skill_change"].iter().all(|x| x.to_bits() == 0.0f64.to_bits()));
        for v in ["economy.gdp", "economy.skills", "population_ages.total"] {
            assert_eq!(bits(&a.values[v]), bits(&b.values[v]), "{v} {}", a.year);
        }
    }
}

#[test]
fn the_skills_change_with_the_human_capital_of_the_path() {
    let catalog = catalog();
    let pack = catalog.get("wic_education_2023", Profile::Open).unwrap();
    let (gap1, gap3) = (pack.series("human_capital_gap_ssp1").unwrap(), pack.series("human_capital_gap_ssp3").unwrap());
    let (middle, fast, slow) = (run(COUPLED, ""), run(COUPLED, &path(1.0)), run(COUPLED, &path(-1.0)));
    let labels = &middle.variables.iter().find(|v| v.id == "education.skill_change").unwrap().labels;
    for ((m, f), s) in middle.frames.iter().zip(&fast.frames).zip(&slow.frames) {
        for (i, r) in labels.iter().enumerate() {
            // Same operations as models/education_skills.toml: path_up x gap1 + path_down x gap3.
            let up = libm::exp(1.0 * gap1.get(r, f.year).unwrap() + 0.0 * gap3.get(r, f.year).unwrap()) - 1.0;
            assert_eq!(f.values["education.skill_change"][i].to_bits(), up.to_bits(), "{r} {}", f.year);
            let down = libm::exp(0.0 * gap1.get(r, s.year).unwrap() + 1.0 * gap3.get(r, s.year).unwrap()) - 1.0;
            assert_eq!(s.values["education.skill_change"][i].to_bits(), down.to_bits(), "{r} {}", s.year);
            // The skills of the growth model: those of the middle path times 1 + the change.
            let skills = m.values["economy.skills"][i] * (1.0 + up);
            assert_eq!(f.values["economy.skills"][i].to_bits(), skills.to_bits(), "{r} {}", f.year);
        }
    }
    // Up to 2025 the paths are the same (the WIC scenarios part in 2020, the gaps start five years later).
    assert_eq!(bits(&fast.frames[1].values["economy.gdp"]), bits(&middle.frames[1].values["economy.gdp"]));
}

#[test]
fn more_schooling_more_income_per_person() {
    let (middle, fast, slow) = (run(COUPLED, ""), run(COUPLED, &path(1.0)), run(COUPLED, &path(-1.0)));
    assert!(gdp_per_person(&fast) > gdp_per_person(&middle));
    assert!(gdp_per_person(&middle) > gdp_per_person(&slow));
}

#[test]
fn a_wrong_birth_change_year_is_refused() {
    let scenario = load(COUPLED, "[modules.population_ages]\nbirth_change_year = \"next\"\n");
    let result = scenario.build_engine_with_data(&registry(), &catalog());
    let message = format!("{}", result.err().unwrap());
    assert!(message.contains("birth_change_year"), "{message}");
}
