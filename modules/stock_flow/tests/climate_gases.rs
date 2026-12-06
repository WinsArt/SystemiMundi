//! Methane, nitrous oxide and F-gases per country (docs/climate_co2.md, "Other gases"): the model file
//! models/co2_gases.toml with the pack primap_gases_2024. Every country carries on the straight line of
//! 2014-2023 (learned with `until = 2023`, the source ends there), bit for bit; GWP* turns methane into
//! CO2-warming-equivalent emissions (nitrous oxide and F-gases count with their GWP100), which add to the warming of models/co2_warming.toml but not to the
//! CO2 in the air.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const FORECAST: &str = include_str!("../../../scenarios/climate_co2.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Result<Scenario, systemimundi_core::EngineError> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let models = systemimundi_core::models::read_dir(&dir).unwrap();
    Scenario::from_toml_with_models(text, &toml::from_str(overrides).unwrap(), &models)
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
    let mut engine = load(FORECAST, overrides).unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

/// The straight line through 2014-2023 by hand, as the engine learns it (docs/formulas/stock_flow.md):
/// years numbered 0..9, least squares, summed left to right. Returns (value in 2023, slope).
fn line(ys: &[f64]) -> (f64, f64) {
    let sum = systemimundi_core::num::sum;
    let k = ys.len();
    let mean = sum(ys) / k as f64;
    let x_mean = (k - 1) as f64 / 2.0;
    let dx: Vec<f64> = (0..k).map(|j| j as f64 - x_mean).collect();
    let top: Vec<f64> = dx.iter().zip(ys).map(|(d, y)| d * (y - mean)).collect();
    let bottom: Vec<f64> = dx.iter().map(|d| d * d).collect();
    let slope = sum(&top) / sum(&bottom);
    (mean + slope * x_mean, slope)
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn every_country_carries_on_its_line_of_2014_2023_and_counts_with_gwp_star() {
    let catalog = catalog();
    let pack = catalog.get("primap_gases_2024", Profile::Commercial).unwrap();
    for change in [0.0, -0.03] {
        let record = run(&format!("[modules.stock_flow.co2.constants.ch4_change]\nvalue = {change:?}\n"));
        let labels = &record.variables.iter().find(|v| v.id == "co2.ch4").unwrap().labels;
        assert_eq!(labels.len(), 177);
        // Start: the line's value of 2023 carried one year on (gases_gap = 1 year).
        let start = |series: &str| -> (Vec<f64>, Vec<f64>) {
            let s = pack.series(series).unwrap();
            labels
                .iter()
                .map(|r| {
                    let ys: Vec<f64> = (2014..2024).map(|y| s.get(r, y).unwrap()).collect();
                    let (end, slope) = line(&ys);
                    (end + slope * 1.0, slope)
                })
                .unzip()
        };
        let (mut ch4_level, ch4_slope) = start("ch4");
        let (mut n2o_level, n2o_slope) = start("n2o");
        let (mut fgases_level, fgases_slope) = start("fgases");
        for f in &record.frames {
            let step = |level: &[f64], slope: &[f64], change: f64| -> (Vec<f64>, Vec<f64>) {
                let trend: Vec<f64> = level.iter().zip(slope).map(|(l, s)| s + change * l).collect();
                let value: Vec<f64> = level.iter().zip(&trend).map(|(l, t)| f64::max(0.0, l + t * 1.0)).collect();
                (trend, value)
            };
            let (ch4_trend, ch4) = step(&ch4_level, &ch4_slope, change);
            let (n2o_trend, n2o) = step(&n2o_level, &n2o_slope, 0.0);
            let (fgases_trend, fgases) = step(&fgases_level, &fgases_slope, 0.0);
            assert_eq!(bits(&f.values["co2.ch4"]), bits(&ch4), "ch4, change {change}, {}", f.year);
            assert_eq!(bits(&f.values["co2.n2o"]), bits(&n2o), "n2o, {}", f.year);
            assert_eq!(bits(&f.values["co2.fgases"]), bits(&fgases), "fgases, {}", f.year);
            // GWP*: 27 * (0.28 * E + 85 years * change from the year before) for methane, 273 * E for N2O,
            // F-gases already as CO2 equivalent.
            let we: Vec<f64> = (0..ch4.len())
                .map(|i| 27.0 * (0.28 * ch4[i] + 85.0 * ((ch4[i] - ch4_level[i]) / 1.0)) + 273.0 * n2o[i] + fgases[i])
                .collect();
            assert_eq!(bits(&f.values["co2.gases_we"]), bits(&we), "gases_we, {}", f.year);
            // The stocks, with nonnegative = true.
            ch4_level = ch4_level.iter().zip(&ch4_trend).map(|(l, t)| f64::max(0.0, l + t * 1.0)).collect();
            n2o_level = n2o_level.iter().zip(&n2o_trend).map(|(l, t)| f64::max(0.0, l + t * 1.0)).collect();
            fgases_level = fgases_level.iter().zip(&fgases_trend).map(|(l, t)| f64::max(0.0, l + t * 1.0)).collect();
        }
    }
}

#[test]
fn the_gases_add_to_the_warming_but_not_to_the_co2_in_the_air() {
    let record = run("");
    let first = &record.frames[0];
    // PRIMAP-hist v2.6: the world emitted 317 Mt CH4, 10.5 Mt N2O and 1.55 Gt CO2 equivalent of F-gases
    // in 2023; the 177 countries are near that on their lines in 2025.
    let world = |id: &str| systemimundi_core::num::sum(&first.values[id]);
    assert!((300.0e6..330.0e6).contains(&world("co2.ch4")), "{}", world("co2.ch4"));
    assert!((10.0e6..11.0e6).contains(&world("co2.n2o")), "{}", world("co2.n2o"));
    assert!((1.5e9..1.8e9).contains(&world("co2.fgases")), "{}", world("co2.fgases"));
    // co2_warming: the gases since 2024, summed up in the stock gases_since, times the TCRE.
    let mut since = 0.0;
    for f in &record.frames {
        let gases =
            systemimundi_core::num::sum(&f.values["co2.gases_we"]) + 27.0 * 0.28 * 7.55e6 + 273.0 * 2.69e5 + 3.26e7;
        let warming = 0.00045 * (since + gases * 1.0) / 1.0e9;
        assert_eq!(f.values["co2.gases_warming"][0].to_bits(), warming.to_bits(), "{}", f.year);
        since += gases * 1.0;
    }
    // Less methane (3 % a year) lowers the warming of 2050, the CO2 in the air stays bit for bit.
    let less = run("[modules.stock_flow.co2.constants.ch4_change]\nvalue = -0.03\n");
    let last = |r: &Record, id: &str| r.frames.last().unwrap().values[id][0];
    assert!(last(&less, "co2.warming") < last(&record, "co2.warming"));
    assert!(last(&less, "co2.gases_warming") < 0.0 && last(&record, "co2.gases_warming") > 0.0);
    assert_eq!(last(&less, "co2.concentration").to_bits(), last(&record, "co2.concentration").to_bits());
}

#[test]
fn learned_values_never_read_the_first_simulated_year_or_later() {
    // `until` later than the year before the first: the years still end in 2024 (the year before the
    // first), never later. The pack has no 2024, so the run from 2025 stops with an error naming 2024.
    let scenario = load(
        FORECAST,
        "[modules.stock_flow.co2.learned.ch4_end]
until = 2030
",
    )
    .unwrap();
    let message = match scenario.build_engine_with_data(&registry(), &catalog()) {
        Ok(_) => panic!("no error"),
        Err(e) => e.to_string(),
    };
    assert!(message.contains("ch4_end") && message.contains("2024"), "{message}");
    // A run from 2020 learns from 2010-2019 (`until = 2023` is later than 2019): it runs.
    let early = load(
        FORECAST,
        "start_year = 2020
years = 31
",
    )
    .unwrap();
    assert!(early.build_engine_with_data(&registry(), &catalog()).is_ok());
}

#[test]
fn every_country_of_the_climate_region_sets_has_gas_data() {
    // Bermuda is not in the source; the pack writes it as 0, and the F-gases of small countries without
    // F-gas data, e.g. Nauru (data/primap_gases_2024/README.md).
    let catalog = catalog();
    let pack = catalog.get("primap_gases_2024", Profile::Commercial).unwrap();
    for series in ["ch4", "n2o", "fgases"] {
        assert_eq!(pack.series(series).unwrap().get("BMU", 2023).unwrap(), 0.0, "{series}");
    }
    assert_eq!(pack.series("fgases").unwrap().get("NRU", 2023).unwrap(), 0.0);
    for text in
        [include_str!("../../../scenarios/climate_energy.toml"), include_str!("../../../scenarios/food_climate.toml")]
    {
        let mut engine = load(text, "").unwrap().build_engine_with_data(&registry(), &catalog).unwrap();
        engine.run_to_end().unwrap();
        assert!(engine.record().frames[0].values.contains_key("co2.gases_we"));
    }
}
