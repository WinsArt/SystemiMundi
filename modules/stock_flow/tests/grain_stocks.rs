//! Grain stocks as a buffer (docs/grain_stocks.md): without a bad year the stocks stay as in 2023/24 and the
//! food balance runs bit for bit as with the world market alone; in a bad year the market is the same, the
//! countries take what is missing from their stocks down to the working stocks, and afterwards fill them up.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const STOCKS: &str = include_str!("../../../scenarios/food_stocks.toml");
const MARKET: &str = include_str!("../../../scenarios/food_market.toml");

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

fn run(text: &str, overrides: &str) -> Record {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
    let mut engine = load(text, overrides).build_engine_with_data(&registry(), &catalog).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

const BAD_YEAR: &str = "[modules.stock_flow.cereals.constants.shock_factor]
value = 0.9
";

/// Every value the world market model writes.
const MARKET_IDS: [&str; 10] = [
    "cereals.import_wish",
    "cereals.surplus",
    "cereals.traded",
    "cereals.imports",
    "cereals.exports",
    "cereals.wish_met",
    "cereals.net_imports",
    "cereals.supply",
    "cereals.food",
    "cereals.kcal",
];

#[test]
fn without_a_bad_year_the_stocks_change_nothing() {
    let (stocks, market) = (run(STOCKS, ""), run(MARKET, ""));
    let start = &stocks.frames[0].values["cereals.stocks"];
    assert_eq!(start.len(), 132);
    for (s, m) in stocks.frames.iter().zip(&market.frames) {
        for id in MARKET_IDS {
            for (a, b) in s.values[id].iter().zip(&m.values[id]) {
                assert_eq!(a.to_bits(), b.to_bits(), "{id} {}", s.year);
            }
        }
        assert_eq!(&s.values["cereals.stocks"], start, "{}", s.year);
        assert!(s.values["cereals.stock_release"].iter().all(|x| *x == 0.0));
        assert!(s.values["cereals.refill_wish"].iter().all(|x| *x == 0.0));
    }
    // The world: 763 Mt of the 796 Mt that USDA lists for 2023/24 are in the 132 countries.
    let world: f64 = start.iter().sum();
    assert!((7.6e8..7.7e8).contains(&world), "{world}");
}

#[test]
fn in_a_bad_year_stocks_fill_the_gap_and_are_filled_up_again() {
    let (stocks, market) = (run(STOCKS, BAD_YEAR), run(MARKET, BAD_YEAR));
    let start = stocks.frames[0].values["cereals.stocks"].clone();
    for (k, (s, m)) in stocks.frames.iter().zip(&market.frames).enumerate() {
        let v = |id: &str| &s.values[id];
        let n = start.len();
        // Up to the bad year (2026) the world market is the same as without stocks.
        if s.year <= 2026 {
            for id in ["cereals.imports", "cereals.exports", "cereals.wish_met"] {
                assert_eq!(v(id), &m.values[id], "{id} {}", s.year);
            }
        }
        for i in 0..n {
            let (intake, release) = (v("cereals.stock_intake")[i], v("cereals.stock_release")[i]);
            assert!(intake == 0.0 || release == 0.0, "{} {i}", s.year);
            // Never below the working stocks: half of the stocks of 2023/24.
            assert!(v("cereals.stocks")[i] >= 0.5 * start[i] * (1.0 - 1e-12), "{} {i}", s.year);
            assert!(v("cereals.stocks")[i] <= start[i], "{} {i}", s.year);
            if k > 0 {
                // The stock moves by what goes in and out, bit for bit as in models/cereal_stocks.toml.
                let before = stocks.frames[k - 1].values["cereals.stocks"][i];
                assert_eq!(v("cereals.stocks")[i].to_bits(), f64::max(0.0, before + intake - release).to_bits());
            }
            if s.year == 2026 {
                // In the bad year nothing goes in and what comes out adds to the supply.
                assert_eq!(intake, 0.0);
                assert!(v("cereals.supply")[i] >= m.values["cereals.supply"][i], "{i}");
            }
        }
        let release: f64 = v("cereals.stock_release").iter().sum();
        match s.year {
            2026 => assert!(release > 5.0e7, "{release}"),
            _ => assert_eq!(release, 0.0, "{}", s.year),
        }
        if s.year > 2026 {
            let (now, before): (f64, f64) =
                (v("cereals.stocks").iter().sum(), stocks.frames[k - 1].values["cereals.stocks"].iter().sum());
            assert!(now >= before, "{}", s.year);
        }
    }
}

#[test]
fn stocks_keep_more_people_above_the_need_in_the_bad_year() {
    let (stocks, market) = (run(STOCKS, BAD_YEAR), run(MARKET, BAD_YEAR));
    let under = |r: &Record| {
        let f = r.frames.iter().find(|f| f.year == 2026).unwrap();
        f.values["cereals.kcal"].iter().filter(|k| **k < 2100.0).count()
    };
    assert_eq!((under(&market), under(&stocks)), (16, 11));
}
