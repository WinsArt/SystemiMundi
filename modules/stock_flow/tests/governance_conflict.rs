//! Governance and conflicts (docs/governance.md, docs/conflict.md): the conflict model reads the change of the
//! chance of a war year from the governance model. Without reform it runs bit for bit as in
//! scenarios/conflict_displacement.toml; with reform flight and battle deaths of every country are those of the
//! plain conflict model times the risk ratio, bit for bit; more rule of law means fewer people abroad.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/governance_conflict.toml");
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

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

/// Index of every region of `coupled` in the regions of `plain`.
fn positions(coupled: &Record, plain: &Record) -> Vec<usize> {
    let all = labels(plain, "conflict.flight");
    labels(coupled, "conflict.flight").iter().map(|r| all.iter().position(|a| a == r).unwrap()).collect()
}

#[test]
fn without_reform_the_conflict_model_runs_as_on_its_own() {
    let (coupled, plain) = (run(COUPLED, ""), run(CONFLICT, ""));
    let at = positions(&coupled, &plain);
    assert_eq!(at.len(), 205);
    for (c, p) in coupled.frames.iter().zip(&plain.frames) {
        assert_eq!(c.year, p.year);
        for id in ["conflict.flight", "conflict.returns", "conflict.displaced_abroad", "conflict.battle_deaths"] {
            for (i, &j) in at.iter().enumerate() {
                assert_eq!(c.values[id][i].to_bits(), p.values[id][j].to_bits(), "{id} {} {}", c.year, i);
            }
        }
        assert!(c.values["governance.risk_ratio"].iter().all(|x| *x == 1.0));
    }
}

#[test]
fn with_reform_flight_and_battle_deaths_follow_the_risk_ratio() {
    let overrides = "[modules.stock_flow.governance.constants.reform]
value = 0.5
";
    let (coupled, plain) = (run(COUPLED, overrides), run(CONFLICT, ""));
    let at = positions(&coupled, &plain);
    for (c, p) in coupled.frames.iter().zip(&plain.frames) {
        let ratio = &c.values["governance.risk_ratio"];
        for (i, &j) in at.iter().enumerate() {
            // Same operations as models/conflict_displacement.toml: the plain value (times 1) times the ratio.
            for id in ["conflict.flight", "conflict.battle_deaths"] {
                assert_eq!(c.values[id][i].to_bits(), (p.values[id][j] * ratio[i]).to_bits(), "{id} {} {i}", c.year);
            }
            assert!(ratio[i] < 1.0, "{} {i}", c.year);
            assert!(c.values["conflict.displaced_abroad"][i] <= p.values["conflict.displaced_abroad"][j]);
        }
    }
}
