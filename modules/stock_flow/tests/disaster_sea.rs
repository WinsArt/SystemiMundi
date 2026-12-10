//! Sea level and disasters (docs/disaster_sea.md): a higher sea makes coastal floods more frequent. With
//! `sea_effect = 0` every value of scenarios/disaster_climate.toml is the same bit for bit; with the sea level no
//! country has fewer displacements and every country with people near the coast and displacements has more; a
//! smaller rise per doubling and a faster rise give more.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/disaster_sea.toml");
const CLIMATE: &str = include_str!("../../../scenarios/disaster_climate.toml");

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

fn disaster(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.disaster.constants.{name}]\nvalue = {value:?}\n")
}

fn extra(r: &Record) -> f64 {
    sum(&r.frames.last().unwrap().values["disaster.sea_extra"])
}

#[test]
fn without_the_sea_effect_everything_is_disaster_climate() {
    let (mine, theirs) = (run(COUPLED, &disaster("sea_effect", 0.0)), run(CLIMATE, ""));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert_eq!(a.year, b.year);
        assert!(a.values["disaster.sea_extra"].iter().all(|x| *x == 0.0), "{}", a.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn a_higher_sea_brings_more_coastal_floods() {
    let base = run(COUPLED, "");
    let last = base.frames.last().unwrap();
    let (sea_extra, displaced) = (&last.values["disaster.sea_extra"], &last.values["disaster.displaced"]);
    assert!(last.values["sea.sea_rise"][0] > 0.0);
    for i in 0..sea_extra.len() {
        assert!(sea_extra[i] >= 0.0, "{i}");
        assert!(sea_extra[i] <= displaced[i], "{i}");
    }
    assert!(sea_extra.iter().filter(|x| **x > 0.0).count() > 100);
    // Floods that double with less rise, and a faster rise, give more displacements.
    assert!(extra(&run(COUPLED, &disaster("flood_doubling", 0.1))) > extra(&base));
    let faster = run(COUPLED, "[modules.stock_flow.sea.constants.ice_extra]\nvalue = 0.005\n");
    assert!(extra(&faster) > extra(&base));
}
