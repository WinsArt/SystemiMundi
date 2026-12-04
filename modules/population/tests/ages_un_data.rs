//! The age-group model with the shipped UN data (pack `un_wpp_2024_ages`): exact replay of every
//! group, agreement with the total series, and the echo of fewer births (docs/verification.md).

use std::path::Path;

use systemimundi_core::{Catalog, Engine, ModuleRegistry, Profile, Scenario};
use systemimundi_population::ages;

const SCENARIO: &str = include_str!("../../../scenarios/population_ages.toml");

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(ages::MODULE_ID, ages::factory);
    r
}

fn shipped() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn run(text: &str, catalog: &Catalog) -> Engine {
    let mut engine = Scenario::from_toml(text).unwrap().build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine
}

#[test]
fn factors_one_reproduce_every_un_group_exactly() {
    let catalog = shipped();
    let engine = run(SCENARIO, &catalog);
    let pack = catalog.get("un_wpp_2024_ages", Profile::Commercial).unwrap();
    let regions = &engine.record().variables[0].labels;
    assert_eq!(regions.len(), 237);
    for group in ages::GROUPS {
        let un = pack.series(&format!("population_{group}")).unwrap();
        for frame in &engine.record().frames {
            let values = &frame.values[&ages::group_var(group)];
            for (i, r) in regions.iter().enumerate() {
                // Bit for bit: no tolerance.
                assert_eq!(values[i], un.get(r, frame.year).unwrap(), "{r} {} {group}", frame.year);
            }
        }
    }
    let s = &engine.summaries()["population_ages"];
    assert_eq!(s["world_end"], s["world_end_un"]);
    assert_eq!(s["clamped_group_region_years"], 0);
}

#[test]
fn groups_add_up_to_the_total_series_exactly() {
    let catalog = shipped();
    let engine = run(SCENARIO, &catalog);
    let total = catalog.get("un_wpp_2024_population", Profile::Commercial).unwrap().series("population").unwrap();
    let regions = &engine.record().variables[0].labels;
    let mut largest = 0.0_f64;
    for frame in &engine.record().frames {
        let sums = &frame.values[ages::TOTAL];
        for (i, r) in regions.iter().enumerate() {
            let un = total.get(r, frame.year).unwrap();
            largest = largest.max((sums[i] - un).abs());
        }
    }
    // The UN totals are the sums of the single ages, so the groups add up exactly (measured with the
    // files of 2026-12-05). If a new UN release breaks this, say so in the docs; no silent tolerance.
    assert_eq!(largest, 0.0, "groups differ from the total series by up to {largest} people");
}

#[test]
fn fewer_births_echo_into_the_next_generation() {
    let catalog = shipped();
    let text = SCENARIO
        .replace("start_year = 1950", "start_year = 2024")
        .replace("years = 151", "years = 77")
        .replace("birth_rate_factor = 1.0", "birth_rate_factor = 0.8");
    let engine = run(&text, &catalog);
    let base =
        run(&SCENARIO.replace("start_year = 1950", "start_year = 2024").replace("years = 151", "years = 77"), &catalog);
    let world = |e: &Engine, year: i32, id: &str| -> f64 {
        let frame = e.record().frames.iter().find(|f| f.year == year).unwrap();
        frame.values[id].iter().sum()
    };
    // The first year: births exactly 80 % of the UN births (the group 15-49 is still as in the data).
    let first = world(&engine, 2024, ages::BIRTHS) / world(&base, 2024, ages::BIRTHS);
    assert!((first - 0.8).abs() < 1e-9, "{first}");
    // Later the group 15-49 is smaller, so births fall below 80 % of the UN births: the echo.
    let later = world(&engine, 2080, ages::BIRTHS) / world(&base, 2080, ages::BIRTHS);
    assert!(later < 0.79, "births in 2080 are {later} of the UN births");
    // The oldest group is hardly affected for decades. Not exactly 0: in coarse groups a smaller
    // younger group passes fewer people on at once (limit in docs/formulas/population_ages.md).
    let old = world(&engine, 2030, &ages::group_var("65_plus")) / world(&base, 2030, &ages::group_var("65_plus"));
    assert!((old - 1.0).abs() < 1e-3, "65+ in 2030: {old} of the UN value");
}
