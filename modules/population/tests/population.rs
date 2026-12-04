//! Verification of the population model: exact replay of the UN data, balance of stock and flows,
//! a hand calculation, limits and errors (docs/verification.md).

use std::collections::BTreeMap;
use std::path::Path;

use systemimundi_core::{Catalog, DataPack, Engine, ModuleRegistry, Profile, Scenario};
use systemimundi_population as population;

const SCENARIO: &str = include_str!("../../../scenarios/population_model.toml");
/// Tolerance for hand calculations with divisions (results are not exact binary fractions).
const EPS: f64 = 1e-9;

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(population::MODULE_ID, population::factory);
    r
}

fn shipped() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn run(text: &str, catalog: &Catalog) -> Engine {
    let scenario = Scenario::from_toml(text).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine
}

fn values<'a>(engine: &'a Engine, frame: usize, id: &str) -> &'a Vec<f64> {
    &engine.record().frames[frame].values[id]
}

#[test]
fn factors_one_reproduce_the_un_population_exactly() {
    let catalog = shipped();
    let engine = run(SCENARIO, &catalog);
    let un = catalog.get("un_wpp_2024_population", Profile::Commercial).unwrap().series("population").unwrap();
    let regions = &engine.record().variables[0].labels;
    assert_eq!(regions.len(), 237);
    for (k, frame) in engine.record().frames.iter().enumerate() {
        let total = values(&engine, k, population::TOTAL);
        for (i, r) in regions.iter().enumerate() {
            // Bit for bit: no tolerance.
            assert_eq!(total[i], un.get(r, frame.year).unwrap(), "{r} {}", frame.year);
        }
    }
    let s = &engine.summaries()["population"];
    assert_eq!(s["world_end"], s["world_end_un"]);
    assert_eq!(s["clamped_region_years"], 0);
}

#[test]
fn stock_and_flows_balance_every_year() {
    let text = SCENARIO
        .replace("birth_rate_factor = 1.0", "birth_rate_factor = 0.8")
        .replace("death_rate_factor = 1.0", "death_rate_factor = 1.2")
        .replace("migration_factor = 1.0", "migration_factor = 0.5");
    let engine = run(&text, &shipped());
    let frames = &engine.record().frames;
    let mut checked = 0;
    for k in 0..frames.len() {
        let total = values(&engine, k, population::TOTAL);
        if k > 0 {
            let previous = values(&engine, k - 1, population::TOTAL);
            let (b, d, m, a) = (
                values(&engine, k, population::BIRTHS),
                values(&engine, k, population::DEATHS),
                values(&engine, k, population::NET_MIGRATION),
                values(&engine, k, population::ADJUSTMENT),
            );
            for i in 0..total.len() {
                let expected = previous[i] + b[i] - d[i] + m[i] + a[i];
                // Same operations in the same order: exactly equal, unless set to 0.
                assert!(total[i] == expected || (expected < 0.0 && total[i] == 0.0), "frame {k} region {i}");
                checked += 1;
            }
        }
        assert!(total.iter().all(|v| *v >= 0.0));
    }
    assert_eq!(checked, 149 * 237);
    // Fewer births, more deaths, half the migration: the world ends smaller than the UN projection.
    let s = &engine.summaries()["population"];
    assert!(s["world_end"].as_f64().unwrap() < s["world_end_un"].as_f64().unwrap());
}

/// A pack with one invented region, small enough to calculate by hand.
fn tiny_pack(net_migration_year_2: &str) -> Catalog {
    let meta = "id = 'tiny'\ntitle = 't'\nsource = 'invented'\nretrieved = '2026-12-04'\nlicense = 'CC-BY-4.0'\n\
                commercial = true\nshare_alike = false\nattribution = 't'\n";
    let series = "[population]\nfile='p.csv'\nunit='people'\ndescription='x'\n\
                  [births]\nfile='b.csv'\nunit='people/year'\ndescription='x'\n\
                  [deaths]\nfile='d.csv'\nunit='people/year'\ndescription='x'\n\
                  [net_migration]\nfile='m.csv'\nunit='people/year'\ndescription='x'\n\
                  [adjustment]\nfile='a.csv'\nunit='people/year'\ndescription='x'\n";
    let csv = |rows: &[(i32, &str)]| {
        let mut s = String::from("region,year,value\n");
        for (y, v) in rows {
            s += &format!("AAA,{y},{v}\n");
        }
        s
    };
    let mut files = BTreeMap::new();
    files.insert("LICENSE".to_string(), "x".to_string());
    files.insert("series.toml".to_string(), series.to_string());
    // UN: 1000 at the end of 2000; 2001: +100 -50 +10 -> 1060; 2002: +106 -53 +m -> ...
    files.insert("p.csv".to_string(), csv(&[(2000, "1000"), (2001, "1060"), (2002, "1113")]));
    files.insert("b.csv".to_string(), csv(&[(2001, "100"), (2002, "106")]));
    files.insert("d.csv".to_string(), csv(&[(2001, "50"), (2002, "53")]));
    files.insert("m.csv".to_string(), csv(&[(2001, "10"), (2002, net_migration_year_2)]));
    files.insert("a.csv".to_string(), csv(&[(2001, "0"), (2002, "0")]));
    let mut catalog = Catalog::new();
    catalog.add(DataPack::from_texts(meta, files).unwrap()).unwrap();
    catalog
}

fn tiny_scenario(factors: &str) -> String {
    format!(
        "format_version = 1\nname = 'tiny'\nseed = 1\nyears = 2\nstart_year = 2001\n[regions]\nids = ['AAA']\n\
         [modules.population]\npack = 'tiny'\n{factors}\n"
    )
}

#[test]
fn hand_calculation() {
    // Half the births per person.
    // 2001: scale 1000/1000 = 1; births 0.5*100 = 50; deaths 50; migration 10 -> 1000+50-50+10 = 1010.
    // 2002: scale 1010/1060; births 0.5*106*1010/1060 = 50.5; deaths 53*1010/1060 = 50.5; migration 0 -> 1010.
    let engine = run(&tiny_scenario("birth_rate_factor = 0.5"), &tiny_pack("0"));
    assert_eq!(values(&engine, 0, population::BIRTHS)[0], 50.0);
    assert_eq!(values(&engine, 0, population::TOTAL)[0], 1010.0);
    assert!((values(&engine, 1, population::BIRTHS)[0] - 50.5).abs() < EPS);
    assert!((values(&engine, 1, population::DEATHS)[0] - 50.5).abs() < EPS);
    assert!((values(&engine, 1, population::TOTAL)[0] - 1010.0).abs() < EPS);
}

#[test]
fn population_never_becomes_negative() {
    // 2002: 5000 people leave, more than there are.
    let engine = run(&tiny_scenario(""), &tiny_pack("-5000"));
    assert_eq!(values(&engine, 1, population::TOTAL)[0], 0.0);
    assert_eq!(engine.summaries()["population"]["clamped_region_years"], 1);
}

#[test]
fn errors() {
    let catalog = tiny_pack("0");
    let build =
        |text: String| Scenario::from_toml(&text).unwrap().build_engine_with_data(&registry(), &catalog).map(|_| ());
    assert!(build(tiny_scenario("")).is_ok());
    // The start needs the population at the end of the previous year (2000 is the first in the pack).
    assert!(build(tiny_scenario("").replace("start_year = 2001", "start_year = 2000")).is_err());
    // Years beyond the pack.
    assert!(build(tiny_scenario("").replace("years = 2", "years = 3")).is_err());
    // Factors out of range, unknown keys, unknown pack, no regions.
    assert!(build(tiny_scenario("birth_rate_factor = -1.0")).is_err());
    assert!(build(tiny_scenario("typo = 1")).is_err());
    assert!(build(tiny_scenario("").replace("pack = 'tiny'", "pack = 'nope'")).is_err());
    assert!(
        Scenario::from_toml(&tiny_scenario("").replace("[regions]\nids = ['AAA']\n", "")).is_err()
            || build(tiny_scenario("").replace("[regions]\nids = ['AAA']\n", "")).is_err()
    );
}
