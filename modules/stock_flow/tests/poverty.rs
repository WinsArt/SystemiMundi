//! Poverty (docs/poverty.md): incomes of every country follow a log-normal distribution that moves with the
//! income of the growth model. The regions are those of the PIP pack; mean and median income, the shares
//! below the poverty line and the food line and the Gini index are recalculated bit for bit; a smaller
//! spread, dearer food and faster growth move the shares the expected way.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const POVERTY: &str = include_str!("../../../scenarios/poverty_economy.toml");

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
    let mut engine = load(POVERTY, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn value(catalog: &Catalog, pack: &str, series: &str, region: &str, year: i32) -> f64 {
    catalog.get(pack, Profile::Open).unwrap().series(series).unwrap().get(region, year).unwrap()
}

/// The `normal(x)` of the formulas: share of a standard normal distribution below `x`.
fn normal(x: f64) -> f64 {
    0.5 * libm::erfc(-x * std::f64::consts::FRAC_1_SQRT_2)
}

#[test]
fn the_regions_are_the_countries_of_the_pip_pack() {
    let catalog = catalog();
    let file = catalog.get("wb_pip_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 122);
    let record = run("");
    assert_eq!(labels(&record, "poverty.poverty_share"), ids.as_slice());
    assert_eq!(labels(&record, "economy.gdp"), ids.as_slice());
}

#[test]
fn incomes_poverty_and_food_follow_the_log_normal_distribution_bit_for_bit() {
    let record = run("");
    let catalog = catalog();
    let regions = labels(&record, "poverty.poverty_share");
    let (pass_consumption, pass_income, root_two) = (0.7, 1.0, std::f64::consts::SQRT_2);
    for (i, r) in regions.iter().enumerate() {
        let pip = |series: &str| value(&catalog, "wb_pip_2026", series, r, 2023);
        let (mean0, spread, consumption) = (pip("mean_income"), pip("income_spread"), pip("consumption"));
        let (poverty_line, food_line) = (pip("poverty_line_fit"), pip("food_line"));
        let g0 = value(&catalog, "wdi_gdp_2026", "gdp", r, 2023)
            / value(&catalog, "un_wpp_2024_population", "population", r, 2023);
        // Same operations and order as models/poverty_income.toml.
        let pass_through = consumption * pass_consumption + (1.0 - consumption) * pass_income;
        let spread = spread * 1.0;
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let income_change = libm::log(v("economy.gdp_per_person") / g0);
            let mean = mean0 * libm::exp(pass_through * income_change);
            let median = mean * libm::exp(-(spread * spread) / (1.0 + 1.0));
            let poor = normal(libm::log(poverty_line / median) / spread);
            let diet = normal(libm::log(food_line * 1.0 / median) / spread);
            let gini = normal(spread / root_two) * (1.0 + 1.0) - 1.0;
            let people = v("population_ages.total");
            let check = |id: &str, expected: f64| {
                assert_eq!(v(id).to_bits(), expected.to_bits(), "{id} {r} {}", f.year);
            };
            check("poverty.mean_income", mean);
            check("poverty.median_income", median);
            check("poverty.poverty_share", poor);
            check("poverty.poor_people", poor * people);
            check("poverty.diet_unaffordable_share", diet);
            check("poverty.diet_unaffordable_people", diet * people);
            check("poverty.gini", gini);
        }
    }
}

#[test]
fn equal_incomes_dear_food_and_growth_move_the_shares() {
    let base = run("");
    let equal = run("[modules.stock_flow.poverty.constants.spread_factor]\nvalue = 0.9\n");
    let dear = run("[modules.stock_flow.poverty.constants.food_price_factor]\nvalue = 1.3\n");
    let growth = run("[modules.stock_flow.economy.constants.tfp_extra]\nvalue = 0.005\n");
    let (b, e, d, g) = (
        base.frames.last().unwrap(),
        equal.frames.last().unwrap(),
        dear.frames.last().unwrap(),
        growth.frames.last().unwrap(),
    );
    let regions = labels(&base, "poverty.poverty_share");
    for i in 0..regions.len() {
        let at = |f: &systemimundi_core::record::Frame, id: &str| f.values[id][i];
        // A smaller spread keeps the mean income and lowers the Gini index.
        assert_eq!(at(e, "poverty.mean_income").to_bits(), at(b, "poverty.mean_income").to_bits(), "{}", regions[i]);
        assert!(at(e, "poverty.gini") < at(b, "poverty.gini"), "{}", regions[i]);
        // Dearer food: more people cannot afford a healthy diet; poverty is unchanged.
        let diet = "poverty.diet_unaffordable_share";
        assert!(at(d, diet) > at(b, diet), "{}", regions[i]);
        assert_eq!(at(d, "poverty.poverty_share").to_bits(), at(b, "poverty.poverty_share").to_bits());
        // Faster growth: higher incomes, fewer poor.
        assert!(at(g, "poverty.mean_income") > at(b, "poverty.mean_income"), "{}", regions[i]);
        assert!(at(g, "poverty.poverty_share") < at(b, "poverty.poverty_share"), "{}", regions[i]);
    }
    // In all 122 countries together a smaller spread means fewer poor people.
    let total = |f: &systemimundi_core::record::Frame, id: &str| sum(&f.values[id]);
    assert!(total(e, "poverty.poor_people") < total(b, "poverty.poor_people"));
}
