//! Public debt with climate damage (docs/finance_climate.md): the GDP of the growth model with climate damage drives
//! the debt ratios. The region set is the CO2 countries of the growth model and the debt pack; the rests outside them
//! agree with the packs; in the first year the damage changes nothing; from the second year a damage raises the debt
//! ratio of every country with debt; a stronger damage gives a higher debt ratio of all countries together.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/finance_climate.toml");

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
    let mut engine = load(COUPLED, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn damage(coefficient: f64) -> String {
    format!(
        "[modules.stock_flow.economy.constants.damage_coefficient]
value = {coefficient:?}
"
    )
}

fn ids() -> Vec<String> {
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect()
}

/// Countries of the CO2 pack that are not in this scenario.
fn left_out(catalog: &Catalog) -> Vec<String> {
    let ids = ids();
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    co2.into_iter().filter(|id| !ids.contains(id)).collect()
}

/// Debt of all countries together as a share of their GDP in the last year.
fn debt(r: &Record) -> f64 {
    let f = r.frames.last().unwrap();
    let (gdp, share) = (&f.values["economy.gdp"], &f.values["finance.debt_share"]);
    sum(&gdp.iter().zip(share).map(|(g, d)| g * d).collect::<Vec<_>>()) / sum(gdp)
}

#[test]
fn the_regions_are_the_co2_countries_of_the_growth_model_with_debt_data() {
    let catalog = catalog();
    let pwt = catalog.region_set("pwt_11_0", Profile::Open).unwrap();
    let imf = catalog.region_set("imf_weo_fiscal_2026", Profile::Open).unwrap();
    let expected: Vec<String> = catalog
        .region_set("gcb_co2_2026", Profile::Open)
        .unwrap()
        .into_iter()
        .filter(|id| pwt.contains(id) && imf.contains(id))
        .collect();
    assert_eq!(expected.len(), 127);
    assert_eq!(ids(), expected);
    assert_eq!(left_out(&catalog).len(), 50);
}

#[test]
fn the_rests_hold_the_countries_left_out() {
    // The rests of the scenario are those of the model files (world minus the 177 countries of gcb_co2_2026)
    // plus the countries left out here, rounded to three digits.
    let catalog = catalog();
    let out = left_out(&catalog);
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let constants = &scenario["modules"]["stock_flow"]["co2"]["constants"];
    let value = |name: &str| constants[name]["value"].as_float().unwrap();
    let mean = |pack: &str, series: &str, years: std::ops::RangeInclusive<i32>| {
        let s = catalog.get(pack, Profile::Open).unwrap().series(series).unwrap();
        let n = years.clone().count() as f64;
        let per_country: Vec<f64> =
            out.iter().map(|r| sum(&years.clone().map(|y| s.get(r, y).unwrap()).collect::<Vec<_>>()) / n).collect();
        sum(&per_country)
    };
    let land_use = (mean("gcb_land_use_2026", "luc_blue", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_oscar", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_luce", 2020..=2024))
        / 3.0;
    let expected = [
        ("other_fossil", 1.725e9 + mean("gcb_co2_2026", "co2", 2015..=2024)),
        ("land_use_rest", 3.3e7 + land_use),
        ("ch4_rest", 7.55e6 + mean("primap_gases_2024", "ch4", 2019..=2023)),
        ("n2o_rest", 2.69e5 + mean("primap_gases_2024", "n2o", 2019..=2023)),
        ("fgases_rest", 3.26e7 + mean("primap_gases_2024", "fgases", 2019..=2023)),
        ("so2_rest", 5.55e6 + mean("ceds_so2_2025", "so2", 2023..=2023)),
    ];
    for (name, x) in expected {
        assert!((value(name) - x).abs() <= 0.005 * x, "{name}: {} against {x}", value(name));
    }
}

#[test]
fn a_damage_raises_the_debt_ratio() {
    let (none, dice, strong) = (run(&damage(0.0)), run(""), run(&damage(0.007438)));
    // First year: no damage yet, the same debt.
    for (x, y) in none.frames[0].values["finance.debt_share"].iter().zip(&dice.frames[0].values["finance.debt_share"]) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
    // Second year: less growth makes every debt above 0 grow faster (same debt and primary balance the year before).
    let (a, b) = (&none.frames[1].values["finance.debt_share"], &dice.frames[1].values["finance.debt_share"]);
    for (x, y) in a.iter().zip(b) {
        assert!(*x == 0.0 || y > x, "{x} against {y}");
    }
    assert!(debt(&none) < debt(&dice));
    assert!(debt(&dice) < debt(&strong));
}
