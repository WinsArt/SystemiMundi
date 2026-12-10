//! Forests and climate coupled (docs/forest_climate.md): the forest area changes the CO2 from land use. The region
//! set is the CO2 countries with forest data; the rests outside them agree with the packs; on the trend the CO2 of
//! the forest is exactly 0 and the land use of every country that of scenarios/climate_co2.toml bit for bit; the
//! land use is that of the trend plus the CO2 of the forest bit for bit; doubling the trend and stopping it change
//! the CO2 of the first year by the same amount in opposite directions; less clearing and new forest lower the
//! warming, more clearing raises it.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/forest_climate.toml");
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

fn forest(name: &str, value: f64) -> String {
    format!("[modules.stock_flow.forest.constants.{name}]\nvalue = {value:?}\n")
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
fn the_regions_are_the_co2_countries_with_forest_data() {
    let catalog = catalog();
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    let forest = catalog.region_set("wdi_forest_2026", Profile::Open).unwrap();
    let expected: Vec<String> = co2.into_iter().filter(|id| forest.contains(id)).collect();
    assert_eq!(expected.len(), 171);
    assert_eq!(ids(), expected);
    assert_eq!(left_out(&catalog), ["BEL", "HKG", "LUX", "MAC", "NRU", "SDN"]);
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
fn on_the_trend_the_land_use_is_that_of_the_climate_model() {
    let (coupled, climate) = (run(COUPLED, ""), run(CLIMATE, ""));
    let (mine, theirs) = (labels(&coupled, "co2.land_use"), labels(&climate, "co2.land_use"));
    for (a, b) in coupled.frames.iter().zip(&climate.frames) {
        assert_eq!(a.year, b.year);
        assert!(a.values["forest.forest_land_use"].iter().all(|x| x.to_bits() == 0.0f64.to_bits()), "{}", a.year);
        for (i, r) in mine.iter().enumerate() {
            let j = theirs.iter().position(|x| x == r).unwrap();
            assert_eq!(a.values["co2.land_use"][i].to_bits(), b.values["co2.land_use"][j].to_bits(), "{r} {}", a.year);
        }
    }
    // The rests are rounded, so the warming agrees only closely with that of the 177 countries.
    assert!((warming(&coupled) - warming(&climate)).abs() < 0.001);
}

#[test]
fn the_land_use_is_the_trend_plus_the_forest() {
    let (base, stop) = (run(COUPLED, ""), run(COUPLED, &forest("change_factor", 0.0)));
    for (b, s) in base.frames.iter().zip(&stop.frames) {
        for i in 0..s.values["co2.land_use"].len() {
            let expected = b.values["co2.land_use"][i] + s.values["forest.forest_land_use"][i];
            assert_eq!(s.values["co2.land_use"][i].to_bits(), expected.to_bits(), "{i} {}", s.year);
        }
    }
}

#[test]
fn doubling_and_stopping_the_trend_are_opposite_in_the_first_year() {
    // In the first year no forest is young yet: the CO2 is only that of the cleared forest, the carbon per hectare
    // times the change against the trend, the same amount with factor 0 and 2.
    let (stop, double) = (run(COUPLED, &forest("change_factor", 0.0)), run(COUPLED, &forest("change_factor", 2.0)));
    let (s, d) = (&stop.frames[0].values["forest.forest_land_use"], &double.frames[0].values["forest.forest_land_use"]);
    for (i, r) in labels(&stop, "forest.forest_land_use").iter().enumerate() {
        assert!(s[i] == -d[i], "{r}: {} against {}", s[i], d[i]);
    }
    assert!(sum(s) < -1e9, "stopping the clearing saves more than 1 Gt CO2 in the first year: {}", sum(s));
}

#[test]
fn less_clearing_and_new_forest_lower_the_warming() {
    let base = run(COUPLED, "");
    let stop = run(COUPLED, &forest("change_factor", 0.0));
    let plant = run(COUPLED, &forest("planting", 0.002));
    let double = run(COUPLED, &forest("change_factor", 2.0));
    assert!(warming(&plant) < warming(&stop));
    assert!(warming(&stop) < warming(&base));
    assert!(warming(&base) < warming(&double));
    // New forest only takes up: its CO2 is never above 0 in any country.
    for f in &plant.frames {
        assert!(f.values["forest.forest_land_use"].iter().all(|x| *x <= 0.0), "{}", f.year);
    }
}
