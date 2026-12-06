//! Health (docs/health.md): under-five mortality and life expectancy of every country change with the
//! income of the growth model and with the spread of basic sanitation. The regions are those of the health
//! pack, mortality, life expectancy and child deaths are recalculated bit for bit, sanitation grows evenly
//! up to 100 %, and faster sanitation or faster growth lowers mortality.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const HEALTH: &str = include_str!("../../../scenarios/health_economy.toml");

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

fn run(overrides: &str) -> Record {
    let mut engine = load(HEALTH, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn value(catalog: &Catalog, pack: &str, series: &str, region: &str, year: i32) -> f64 {
    catalog.get(pack, Profile::Open).unwrap().series(series).unwrap().get(region, year).unwrap()
}

#[test]
fn the_regions_are_the_countries_of_the_health_pack() {
    let catalog = catalog();
    let file = catalog.get("wdi_health_2026", Profile::Open).unwrap().file("regions.csv").unwrap();
    let ids: Vec<String> = file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect();
    assert_eq!(ids.len(), 133);
    let record = run("");
    assert_eq!(labels(&record, "health.child_mortality"), ids.as_slice());
    assert_eq!(labels(&record, "economy.gdp"), ids.as_slice());
}

#[test]
fn mortality_and_life_expectancy_follow_income_and_sanitation_bit_for_bit() {
    let record = run("");
    let catalog = catalog();
    let regions = labels(&record, "health.child_mortality");
    let (m_income, m_sanitation, m_shift) = (-0.6172, -0.01289, -0.00739);
    let (l_income, l_sanitation, l_shift) = (3.34, 0.1342, 0.1063);
    for (i, r) in regions.iter().enumerate() {
        let m0 = value(&catalog, "wdi_health_2026", "child_mortality", r, 2023);
        let l0 = value(&catalog, "wdi_health_2026", "life_expectancy", r, 2023);
        let s0 = value(&catalog, "wdi_health_2026", "sanitation_basic", r, 2023);
        let g0 = value(&catalog, "wdi_gdp_2026", "gdp", r, 2023)
            / value(&catalog, "un_wpp_2024_population", "population", r, 2023);
        let (mut m_level, mut l_level, mut previous_sanitation) = (0.0, l0 - l0, s0);
        let mut step: Option<f64> = None;
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            // Sanitation grows by the same amount every year until it reaches 100 %.
            let sanitation = v("health.sanitation");
            let change = sanitation - previous_sanitation;
            assert!(sanitation <= 100.0 && change >= 0.0, "{r} {}", f.year);
            if sanitation < 100.0 {
                match step {
                    None => step = Some(change),
                    // A difference of two sums is not bit for bit the step that was added; this checks the
                    // even growth only (the values themselves are checked bit for bit below).
                    Some(s) => assert!((s - change).abs() <= 1e-9 * s.abs().max(1.0), "{r} {}", f.year),
                }
            }
            previous_sanitation = sanitation;
            // Same operations and order as models/health_mortality.toml.
            let income = libm::log(v("economy.gdp_per_person") / g0);
            let mortality =
                m0 * libm::exp(m_income * income + m_sanitation * (sanitation - s0) + m_level + m_shift * 1.0);
            let life = l0 + l_income * income + l_sanitation * (sanitation - s0) + l_level + l_shift * 1.0;
            assert_eq!(v("health.child_mortality").to_bits(), mortality.to_bits(), "{r} {}", f.year);
            assert_eq!(v("health.life_expectancy").to_bits(), life.to_bits(), "{r} {}", f.year);
            let deaths = mortality * v("population_ages.births") / 1000.0;
            assert_eq!(v("health.child_deaths").to_bits(), deaths.to_bits(), "{r} {}", f.year);
            m_level += m_shift * 1.0;
            l_level += l_shift * 1.0;
        }
    }
}

#[test]
fn faster_sanitation_or_growth_lowers_mortality() {
    let base = run("");
    let sanitation = run("[modules.stock_flow.health.constants.sanitation_factor]\nvalue = 3\n");
    let growth = run("[modules.stock_flow.economy.constants.tfp_extra]\nvalue = 0.005\n");
    let still = run("[modules.stock_flow.health.constants.sanitation_factor]\nvalue = 0\n");
    let (b, s, g, n) = (
        base.frames.last().unwrap(),
        sanitation.frames.last().unwrap(),
        growth.frames.last().unwrap(),
        still.frames.last().unwrap(),
    );
    let regions = labels(&base, "health.child_mortality");
    let id = "health.child_mortality";
    for i in 0..regions.len() {
        assert!(s.values[id][i] <= b.values[id][i] && b.values[id][i] <= n.values[id][i], "{}", regions[i]);
        assert!(g.values[id][i] < b.values[id][i], "{}", regions[i]);
    }
    // Without growth of sanitation it stays as in 2023.
    let first = &still.frames[0];
    assert_eq!(first.values["health.sanitation"], n.values["health.sanitation"]);
    // Fewer children die in 2050 than in 2024 in the 133 countries.
    let deaths = |f: &systemimundi_core::record::Frame| f.values["health.child_deaths"].iter().sum::<f64>();
    assert!(deaths(b) < 0.7 * deaths(&base.frames[0]));
}
