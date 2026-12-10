//! A world price of cereals (docs/food_prices.md): when the grain offered is less than the grain wanted, the
//! price rises and every country buys less by its own price elasticity, poorer countries more. With
//! `price_response = 0`, and whenever there is enough grain, every value is that of food_market, bit for bit;
//! with a tenth less harvest the price rises, the market clears and poorer countries give up a larger share.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const PRICES: &str = include_str!("../../../scenarios/food_prices.toml");
const MARKET: &str = include_str!("../../../scenarios/food_market.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Result<Scenario, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models).map_err(|e| e.to_string())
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

fn run(text: &str, overrides: &str) -> Result<Record, String> {
    let mut engine =
        load(text, overrides)?.build_engine_with_data(&registry(), &catalog()).map_err(|e| e.to_string())?;
    engine.run_to_end().map_err(|e| e.to_string())?;
    Ok(engine.record().clone())
}

const HARVEST: &str = "[modules.stock_flow.cereals.constants.harvest_factor]\nvalue = 0.9\n";
const NO_PRICE: &str = "[modules.stock_flow.cereals.constants.price_response]\nvalue = 0.0\n";

/// Every variable of `theirs` has the same bits in `mine`.
fn same(mine: &Record, theirs: &Record) {
    assert_eq!(mine.frames.len(), theirs.frames.len());
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn without_a_price_response_it_is_the_market_without_prices() {
    let prices = run(PRICES, &format!("{HARVEST}{NO_PRICE}")).unwrap();
    same(&prices, &run(MARKET, HARVEST).unwrap());
    for f in &prices.frames {
        assert_eq!(f.values["cereals.world_price"][0], 1.0, "{}", f.year);
    }
}

#[test]
fn when_there_is_enough_the_price_changes_nothing() {
    // With the trend harvest the offers exceed the wishes in every year: the price stays 1.
    let prices = run(PRICES, "").unwrap();
    same(&prices, &run(MARKET, "").unwrap());
    for f in &prices.frames {
        assert_eq!(f.values["cereals.world_price"][0], 1.0, "{}", f.year);
    }
}

#[test]
fn a_shortage_raises_the_price_and_the_poor_buy_less() {
    let prices = run(PRICES, HARVEST).unwrap();
    let market = run(MARKET, HARVEST).unwrap();
    let (p, m) = (&prices.frames[0].values, &market.frames[0].values);
    let price = p["cereals.world_price"][0];
    assert!(price > 1.2 && price < 1.5, "{price}");
    // Without a price a third of the import wishes stays open; with it the market (nearly) clears.
    assert!(m["cereals.wish_met"][0] < 0.7);
    assert!(p["cereals.wish_met"][0] > 0.99, "{}", p["cereals.wish_met"][0]);
    // Every country gives up its elasticity times the rise of the price (none gives up everything).
    let (e, cut) = (&p["cereals.elasticity"], &p["cereals.cut_share"]);
    for i in 0..e.len() {
        assert!((cut[i] - e[i] * (price - 1.0)).abs() < 1e-12, "{i}");
    }
    // Poorer countries have the larger elasticities: Yemen and Madagascar more than India, India more than Germany.
    let labels = &prices.variables.iter().find(|v| v.id == "cereals.elasticity").unwrap().labels;
    let of = |c: &str| e[labels.iter().position(|l| l == c).unwrap()];
    assert!(of("YEM") > of("IND") && of("MDG") > of("IND") && of("IND") > of("DEU") && of("DEU") > 0.0);
    // Countries without WDI income (Taiwan, Venezuela, Yemen, New Caledonia) have one from the second source.
    for c in ["TWN", "VEN", "YEM", "NCL"] {
        assert!(of(c).is_finite() && of(c) > 0.0 && of(c) <= 0.5024, "{c}");
    }
}

#[test]
fn a_missing_value_needs_a_known_fallback() {
    let wrong = |missing: &str| {
        let text = PRICES.replace(
            "[modules.stock_flow.cereals.reads]",
            &format!(
                "[modules.stock_flow.cereals.learned.income_pwt]\npack = \"pwt_11_0\"\nseries = \"gdp_national\"\n\
                 per = {{ pack = \"un_wpp_2024_population\", series = \"population\" }}\n\
                 unit = \"USD2021/people/year\"\nmethod = \"mean\"\nyears = 10\n{missing}\n\n[modules.stock_flow.cereals.reads]"
            ),
        );
        run(&text, "").err().unwrap_or_default()
    };
    let factor = |name: &str| {
        let over = format!("[modules.stock_flow.cereals.learned.income]\nmissing_factor = \"{name}\"\n");
        run(PRICES, &over).err().unwrap_or_default()
    };
    // (A scenario changes single fields of an included entry, so `missing` cannot be taken away here.)
    assert!(wrong("missing = \"nothing\"").contains("use \"median\""), "{}", wrong("missing = \"nothing\""));
    assert!(wrong("missing = \"income\"").contains("may only use \"median\""), "{}", wrong("missing = \"income\""));
    // The factor must convert the unit of the second source into that of the first.
    assert!(factor("zero_income").contains("must be in"), "{}", factor("zero_income"));
}
