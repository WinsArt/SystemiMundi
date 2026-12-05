//! Backtest of the age-group model with the shipped UN data (scenarios/population_backtest.toml,
//! docs/backtest.md): the model must not read any data after 1990, and the comparison must count
//! every country and year.

use std::collections::BTreeMap;
use std::path::Path;

use systemimundi_core::backtest::{self, BacktestSpec};
use systemimundi_core::{Catalog, Engine, ModuleRegistry, Profile, Scenario};
use systemimundi_population::ages;

const SCENARIO: &str = include_str!("../../../scenarios/population_backtest.toml");

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(ages::MODULE_ID, ages::factory);
    r
}

/// The shipped packs the scenario needs. With `last = Some(y)`, every CSV row of a later year is
/// removed (the year is the second column in the UN files).
fn packs(last: Option<i32>) -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut folders = BTreeMap::new();
    for pack in ["countries", "un_wpp_2024_ages", "un_wpp_2024_population"] {
        let mut files = BTreeMap::new();
        for entry in std::fs::read_dir(root.join(pack)).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let mut text = std::fs::read_to_string(&path).unwrap();
            if let (Some(last), true) = (last, pack.starts_with("un_wpp") && name.ends_with(".csv")) {
                text = text
                    .lines()
                    .filter(|l| l.split(',').nth(1).and_then(|y| y.parse::<i32>().ok()).is_none_or(|y| y <= last))
                    .map(|l| format!("{l}\n"))
                    .collect();
            }
            files.insert(name, text);
        }
        folders.insert(pack.to_string(), files);
    }
    Catalog::from_texts(folders).unwrap()
}

fn run(catalog: &Catalog) -> Engine {
    let mut engine = Scenario::from_toml(SCENARIO).unwrap().build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine
}

#[test]
fn the_model_reads_no_data_after_1990() {
    // Same run with all data and with every value after 1990 removed: equal bit for bit.
    let full = run(&packs(None));
    let cut = run(&packs(Some(1990)));
    assert_eq!(full.record().frames.len(), 33);
    for (a, b) in full.record().frames.iter().zip(&cut.record().frames) {
        assert_eq!(a.values, b.values, "year {}", a.year);
    }
}

#[test]
fn comparison_covers_every_country_and_year() {
    let catalog = packs(None);
    let engine = run(&catalog);
    let spec = BacktestSpec {
        variable: ages::TOTAL.into(),
        pack: "un_wpp_2024_population".into(),
        series: "population".into(),
    };
    let (b, meta) = backtest::compare(&engine, &spec, &catalog, Profile::Open).unwrap();
    assert_eq!(meta.id, "un_wpp_2024_population");
    assert_eq!((b.first_year, b.last_year), (1991, 2023));
    assert_eq!(b.regions_compared, 237);
    assert!(b.regions_left_out.is_empty());
    assert_eq!(b.total.len(), 33);
    // The observed total is the sum of the UN values of all countries.
    let un = catalog.get("un_wpp_2024_population", Profile::Open).unwrap().series("population").unwrap();
    let regions = &engine.record().variables[0].labels;
    let world_2023: f64 = regions.iter().map(|r| un.get(r, 2023).unwrap()).sum();
    assert_eq!(b.total[32].observed, world_2023);
    // The naive forecast of the total is the UN world population at the end of 1990.
    let world_1990: f64 = regions.iter().map(|r| un.get(r, 1990).unwrap()).sum();
    assert_eq!(b.total[32].naive_error_percent, 100.0 * (world_1990 - world_2023) / world_2023);
}
