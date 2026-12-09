//! Governance (docs/governance.md): the rule-of-law score of every country as in the year before the first, with
//! an optional reform, and as a view the chance of a war year from a logistic curve. The regions are those of the
//! governance pack; score and chance are recalculated bit for bit; without reform the score stays; the score
//! stays between 0 and 100; a weaker link pulls every chance towards that of a score of 50.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const GOVERNANCE: &str = include_str!("../../../scenarios/governance_war.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Scenario {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models).unwrap()
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r
}

fn catalog() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn run(overrides: &str) -> Record {
    let mut engine = load(GOVERNANCE, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn score(catalog: &Catalog, region: &str, year: i32) -> f64 {
    catalog.get("wb_wgi_2026", Profile::Open).unwrap().series("rule_of_law").unwrap().get(region, year).unwrap()
}

/// Recalculates every country and year with the same operations and order as models/governance_war.toml.
fn check_bit_for_bit(record: &Record, reform: f64, link: f64) {
    let catalog = catalog();
    for (i, r) in labels(record, "governance.rule_of_law").iter().enumerate() {
        let mut level = score(&catalog, r, 2024);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let change = (0.0 - level / 1.0).max(((100.0 - level) / 1.0).min(reform));
            let rule = level + change * 1.0;
            let risk = 1.0 / (1.0 + libm::exp(0.0 - (-3.7411 + link * -0.13353 * (rule - 50.0))));
            assert_eq!(v("governance.rule_of_law").to_bits(), rule.to_bits(), "{r} {}", f.year);
            assert_eq!(v("governance.war_risk").to_bits(), risk.to_bits(), "{r} {}", f.year);
            let start = score(&catalog, r, 2024);
            let risk_start = 1.0 / (1.0 + libm::exp(0.0 - (-3.7411 + link * -0.13353 * (start - 50.0))));
            assert_eq!(v("governance.risk_ratio").to_bits(), (risk / risk_start).to_bits(), "{r} {}", f.year);
            assert!((0.0..=100.0).contains(&rule), "{r} {}", f.year);
            level = 0.0f64.max(level + change * 1.0);
        }
    }
}

#[test]
fn the_regions_are_the_countries_of_the_governance_pack() {
    let catalog = catalog();
    let file = catalog.get("wb_wgi_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 205);
    let record = run("");
    assert_eq!(labels(&record, "governance.rule_of_law"), ids.as_slice());
    assert_eq!(record.frames[0].year, 2025);
}

#[test]
fn score_and_war_risk_bit_for_bit() {
    let record = run("[modules.stock_flow.governance.constants.reform]
value = 0.7
[modules.stock_flow.governance.constants.link]
value = 0.8
");
    check_bit_for_bit(&record, 0.7, 0.8);
    // Losing points: still between 0 and 100.
    let record = run("[modules.stock_flow.governance.constants.reform]
value = -1.0
");
    check_bit_for_bit(&record, -1.0, 1.0);
}

#[test]
fn without_reform_the_score_stays_and_without_link_every_country_has_the_same_chance() {
    let catalog = catalog();
    let record = run("");
    for (i, r) in labels(&record, "governance.rule_of_law").iter().enumerate() {
        for f in &record.frames {
            assert_eq!(f.values["governance.rule_of_law"][i].to_bits(), score(&catalog, r, 2024).to_bits(), "{r}");
        }
    }
    let flat = run("[modules.stock_flow.governance.constants.link]
value = 0.0
");
    let risks = &flat.frames[0].values["governance.war_risk"];
    let at_50 = 1.0 / (1.0 + libm::exp(0.0 - -3.7411));
    assert!(risks.iter().all(|x| x.to_bits() == at_50.to_bits()));
}
