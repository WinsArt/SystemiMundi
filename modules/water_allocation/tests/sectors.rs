//! Groups and water of real countries from the pack wdi_water_sectors_2026
//! (docs/formulas/water_sectors.md): the formulas by hand, the override text, the example scenario.

use std::path::Path;

use systemimundi_core::{Catalog, DataPack, Profile, Scenario};
use systemimundi_water_allocation as water;

fn catalog() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

fn pack(catalog: &Catalog) -> &DataPack {
    catalog.get(water::SECTOR_PACK, Profile::Open).unwrap()
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn egypt_by_hand() {
    let catalog = catalog();
    let s = water::sector_setup(pack(&catalog), "EGY", 2022).unwrap();
    // The published values of the row "EGY,2022" of sectors.csv.
    let (agri, ind, dom, stress) = (79.16129032, 6.967741936, 13.87096774, 141.1657559);
    let total = agri + ind + dom;
    let names: Vec<&str> = s.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Agriculture", "Industry", "Households"]);
    assert_eq!(s.groups[0].need, 100.0 * agri / total);
    assert_eq!(s.groups[1].need, 100.0 * ind / total);
    assert_eq!(s.groups[2].need, 100.0 * dom / total);
    assert_eq!(s.groups[0].pop, 18.9342357113841);
    assert_eq!(s.groups[1].pop, 28.6423937858317);
    assert_eq!(s.groups[2].pop, 52.4233638964086);
    assert_eq!(s.mean, 100.0 * 100.0 / stress);
    assert_eq!(s.spread, water::SPREAD_SHARE * s.mean);
    assert_eq!(s.water_stress_percent, stress);
    assert_eq!(s.sectors.mean, s.mean);
    assert_eq!(s.sectors.source, pack(&catalog).meta.attribution);
    // Egypt withdraws more than its renewable water: less than 100 units for a demand of 100.
    assert!(s.mean < 100.0);
}

#[test]
fn the_override_text_gives_the_same_numbers() {
    let catalog = catalog();
    for region in ["EGY", "DEU", "IND", "SAU", "BRA"] {
        let s = water::sector_setup(pack(&catalog), region, 2022).unwrap();
        let base = std::fs::read_to_string(root().join("scenarios/water_reference.toml")).unwrap();
        let overrides: toml::Table = toml::from_str(&s.overrides).unwrap();
        let scenario = Scenario::from_toml_with_overrides(&base, &overrides).unwrap();
        let config: water::WaterConfig = systemimundi_core::scenario::parse_config(
            water::MODULE_ID,
            scenario.modules.get(water::MODULE_ID).unwrap(),
        )
        .unwrap();
        assert_eq!(config.groups, s.groups, "{region}");
        assert_eq!(config.params.mean, s.mean, "{region}");
        assert_eq!(config.params.spread, s.spread, "{region}");
        assert_eq!(config.sectors.as_ref(), Some(&s.sectors), "{region}");
    }
}

#[test]
fn every_country_of_the_region_set_gives_groups() {
    let catalog = catalog();
    let regions = catalog.region_set(water::SECTOR_PACK, Profile::Open).unwrap();
    assert_eq!(regions.len(), 166);
    for region in &regions {
        let s = water::sector_setup(pack(&catalog), region, water::SECTOR_YEAR).unwrap();
        let need: f64 = s.groups.iter().map(|g| g.need).sum();
        let pop: f64 = s.groups.iter().map(|g| g.pop).sum();
        assert!((need - 100.0).abs() < 1e-9, "{region}: demand adds up to {need}");
        assert!((pop - 100.0).abs() < 0.01, "{region}: employment adds up to {pop}");
        assert!(s.mean.is_finite() && s.mean > 0.0, "{region}: mean {}", s.mean);
    }
}

#[test]
fn unknown_country_or_year_is_an_error() {
    let catalog = catalog();
    let e = water::sector_setup(pack(&catalog), "XYZ", 2022).unwrap_err().to_string();
    assert!(e.contains("no value for region 'XYZ' in 2022"), "{e}");
    let e = water::sector_setup(pack(&catalog), "EGY", 1990).unwrap_err().to_string();
    assert!(e.contains("in 1990"), "{e}");
}

#[test]
fn the_example_scenario_is_what_the_command_makes() {
    // scenarios/water_sectors_egypt.toml was written with `water-sectors --region EGY --overrides`.
    let catalog = catalog();
    let s = water::sector_setup(pack(&catalog), "EGY", 2022).unwrap();
    let text = std::fs::read_to_string(root().join("scenarios/water_sectors_egypt.toml")).unwrap();
    let scenario = Scenario::from_toml(&text).unwrap();
    let config: water::WaterConfig =
        systemimundi_core::scenario::parse_config(water::MODULE_ID, scenario.modules.get(water::MODULE_ID).unwrap())
            .unwrap();
    assert_eq!(config.groups, s.groups);
    assert_eq!(config.params.mean, s.mean);
    assert_eq!(config.params.spread, s.spread);
    assert_eq!(config.sectors, Some(s.sectors));
}

#[test]
fn assumptions_name_the_data_and_ranges_follow_it() {
    let text = std::fs::read_to_string(root().join("scenarios/water_sectors_egypt.toml")).unwrap();
    let scenario = Scenario::from_toml(&text).unwrap();
    let config: water::WaterConfig =
        systemimundi_core::scenario::parse_config(water::MODULE_ID, scenario.modules.get(water::MODULE_ID).unwrap())
            .unwrap();
    let mean = config.sectors.as_ref().unwrap().mean;
    let list = water::sweepable(&config).unwrap();
    let get = |name: &str| list.iter().find(|p| p.name == name).unwrap();
    assert_eq!(get("mean").range, (0.5 * mean, 1.5 * mean));
    assert_eq!(get("spread").range, (0.0, 0.6 * mean));
    let module = water::WaterAllocation::new(config).unwrap();
    use systemimundi_core::Module;
    let assumptions = module.assumptions();
    let source = |id: &str| assumptions.iter().find(|a| a.id == id).unwrap().source.clone();
    assert!(source("water_allocation.mean").contains("Values of EGY in 2022"));
    assert!(source("water_allocation.group.Agriculture.need").contains("FAO AQUASTAT"));
    assert!(source("water_allocation.drought").starts_with("invented"));
}

#[test]
fn the_year_a_value_was_last_reported() {
    let catalog = catalog();
    let pack = pack(&catalog);
    // sectors.csv: Egypt's withdrawal shares and water stress change from 2016 to 2017 and then stay
    // the same until 2022.
    let egypt = water::sector_setup(pack, "EGY", 2022).unwrap();
    assert_eq!((egypt.withdrawal_since, egypt.withdrawal_since_or_earlier), (2017, false));
    assert_eq!((egypt.water_stress_since, egypt.water_stress_since_or_earlier), (2017, false));
    // Pakistan: the shares of 2008 are repeated until 2022; the water stress is new in 2022.
    let pakistan = water::sector_setup(pack, "PAK", 2022).unwrap();
    assert_eq!((pakistan.withdrawal_since, pakistan.withdrawal_since_or_earlier), (2008, false));
    assert_eq!((pakistan.water_stress_since, pakistan.water_stress_since_or_earlier), (2022, false));
    // 2022 − 2017 = 5 years: Egypt's values are not old; Pakistan's shares (14 years) are.
    assert!(!egypt.withdrawal_old && !egypt.water_stress_old);
    assert!(pakistan.withdrawal_old && !pakistan.water_stress_old);
    assert_eq!(water::OLD_AFTER_YEARS, 10);
    // Asked for 2010, Pakistan's shares are still those of 2008.
    assert_eq!(water::sector_setup(pack, "PAK", 2010).unwrap().withdrawal_since, 2008);
    // No country's value is newer than the year asked for, and none older than the first year of data.
    for region in catalog.region_set(water::SECTOR_PACK, Profile::Open).unwrap() {
        let s = water::sector_setup(pack, &region, 2022).unwrap();
        assert!((2000..=2022).contains(&s.withdrawal_since), "{region}");
        assert!((2000..=2022).contains(&s.water_stress_since), "{region}");
    }
}
