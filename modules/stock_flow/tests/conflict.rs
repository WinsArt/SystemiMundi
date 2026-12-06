//! Conflicts and displacement (docs/conflict.md): refugees and asylum-seekers of every country with the
//! flight and returns of 2015-2024. The people abroad, the hosted people and the battle deaths are
//! recalculated bit for bit; peace in the countries with a war and more returns lower the numbers.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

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

fn run(overrides: &str) -> Record {
    let mut engine = load(CONFLICT, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn value(catalog: &Catalog, series: &str, region: &str) -> f64 {
    catalog.get("unhcr_displacement_2026", Profile::Open).unwrap().series(series).unwrap().get(region, 2024).unwrap()
}

#[test]
fn people_abroad_hosted_people_and_battle_deaths_bit_for_bit() {
    let record = run("[modules.stock_flow.conflict.constants.war_factor]\nvalue = 1.5\n");
    let catalog = catalog();
    let regions = labels(&record, "conflict.displaced_abroad").to_vec();
    assert_eq!(regions.len(), 237);
    let (return_rate, war_factor, other_factor, return_factor) = (0.025933, 1.5, 1.0, 1.0);
    let get = |series: &str| -> Vec<f64> { regions.iter().map(|r| value(&catalog, series, r)).collect() };
    let (abroad_start, hosted_start, war) = (get("displaced_abroad"), get("hosted"), get("war"));
    let (deaths_mean, new_flight) = (get("battle_deaths_mean"), get("new_flight"));
    let n = regions.len();
    let mut level = abroad_start.clone();
    for f in &record.frames {
        // Same operations and order as models/conflict_displacement.toml.
        let mut abroad = vec![0.0; n];
        for i in 0..n {
            let flight = new_flight[i] * (war[i] * war_factor + (1.0 - war[i]) * other_factor);
            let returns = return_rate * return_factor * level[i];
            abroad[i] = f64::max(0.0, level[i] + flight * 1.0 - returns * 1.0);
            let at = |id: &str| f.values[id][i].to_bits();
            assert_eq!(at("conflict.flight"), flight.to_bits(), "{} {}", regions[i], f.year);
            assert_eq!(at("conflict.returns"), returns.to_bits(), "{} {}", regions[i], f.year);
            assert_eq!(at("conflict.displaced_abroad"), abroad[i].to_bits(), "{} {}", regions[i], f.year);
            let deaths = deaths_mean[i] * (war[i] * war_factor + (1.0 - war[i]));
            assert_eq!(at("conflict.battle_deaths"), deaths.to_bits(), "{}", regions[i]);
            // The engine moves a stock by each flow in turn (dt = 1 year): the value at the end of the year.
            level[i] = f64::max(0.0, level[i] + flight - returns);
            assert_eq!(level[i].to_bits(), abroad[i].to_bits());
        }
        let (all_abroad, all_start) = (sum(&abroad), sum(&abroad_start));
        for i in 0..n {
            let hosted = hosted_start[i] * all_abroad / all_start;
            assert_eq!(f.values["conflict.hosted"][i].to_bits(), hosted.to_bits(), "{} {}", regions[i], f.year);
        }
    }
}

#[test]
fn peace_and_returns_lower_the_numbers() {
    let base = run("");
    let peace = run("[modules.stock_flow.conflict.constants.war_factor]\nvalue = 0.0\n");
    let home = run("[modules.stock_flow.conflict.constants.return_factor]\nvalue = 2.0\n");
    let regions = labels(&base, "conflict.displaced_abroad");
    let catalog = catalog();
    let id = "conflict.displaced_abroad";
    let (b, p, h) = (base.frames.last().unwrap(), peace.frames.last().unwrap(), home.frames.last().unwrap());
    for (i, r) in regions.iter().enumerate() {
        let war = value(&catalog, "war", r);
        if war == 1.0 {
            // Without new flight the people abroad from a country with a war only return.
            assert!(p.values[id][i] <= value(&catalog, "displaced_abroad", r), "{r}");
            assert_eq!(p.values["conflict.battle_deaths"][i], 0.0, "{r}");
        } else {
            assert_eq!(p.values[id][i].to_bits(), b.values[id][i].to_bits(), "{r}");
        }
        assert!(p.values[id][i] <= b.values[id][i] && h.values[id][i] <= b.values[id][i], "{r}");
    }
    // Every host keeps its share of 2024 of all people abroad.
    let total = |f: &systemimundi_core::record::Frame, v: &str| sum(&f.values[v]);
    assert!(total(p, "conflict.hosted") < total(b, "conflict.hosted"));
    assert!(total(h, id) < total(b, id));
}
