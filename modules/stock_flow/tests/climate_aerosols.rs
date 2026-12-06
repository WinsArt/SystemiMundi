//! Sulphur dioxide per country and the warming of aerosols (docs/climate_co2.md, "Aerosols"): the model
//! file models/co2_aerosols.toml with the pack ceds_so2_2025. Every country carries on from 2023 (learned
//! with `until = 2023`): a fall as a share of its mean per year, a rise as an amount per year, bit for bit;
//! less SO2 than in 2024 adds to the warming, in proportion to the aerosol effect of 1750-2019.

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

/// Mean and slope of the straight line through 2014-2023 by hand, as the engine learns them
/// (docs/formulas/stock_flow.md): years numbered 0..9, least squares, summed left to right.
fn mean_and_slope(ys: &[f64]) -> (f64, f64) {
    let sum = systemimundi_core::num::sum;
    let k = ys.len();
    let mean = sum(ys) / k as f64;
    let x_mean = (k - 1) as f64 / 2.0;
    let dx: Vec<f64> = (0..k).map(|j| j as f64 - x_mean).collect();
    let top: Vec<f64> = dx.iter().zip(ys).map(|(d, y)| d * (y - mean)).collect();
    let bottom: Vec<f64> = dx.iter().map(|d| d * d).collect();
    (mean, sum(&top) / sum(&bottom))
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn every_country_carries_on_from_2023_and_less_so2_warms() {
    let catalog = catalog();
    let pack = catalog.get("ceds_so2_2025", Profile::Commercial).unwrap().series("so2").unwrap();
    for change in [0.0, -0.05] {
        let record = run(&format!("[modules.stock_flow.co2.constants.so2_change]\nvalue = {change:?}\n"));
        let labels = &record.variables.iter().find(|v| v.id == "co2.so2").unwrap().labels;
        assert_eq!(labels.len(), 177);
        // Rate of fall (share of the mean) and rise (amount) per country, and the start in 2024.
        let mut rate = Vec::new();
        let mut rise = Vec::new();
        let mut start = Vec::new();
        for r in labels {
            let ys: Vec<f64> = (2014..2024).map(|y| pack.get(r, y).unwrap()).collect();
            let (mean, slope) = mean_and_slope(&ys);
            let fall = if slope < 0.0 { slope / mean } else { 0.0 };
            let up = f64::max(0.0, slope);
            let last = pack.get(r, 2023).unwrap();
            rate.push(fall);
            rise.push(up);
            start.push(f64::max(0.0, last + (fall * last + up) * 1.0));
        }
        let start_world = systemimundi_core::num::sum(&start);
        let mut level = start.clone();
        for f in &record.frames {
            let trend: Vec<f64> = (0..level.len()).map(|i| (rate[i] + change) * level[i] + rise[i]).collect();
            let so2: Vec<f64> = (0..level.len()).map(|i| f64::max(0.0, level[i] + trend[i] * 1.0)).collect();
            assert_eq!(bits(&f.values["co2.so2"]), bits(&so2), "so2, change {change}, {}", f.year);
            let total = systemimundi_core::num::sum(&so2);
            assert_eq!(f.values["co2.so2_world"][0].to_bits(), (total + 5.55e6).to_bits(), "{}", f.year);
            // TCR / F2x * aerosol effect * (SO2 now - SO2 of 2024) / (SO2 of 2019 - SO2 of 1750).
            let warming = 1.8 / 3.93 * -1.3 * (total - start_world) / (7.82e7 - 3.83e5);
            assert_eq!(f.values["co2.aerosol_warming"][0].to_bits(), warming.to_bits(), "{}", f.year);
            level = (0..level.len()).map(|i| f64::max(0.0, level[i] + trend[i] * 1.0)).collect();
        }
    }
}

#[test]
fn falling_so2_falls_as_a_share_and_never_below_zero() {
    let record = run("");
    let first = &record.frames[0];
    let last = record.frames.last().unwrap();
    let labels = &record.variables.iter().find(|v| v.id == "co2.so2").unwrap().labels;
    let at = |f: &systemimundi_core::record::Frame, id: &str| {
        f.values["co2.so2"][labels.iter().position(|l| l == id).unwrap()]
    };
    // CEDS: the world (with ships and planes) emitted 69.1 Mt in 2023; the 177 countries with the rest are
    // near that in 2025. China's SO2 fell in 2014-2023 and keeps falling, but stays above 0.
    let world = first.values["co2.so2_world"][0];
    assert!((60.0e6..70.0e6).contains(&world), "{world}");
    assert!(at(last, "CHN") < at(first, "CHN") && at(last, "CHN") > 0.0);
    assert!(last.values["co2.so2"].iter().all(|v| *v >= 0.0));
    // Andorra, Nauru and Tuvalu are not in the source and written as 0: they stay 0.
    for id in ["AND", "NRU", "TUV"] {
        assert_eq!(at(last, id), 0.0, "{id}");
    }
    // Cleaner air (5 % less SO2 a year in every country) warms more than the trend; the CO2 in the air
    // stays bit for bit.
    let cleaner = run("[modules.stock_flow.co2.constants.so2_change]\nvalue = -0.05\n");
    let end = |r: &Record, id: &str| r.frames.last().unwrap().values[id][0];
    assert!(end(&cleaner, "co2.aerosol_warming") > end(&record, "co2.aerosol_warming") + 0.1);
    assert!(end(&cleaner, "co2.warming") > end(&record, "co2.warming"));
    assert_eq!(end(&cleaner, "co2.concentration").to_bits(), end(&record, "co2.concentration").to_bits());
}

#[test]
fn every_country_of_the_climate_region_sets_has_so2_data() {
    for text in
        [include_str!("../../../scenarios/climate_energy.toml"), include_str!("../../../scenarios/food_climate.toml")]
    {
        let mut engine = load(text, "").unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
        engine.run_to_end().unwrap();
        assert!(engine.record().frames[0].values.contains_key("co2.aerosol_warming"));
    }
}
