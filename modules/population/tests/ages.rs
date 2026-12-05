//! Verification of the age-group model with a small invented pack: exact replay, a hand calculation,
//! ageing, limits and errors (docs/verification.md). The test with the shipped UN data is in
//! `ages_un_data.rs`.

use std::collections::BTreeMap;

use systemimundi_core::{Catalog, DataPack, Engine, ModuleRegistry, Scenario};
use systemimundi_population::ages;

/// Tolerance for hand calculations with divisions (results are not exact binary fractions).
const EPS: f64 = 1e-9;

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(ages::MODULE_ID, ages::factory);
    r
}

fn run(text: &str, catalog: &Catalog) -> Engine {
    let scenario = Scenario::from_toml(text).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine
}

fn value(engine: &Engine, frame: usize, id: &str) -> f64 {
    engine.record().frames[frame].values[id][0]
}

fn group(engine: &Engine, frame: usize, g: usize) -> f64 {
    value(engine, frame, &ages::group_var(ages::GROUPS[g]))
}

const META: &str = "id = '{id}'\ntitle = 't'\nsource = 'invented'\nretrieved = '2026-12-05'\nlicense = 'CC-BY-4.0'\n\
                    commercial = true\nshare_alike = false\nattribution = 't'\n";

/// One invented region AAA. UN numbers (groups 0–14, 15–49, 50–64, 65+):
///
/// ```text
/// end of 2000: 300 400 200 100
/// 2001: births 30, deaths 3 2 4 10, ageing 20 (to 15–49), 8 (to 50–64), 5 (to 65+)
///       net migration (implied) 1 2 0 -50
/// end of 2001: 308 412 199 45
/// 2002: births 31, deaths and ageing as in 2001, net migration 0
/// end of 2002: 316 422 198 40
/// ```
fn tiny() -> Catalog {
    tiny_until(2002)
}

/// The tiny pack without the rows of the years after `last`.
fn tiny_until(last: i32) -> Catalog {
    let keep = |rows: &str| -> String {
        rows.lines()
            .filter(|l| l.split(',').nth(1).and_then(|y| y.parse::<i32>().ok()).is_none_or(|y| y <= last))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    let mut series = String::new();
    for g in ages::GROUPS {
        series += &format!("[population_{g}]\nfile='a.csv'\ncolumn='p{g}'\nunit='people'\ndescription='x'\n");
        series += &format!("[deaths_{g}]\nfile='a.csv'\ncolumn='d{g}'\nunit='people/year'\ndescription='x'\n");
    }
    for a in ages::BORDERS {
        series += &format!("[ageing_{a}]\nfile='a.csv'\ncolumn='a{a}'\nunit='people/year'\ndescription='x'\n");
    }
    let header = "region,year,p0_14,p15_49,p50_64,p65_plus,d0_14,d15_49,d50_64,d65_plus,a15,a50,a65\n";
    let rows = "AAA,2000,300,400,200,100,0,0,0,0,0,0,0\n\
                AAA,2001,308,412,199,45,3,2,4,10,20,8,5\n\
                AAA,2002,316,422,198,40,3,2,4,10,20,8,5\n";
    let ages_files = BTreeMap::from([
        ("LICENSE".to_string(), "x".to_string()),
        ("series.toml".to_string(), series),
        ("a.csv".to_string(), keep(&format!("{header}{rows}"))),
    ]);
    let births_files = BTreeMap::from([
        ("LICENSE".to_string(), "x".to_string()),
        ("series.toml".to_string(), "[births]\nfile='b.csv'\nunit='people/year'\ndescription='x'\n".to_string()),
        ("b.csv".to_string(), keep("region,year,value\nAAA,2001,30\nAAA,2002,31\n")),
    ]);
    let mut catalog = Catalog::new();
    catalog.add(DataPack::from_texts(&META.replace("{id}", "tiny_ages"), ages_files).unwrap()).unwrap();
    catalog.add(DataPack::from_texts(&META.replace("{id}", "tiny_births"), births_files).unwrap()).unwrap();
    catalog
}

fn scenario(factors: &str) -> String {
    format!(
        "format_version = 1\nname = 'tiny'\nseed = 1\nyears = 2\nstart_year = 2001\n[regions]\nids = ['AAA']\n\
         [modules.population_ages]\nage_pack = 'tiny_ages'\npack = 'tiny_births'\n{factors}\n"
    )
}

#[test]
fn factors_one_reproduce_the_un_groups_exactly() {
    let engine = run(&scenario(""), &tiny());
    let un = [[308.0, 412.0, 199.0, 45.0], [316.0, 422.0, 198.0, 40.0]];
    for (k, expected) in un.iter().enumerate() {
        for (g, v) in expected.iter().enumerate() {
            assert_eq!(group(&engine, k, g), *v, "year {} group {g}", 2001 + k);
        }
        assert_eq!(value(&engine, k, ages::TOTAL), expected.iter().sum::<f64>());
    }
    // Totals of the flows in 2001: deaths 3+2+4+10, migration 1+2+0-50.
    assert_eq!(value(&engine, 0, ages::DEATHS), 19.0);
    assert_eq!(value(&engine, 0, ages::NET_MIGRATION), -47.0);
    let s = &engine.summaries()["population_ages"];
    assert_eq!(s["world_end"], s["world_end_un"]);
}

#[test]
fn hand_calculation_half_the_births() {
    let engine = run(&scenario("birth_rate_factor = 0.5"), &tiny());
    // 2001: all scales 1. Births 0.5*30 = 15; 0–14: 300 + 15 - 3 - 20 + 1 = 293. Other groups as UN.
    assert_eq!(value(&engine, 0, ages::BIRTHS), 15.0);
    assert_eq!(group(&engine, 0, 0), 293.0);
    assert_eq!(group(&engine, 0, 1), 412.0);
    // 2002: scale 0–14 = 293/308, scale 15–49 = 1. Births 0.5*31 = 15.5.
    // 0–14:  293 + 15.5 - 3*293/308 - 20*293/308 + 0
    // 15–49: 412 + 20*293/308 - 2 - 8 + 0  (fewer children turn 15)
    let s0 = 293.0 / 308.0;
    assert_eq!(value(&engine, 1, ages::BIRTHS), 15.5);
    assert!((group(&engine, 1, 0) - (293.0 + 15.5 - 3.0 * s0 - 20.0 * s0)).abs() < EPS);
    assert!((group(&engine, 1, 1) - (412.0 + 20.0 * s0 - 2.0 - 8.0)).abs() < EPS);
    assert_eq!(group(&engine, 1, 3), 40.0); // 65+ unchanged
}

#[test]
fn no_deaths_make_the_oldest_group_grow() {
    let engine = run(&scenario("death_rate_factor = 0.0"), &tiny());
    // 65+ in 2001: 100 + 5 - 0 - 50 = 55 instead of 45.
    assert_eq!(group(&engine, 0, 3), 55.0);
    assert_eq!(value(&engine, 0, ages::DEATHS), 0.0);
}

#[test]
fn groups_never_become_negative() {
    // Three times the emigration of 65+: 100 + 5 - 10 - 150 < 0 -> 0.
    let engine = run(&scenario("migration_factor = 3.0"), &tiny());
    assert_eq!(group(&engine, 0, 3), 0.0);
    assert!(engine.summaries()["population_ages"]["clamped_group_region_years"].as_u64().unwrap() >= 1);
}

#[test]
fn errors() {
    let catalog = tiny();
    let build =
        |text: String| Scenario::from_toml(&text).unwrap().build_engine_with_data(&registry(), &catalog).map(|_| ());
    assert!(build(scenario("")).is_ok());
    assert!(build(scenario("").replace("start_year = 2001", "start_year = 2000")).is_err()); // no 1999
    assert!(build(scenario("").replace("years = 2", "years = 3")).is_err()); // no 2003
    assert!(build(scenario("death_rate_factor = 4.0")).is_err());
    assert!(build(scenario("typo = 1")).is_err());
    assert!(build(scenario("").replace("age_pack = 'tiny_ages'", "age_pack = 'tiny_births'")).is_err()); // no age series
    assert!(build(scenario("").replace("pack = 'tiny_births'", "pack = 'tiny_ages'")).is_err()); // no births
}

#[test]
fn rates_of_the_year_per_1000_of_the_mean_population() {
    let engine = run(&scenario(""), &tiny());
    // 2001: population 1000 at the start, 964 at the end, mean 982; group 15–49: 400 and 412, mean 406.
    // Same order of operations as the module, so the results are equal bit for bit.
    let mean = (1000.0 + 964.0) / 2.0;
    assert_eq!(value(&engine, 0, ages::BIRTH_RATE), 1000.0 * 30.0 / mean);
    assert_eq!(value(&engine, 0, ages::DEATH_RATE), 1000.0 * 19.0 / mean);
    assert_eq!(value(&engine, 0, ages::MIGRATION_RATE), 1000.0 * -47.0 / mean);
    assert_eq!(value(&engine, 0, ages::BIRTHS_PER_15_49), 1000.0 * 30.0 / ((400.0 + 412.0) / 2.0));
    // About 30.5 births and 19.3 deaths per 1000 people.
    assert!((value(&engine, 0, ages::BIRTH_RATE) - 30.55).abs() < 0.01);
}

#[test]
fn rates_stay_finite_at_the_limits() {
    // No births, three times the migration (65+ is emptied): every rate is still a number.
    // A region without people gets the rate 0 instead of a division by zero (`per_thousand`).
    let engine = run(&scenario("birth_rate_factor = 0.0\nmigration_factor = 3.0"), &tiny());
    assert_eq!(value(&engine, 0, ages::BIRTH_RATE), 0.0);
    for k in 0..engine.record().frames.len() {
        for id in [ages::BIRTH_RATE, ages::DEATH_RATE, ages::MIGRATION_RATE, ages::BIRTHS_PER_15_49] {
            assert!(value(&engine, k, id).is_finite(), "{id} in frame {k}");
        }
    }
}

/// Backtest scenario on the tiny pack: rates learned from 2001 only, simulated 2002-2004.
fn calibrated(extra: &str) -> String {
    scenario(&format!("calibration_years = 1\n{extra}"))
        .replace("start_year = 2001", "start_year = 2002")
        .replace("years = 2", "years = 3")
}

#[test]
fn calibrated_rates_hand_calculation() {
    let engine = run(&calibrated(""), &tiny());
    // Rates from 2001 (stocks at the end of 2000: 300 400 200 100):
    // births 30/400, deaths 3/300 2/400 4/200 10/100, ageing 20/300 8/400 5/200, migration 1/300 2/400 0/200 -50/100.
    // 2002 starts from the UN groups at the end of 2001: 308 412 199 45. Same order of operations as the module.
    let births = 1.0 * (30.0 / 400.0) * 412.0;
    let young = 308.0 + births - 1.0 * (3.0 / 300.0) * 308.0 - (20.0 / 300.0) * 308.0 + 1.0 * (1.0 / 300.0) * 308.0;
    let old = 45.0 + (5.0 / 200.0) * 199.0 - 1.0 * (10.0 / 100.0) * 45.0 - 0.0 * 45.0 + 1.0 * (-50.0 / 100.0) * 45.0;
    assert_eq!(value(&engine, 0, ages::BIRTHS), births);
    assert_eq!(group(&engine, 0, 0), young);
    assert_eq!(group(&engine, 0, 3), old);
    // The summary does not know the UN value of the last year.
    assert!(engine.summaries()["population_ages"]["world_end_un"].is_null());
}

#[test]
fn calibrated_rates_read_no_data_after_the_start() {
    // The tiny pack ends in 2002, yet a backtest from 2002 to 2004 runs: it reads nothing of 2002-2004.
    // The same run with the 2002 row removed from both packs gives the same numbers, bit for bit.
    let full = run(&calibrated(""), &tiny());
    let without = run(&calibrated(""), &tiny_until(2001));
    assert_eq!(full.record().frames.len(), 3);
    for (a, b) in full.record().frames.iter().zip(&without.record().frames) {
        assert_eq!(a.values, b.values, "year {}", a.year);
    }
}

#[test]
fn calibration_errors() {
    let catalog = tiny();
    let build =
        |text: String| Scenario::from_toml(&text).unwrap().build_engine_with_data(&registry(), &catalog).map(|_| ());
    assert!(build(calibrated("")).is_ok());
    assert!(build(scenario("calibration_years = 0")).is_err());
    assert!(build(scenario("calibration_years = 51")).is_err());
    // Two calibration years before 2002 need the end of 1999: not in the pack.
    assert!(build(calibrated("").replace("calibration_years = 1", "calibration_years = 2")).is_err());
}

#[test]
fn migration_in_people_per_year_hand_calculation() {
    let engine = run(&calibrated("migration = \"people\""), &tiny());
    // Migration of 2001 (the one calibration year) in people: 1 2 0 -50, the same every year.
    // 65+ in 2002: 45 + 5/200 × 199 − 10/100 × 45 − 0 + (−50).
    let old = 45.0 + (5.0 / 200.0) * 199.0 - 1.0 * (10.0 / 100.0) * 45.0 - 0.0 * 45.0 + 1.0 * -50.0;
    assert_eq!(group(&engine, 0, 3), js_max0(old));
    assert_eq!(value(&engine, 0, ages::NET_MIGRATION), 1.0 + 2.0 + 0.0 - 50.0);
}

/// The model sets a group below 0 to 0.
fn js_max0(x: f64) -> f64 {
    if x > 0.0 { x } else { 0.0 }
}

#[test]
fn trend_options_need_a_backtest_and_known_values() {
    let catalog = tiny();
    let build =
        |text: String| Scenario::from_toml(&text).unwrap().build_engine_with_data(&registry(), &catalog).map(|_| ());
    for option in ["mortality = \"trend\"", "migration = \"people\"", "fertility = \"transition\""] {
        assert!(build(scenario(option)).is_err(), "{option} without calibration_years");
    }
    assert!(build(calibrated("mortality = \"trend\"")).is_ok());
    // The transition curves learn from every year since 1950; the tiny pack starts in 2000.
    // (With the UN data: backtest_un_data.rs.)
    assert!(build(calibrated("mortality = \"transition\"")).is_err());
    assert!(build(calibrated("mortality = \"sometimes\"")).is_err());
    assert!(build(calibrated("migration = \"birds\"")).is_err());
    assert!(build(calibrated("fertility = \"magic\"")).is_err());
    // The tiny births pack has no series `fertility`.
    assert!(build(calibrated("fertility = \"transition\"")).is_err());
}
