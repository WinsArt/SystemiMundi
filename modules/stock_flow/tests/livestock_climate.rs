//! Meat and climate coupled (docs/livestock_climate.md): the meat per person of the livestock model changes the
//! methane of livestock. The region set is the CO2 countries with meat and gas data; the rests outside them agree
//! with the packs; on the reference (growth factor 1, no change of diet) the extra methane is exactly 0 and the
//! methane of every country that of scenarios/climate_co2.toml bit for bit; the methane is that of the reference
//! plus the extra methane bit for bit; the extra methane is the meat beyond the reference times one methane per kg;
//! less meat lowers the warming, more raises it.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/livestock_climate.toml");
const CLIMATE: &str = include_str!("../../../scenarios/climate_co2.toml");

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

fn livestock(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.livestock.constants.{name}]\nvalue = {value:?}\n")
}

fn ids() -> Vec<String> {
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect()
}

/// Countries of the CO2 pack that are not in this scenario.
fn left_out(catalog: &Catalog) -> Vec<String> {
    let ids = ids();
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    co2.into_iter().filter(|id| !ids.contains(id)).collect()
}

fn labels<'a>(r: &'a Record, id: &str) -> &'a Vec<String> {
    &r.variables.iter().find(|v| v.id == id).unwrap().labels
}

fn warming(r: &Record) -> f64 {
    r.frames.last().unwrap().values["co2.warming"][0]
}

#[test]
fn the_regions_are_the_co2_countries_with_meat_and_gas_data() {
    let catalog = catalog();
    let meat = catalog.region_set("fao_meat_2026", Profile::Open).unwrap();
    let gases = catalog.region_set("primap_gases_2024", Profile::Open).unwrap();
    let expected: Vec<String> = catalog
        .region_set("gcb_co2_2026", Profile::Open)
        .unwrap()
        .into_iter()
        .filter(|id| meat.contains(id) && gases.contains(id))
        .collect();
    assert_eq!(expected.len(), 124);
    assert_eq!(ids(), expected);
    assert_eq!(left_out(&catalog).len(), 53);
}

#[test]
fn the_rests_hold_the_countries_left_out() {
    // The rests of the scenario are those of the model files (world minus the 177 countries of gcb_co2_2026)
    // plus the countries left out here, rounded to three digits.
    let catalog = catalog();
    let out = left_out(&catalog);
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let constants = &scenario["modules"]["stock_flow"]["co2"]["constants"];
    let value = |name: &str| constants[name]["value"].as_float().unwrap();
    let mean = |pack: &str, series: &str, years: std::ops::RangeInclusive<i32>| {
        let s = catalog.get(pack, Profile::Open).unwrap().series(series).unwrap();
        let n = years.clone().count() as f64;
        let per_country: Vec<f64> =
            out.iter().map(|r| sum(&years.clone().map(|y| s.get(r, y).unwrap()).collect::<Vec<_>>()) / n).collect();
        sum(&per_country)
    };
    let land_use = (mean("gcb_land_use_2026", "luc_blue", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_oscar", 2020..=2024)
        + mean("gcb_land_use_2026", "luc_luce", 2020..=2024))
        / 3.0;
    let expected = [
        ("other_fossil", 1.725e9 + mean("gcb_co2_2026", "co2", 2015..=2024)),
        ("land_use_rest", 3.3e7 + land_use),
        ("ch4_rest", 7.55e6 + mean("primap_gases_2024", "ch4", 2019..=2023)),
        ("n2o_rest", 2.69e5 + mean("primap_gases_2024", "n2o", 2019..=2023)),
        ("fgases_rest", 3.26e7 + mean("primap_gases_2024", "fgases", 2019..=2023)),
        ("so2_rest", 5.55e6 + mean("ceds_so2_2025", "so2", 2023..=2023)),
    ];
    for (name, x) in expected {
        assert!((value(name) - x).abs() <= 0.005 * x, "{name}: {} against {x}", value(name));
    }
}

#[test]
fn on_the_reference_the_methane_is_that_of_the_climate_model() {
    let (coupled, climate) = (run(COUPLED, ""), run(CLIMATE, ""));
    let (mine, theirs) = (labels(&coupled, "co2.ch4"), labels(&climate, "co2.ch4"));
    for (a, b) in coupled.frames.iter().zip(&climate.frames) {
        assert_eq!(a.year, b.year);
        assert!(a.values["livestock.livestock_ch4"].iter().all(|x| x.to_bits() == 0.0f64.to_bits()), "{}", a.year);
        for (i, r) in mine.iter().enumerate() {
            let j = theirs.iter().position(|x| x == r).unwrap();
            for id in ["co2.ch4", "co2.gases_we"] {
                assert_eq!(a.values[id][i].to_bits(), b.values[id][j].to_bits(), "{id} {r} {}", a.year);
            }
        }
    }
}

#[test]
fn the_methane_is_the_reference_plus_the_meat_beyond_it() {
    let (base, diet) = (run(COUPLED, ""), run(COUPLED, &livestock("diet_change", -0.02)));
    let people = &diet.frames[0].values["population_ages.total"];
    // One methane per kg of meat for all countries: the extra methane over the meat beyond the reference.
    let first = &diet.frames[0].values;
    let per_kg: Vec<f64> = (0..people.len())
        .map(|i| {
            let meat = first["livestock.meat_per_person"][i] - first["livestock.reference_meat_per_person"][i];
            first["livestock.livestock_ch4"][i] / (people[i] * meat)
        })
        .collect();
    for x in &per_kg {
        assert!((x / per_kg[0] - 1.0).abs() < 1e-12, "{x} against {}", per_kg[0]);
    }
    assert!(per_kg[0] > 1e-4 && per_kg[0] < 3e-4, "{} t CH4 per kg of meat", per_kg[0]);
    for (b, d) in base.frames.iter().zip(&diet.frames) {
        for i in 0..d.values["co2.ch4"].len() {
            let expected = (b.values["co2.ch4"][i] + d.values["livestock.livestock_ch4"][i]).max(0.0);
            assert_eq!(d.values["co2.ch4"][i].to_bits(), expected.to_bits(), "{i} {}", d.year);
        }
    }
}

#[test]
fn less_meat_lowers_the_warming_and_more_raises_it() {
    let base = run(COUPLED, "");
    let less = run(COUPLED, &livestock("diet_change", -0.02));
    let more = run(COUPLED, &livestock("diet_change", 0.01));
    let poorer = run(COUPLED, &livestock("growth_factor", 0.0));
    assert!(warming(&less) < warming(&poorer));
    assert!(warming(&poorer) < warming(&base));
    assert!(warming(&base) < warming(&more));
    let extra = |r: &Record| sum(&r.frames.last().unwrap().values["livestock.livestock_ch4"]);
    assert!(extra(&less) < -2e7 && extra(&less) > -5e7, "{}", extra(&less));
}
