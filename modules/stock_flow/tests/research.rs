//! Research and productivity (docs/research.md): the growth model with productivity raised by extra R&D,
//! at home (rate of return) and in all countries (spillovers). With the R&D of 2014-2023 the results are
//! those of the growth model bit for bit; productivity is recalculated bit for bit; one country that does
//! more research gains most, the others gain through spillovers only.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const GROWTH: &str = include_str!("../../../scenarios/economy_growth.toml");
const RESEARCH: &str = include_str!("../../../scenarios/economy_research.toml");

/// Reads a scenario with the model files of `models/` put in (docs/model_files.md).
fn load(text: &str, overrides: &str) -> Scenario {
    load_with(text, overrides, None)
}

/// As `load`, with `rd_factor` of models/research_productivity.toml given per region.
fn load_with(text: &str, overrides: &str, per_region: Option<&str>) -> Scenario {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let mut models = systemimundi_core::models::read_dir(&dir).unwrap();
    if let Some(values) = per_region {
        let file = models.get_mut("research_productivity").unwrap();
        let from = "rd_factor = { value = 1.0,";
        assert!(file.contains(from));
        *file = file.replace(from, &format!("rd_factor = {{ per_region = {{ {values} }},"));
    }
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
    run_scenario(load(text, overrides))
}

fn run_scenario(scenario: Scenario) -> Record {
    let mut engine = scenario.build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn value(catalog: &Catalog, pack: &str, series: &str, region: &str, year: i32) -> f64 {
    catalog.get(pack, Profile::Open).unwrap().series(series).unwrap().get(region, year).unwrap()
}

/// `rd_factor` per region: 1 for every country except `country`.
fn one_country(record: &Record, country: &str, factor: f64) -> String {
    let values: Vec<String> = labels(record, "economy.gdp")
        .iter()
        .map(|r| format!("{r} = {:?}", if r == country { factor } else { 1.0 }))
        .collect();
    values.join(", ")
}

#[test]
fn with_the_research_of_2014_2023_the_growth_model_is_unchanged_bit_for_bit() {
    let (growth, research) = (run(GROWTH, ""), run(RESEARCH, ""));
    assert_eq!(growth.frames.len(), research.frames.len());
    for (a, b) in growth.frames.iter().zip(&research.frames) {
        for (id, va) in &a.values {
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
            assert_eq!(bits(va), bits(&b.values[id]), "{id} in {}", a.year);
        }
    }
}

#[test]
fn productivity_grows_with_own_and_world_research_bit_for_bit() {
    let record = run(RESEARCH, "[modules.stock_flow.economy.constants.rd_factor]\nvalue = 1.5\n");
    let catalog = catalog();
    let regions = labels(&record, "economy.gdp").to_vec();
    let (tfp_low, tfp_high, rd_return, spill_return, factor) = (-0.0195, 0.0127, 0.25, 0.3, 1.5);
    let reference: Vec<f64> =
        regions.iter().map(|r| value(&catalog, "wdi_research_2026", "rd_reference", r, 2023)).collect();
    let gdp_start: Vec<f64> = regions.iter().map(|r| value(&catalog, "wdi_gdp_2026", "gdp", r, 2023)).collect();
    let base: Vec<f64> = regions
        .iter()
        .map(|r| {
            let ys: Vec<f64> = (2014..=2023).map(|y| value(&catalog, "pwt_11_0", "tfp_growth", r, y)).collect();
            f64::max(tfp_low, f64::min(tfp_high, sum(&ys) / 10.0)) + 0.0
        })
        .collect();
    let n = regions.len();
    let (mut tfp_level, mut output_level) = (vec![1.0; n], vec![1.0; n]);
    for f in &record.frames {
        // Same operations and order as models/research_productivity.toml and the scenario's tfp_growth.
        let extra: Vec<f64> = (0..n).map(|i| (factor - 1.0) * reference[i] * gdp_start[i] * output_level[i]).collect();
        let before: Vec<f64> = (0..n).map(|i| gdp_start[i] * output_level[i]).collect();
        let spill = spill_return * sum(&extra) / sum(&before);
        for i in 0..n {
            assert_eq!(f.values["economy.rd_share"][i].to_bits(), (factor * reference[i]).to_bits());
            let gain = rd_return * (factor - 1.0) * reference[i] + spill;
            let tfp = tfp_level[i] + (base[i] + gain) * tfp_level[i] * 1.0;
            assert_eq!(f.values["economy.tfp"][i].to_bits(), tfp.to_bits(), "{} {}", regions[i], f.year);
            tfp_level[i] = tfp;
            output_level[i] = f.values["economy.output"][i];
        }
    }
}

#[test]
fn one_country_that_does_more_research_gains_most_and_the_others_through_spillovers() {
    let base = run(RESEARCH, "");
    let regions = labels(&base, "economy.gdp").to_vec();
    let usa = regions.iter().position(|r| r == "USA").unwrap();
    let values = one_country(&base, "USA", 2.0);
    let more = run_scenario(load_with(RESEARCH, "", Some(&values)));
    let no_spill = "[modules.stock_flow.economy.constants.spill_return]\nvalue = 0.0\n";
    let alone = run_scenario(load_with(RESEARCH, no_spill, Some(&values)));
    let (b, m, a) = (base.frames.last().unwrap(), more.frames.last().unwrap(), alone.frames.last().unwrap());
    let gain = |f: &systemimundi_core::record::Frame, i: usize| f.values["economy.gdp"][i] / b.values["economy.gdp"][i];
    for i in 0..regions.len() {
        if i == usa {
            continue;
        }
        // Every other country gains a little through spillovers, less than the USA; without them nothing.
        assert!(gain(m, i) > 1.0 && gain(m, i) < gain(m, usa), "{}", regions[i]);
        assert_eq!(a.values["economy.gdp"][i].to_bits(), b.values["economy.gdp"][i].to_bits(), "{}", regions[i]);
    }
    assert!(gain(a, usa) > 1.0 && gain(a, usa) < gain(m, usa));
    // Less research everywhere: less GDP everywhere.
    let less = run(RESEARCH, "[modules.stock_flow.economy.constants.rd_factor]\nvalue = 0.5\n");
    let l = less.frames.last().unwrap();
    assert!((0..regions.len()).all(|i| l.values["economy.gdp"][i] < b.values["economy.gdp"][i]));
}
