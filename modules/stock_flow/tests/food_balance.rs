//! Food balance (docs/food_balance.md): the cereal harvest of the population-coupled forecast, put
//! into the food balance of each country. The harvest part must stay the same model, the written
//! balance values must fit together, and without trade a net importer must have less to eat.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const BALANCE: &str = include_str!("../../../scenarios/food_balance.toml");
const COUPLED: &str = include_str!("../../../scenarios/food_population.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::Table::new(), &models)
}

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r.register(systemimundi_population::ages::MODULE_ID, systemimundi_population::ages::factory);
    r
}

fn run(text: &str) -> Record {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
    let scenario = load(text).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), &catalog).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

/// The region labels of a per-region variable.
fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

#[test]
fn the_harvest_is_that_of_the_population_coupled_forecast() {
    let (balance, coupled) = (run(BALANCE), run(COUPLED));
    let (b_labels, c_labels) = (labels(&balance, "cereals.production"), labels(&coupled, "cereals.production"));
    assert_eq!(b_labels.len(), 132);
    assert_eq!(c_labels.len(), 141);
    assert_eq!(balance.frames.len(), 27);
    // Every country of the balance is one of the forecast's; each country is calculated on its own,
    // so harvest, people and cereals per person are the same bit for bit.
    for (b, c) in balance.frames.iter().zip(&coupled.frames) {
        for (i, label) in b_labels.iter().enumerate() {
            let j = c_labels.iter().position(|l| l == label).unwrap();
            for id in ["cereals.production", "cereals.per_person", "population_ages.total"] {
                assert_eq!(b.values[id][i].to_bits(), c.values[id][j].to_bits(), "{id} of {label} in {}", b.year);
            }
        }
    }
}

#[test]
fn the_written_values_fit_together() {
    let record = run(BALANCE);
    for f in &record.frames {
        let v = |id: &str| &f.values[id];
        for i in 0..v("cereals.supply").len() {
            let (supply, food, feed) = (v("cereals.supply")[i], v("cereals.food")[i], v("cereals.feed")[i]);
            assert!(supply >= 0.0 && food >= 0.0 && feed >= 0.0, "country {i} in {}", f.year);
            assert!(
                food + feed <= supply * (1.0 + 1e-12),
                "food and feed within the supply: country {i} in {}",
                f.year
            );
            // Recalculated with the same operations as the model file.
            let per_person = food * 1000.0 / v("population_ages.total")[i];
            assert_eq!(per_person.to_bits(), v("cereals.food_per_person")[i].to_bits(), "country {i} in {}", f.year);
            let covered = v("cereals.kcal")[i] / 2100.0;
            assert_eq!(covered.to_bits(), v("cereals.need_covered")[i].to_bits(), "country {i} in {}", f.year);
        }
    }
}

#[test]
fn without_trade_importers_have_less_and_exporters_more() {
    let base = run(BALANCE);
    // The factor is in the model file models/cereal_trade_fixed.toml; the scenario changes it.
    let closed = run(&format!("{BALANCE}\n[modules.stock_flow.cereals.constants.trade_factor]\nvalue = 0.0\n"));
    let (b, c) = (base.frames.last().unwrap(), closed.frames.last().unwrap());
    assert_eq!(b.year, 2050);
    let regions = labels(&base, "cereals.kcal");
    let mut importers = 0;
    for i in 0..regions.len() {
        assert_eq!(c.values["cereals.net_imports"][i], 0.0);
        let net = b.values["cereals.net_imports"][i];
        let (with, without) = (b.values["cereals.kcal"][i], c.values["cereals.kcal"][i]);
        if net > 0.0 {
            importers += 1;
            assert!(without < with, "{} imports cereals, so it has less without trade", regions[i]);
        } else {
            assert!(without >= with, "{} exports cereals, so it keeps more without trade", regions[i]);
        }
    }
    // Most countries buy cereals abroad.
    assert!(importers > 100, "{importers} net importers");
}
