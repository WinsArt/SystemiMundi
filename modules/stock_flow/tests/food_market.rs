//! Food balance with a world market (docs/food_market.md): the harvest is that of the fixed-trade
//! balance, the market never trades more than is offered or asked, every importer gets the same
//! share of its wish, and with enough on offer every wish is met.

use std::path::Path;

use systemimundi_core::record::Frame;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const MARKET: &str = include_str!("../../../scenarios/food_market.toml");
const BALANCE: &str = include_str!("../../../scenarios/food_balance.toml");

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

fn with_harvest(factor: &str) -> String {
    // The factor is in the model file models/cereal_world_market.toml; the scenario changes it.
    format!("{MARKET}\n[modules.stock_flow.cereals.constants.harvest_factor]\nvalue = {factor}\n")
}

/// Checks that hold in every year: what is traded fits what is offered and asked.
fn check_market(f: &Frame) {
    let v = |id: &str| &f.values[id];
    let n = v("cereals.imports").len();
    let traded = v("cereals.traded")[0];
    let met = v("cereals.wish_met")[0];
    assert!((0.0..=1.0).contains(&met), "share met {met} in {}", f.year);
    let imports: f64 = v("cereals.imports").iter().sum();
    let exports: f64 = v("cereals.exports").iter().sum();
    let wishes: f64 = v("cereals.import_wish").iter().sum();
    let surplus: f64 = v("cereals.surplus").iter().sum();
    // The countries import at most what is traded (the rest of the world may buy some of it).
    assert!(imports <= traded * (1.0 + 1e-12), "imports {imports} > traded {traded} in {}", f.year);
    assert!(exports <= traded * (1.0 + 1e-12), "exports {exports} > traded {traded} in {}", f.year);
    // Never more than all wishes or all surpluses together with the rest of the world.
    assert!(imports <= wishes * (1.0 + 1e-12) && exports <= surplus * (1.0 + 1e-12), "in {}", f.year);
    for i in 0..n {
        assert_eq!(v("cereals.traded")[i], traded, "traded is one number for the world");
        let (imp, exp) = (v("cereals.imports")[i], v("cereals.exports")[i]);
        let (wish, over) = (v("cereals.import_wish")[i], v("cereals.surplus")[i]);
        assert!(imp == 0.0 || exp == 0.0, "country {i} imports and exports in {}", f.year);
        assert!(imp <= wish * (1.0 + 1e-12) && exp <= over * (1.0 + 1e-12), "country {i} in {}", f.year);
        // Every importer gets the same share of its wish.
        if wish > 0.0 {
            let share = imp / wish;
            assert!((share - met).abs() <= 1e-12, "country {i}: share {share}, market {met} in {}", f.year);
        }
    }
}

#[test]
fn the_harvest_is_that_of_the_fixed_trade_balance() {
    let (market, balance) = (run(MARKET), run(BALANCE));
    assert_eq!(market.frames.len(), 27);
    for (m, b) in market.frames.iter().zip(&balance.frames) {
        for id in ["cereals.production", "cereals.per_person", "population_ages.total"] {
            let bits = |f: &Frame| f.values[id].iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(m), bits(b), "{id} in {}", m.year);
        }
    }
}

#[test]
fn with_enough_on_offer_every_wish_is_met() {
    let record = run(MARKET);
    for f in &record.frames {
        check_market(f);
        assert_eq!(f.values["cereals.wish_met"][0], 1.0, "in {}", f.year);
        // Every importer buys its whole wish, so its supply is exactly what it wants.
        let v = |id: &str| &f.values[id];
        for i in 0..v("cereals.imports").len() {
            assert_eq!(v("cereals.imports")[i], v("cereals.import_wish")[i], "country {i} in {}", f.year);
        }
    }
}

#[test]
fn a_bad_harvest_everywhere_leaves_importers_short() {
    let base = run(MARKET);
    let bad = run(&with_harvest("0.9"));
    let (b, w) = (&base.frames[0], &bad.frames[0]);
    assert_eq!(w.year, 2024);
    check_market(w);
    let met = w.values["cereals.wish_met"][0];
    assert!(met < 1.0, "share met {met}");
    for f in &bad.frames {
        check_market(f);
    }
    let labels = &bad.variables.iter().find(|v| v.id == "cereals.kcal").unwrap().labels;
    for i in 0..labels.len() {
        // Nobody has more food than with the normal harvest.
        assert!(w.values["cereals.kcal"][i] <= b.values["cereals.kcal"][i], "{}", labels[i]);
    }
    let egypt = labels.iter().position(|l| l == "EGY").unwrap();
    assert!(w.values["cereals.kcal"][egypt] < b.values["cereals.kcal"][egypt]);
}
