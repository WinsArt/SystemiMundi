//! The world model (docs/world_model.md): nine models in one run. The region set is the countries with at
//! least 1 million people; gaps in their data are filled from the pack `world_estimates` and nowhere else; the rests
//! outside them agree with the packs; without climate damage and on the middle education path the
//! parts give what their own scenarios give; the loops (warming -> GDP, child mortality -> people) act a year later.

use std::path::Path;

use systemimundi_core::num::sum;
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/world_model.toml");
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

fn run(overrides: &str) -> Record {
    let mut engine = load(COUPLED, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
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

/// Every number of variable `name` in the frame, as bits.
fn bits(r: &Record, frame: usize, name: &str) -> Vec<u64> {
    r.frames[frame].values[name].iter().map(|x| x.to_bits()).collect()
}

fn set(table: &str, name: &str, value: f64) -> String {
    format!("[modules.stock_flow.{table}.constants.{name}]\nvalue = {value:?}\n")
}

/// Sum of all countries in the last year.
fn total(r: &Record, name: &str) -> f64 {
    sum(&r.frames.last().unwrap().values[name])
}

/// The countries with a replacement value in the pack `world_estimates`, and how many values there are.
fn estimated(catalog: &Catalog) -> (Vec<String>, usize) {
    let table = catalog.get("world_estimates", Profile::Open).unwrap().table("values.csv").unwrap();
    let region = table.column("region").unwrap();
    let mut ids: Vec<String> = table.rows.iter().map(|r| r[region].clone()).collect();
    let n = ids.len();
    ids.dedup();
    (ids, n)
}

#[test]
fn the_regions_are_the_countries_with_a_million_people() {
    let catalog = catalog();
    let people = catalog.get("un_wpp_2024_population", Profile::Open).unwrap().series("population").unwrap();
    // Kosovo has no education projection, the emissions of Puerto Rico are counted in the USA.
    let expected: Vec<String> = people
        .values
        .iter()
        .filter(|((id, year), n)| *year == 2024 && **n >= 1e6 && id != "XKX" && id != "PRI")
        .map(|((id, _), _)| id.clone())
        .collect();
    assert_eq!(expected.len(), 159);
    assert_eq!(ids(), expected);
    assert_eq!(catalog.region_set("world_estimates", Profile::Open).unwrap(), expected);
}

#[test]
fn every_estimate_fills_a_gap_and_without_them_the_run_is_an_error() {
    let catalog = catalog();
    let (countries, n) = estimated(&catalog);
    assert_eq!(ids().len() - countries.len(), 107);
    // The engine takes an estimate only where the source has a gap: it used every one of the pack.
    let mut engine = load(COUPLED, "").build_engine_with_data(&registry(), &catalog).unwrap();
    engine.run_to_end().unwrap();
    let summary = engine.summaries()["stock_flow"].clone();
    let used: u64 = summary.as_object().unwrap().values().map(|m| m["estimated_values"].as_u64().unwrap()).sum();
    assert_eq!(used as usize, n);
    // Without the pack a gap is an error, never filled in silently.
    let bare = COUPLED.replace("estimates = \"world_estimates\"\n", "");
    let error = load(&bare, "").build_engine_with_data(&registry(), &catalog).err().unwrap().to_string();
    assert!(error.contains("no value for region"), "{error}");
}

#[test]
fn the_rests_hold_the_countries_left_out() {
    // The rests of the scenario are those of the model files (world minus the 177 countries of gcb_co2_2026)
    // plus those of the 177 left out here, minus the countries here that are not among the 177, rounded to three digits.
    let catalog = catalog();
    let out = left_out(&catalog);
    let co2 = catalog.region_set("gcb_co2_2026", Profile::Open).unwrap();
    let more: Vec<String> = ids().into_iter().filter(|id| !co2.contains(id)).collect();
    assert_eq!((out.len(), more.len()), (33, 15));
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let constants = &scenario["modules"]["stock_flow"]["co2"]["constants"];
    let value = |name: &str| constants[name]["value"].as_float().unwrap();
    let mean = |pack: &str, series: &str, years: std::ops::RangeInclusive<i32>| {
        let s = catalog.get(pack, Profile::Open).unwrap().series(series).unwrap();
        let n = years.clone().count() as f64;
        let total = |r: &String| sum(&years.clone().map(|y| s.get(r, y).unwrap()).collect::<Vec<_>>()) / n;
        // Taiwan and Palestine lack some of these series; what is not published was not in the difference either.
        let known = |r: &&String| years.clone().all(|y| s.get(r, y).is_ok());
        let minus: Vec<f64> = more.iter().filter(known).map(total).collect();
        sum(&out.iter().map(total).collect::<Vec<_>>()) - sum(&minus)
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
fn without_damage_the_people_are_those_of_the_un_projection_and_the_gdp_that_of_the_growth_model() {
    let world = run(&set("economy", "damage_coefficient", 0.0));
    let engine = load(ECONOMY, "").build_engine_with_data(&registry(), &catalog());
    let mut engine = engine.unwrap();
    engine.run_to_end().unwrap();
    let alone = engine.record();
    let labels = &alone.variables.iter().find(|v| v.id == "economy.gdp").unwrap().labels;
    // The countries of both scenarios without estimates.
    let (estimated, _) = estimated(&catalog());
    let pairs: Vec<(usize, usize)> = ids()
        .iter()
        .enumerate()
        .filter(|(_, id)| !estimated.contains(id))
        .filter_map(|(i, id)| labels.iter().position(|l| l == id).map(|k| (i, k)))
        .collect();
    assert!(pairs.len() > 90, "{}", pairs.len());
    for frame in 0..world.frames.len() {
        assert!(world.frames[frame].values["health.child_death_change"].iter().all(|x| *x == 0.0));
        for name in ["economy.gdp", "population_ages.total"] {
            let all = bits(alone, frame, name);
            let own = bits(&world, frame, name);
            assert!(pairs.iter().all(|(i, k)| own[*i] == all[*k]), "{name} in frame {frame}");
        }
    }
}

#[test]
fn the_loops_act_a_year_later() {
    let (none, file) = (run(&set("economy", "damage_coefficient", 0.0)), run(""));
    // Warming -> GDP: the first year is the same, the second has a damage in every country.
    assert_eq!(bits(&none, 0, "economy.gdp"), bits(&file, 0, "economy.gdp"));
    for (a, b) in none.frames[1].values["economy.gdp"].iter().zip(&file.frames[1].values["economy.gdp"]) {
        assert!(b < a);
    }
    // GDP -> child mortality in the same year -> people the year after.
    assert_eq!(bits(&none, 1, "population_ages.total"), bits(&file, 1, "population_ages.total"));
    assert!(
        sum(&file.frames[2].values["population_ages.total"]) < sum(&none.frames[2].values["population_ages.total"])
    );
}

#[test]
fn hunger_raises_child_mortality_only_when_switched_on() {
    let bad = set("cereals", "harvest_factor", 0.8);
    let on = set("cereals", "food_link", 1.0);
    let (file, short, hungry) = (run(""), run(&bad), run(&format!("{bad}{on}")));
    // Off: the change is exactly 0, however little food there is.
    assert!(short.frames.iter().all(|f| f.values["cereals.food_mortality"].iter().all(|x| x.to_bits() == 0)));
    // On: every country is recalculated bit for bit from its food, up to 2940 kcal.
    let means = catalog();
    let pack = means.get("fao_food_balances_2026", Profile::Open).unwrap().series("all_food_kcal").unwrap();
    let kcal = &hungry.frames[0].values["cereals.kcal"];
    let change = &hungry.frames[0].values["cereals.food_mortality"];
    let mut checked = 0;
    for (i, id) in ids().iter().enumerate() {
        let years: Option<Vec<f64>> = (2015..=2024).map(|y| pack.get(id, y).ok()).collect();
        let Some(years) = years else { continue }; // a country with an estimate
        let mean = sum(&years) / 10.0;
        let underweight = -0.0044 * (kcal[i].min(2940.0) - mean.min(2940.0));
        let expected = libm::exp(1.0 * 0.0214 * 0.65 * underweight) - 1.0;
        assert_eq!(change[i].to_bits(), expected.to_bits(), "{id}");
        checked += 1;
    }
    assert!(checked > 100, "{checked}");
    // A fifth less grain: 1 to 5 % more child deaths in the world, not more; the people follow a year later.
    let deaths = |r: &Record| sum(&r.frames[0].values["health.child_deaths"]);
    let more = deaths(&hungry) / deaths(&short) - 1.0;
    assert!((0.01..0.05).contains(&more), "{more}");
    assert_eq!(bits(&hungry, 0, "population_ages.total"), bits(&short, 0, "population_ages.total"));
    assert!(total(&hungry, "population_ages.total") < total(&short, "population_ages.total"));
    // With the harvests of the file the grain is enough: switching on changes the deaths by less than 1 %.
    let calm = deaths(&run(&on)) / deaths(&file) - 1.0;
    assert!(calm.abs() < 0.01, "{calm}");
}

#[test]
fn one_setting_reaches_the_other_parts() {
    let file = run("");
    // Schooling: fewer children die, fewer people are poor, more GDP, but also more CO2.
    let school = run(&set("education", "education_path", 1.0));
    assert!(total(&school, "health.child_mortality") < total(&file, "health.child_mortality"));
    assert!(total(&school, "poverty.poor_people") < total(&file, "poverty.poor_people"));
    assert!(total(&school, "economy.gdp") > total(&file, "economy.gdp"));
    assert!(total(&school, "co2.co2") > total(&file, "co2.co2"));
    // Less CO2 per dollar: less warming, more grain, less poverty.
    let clean = run(&set("co2", "intensity_extra", -0.03));
    let warming = |r: &Record| r.frames.last().unwrap().values["co2.warming"][0];
    assert!(warming(&clean) < warming(&file));
    assert!(total(&clean, "cereals.production") > total(&file, "cereals.production"));
    assert!(total(&clean, "poverty.poor_people") < total(&file, "poverty.poor_people"));
    // More equal incomes: fewer children die, so there are more people.
    let equal = run(&set("poverty", "spread_factor", 0.8));
    assert!(total(&equal, "health.child_mortality") < total(&file, "health.child_mortality"));
    assert!(total(&equal, "population_ages.total") > total(&file, "population_ages.total"));
}
