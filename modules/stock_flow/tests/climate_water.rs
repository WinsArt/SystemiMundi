//! Climate and water coupled (docs/climate_water.md): the water model reads the warming of the CO2 model
//! of the same year; every degree above 2024 changes the renewable water of a country through its
//! precipitation (CMIP6 pattern per degree) and the evaporation of its own warming, and the water stress
//! of 2022 follows. The region set is right, the water factor and the stress are recalculated bit for bit
//! from the packs, and without any sensitivity the stress stays that of the data. The mean drought index
//! SPEI-12 moves with the warming above that of 1995-2014, and the chance of a drought year follows.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const COUPLED: &str = include_str!("../../../scenarios/water_climate.toml");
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

fn ids(file: &str) -> Vec<String> {
    file.lines().skip(1).map(|l| l.split(',').next().unwrap().to_string()).collect()
}

#[test]
fn the_regions_are_the_co2_countries_with_water_data() {
    let catalog = catalog();
    let water = ids(catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let climate = ids(catalog.get("cckp_cmip6_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let co2 = ids(catalog.get("gcb_co2_2026", Profile::Open).unwrap().file("regions.csv").unwrap());
    let expected: Vec<String> = co2.into_iter().filter(|id| water.contains(id) && climate.contains(id)).collect();
    let scenario: toml::Table = toml::from_str(COUPLED).unwrap();
    let ids: Vec<String> =
        scenario["regions"]["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    assert_eq!(ids.len(), 152);
    assert_eq!(ids, expected);
}

#[test]
fn the_water_changes_with_the_warming_of_the_same_year() {
    let record = run(COUPLED, "");
    let catalog = catalog();
    let stress = catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap().series("water_stress").unwrap();
    let pattern = catalog.get("cckp_cmip6_2026", Profile::Open).unwrap();
    let (rain, local) = (pattern.series("pr_per_k").unwrap(), pattern.series("tas_per_k").unwrap());
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.water_factor").unwrap().labels;
    assert_eq!(labels.len(), 152);
    // Per degree: 2 x the precipitation change - 4 % x the country's own warming (same order as the file).
    let per_k: Vec<f64> =
        labels.iter().map(|r| 2.0 * rain.get(r, 2014).unwrap() + -0.04 * local.get(r, 2014).unwrap()).collect();
    for f in &record.frames {
        let warming = f.values["co2.warming"][0];
        for (i, r) in labels.iter().enumerate() {
            let factor = f64::max(0.0, 1.0 + per_k[i] * (warming - 1.36));
            assert_eq!(f.values["freshwater.water_factor"][i].to_bits(), factor.to_bits(), "{r} {}", f.year);
            let s = stress.get(r, 2022).unwrap() * f.values["freshwater.withdrawal_factor"][i] / factor;
            assert_eq!(f.values["freshwater.water_stress"][i].to_bits(), s.to_bits(), "{r} {}", f.year);
        }
    }
    // Spain and Morocco get drier, India wetter; most countries lose water.
    let last = record.frames.last().unwrap();
    let of = |id: &str| last.values["freshwater.water_factor"][labels.iter().position(|l| l == id).unwrap()];
    assert!(of("ESP") < 0.95 && of("MAR") < 0.95 && of("IND") > 1.0, "{} {} {}", of("ESP"), of("MAR"), of("IND"));
    let drier = last.values["freshwater.water_factor"].iter().filter(|x| **x < 1.0).count();
    assert!(drier > 76, "{drier}");
    // The warming is close to that of the climate scenario with all 177 countries.
    let climate = run(CLIMATE, "");
    let (a, b) = (last.values["co2.warming"][0], climate.frames.last().unwrap().values["co2.warming"][0]);
    assert!((a - b).abs() < 0.01, "{a} vs {b}");
}

#[test]
fn the_withdrawal_grows_with_people_and_gdp_and_saves_one_percent_a_year() {
    let record = run(COUPLED, "");
    let catalog = catalog();
    let sectors = catalog.get("wdi_water_sectors_2026", Profile::Open).unwrap();
    let share = |series: &str, r: &str| sectors.series(series).unwrap().get(r, 2022).unwrap();
    let gdp = catalog.get("wdi_gdp_2026", Profile::Open).unwrap().series("gdp").unwrap();
    let people = catalog.get("un_wpp_2024_population", Profile::Open).unwrap().series("population").unwrap();
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.withdrawal_factor").unwrap().labels;
    // Efficiency: 1 in 2024, 1 % less every year (stock and flow as the engine computes them).
    let mut level = 1.0_f64;
    for f in &record.frames {
        let saving = -0.01 * level;
        let efficiency = level + saving * 1.0;
        for (i, r) in labels.iter().enumerate() {
            let (a, n, d) = (share("water_agriculture", r), share("water_industry", r), share("water_domestic", r));
            // Same order as the formula: share * GDP / GDP of 2022 * efficiency.
            let industry = n * f.values["co2.gdp"][i] / gdp.get(r, 2022).unwrap() * efficiency;
            let domestic = d * f.values["population_ages.total"][i] / people.get(r, 2022).unwrap() * efficiency;
            let factor = 1.0 + 1.0 * ((a + industry + domestic) / (a + n + d) - 1.0);
            assert_eq!(f.values["freshwater.withdrawal_factor"][i].to_bits(), factor.to_bits(), "{r} {}", f.year);
        }
        level = f64::max(0.0, level + saving * 1.0);
    }
    // Germany uses less water in 2050 (few more people, saving faster than growth), Nigeria more.
    let last = record.frames.last().unwrap();
    let of = |id: &str| last.values["freshwater.withdrawal_factor"][labels.iter().position(|l| l == id).unwrap()];
    assert!(of("DEU") < 0.9 && of("NGA") > 1.05, "{} {}", of("DEU"), of("NGA"));
}

#[test]
fn without_any_sensitivity_the_water_stress_is_that_of_the_data() {
    let none = "[modules.stock_flow.freshwater.constants.runoff_elasticity]\nvalue = 0.0\n\
                [modules.stock_flow.freshwater.constants.runoff_heat]\nvalue = 0.0\n\
                [modules.stock_flow.freshwater.constants.withdrawal_growth]\nvalue = 0.0\n";
    let record = run(COUPLED, none);
    let stress = catalog().get("wdi_water_sectors_2026", Profile::Open).unwrap().series("water_stress").unwrap();
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.water_stress").unwrap().labels;
    for f in &record.frames {
        for (i, r) in labels.iter().enumerate() {
            assert_eq!(f.values["freshwater.water_stress"][i].to_bits(), stress.get(r, 2022).unwrap().to_bits());
        }
    }
}

#[test]
fn the_chance_of_a_drought_year_follows_the_mean_drought_index() {
    let record = run(COUPLED, "");
    let catalog = catalog();
    let pattern = catalog.get("cckp_cmip6_2026", Profile::Open).unwrap();
    let (start, per_k) = (pattern.series("spei_start").unwrap(), pattern.series("spei_per_k").unwrap());
    let labels = &record.variables.iter().find(|v| v.id == "freshwater.drought_chance").unwrap().labels;
    assert_eq!(labels.len(), 152);
    for f in &record.frames {
        let warming = f.values["co2.warming"][0];
        for (i, r) in labels.iter().enumerate() {
            // Mean SPEI-12 of 1995-2014 plus the change per degree above the 0.85 K of that period.
            let mean = start.get(r, 2014).unwrap() + per_k.get(r, 2014).unwrap() * (warming - 0.85);
            assert_eq!(f.values["freshwater.spei_mean"][i].to_bits(), mean.to_bits(), "{r} {}", f.year);
            // Share of a normal distribution (spread 1) at or below -1, as a logistic curve.
            let chance = 1.0 / (1.0 + libm::exp(1.702 * (mean - -1.0) / 1.0));
            assert_eq!(f.values["freshwater.drought_chance"][i].to_bits(), chance.to_bits(), "{r} {}", f.year);
            // Change against the chance at the warming of 2024 (1.36 K).
            let mean_start = start.get(r, 2014).unwrap() + per_k.get(r, 2014).unwrap() * (1.36 - 0.85);
            let change = chance - 1.0 / (1.0 + libm::exp(1.702 * (mean_start - -1.0) / 1.0));
            assert_eq!(f.values["freshwater.drought_change"][i].to_bits(), change.to_bits(), "{r} {}", f.year);
        }
    }
    // Morocco and Spain get more drought years, India about as many; most countries get more.
    let (first, last) = (&record.frames[0], record.frames.last().unwrap());
    let of = |f: &systemimundi_core::record::Frame, id: &str| {
        f.values["freshwater.drought_chance"][labels.iter().position(|l| l == id).unwrap()]
    };
    assert!(of(last, "MAR") > of(first, "MAR") + 0.2 && of(last, "ESP") > of(first, "ESP") + 0.1);
    assert!((of(last, "IND") - of(first, "IND")).abs() < 0.02, "{} {}", of(first, "IND"), of(last, "IND"));
    let more = (0..labels.len())
        .filter(|i| last.values["freshwater.drought_chance"][*i] > first.values["freshwater.drought_chance"][*i])
        .count();
    assert!(more > 100, "{more}");
}

#[test]
fn extreme_droughts_are_rarer_and_the_water_does_not_change() {
    // A mean index of 0 gives the logistic curve at -1: about the 15.9 % of the normal distribution.
    let none = 1.0 / (1.0 + libm::exp(1.702));
    assert!((none - 0.1587).abs() < 0.01, "{none}");
    // Counting only extreme droughts (SPEI-12 at or below -2) lowers the chance in every country and
    // year; the water factor stays bit for bit.
    let moderate = run(COUPLED, "");
    let extreme = run(
        COUPLED,
        "[modules.stock_flow.freshwater.constants.drought_threshold]
value = -2.0
",
    );
    for (a, b) in moderate.frames.iter().zip(&extreme.frames) {
        let (x, y) = (&a.values["freshwater.drought_chance"], &b.values["freshwater.drought_chance"]);
        assert!(x.iter().zip(y).all(|(x, y)| y < x), "{}", a.year);
        let (x, y) = (&a.values["freshwater.water_factor"], &b.values["freshwater.water_factor"]);
        assert!(x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits()), "{}", a.year);
    }
}
