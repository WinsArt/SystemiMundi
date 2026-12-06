//! Climate and harvest coupled (docs/climate_harvest.md): the cereal model reads the warming of the CO2
//! model of the same year and lowers the yield by a share per degree above 2024: the losses of wheat,
//! rice and maize weighted by their shares in the country's cereals. The region set is right, the heat
//! factor is recalculated bit for bit from the packs, without losses the harvest is the trend, and two
//! models that read each other's values of the same year are refused.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/food_climate.toml");
const CLIMATE: &str = include_str!("../../../scenarios/climate_co2.toml");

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

fn run(text: &str, overrides: &str) -> Record {
    let mut engine = load(text, overrides).unwrap().build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn total(record: &Record, id: &str, year: i32) -> f64 {
    let frame = record.frames.iter().find(|f| f.year == year).unwrap();
    systemimundi_core::num::sum(&frame.values[id])
}

#[test]
fn the_regions_are_the_co2_countries_with_cereal_data_in_every_calibration_year() {
    let catalog = catalog();
    let co2 = catalog.get("gcb_co2_2026", Profile::Open).unwrap();
    let cereals = catalog.get("fao_cereals_2025", Profile::Open).unwrap();
    let (area, yields) = (cereals.series("cereal_area").unwrap(), cereals.series("cereal_yield").unwrap());
    let mut expected = Vec::new();
    for line in co2.file("regions.csv").unwrap().lines().skip(1) {
        let id = line.split(',').next().unwrap().to_string();
        let complete =
            (2015..=2024).all(|y| matches!((area.get(&id, y), yields.get(&id, y)), (Ok(a), Ok(_)) if a > 0.0));
        if complete {
            expected.push(id);
        }
    }
    expected.sort();
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let ids: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert_eq!(ids.len(), 158);
    assert_eq!(ids, expected);
}

/// The loss per degree of every country by hand: the shares of wheat, rice and maize in its cereals
/// (mean of 2015-2024 of crop / cereals, as the engine learns with `per`), times the losses of Zhao et
/// al. 2017, the rest of the cereals with `other_loss`; same operations as the scenario file.
fn losses(labels: &[String]) -> Vec<f64> {
    let catalog = catalog();
    let crops = catalog.get("fao_cereal_crops_2025", Profile::Open).unwrap();
    let cereals = catalog.get("fao_cereals_2025", Profile::Open).unwrap().series("cereal_production").unwrap();
    let share = |series: &str, region: &str| {
        let s = crops.series(series).unwrap();
        let ys: Vec<f64> = (2015..2025).map(|y| s.get(region, y).unwrap() / cereals.get(region, y).unwrap()).collect();
        systemimundi_core::num::sum(&ys) / 10.0
    };
    labels
        .iter()
        .map(|r| {
            let (w, ri, m) = (share("wheat_production", r), share("rice_production", r), share("maize_production", r));
            w * 0.06 + ri * 0.032 + m * 0.074 + (1.0 - w - ri - m) * 0.06
        })
        .collect()
}

#[test]
fn the_yield_falls_by_the_heat_factor_of_the_same_year() {
    let record = run(COUPLED, "");
    assert_eq!((record.frames[0].year, record.frames.last().unwrap().year), (2025, 2050));
    let labels = &record.variables.iter().find(|v| v.id == "cereals.heat_factor").unwrap().labels;
    let loss = losses(labels);
    for f in &record.frames {
        let warming = f.values["co2.warming"][0];
        let v = |id: &str| &f.values[id];
        for i in 0..v("cereals.yield").len() {
            let heat = (1.0 - 1.0 * loss[i] * (warming - 1.36).max(0.0)).max(0.0);
            assert_eq!(v("cereals.heat_factor")[i].to_bits(), heat.to_bits(), "{} {}", labels[i], f.year);
            assert_eq!((v("cereals.yield_trend")[i] * heat).to_bits(), v("cereals.yield")[i].to_bits(), "{}", f.year);
        }
    }
    // Rice loses least, maize most: Bangladesh (mostly rice) loses less per degree than the USA (mostly
    // maize); every country lies between the rice and the maize loss.
    let of = |id: &str| loss[labels.iter().position(|l| l == id).unwrap()];
    assert!(of("BGD") < of("USA"), "{} {}", of("BGD"), of("USA"));
    assert!(loss.iter().all(|l| (0.032..=0.074).contains(l)));
    // About 2 degrees in 2050: some 4 % less cereals than on the trend.
    let (p, t) = (total(&record, "cereals.production", 2050), total(&record, "cereals.production_trend", 2050));
    assert!((0.95 * t..0.99 * t).contains(&p), "{p} vs {t}");
    // The warming is close to that of the climate scenario with all 177 countries.
    let climate = run(CLIMATE, "");
    let (a, b) = (record.frames[25].values["co2.warming"][0], climate.frames[25].values["co2.warming"][0]);
    assert!((a - b).abs() < 0.01, "{a} vs {b}");
}

#[test]
fn when_adaptation_makes_up_all_losses_the_harvest_is_the_trend() {
    let record = run(COUPLED, "[modules.stock_flow.cereals.constants.heat_scale]\nvalue = 0.0\n");
    for f in &record.frames {
        let bits = |id: &str| f.values[id].iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits("cereals.production"), bits("cereals.production_trend"), "{}", f.year);
    }
}

#[test]
fn models_that_read_each_other_in_the_same_year_are_refused() {
    let looped = "[modules.stock_flow.co2.reads.heat]\nvariable = \"cereals.heat_factor\"\nunit = \"1\"\n";
    let error = match load(COUPLED, looped).unwrap().build_engine_with_data(&registry(), &catalog()) {
        Ok(mut engine) => engine.run_to_end().unwrap_err().to_string(),
        Err(e) => e.to_string(),
    };
    assert!(error.contains("read each other's values of the same year"), "{error}");
}
