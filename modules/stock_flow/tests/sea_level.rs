//! Sea level (docs/sea_level.md): the global mean sea level rises with the warming of the climate model, and
//! every country has people living 5 metres or less above sea level. The rate, the rise and the people are
//! recalculated bit for bit from the warming and the people the other models wrote; the rise is the same for
//! every country; an extra loss of the ice sheets raises it and leaves the climate untouched.

use std::path::Path;

use systemimundi_core::{Catalog, ModuleRegistry, Profile, Record, Scenario};

const SEA: &str = include_str!("../../../scenarios/climate_sea_level.toml");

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
    let mut engine = load(SEA, overrides).build_engine_with_data(&registry(), &catalog()).unwrap();
    engine.run_to_end().unwrap();
    engine.record().clone()
}

fn labels<'a>(record: &'a Record, id: &str) -> &'a [String] {
    &record.variables.iter().find(|v| v.id == id).unwrap().labels
}

#[test]
fn rise_and_people_bit_for_bit() {
    let ice = 0.004;
    let record = run("[modules.stock_flow.sea.constants.ice_extra]
value = 0.004
");
    let catalog = catalog();
    let coast = catalog.get("wdi_coast_2026", Profile::Open).unwrap().series("low_people").unwrap();
    let regions = labels(&record, "sea.low_people");
    assert_eq!(regions, labels(&record, "co2.warming"));
    for (i, r) in regions.iter().enumerate() {
        let share = coast.get(r, 2015).unwrap();
        // Same operations and order as models/sea_level.toml.
        let mut level = 0.0;
        for f in &record.frames {
            let v = |id: &str| f.values[id][i];
            let rate = 0.003358 * (v("co2.warming") - -0.0758) + ice;
            let rise = level + rate * 1.0;
            assert_eq!(v("sea.rise_rate").to_bits(), rate.to_bits(), "{r} {}", f.year);
            assert_eq!(v("sea.sea_rise").to_bits(), rise.to_bits(), "{r} {}", f.year);
            assert_eq!(v("sea.sea_rise_1993").to_bits(), (0.1013 + rise).to_bits(), "{r} {}", f.year);
            let people = share / 100.0 * v("population_ages.total");
            assert_eq!(v("sea.low_people").to_bits(), people.to_bits(), "{r} {}", f.year);
            // The sea level is the same for every country.
            assert_eq!(v("sea.sea_rise").to_bits(), f.values["sea.sea_rise"][0].to_bits(), "{r} {}", f.year);
            level += rate;
        }
    }
}

#[test]
fn faster_ice_loss_raises_the_sea_and_leaves_the_climate_alone() {
    let (base, fast) = (
        run(""),
        run("[modules.stock_flow.sea.constants.ice_extra]
value = 0.005
"),
    );
    let (b, f) = (base.frames.last().unwrap(), fast.frames.last().unwrap());
    assert_eq!(base.frames[0].year, 2025);
    assert_eq!(b.year, 2050);
    // 26 years with 5 mm more each year (summed year by year, so equal up to rounding in the last digits).
    let extra = f.values["sea.sea_rise"][0] - b.values["sea.sea_rise"][0];
    assert!((extra - 26.0 * 0.005).abs() < 1e-12, "{extra}");
    assert_eq!(b.values["co2.warming"], f.values["co2.warming"]);
    assert_eq!(b.values["sea.low_people"], f.values["sea.low_people"]);
    // The rise grows every year while the world warms above t0.
    for w in base.frames.windows(2) {
        assert!(w[1].values["sea.sea_rise"][0] > w[0].values["sea.sea_rise"][0]);
    }
}
