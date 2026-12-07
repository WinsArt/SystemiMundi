//! Economy (docs/economy.md): GDP from capital, workers aged 15-64, their skills and productivity, a Solow
//! growth model in models/economy_growth.toml. The regions are the countries of the Penn World Table pack,
//! every value is recalculated bit for bit from the packs and the population model, more investment or
//! faster productivity give more GDP, and the backtest (learns 2004-2013, simulates 2014-2023) reads no
//! economic data after 2013 and is closer to the World Bank's GDP than the naive forecast.

use std::collections::BTreeMap;
use std::path::Path;

use systemimundi_core::data::read_dir_texts;
use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const GROWTH: &str = include_str!("../../../scenarios/economy_growth.toml");
const BACKTEST: &str = include_str!("../../../scenarios/economy_backtest.toml");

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

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn catalog() -> Catalog {
    Catalog::load_dir(&data_dir()).unwrap()
}

fn run_with(text: &str, overrides: &str, catalog: &Catalog) -> Record {
    let mut engine = load(text, overrides).build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn run(text: &str, overrides: &str) -> Record {
    run_with(text, overrides, &catalog())
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

/// One value of a pack series.
fn value(catalog: &Catalog, pack: &str, series: &str, region: &str, year: i32) -> f64 {
    catalog.get(pack, Profile::Open).unwrap().series(series).unwrap().get(region, year).unwrap()
}

/// Mean of a series over 2014-2023, as the engine learns it.
fn mean(catalog: &Catalog, series: &str, region: &str) -> f64 {
    let ys: Vec<f64> = (2014..=2023).map(|y| value(catalog, "pwt_11_0", series, region, y)).collect();
    sum(&ys) / 10.0
}

#[test]
fn the_regions_are_the_countries_of_the_penn_world_table_pack() {
    let catalog = catalog();
    let file = catalog.get("pwt_11_0", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 140);
    let record = run(GROWTH, "");
    assert_eq!(labels(&record, "economy.gdp"), ids.as_slice());
    assert_eq!((record.frames[0].year, record.frames.last().unwrap().year), (2024, 2050));
}

#[test]
fn gdp_follows_capital_workers_skills_and_productivity_bit_for_bit() {
    let record = run(GROWTH, "");
    let catalog = catalog();
    let regions = labels(&record, "economy.gdp");
    let (tfp_low, tfp_high) = (-0.0195, 0.0127);
    for (i, r) in regions.iter().enumerate() {
        let a = mean(&catalog, "capital_share", r);
        let depreciation = mean(&catalog, "depreciation", r);
        let investment = mean(&catalog, "investment_rate", r);
        let skill_growth = mean(&catalog, "human_capital_growth", r);
        let tfp_growth = f64::max(tfp_low, f64::min(tfp_high, mean(&catalog, "tfp_growth", r))) + 0.0;
        let capital_output = value(&catalog, "pwt_11_0", "capital_output", r, 2023);
        let gdp_start = value(&catalog, "wdi_gdp_2026", "gdp", r, 2023);
        let workers_start = value(&catalog, "un_wpp_2024_ages", "population_15_49", r, 2023)
            + value(&catalog, "un_wpp_2024_ages", "population_50_64", r, 2023);
        // Same operations and order as models/economy_growth.toml; every index is 1 in 2023.
        let (mut k, mut tfp_level, mut h, mut y) = (1.0, 1.0, 1.0, 1.0);
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let capital_change = 1.0 * investment * y / capital_output - depreciation * k;
            let tfp_change = tfp_growth * tfp_level;
            let skill_change = 1.0 * skill_growth * h;
            let capital = k + capital_change * 1.0;
            let tfp = tfp_level + tfp_change * 1.0;
            let skills = h + skill_change * 1.0;
            let labour = (v("population_ages.age_15_49") + v("population_ages.age_50_64")) / workers_start;
            let output = tfp * libm::exp(a * libm::log(capital)) * libm::exp((1.0 - a) * libm::log(labour * skills));
            let gdp = gdp_start * output;
            for (id, x) in [
                ("economy.capital", capital),
                ("economy.tfp", tfp),
                ("economy.skills", skills),
                ("economy.labour", labour),
                ("economy.output", output),
                ("economy.gdp_growth", output / y - 1.0),
                ("economy.gdp", gdp),
                ("economy.gdp_per_person", gdp / v("population_ages.total")),
            ] {
                assert_eq!(v(id).to_bits(), x.to_bits(), "{id} {r} {}", f.year);
            }
            let output_change = (output - y) / 1.0;
            k += capital_change * 1.0;
            tfp_level += tfp_change * 1.0;
            h += skill_change * 1.0;
            y += output_change * 1.0;
        }
    }
}

#[test]
fn more_investment_and_faster_productivity_give_more_gdp() {
    let base = run(GROWTH, "");
    let invest = run(GROWTH, "[modules.stock_flow.economy.constants.investment_factor]\nvalue = 1.2\n");
    let tfp = run(GROWTH, "[modules.stock_flow.economy.constants.tfp_extra]\nvalue = 0.005\n");
    let still = run(GROWTH, "[modules.stock_flow.economy.constants.skill_factor]\nvalue = 0\n");
    let world = |r: &Record| sum(&r.frames.last().unwrap().values["economy.gdp"]);
    let (b, i, t, s) = (world(&base), world(&invest), world(&tfp), world(&still));
    assert!(i > b && t > b && s < b, "{b} {i} {t} {s}");
    // Half a percent more productivity growth a year for 27 years: more than 10 % more GDP.
    assert!(t > 1.1 * b, "{t} {b}");
    // The world economy grows between 1 and 3 % a year to 2050.
    let first = sum(&base.frames[0].values["economy.gdp"]);
    let growth = libm::pow(b / first, 1.0 / 26.0) - 1.0;
    assert!(growth > 0.01 && growth < 0.03, "{growth}");
}

/// The shipped packs with every row of the economic packs after `last` removed.
fn packs_until(last: i32) -> Catalog {
    let mut folders: BTreeMap<String, BTreeMap<String, String>> = read_dir_texts(&data_dir()).unwrap();
    for (pack, file) in [("pwt_11_0", "pwt.csv"), ("wdi_gdp_2026", "gdp.csv")] {
        let text = folders.get_mut(pack).unwrap().get_mut(file).unwrap();
        let kept: String = text
            .lines()
            .filter(|l| l.split(',').nth(1).and_then(|y| y.parse::<i32>().ok()).is_none_or(|y| y <= last))
            .map(|l| format!("{l}\n"))
            .collect();
        assert!(kept.len() < text.len());
        *text = kept;
    }
    Catalog::from_texts(folders).unwrap()
}

#[test]
fn the_backtest_reads_no_economic_data_after_2013() {
    let (a, b) = (run(BACKTEST, ""), run_with(BACKTEST, "", &packs_until(2013)));
    assert_eq!((a.frames[0].year, a.frames.len()), (2014, 10));
    for (fa, fb) in a.frames.iter().zip(&b.frames) {
        for (id, va) in &fa.values {
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
            assert_eq!(bits(va), bits(&fb.values[id]), "{id} in {}", fa.year);
        }
    }
}

#[test]
fn the_backtest_is_closer_than_the_naive_forecast_and_the_straight_line() {
    let report = load(BACKTEST, "").backtest_report(&registry(), &catalog()).unwrap();
    let b = &report["backtest"];
    assert_eq!(b["regions_compared"], 140);
    let (model, naive) =
        (b["median_abs_error_percent"].as_f64().unwrap(), b["naive_median_abs_error_percent"].as_f64().unwrap());
    assert!(model < naive, "{model} vs naive {naive}");
    let last = b["total"].as_array().unwrap().last().unwrap();
    let error = last["error_percent"].as_f64().unwrap();
    assert!(error.abs() < 3.0, "world 2023: {error} %");
    // The straight line of GDP per person (as co2_kaya) times the people misses the world GDP of 2023 by more.
    let record = run(BACKTEST, "");
    let catalog = catalog();
    let regions = labels(&record, "economy.gdp");
    let f = record.frames.last().unwrap();
    let line: Vec<f64> = (0..regions.len())
        .map(|i| f.values["economy.trend_gdp_per_person"][i] * f.values["population_ages.total"][i])
        .collect();
    let observed: Vec<f64> = regions.iter().map(|r| value(&catalog, "wdi_gdp_2026", "gdp", r, 2023)).collect();
    let line_error = 100.0 * (sum(&line) - sum(&observed)) / sum(&observed);
    assert!(error.abs() < line_error.abs(), "model {error} %, straight line {line_error} %");
}
