//! Meat and feed (docs/livestock.md): the livestock model writes meat per person from the income and the
//! change of the meat eaten; the cereal balance feeds that much more or less and the rest is food. The
//! regions are the countries of the meat pack, meat per person, the feed factor, feed and food are
//! recalculated bit for bit from the packs, the harvest is that of the food balance, and a diet with less
//! meat leaves more cereals for food.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const LIVESTOCK: &str = include_str!("../../../scenarios/food_livestock.toml");
const BALANCE: &str = include_str!("../../../scenarios/food_balance.toml");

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

fn ids(file: &str) -> Vec<String> {
    file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect()
}

/// Mean of a series (optionally divided by a second one) over 2014-2023, as the engine learns it.
fn mean(catalog: &Catalog, pack: &str, series: &str, per: Option<(&str, &str)>, region: &str) -> f64 {
    let s = catalog.get(pack, Profile::Open).unwrap().series(series).unwrap();
    let ys: Vec<f64> = (2014..=2023)
        .map(|y| {
            let v = s.get(region, y).unwrap();
            match per {
                Some((p, q)) => v / catalog.get(p, Profile::Open).unwrap().series(q).unwrap().get(region, y).unwrap(),
                None => v,
            }
        })
        .collect();
    sum(&ys) / 10.0
}

#[test]
fn the_regions_are_the_meat_countries_of_the_food_balance() {
    let catalog = catalog();
    let meat = ids(catalog.get("fao_meat_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let balance = ids(catalog.get("fao_food_balances_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    assert_eq!(meat.len(), 127);
    assert!(meat.iter().all(|r| balance.contains(r)));
    let record = run(LIVESTOCK, "");
    assert_eq!(labels(&record, "livestock.feed_factor"), meat.as_slice());
}

#[test]
fn meat_feed_and_food_follow_the_income_bit_for_bit() {
    let record = run(LIVESTOCK, "");
    let catalog = catalog();
    let regions = labels(&record, "livestock.meat_per_person");
    let (slope, midpoint) = (1.1, 14676.0);
    let curve = |g: f64| 1.0 / (1.0 + libm::exp(0.0 - slope * libm::log(g / midpoint)));
    for (i, r) in regions.iter().enumerate() {
        let meat_mean = mean(&catalog, "fao_meat_2026", "meat_per_person", None, r);
        let people_mean = mean(&catalog, "un_wpp_2024_population", "population", None, r);
        let gdp_mean = mean(&catalog, "wdi_gdp_2026", "gdp", Some(("un_wpp_2024_population", "population")), r);
        let (food_mean, feed_mean, supply_mean) = (
            mean(&catalog, "fao_food_balances_2026", "food", None, r),
            mean(&catalog, "fao_food_balances_2026", "feed", None, r),
            mean(&catalog, "fao_food_balances_2026", "domestic_supply", None, r),
        );
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            // Same operations and order as models/livestock_meat.toml (diet 1: no diet change).
            let meat = meat_mean * curve(v("livestock.gdp_per_person")) / curve(gdp_mean) * 1.0;
            assert_eq!(v("livestock.meat_per_person").to_bits(), meat.to_bits(), "{r} {}", f.year);
            let factor = meat * v("population_ages.total") / (meat_mean * people_mean);
            assert_eq!(v("livestock.feed_factor").to_bits(), factor.to_bits(), "{r} {}", f.year);
            // And as scenarios/food_livestock.toml.
            let food_and_feed = v("cereals.supply") * (food_mean + feed_mean) / supply_mean;
            let feed = f64::min(food_and_feed, feed_mean * factor);
            assert_eq!(v("cereals.feed").to_bits(), feed.to_bits(), "{r} {}", f.year);
            assert_eq!(v("cereals.food").to_bits(), (food_and_feed - feed).to_bits(), "{r} {}", f.year);
        }
    }
    // Richer countries eat more meat in 2050, India and China clearly more.
    let (first, last) = (&record.frames[0], record.frames.last().unwrap());
    let of = |f: &systemimundi_core::record::Frame, id: &str| {
        f.values["livestock.meat_per_person"][regions.iter().position(|l| l == id).unwrap()]
    };
    assert!(of(last, "CHN") > 1.2 * of(first, "CHN") && of(last, "IND") > 1.2 * of(first, "IND"));
}

#[test]
fn the_harvest_is_that_of_the_food_balance_and_less_meat_leaves_more_food() {
    let (balance, livestock) = (run(BALANCE, ""), run(LIVESTOCK, ""));
    let less = run(LIVESTOCK, "[modules.stock_flow.livestock.constants.diet_change]\nvalue = -0.02\n");
    let all = labels(&balance, "cereals.production");
    let regions = labels(&livestock, "cereals.production");
    for (a, b) in balance.frames.iter().zip(&livestock.frames) {
        for (i, r) in regions.iter().enumerate() {
            let j = all.iter().position(|x| x == r).unwrap();
            let (x, y) = (a.values["cereals.production"][j], b.values["cereals.production"][i]);
            assert_eq!(x.to_bits(), y.to_bits(), "{r} {}", a.year);
        }
    }
    let (base, diet) = (livestock.frames.last().unwrap(), less.frames.last().unwrap());
    for i in 0..regions.len() {
        assert!(diet.values["cereals.feed"][i] <= base.values["cereals.feed"][i], "{}", regions[i]);
        assert!(diet.values["cereals.food"][i] >= base.values["cereals.food"][i], "{}", regions[i]);
    }
    let (a, b) = (sum(&diet.values["cereals.food"]), sum(&base.values["cereals.food"]));
    assert!(a > 1.1 * b, "{a} {b}");
}
