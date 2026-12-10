//! Climate in the world market (docs/food_climate_market.md): the cereal yield of every country falls with the
//! warming on a straight path to the warming of 2050, and the world market with a world price shares out the loss.
//! Without heat losses, or without warming beyond 2024, every value is that of food_prices, bit for bit; with the
//! warming the harvest falls, maize countries lose more than rice countries, and a bad year costs more.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const CLIMATE: &str = include_str!("../../../scenarios/food_climate_market.toml");
const PRICES: &str = include_str!("../../../scenarios/food_prices.toml");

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

fn set(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.cereals.constants.{name}]\nvalue = {value:?}\n")
}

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

fn world(record: &Record, year: i32, variable: &str) -> f64 {
    sum(&record.frames.iter().find(|f| f.year == year).unwrap().values[variable])
}

#[test]
fn without_heat_losses_or_warming_it_is_the_market_with_prices() {
    let prices = run(PRICES, "");
    same(&run(CLIMATE, &set("heat_scale", 0.0)), &prices);
    same(&run(CLIMATE, &set("warming_2050", 1.36)), &prices);
}

#[test]
fn the_warming_follows_its_path_and_lowers_the_harvest() {
    let (climate, prices) = (run(CLIMATE, ""), run(PRICES, ""));
    let warming = |year: i32| climate.frames.iter().find(|f| f.year == year).unwrap().values["cereals.warming"][0];
    assert_eq!(warming(2024), 1.36);
    assert!((warming(2050) - 2.033).abs() < 1e-12);
    // About 3 to 5 % less cereals in 2050 than on the trends.
    let loss = 1.0 - world(&climate, 2050, "cereals.production") / world(&prices, 2050, "cereals.production");
    assert!(loss > 0.03 && loss < 0.05, "{loss}");
    // Maize loses more per degree than rice: the USA (mostly maize) more than Bangladesh (mostly rice).
    let last = climate.frames.last().unwrap();
    let labels = &climate.variables.iter().find(|v| v.id == "cereals.heat_factor").unwrap().labels;
    let of = |c: &str| last.values["cereals.heat_factor"][labels.iter().position(|l| l == c).unwrap()];
    assert!(of("USA") < of("BGD") && of("BGD") < 1.0, "{} {}", of("USA"), of("BGD"));
}

#[test]
fn with_the_warming_a_bad_year_costs_more() {
    let bad = format!("{}{}", set("shock_factor", 0.8), set("shock_after", 21.0));
    let (climate, prices) = (run(CLIMATE, &bad), run(PRICES, &bad));
    let price = |r: &Record| r.frames.iter().find(|f| f.year == 2045).unwrap().values["cereals.world_price"][0];
    assert!(price(&prices) > 1.0);
    assert!(price(&climate) > price(&prices), "{} {}", price(&climate), price(&prices));
}
