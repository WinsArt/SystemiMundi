//! Data packs: the packs shipped in `data/`, region sets in scenarios and licence profiles.

use std::collections::BTreeMap;
use std::path::Path;

use systemimundi_core::borders::BordersOfTheTime;
use systemimundi_core::history::HistoricalStates;
use systemimundi_core::{
    Catalog, Context, DataPack, Declaration, EngineError, Module, ModuleRegistry, Profile, Scenario,
};

/// A module that does nothing; scenarios need at least one.
struct Noop;
impl Module for Noop {
    fn id(&self) -> &str {
        "noop"
    }
    fn declare(&self) -> Declaration {
        Declaration::default()
    }
    fn step(&mut self, _ctx: &mut Context) -> Result<(), EngineError> {
        Ok(())
    }
}

fn shipped() -> Catalog {
    Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).unwrap()
}

/// A small pack with a region set; `commercial = false` stands for an NC licence.
fn region_pack(id: &str, commercial: bool) -> DataPack {
    let toml = format!(
        "id = '{id}'\ntitle = 'Test regions'\nsource = 'invented'\nretrieved = '2026-12-04'\n\
         license = 'CC-BY-NC-4.0'\ncommercial = {commercial}\nshare_alike = false\nattribution = 'Test'\n"
    );
    let mut files = BTreeMap::new();
    files.insert("LICENSE".to_string(), "CC-BY-NC-4.0".to_string());
    files.insert("regions.csv".to_string(), "id,name\nPOL,Poland\nDEU,Germany\n".to_string());
    DataPack::from_texts(&toml, files).unwrap()
}

#[test]
fn shipped_packs_load_and_historical_states_are_valid() {
    let catalog = shipped();
    let pack = catalog.get("historical_states", Profile::Commercial).unwrap();
    assert_eq!(pack.meta.license, "CC-BY-4.0");
    let table = HistoricalStates::from_pack(pack).unwrap();
    assert_eq!(table.first_year, 1990);
    // End-of-year rule on the real table.
    let ids = |year| table.active_in(year).unwrap().iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    assert!(ids(1990).contains(&"SUN".to_string()));
    assert!(!ids(1991).contains(&"SUN".to_string()));
    assert!(ids(1992).contains(&"CSK".to_string()));
    assert!(!ids(1993).contains(&"CSK".to_string()));
    assert_eq!(ids(2011), Vec::<String>::new());
}

#[test]
fn scenario_reads_region_set_and_lists_the_pack() {
    let mut catalog = Catalog::new();
    catalog.add(region_pack("test_regions", false)).unwrap();
    let text = "format_version = 1\nname = 'x'\nseed = 1\nyears = 1\n[modules.noop]\n[regions]\nset = 'test_regions'\n";
    let mut registry = ModuleRegistry::new();
    registry.register("noop", |_| Ok(Box::new(Noop)));

    let scenario = Scenario::from_toml(text).unwrap();
    let engine = scenario.build_engine_with_data(&registry, &catalog).unwrap();
    assert_eq!(engine.data_sources().len(), 1);
    assert_eq!(engine.data_sources()[0].id, "test_regions");
    let report = scenario.run_report_with_data(&registry, &catalog).unwrap();
    assert_eq!(report["data"][0]["id"], "test_regions");

    // The NC pack is refused in the commercial profile – with an error, not skipped.
    let commercial = Scenario::from_toml(&format!("profile = 'commercial'\n{text}")).unwrap();
    let message = commercial.build_engine_with_data(&registry, &catalog).err().unwrap().to_string();
    assert!(message.contains("commercial"), "{message}");

    // Unknown set, and set together with ids.
    assert!(
        Scenario::from_toml(&text.replace("test_regions", "nope"))
            .unwrap()
            .build_engine_with_data(&registry, &catalog)
            .is_err()
    );
    let both = format!("{text}ids = ['DEU']\n");
    assert!(Scenario::from_toml(&both).unwrap().build_engine_with_data(&registry, &catalog).is_err());
}

#[test]
fn countries_and_population_packs_fit_together() {
    let catalog = shipped();
    let countries = catalog.region_set("countries", Profile::Commercial).unwrap();
    assert_eq!(countries.len(), 237);
    let mut sorted = countries.clone();
    sorted.sort();
    assert_eq!(sorted, countries, "region ids are sorted");

    let population = catalog.get("un_wpp_2024_population", Profile::Commercial).unwrap().series("population").unwrap();
    assert_eq!(population.unit, "people");
    // Every country has a value for every year 1950..=2100, and nothing else is in the file.
    assert_eq!(population.values.len(), 237 * 151);
    for id in &countries {
        for year in [1950, 1990, 2023, 2100] {
            assert!(population.get(id, year).unwrap() > 0.0, "{id} {year}");
        }
    }
    // Spot check against the UN file: Germany on 1 Jan 1991 = 80 039.898 thousand.
    assert_eq!(population.get("DEU", 1990).unwrap(), 80_039_898.0);

    // Every outline of the world map belongs to a unit of the country list, at most once.
    let map = catalog.get("natural_earth_map", Profile::Commercial).unwrap().table("shapes.csv").unwrap();
    let ids: Vec<&String> = map.rows.iter().map(|r| &r[0]).collect();
    assert!(ids.iter().all(|id| countries.contains(id)));
    assert!(ids.len() >= 230, "only {} outlines", ids.len());
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());

    // Every member of a historical state is a unit of the country list.
    let table = HistoricalStates::from_pack(catalog.get("historical_states", Profile::Commercial).unwrap()).unwrap();
    for state in &table.states {
        for m in &state.members {
            assert!(countries.contains(m), "{}: '{m}' is not in the country list", state.id);
        }
        assert!(state.checked, "{} is not checked", state.id);
    }
    // Gleditsch-Ward dates: Macedonia was independent at the end of 1991, Slovenia not yet.
    let units = table.units_in(1991, &countries).unwrap();
    let yugoslavia = units.iter().find(|u| u.id == "YUG_1991").unwrap();
    assert!(yugoslavia.members.contains(&"SVN".to_string()) && !yugoslavia.members.contains(&"MKD".to_string()));
}

#[test]
fn borders_of_the_time_fit_the_country_list_and_stay_out_of_commercial() {
    let catalog = shipped();
    // CC BY-NC-SA: never in the profile `commercial`.
    assert!(catalog.get("cshapes_2_0", Profile::Commercial).is_err());
    let pack = catalog.get("cshapes_2_0", Profile::Open).unwrap();
    let borders = BordersOfTheTime::from_pack(pack).unwrap();
    assert_eq!((borders.coverage.first_year, borders.coverage.last_year), (1950, 1989));
    let countries = catalog.region_set("countries", Profile::Open).unwrap();
    for record in &borders.records {
        for m in record.members.iter().chain(&record.parts) {
            assert!(countries.contains(m), "{}: '{m}' is not in the country list", record.id);
        }
    }
    // 1980: Germany is shown as the FRG (whole of DEU, not exact); the GDR has no separate data.
    let values = vec![1.0; countries.len()];
    let units = borders.sums_in(1980, &countries, &values).unwrap();
    let frg = units.iter().find(|u| u.name == "German Federal Republic").unwrap();
    assert_eq!((frg.members.clone(), frg.exact), (vec!["DEU".to_string()], false));
    let gdr = units.iter().find(|u| u.name == "German Democratic Republic").unwrap();
    assert_eq!(gdr.value, None);
    // Every present-day unit is counted exactly once.
    let counted: usize = units.iter().map(|u| u.members.len()).sum();
    assert_eq!(counted, countries.len());
    let soviet = units.iter().find(|u| u.name == "Russia (Soviet Union)").unwrap();
    assert_eq!(soviet.value, Some(soviet.members.len() as f64));
}
