//! Data packs: the packs shipped in `data/`, region sets in scenarios and licence profiles.

use std::collections::BTreeMap;
use std::path::Path;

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
