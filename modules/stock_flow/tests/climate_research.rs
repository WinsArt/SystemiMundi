//! Research, economy and climate (docs/research_efficiency.md): the productivity gain from R&D raises the GDP and
//! also lowers the CO2 per dollar. With the R&D of 2014-2023 every value is that of scenarios/climate_economy.toml bit
//! for bit; more R&D gives more GDP and a lower CO2 per dollar in every country; with the saving the CO2 is lower than
//! without it.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/climate_research.toml");
const ECONOMY: &str = include_str!("../../../scenarios/climate_economy.toml");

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

const MORE_RD: &str = "[modules.stock_flow.economy.constants.rd_factor]\nvalue = 1.5\n";

fn last_total(r: &Record, id: &str) -> f64 {
    sum(&r.frames.last().unwrap().values[id])
}

#[test]
fn with_the_rd_of_2014_2023_everything_is_climate_economy() {
    let (mine, theirs) = (run(COUPLED, ""), run(ECONOMY, ""));
    assert_eq!(mine.frames.len(), theirs.frames.len());
    for (a, b) in mine.frames.iter().zip(&theirs.frames) {
        assert!(a.values["co2.research_saving"].iter().all(|x| *x == 0.0), "{}", a.year);
        for (id, values) in &b.values {
            for (x, y) in a.values[id].iter().zip(values) {
                assert_eq!(x.to_bits(), y.to_bits(), "{id} {}", a.year);
            }
        }
    }
}

#[test]
fn research_lowers_the_co2_per_dollar() {
    let base = run(COUPLED, "");
    let more = run(COUPLED, MORE_RD);
    let no_saving =
        run(COUPLED, &format!("{MORE_RD}[modules.stock_flow.co2.constants.efficiency_share]\nvalue = 0.0\n"));
    let (a, b, c) = (base.frames.last().unwrap(), more.frames.last().unwrap(), no_saving.frames.last().unwrap());
    for i in 0..a.values["co2.intensity"].len() {
        assert!(b.values["economy.gdp"][i] > a.values["economy.gdp"][i], "{i}");
        assert!(b.values["co2.intensity"][i] < a.values["co2.intensity"][i], "{i}");
        // Without the saving the CO2 per dollar is that of the R&D of 2014-2023.
        assert_eq!(c.values["co2.intensity"][i].to_bits(), a.values["co2.intensity"][i].to_bits(), "{i}");
    }
    assert!(last_total(&more, "co2.co2") < last_total(&no_saving, "co2.co2"));
    assert_eq!(last_total(&more, "economy.gdp").to_bits(), last_total(&no_saving, "economy.gdp").to_bits());
}
