//! Public finances (docs/finance.md): the debt of the general government as a share of GDP with the
//! effective rate of the ten years before the first, the primary balance of the year before, a reaction
//! to the debt and the GDP growth of the growth model. The regions are those of the IMF pack; debt and
//! balances are recalculated bit for bit; saving lowers the debt and higher rates raise it; the backtest
//! learns nothing after 2013.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const DEBT: &str = include_str!("../../../scenarios/finance_debt.toml");
const BACKTEST: &str = include_str!("../../../scenarios/finance_backtest.toml");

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

fn series(catalog: &Catalog, name: &str, region: &str, year: i32) -> f64 {
    catalog.get("imf_weo_fiscal_2026", Profile::Open).unwrap().series(name).unwrap().get(region, year).unwrap()
}

/// The middle value, as `learned` with `method = "median"` computes it (modules/stock_flow/src/lib.rs).
fn median(ys: &[f64]) -> f64 {
    let mut s = ys.to_vec();
    s.sort_by(f64::total_cmp);
    let k = s.len();
    if k % 2 == 1 { s[k / 2] } else { (s[k / 2 - 1] + s[k / 2]) / 2.0 }
}

/// Recalculates the debt of every country and year of `record` with the same operations and order as
/// models/finance_debt.toml, with the GDP growth the growth model wrote, and compares bit for bit.
fn check_bit_for_bit(record: &Record, first: i32, primary_extra: f64, rate_extra: f64, reaction: f64) {
    let catalog = catalog();
    let last = first - 1;
    for (i, r) in labels(record, "finance.debt_share").iter().enumerate() {
        let rates: Vec<f64> = (first - 10..=last).map(|y| series(&catalog, "effective_rate", r, y)).collect();
        let rate = (-0.05f64).max(0.05f64.min(median(&rates))) + rate_extra;
        let (debt_start, primary_start) =
            (series(&catalog, "debt_share", r, last), series(&catalog, "primary_share", r, last));
        let mut level = debt_start;
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let g = v("economy.gdp_growth");
            let primary = primary_start + primary_extra + reaction * (level - debt_start);
            let steady = level * (rate - g / 1.0) / (1.0 + g);
            let change = level * (rate - g / 1.0) / (1.0 + g) - primary;
            let next = 0.0f64.max(level + change * 1.0);
            assert_eq!(v("finance.rate").to_bits(), rate.to_bits(), "{r} {}", f.year);
            assert_eq!(v("finance.primary_balance").to_bits(), primary.to_bits(), "{r} {}", f.year);
            assert_eq!(v("finance.steady_balance").to_bits(), steady.to_bits(), "{r} {}", f.year);
            assert_eq!(v("finance.debt_share").to_bits(), next.to_bits(), "{r} {}", f.year);
            assert_eq!(v("finance.debt_percent").to_bits(), (next * 100.0).to_bits(), "{r} {}", f.year);
            level = next;
        }
    }
}

#[test]
fn the_regions_are_the_countries_of_the_imf_pack() {
    let catalog = catalog();
    let file = catalog.get("imf_weo_fiscal_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 129);
    let record = run(DEBT, "");
    assert_eq!(labels(&record, "finance.debt_share"), ids.as_slice());
    assert_eq!(record.frames[0].year, 2024);
}

#[test]
fn debt_and_balances_bit_for_bit() {
    let record = run(
        DEBT,
        "[modules.stock_flow.finance.constants.primary_extra]
value = 0.01
[modules.stock_flow.finance.constants.rate_extra]
value = 0.005
[modules.stock_flow.finance.constants.reaction]
value = 0.03
",
    );
    check_bit_for_bit(&record, 2024, 0.01, 0.005, 0.03);
}

#[test]
fn saving_lowers_the_debt_higher_rates_raise_it_and_the_backtest_learns_only_until_2013() {
    let (base, saving, dear) = (
        run(DEBT, ""),
        run(
            DEBT,
            "[modules.stock_flow.finance.constants.primary_extra]
value = 0.01
",
        ),
        run(
            DEBT,
            "[modules.stock_flow.finance.constants.rate_extra]
value = 0.01
",
        ),
    );
    let id = "finance.debt_share";
    let (b, s, d) = (base.frames.last().unwrap(), saving.frames.last().unwrap(), dear.frames.last().unwrap());
    for (i, r) in labels(&base, id).iter().enumerate() {
        assert!(s.values[id][i] <= b.values[id][i], "{r}");
        assert!(d.values[id][i] >= b.values[id][i], "{r}");
    }
    // The backtest learns 2004-2013 and starts from the debt of 2013.
    let back = run(BACKTEST, "");
    assert_eq!(back.frames[0].year, 2014);
    check_bit_for_bit(&back, 2014, 0.0, 0.0, 0.01);
}
