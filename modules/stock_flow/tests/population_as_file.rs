//! The population model written as a model file (scenarios/population_file_model.toml) gives
//! exactly the same numbers as the module `population` written in Rust
//! (scenarios/population_model.toml): every country, every year, every flow, bit for bit, with the
//! shipped UN data and with the "what if" factors the web page uses (docs/model_files.md).

use std::path::Path;

use systemimundi_core::{Catalog, Engine, ModuleRegistry, Scenario};

const RUST_MODEL: &str = include_str!("../../../scenarios/population_model.toml");
const FILE_MODEL: &str = include_str!("../../../scenarios/population_file_model.toml");

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_population::MODULE_ID, systemimundi_population::factory);
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r
}

fn run(text: &str, overrides: &str, catalog: &Catalog) -> Engine {
    let overrides: toml::Table = toml::from_str(overrides).unwrap();
    let scenario = Scenario::from_toml_with_overrides(text, &overrides).unwrap();
    let mut engine = scenario.build_engine_with_data(&registry(), catalog).unwrap();
    engine.run_to_end().unwrap();
    engine
}

/// The same "what if" for both: years and the three factors.
fn both(years: &str, birth: f64, death: f64, migration: f64) -> (String, String) {
    let rust = format!(
        "{years}\n[modules.population]\nbirth_rate_factor = {birth:?}\ndeath_rate_factor = {death:?}\n\
         migration_factor = {migration:?}\n"
    );
    let file = format!(
        "{years}\n[modules.stock_flow.population.constants]\nbirth_rate_factor = {{ value = {birth:?} }}\n\
         death_rate_factor = {{ value = {death:?} }}\nmigration_factor = {{ value = {migration:?} }}\n"
    );
    (rust, file)
}

#[test]
fn file_model_equals_the_rust_module_bit_for_bit() {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap();
    let cases = [
        both("", 1.0, 1.0, 1.0),
        both("start_year = 2024\nyears = 77", 0.8, 1.0, 1.0),
        both("start_year = 2024\nyears = 77", 1.35, 0.55, 0.0),
        both("start_year = 1990\nyears = 20", 0.5, 1.5, 2.0),
        both("start_year = 1960\nyears = 60", 0.0, 3.0, -3.0), // populations fall to 0
    ];
    for (rust_overrides, file_overrides) in cases {
        let rust = run(RUST_MODEL, &rust_overrides, &catalog);
        let file = run(FILE_MODEL, &file_overrides, &catalog);
        let (a, b) = (rust.record(), file.record());
        assert_eq!(a.frames.len(), b.frames.len());
        for (fa, fb) in a.frames.iter().zip(&b.frames) {
            assert_eq!(fa.year, fb.year);
            for id in ["total", "births", "deaths", "net_migration", "adjustment"] {
                let id = format!("population.{id}");
                let (va, vb) = (&fa.values[&id], &fb.values[&id]);
                let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
                assert_eq!(bits(va), bits(vb), "{id} in {} with {file_overrides:?}", fa.year);
            }
        }
        // The same assumptions (id, value, unit, range, source, description) …
        assert_eq!(rust.assumptions(), file.assumptions());
        // … and the same count of region-years set to 0.
        let clamped_rust = &rust.summaries()["population"]["clamped_region_years"];
        let clamped_file = &file.summaries()["stock_flow"]["population"]["clamped_region_years"]["total"];
        assert_eq!(clamped_rust, clamped_file, "{file_overrides:?}");
    }
}
