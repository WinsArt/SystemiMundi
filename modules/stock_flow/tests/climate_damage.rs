//! Climate damage coupled (docs/climate_damage.md): the warming of the year before lowers the GDP of the growth
//! model, which drives the CO2. The scenario is climate_economy.toml with the damage added: the same regions and
//! rests; with no damage every value equals climate_economy.toml bit for bit; the damage factor is recalculated
//! bit for bit from the warming of the year before (1 in the first year); a stronger damage gives less GDP, less
//! CO2 and less warming.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const DAMAGE: &str = include_str!("../../../scenarios/climate_damage.toml");
const ECONOMY: &str = include_str!("../../../scenarios/climate_economy.toml");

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

fn damage(coefficient: f64) -> String {
    format!("[modules.stock_flow.economy.constants.damage_coefficient]\nvalue = {coefficient:?}\n")
}

fn world(r: &Record, id: &str) -> f64 {
    sum(&r.frames.last().unwrap().values[id])
}

#[test]
fn regions_and_rests_are_those_of_climate_economy() {
    let (a, b): (toml::Table, toml::Table) = (toml::from_str(DAMAGE).unwrap(), toml::from_str(ECONOMY).unwrap());
    assert_eq!(a["regions"], b["regions"]);
    assert_eq!(a["modules"]["stock_flow"]["co2"], b["modules"]["stock_flow"]["co2"]);
}

#[test]
fn without_damage_everything_is_climate_economy() {
    let (mine, theirs) = (run(DAMAGE, &damage(0.0)), run(ECONOMY, ""));
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert_eq!(a.year, b.year);
        for (id, values) in &b.values {
            let other = &a.values[id];
            for (x, y) in other.iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
        assert!(a.values["economy.damage_factor"].iter().all(|x| *x == 1.0), "{}", a.year);
    }
}

#[test]
fn the_damage_factor_follows_the_warming_of_the_year_before() {
    let r = run(DAMAGE, "");
    let (a, t0) = (0.003467f64, 1.36f64);
    for (i, f) in r.frames.iter().enumerate() {
        let warming = if i == 0 { t0 } else { r.frames[i - 1].values["co2.warming"][0] };
        let expected = (1.0 - a * warming * warming) / (1.0 - a * t0 * t0);
        for x in &f.values["economy.damage_factor"] {
            assert_eq!(x.to_bits(), expected.to_bits(), "{}", f.year);
        }
    }
    // The first year has no damage yet: GDP as without damage.
    let none = run(DAMAGE, &damage(0.0));
    for (x, y) in r.frames[0].values["economy.gdp"].iter().zip(&none.frames[0].values["economy.gdp"]) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn a_stronger_damage_lowers_gdp_co2_and_warming() {
    let (none, dice, strong) = (run(DAMAGE, &damage(0.0)), run(DAMAGE, ""), run(DAMAGE, &damage(0.007438)));
    assert!(world(&strong, "economy.gdp") < world(&dice, "economy.gdp"));
    assert!(world(&dice, "economy.gdp") < world(&none, "economy.gdp"));
    assert!(world(&strong, "co2.co2") < world(&dice, "co2.co2"));
    assert!(world(&dice, "co2.co2") < world(&none, "co2.co2"));
    let warming = |r: &Record| r.frames.last().unwrap().values["co2.warming"][0];
    assert!(warming(&strong) < warming(&dice));
    assert!(warming(&dice) < warming(&none));
    // DICE-2023: about 1 % less GDP in 2050 (0.8 % from the damage of the year, the rest from less capital).
    let loss = 1.0 - world(&dice, "economy.gdp") / world(&none, "economy.gdp");
    assert!(loss > 0.008 && loss < 0.012, "{loss}");
}
