//! CO2 with the Kaya identity (docs/climate_co2.md): the model file models/co2_kaya.toml with the packs
//! gcb_co2_2026, wdi_gdp_2026 and un_wpp_2024_population. The identity holds bit for bit, the backtests
//! are closer than the naive forecast, the "what if" factors work, learned values divided by a second
//! series (`per`) check their unit, the warming of models/co2_warming.toml follows the summed-up CO2, and
//! the people of the engine's age-group model give the same CO2 as the UN series (all factors 1), and
//! the CO2 in the air of models/co2_air.toml follows emissions and sinks and meets the measurement of 2025.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const FORECAST: &str = include_str!("../../../scenarios/climate_co2.toml");
const BACKTEST: &str = include_str!("../../../scenarios/climate_co2_backtest.toml");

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

fn world(record: &Record, year: i32) -> f64 {
    let frame = record.frames.iter().find(|f| f.year == year).unwrap();
    systemimundi_core::num::sum(&frame.values["co2.co2"])
}

#[test]
fn the_kaya_identity_holds_in_every_country_and_year() {
    let record = run("");
    assert_eq!(record.frames.len(), 26);
    assert_eq!((record.frames[0].year, record.frames[25].year), (2025, 2050));
    let labels = &record.variables.iter().find(|v| v.id == "co2.co2").unwrap().labels;
    assert_eq!(labels.len(), 177);
    let catalog = catalog();
    let population = catalog.get("un_wpp_2024_population", Profile::Open).unwrap().series("population").unwrap();
    let people = |region: &str, year: i32| population.get(region, year).unwrap();
    for f in &record.frames {
        let v = |id: &str| &f.values[id];
        for (i, region) in labels.iter().enumerate() {
            // Recalculated with the same operations as the model file.
            let gdp = v("co2.gdp_per_person")[i] * people(region, f.year);
            assert_eq!(gdp.to_bits(), v("co2.gdp")[i].to_bits(), "{region} in {}", f.year);
            let co2 = gdp * v("co2.intensity")[i];
            assert_eq!(co2.to_bits(), v("co2.co2")[i].to_bits(), "{region} in {}", f.year);
            assert!(co2 > 0.0, "{region} in {}", f.year);
        }
    }
}

#[test]
fn faster_falling_intensity_and_no_growth_mean_less_co2() {
    let base = run("");
    let faster = run("[modules.stock_flow.co2.constants.intensity_extra]\nvalue = -0.03\n");
    let no_growth = run("[modules.stock_flow.co2.constants.growth_factor]\nvalue = 0.0\n");
    let (b, f, g) = (world(&base, 2050), world(&faster, 2050), world(&no_growth, 2050));
    assert!(f < 0.5 * b, "3 % a year faster: {f} vs {b}");
    assert!(g < b, "no growth: {g} vs {b}");
    // The first year is close to what the Global Carbon Budget recorded for 2024 (36.9 Gt for these
    // 177 countries): the trends start where the data ends.
    let first = world(&base, 2025);
    assert!((first - 36.87e9).abs() < 0.05 * 36.87e9, "{first}");
}

#[test]
fn the_backtests_are_closer_than_the_naive_forecast() {
    for (overrides, first) in [("", 2000), ("start_year = 2010\nyears = 15\n", 2010)] {
        let report = load(BACKTEST, overrides).unwrap().backtest_report(&registry(), &catalog()).unwrap();
        let b = &report["backtest"];
        assert_eq!(b["regions_compared"], 177);
        assert_eq!((b["first_year"].as_i64(), b["last_year"].as_i64()), (Some(first), Some(2024)));
        let (model, naive) =
            (b["median_abs_error_percent"].as_f64().unwrap(), b["naive_median_abs_error_percent"].as_f64().unwrap());
        assert!(model < naive, "from {first}: {model} vs naive {naive}");
        let last = b["total"].as_array().unwrap().last().unwrap();
        let (model, naive) = (last["error_percent"].as_f64().unwrap(), last["naive_error_percent"].as_f64().unwrap());
        assert!(model.abs() < naive.abs(), "world from {first}: {model} vs naive {naive}");
    }
}

#[test]
fn a_learned_value_per_a_second_series_checks_its_unit() {
    // CO2 per person instead of CO2 per dollar: the unit of the result does not fit.
    let wrong = "[modules.stock_flow.co2.learned.intensity_start.per]\npack = \"un_wpp_2024_population\"\nseries = \"population\"\n";
    let scenario = load(FORECAST, wrong).unwrap();
    let error = match scenario.build_engine_with_data(&registry(), &catalog()) {
        Ok(mut engine) => engine.run_to_end().unwrap_err().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(error.contains("per 'population'") && error.contains("intensity_start"), "{error}");
}

#[test]
fn warming_follows_the_summed_up_co2_of_the_world() {
    // models/co2_warming.toml recalculated by hand with the same operations and in the same order;
    // the warming of methane, nitrous oxide and F-gases (`gases_warming`, tests/climate_gases.rs) and of
    // aerosols (`aerosol_warming`, tests/climate_aerosols.rs) are added last.
    let record = run("");
    let (tcre, t_per_gt, start, other, land_rest) = (0.00045, 1e9, 1.36, 1.73e9, 3.3e7);
    let mut since = 0.0;
    let mut last = start;
    for f in &record.frames {
        let land = systemimundi_core::num::sum(&f.values["co2.land_use"]);
        let emitted = systemimundi_core::num::sum(&f.values["co2.co2"]) + other + land + land_rest;
        let warming = start
            + tcre * (since + emitted * 1.0) / t_per_gt
            + f.values["co2.gases_warming"][0]
            + f.values["co2.aerosol_warming"][0];
        for (w, c) in f.values["co2.warming"].iter().zip(&f.values["co2.world_co2"]) {
            assert_eq!(w.to_bits(), warming.to_bits(), "warming in {}", f.year);
            assert_eq!(c.to_bits(), emitted.to_bits(), "world CO2 in {}", f.year);
        }
        assert!(warming > last, "{}", f.year);
        (since, last) = (since + emitted, warming);
    }
    // About 2 degrees in 2050 on the trends; less if CO2 per dollar falls faster.
    assert!((1.8..2.1).contains(&last), "{last}");
    let faster = run("[modules.stock_flow.co2.constants.intensity_extra]\nvalue = -0.03\n");
    let lower = faster.frames.last().unwrap().values["co2.warming"][0];
    assert!(lower < last - 0.1, "{lower} vs {last}");
}

/// The forecast with the UN series instead of the age-group model (as before the coupling).
fn with_un_series() -> String {
    let start = FORECAST.find("[modules.population_ages]").unwrap();
    let end = FORECAST.find("[modules.stock_flow.co2]").unwrap();
    let text = format!("{}{}", &FORECAST[..start], &FORECAST[end..]);
    let reads = "[modules.stock_flow.co2.reads]
people = { variable = \"population_ages.total\", unit = \"people\" }";
    let data = "[modules.stock_flow.co2.data]
people = { pack = \"un_wpp_2024_population\", series = \"population\", unit = \"people\" }";
    assert!(text.contains(reads));
    text.replace(reads, data)
}

#[test]
fn the_age_group_model_gives_the_same_co2_as_the_un_series() {
    let coupled = run("");
    let mut engine = load(&with_un_series(), "").unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    let un = engine.record().clone();
    assert!(un.frames[0].values.keys().all(|k| !k.starts_with("population_ages.")));
    for (c, u) in coupled.frames.iter().zip(&un.frames) {
        for id in ["co2.gdp", "co2.co2", "co2.co2_per_person", "co2.world_co2", "co2.warming"] {
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&c.values[id]), bits(&u.values[id]), "{id} in {}", c.year);
        }
    }
}

#[test]
fn fewer_births_mean_less_co2_and_less_warming() {
    let base = run("");
    let fewer = run("[modules.population_ages]
birth_rate_factor = 0.8
");
    assert!(world(&fewer, 2050) < world(&base, 2050));
    let warming = |r: &Record| r.frames.last().unwrap().values["co2.warming"][0];
    assert!(warming(&fewer) < warming(&base), "{} vs {}", warming(&fewer), warming(&base));
}

#[test]
fn co2_in_the_air_follows_emissions_and_sinks_and_meets_the_measurement_of_2025() {
    // models/co2_air.toml recalculated by hand with the same operations and in the same order:
    // the stock `air` changes by what is emitted minus what the sinks take up; the sinks weaken by
    // 14 % of their strength per degree of warming above 1.19 K (the warming at the start of the year).
    let record = run("");
    let (pre, rate, gtc_per_ppm, t_per_gtc) = (278.0, 0.022, 2.124, 3.664e9);
    let (weakening, warming_sinks, warming_start, tcre) = (0.14, 1.19, 1.36, 0.00045);
    let mut air = 422.79;
    let mut emitted_since = 0.0;
    for f in &record.frames {
        let emitted = f.values["co2.world_co2"][0];
        let warming_at_start = warming_start + tcre * emitted_since / 1.0e9;
        let strength = f64::max(0.0, 1.0 - weakening * (warming_at_start - warming_sinks));
        let change = emitted / (gtc_per_ppm * t_per_gtc) - rate * strength * (air - pre);
        let uptake = rate * strength * (air - pre) * gtc_per_ppm * t_per_gtc;
        let ppm = air + change * 1.0;
        let v = |id: &str| f.values[id][0];
        assert_eq!(v("co2.sink_strength").to_bits(), strength.to_bits(), "{}", f.year);
        assert_eq!(v("co2.concentration").to_bits(), ppm.to_bits(), "{}", f.year);
        assert_eq!(v("co2.uptake").to_bits(), uptake.to_bits(), "{}", f.year);
        assert_eq!(v("co2.airborne_share").to_bits(), (1.0 - uptake / emitted).to_bits(), "{}", f.year);
        air += change;
        emitted_since += emitted * 1.0;
    }
    // Warmer means weaker sinks: below 1 from the start (2024 was warmer than 2014-2023) and falling.
    let strength = |i: usize| record.frames[i].values["co2.sink_strength"][0];
    assert!(strength(0) < 1.0 && strength(25) < strength(0), "{} {}", strength(0), strength(25));
    // Sinks that do not weaken (sink_weakening 0, the first version of the file): less CO2 in the air.
    let steady = run("[modules.stock_flow.co2.constants.sink_weakening]
value = 0.0
");
    let ppm_2050 = |r: &Record| r.frames.last().unwrap().values["co2.concentration"][0];
    assert!(ppm_2050(&steady) < ppm_2050(&record), "{} {}", ppm_2050(&steady), ppm_2050(&record));
    assert!(steady.frames.iter().all(|f| f.values["co2.sink_strength"][0] == 1.0));
    // NOAA measured 425.63 ppm for 2025 (global annual mean, co2_annmean_gl.txt, version 2026-11),
    // a year the model has not learned from.
    let first = record.frames[0].values["co2.concentration"][0];
    assert!((first - 425.63).abs() < 1.0, "{first}");
    let last = record.frames.last().unwrap().values["co2.concentration"][0];
    assert!((450.0..480.0).contains(&last), "{last}");
    // With falling emissions and growing sinks, a smaller share stays in the air.
    let share = |i: usize| record.frames[i].values["co2.airborne_share"][0];
    assert!((0.3..0.5).contains(&share(0)) && share(25) < share(0), "{} {}", share(0), share(25));
    // CO2 that falls fast: the concentration stops rising before 2050.
    let fast = run("[modules.stock_flow.co2.constants.intensity_extra]
value = -0.08
");
    let ppm = |i: usize| fast.frames[i].values["co2.concentration"][0];
    assert!(ppm(25) < ppm(20), "{} {}", ppm(20), ppm(25));
}
