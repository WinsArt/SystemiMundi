//! Model files with small invented models: hand calculations, the balance of every stock, coupling
//! to other modules, and the errors a model file must give (docs/model_files.md).

use systemimundi_core::{Engine, EngineError, ModuleRegistry, Scenario};

fn registry() -> ModuleRegistry {
    let mut r = ModuleRegistry::new();
    r.register(systemimundi_inputs::MODULE_ID, systemimundi_inputs::factory);
    r.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    r
}

fn build(text: &str) -> Result<Engine, EngineError> {
    Scenario::from_toml(text).map_err(|e| EngineError::module("test", e.to_string()))?.build_engine(&registry())
}

fn run(text: &str) -> Result<Engine, EngineError> {
    let mut engine = build(text)?;
    engine.run_to_end()?;
    Ok(engine)
}

fn values(engine: &Engine, id: &str) -> Vec<Vec<f64>> {
    engine.record().frames.iter().map(|f| f.values[id].clone()).collect()
}

const HEAD: &str = "format_version = 1\nname = \"test\"\nseed = 1\nyears = 3\nstart_year = 2001\n";

/// A reservoir: rain fills it, a share of the water flows out every year.
const RESERVOIR: &str = r#"
[modules.stock_flow.lake]
description = "Invented reservoir"

[modules.stock_flow.lake.constants]
rain = { value = 20.0, unit = "km3/year", range = [0.0, 40.0], source = "invented" }
share = { value = 0.1, unit = "1/year", source = "invented" }
start = { value = 100.0, unit = "km3", source = "invented" }

[modules.stock_flow.lake.flows]
inflow = { unit = "km3/year", formula = "rain" }
outflow = { unit = "km3/year", formula = "share * water" }

[modules.stock_flow.lake.stocks]
water = { unit = "km3", initial = "start", change = "inflow - outflow" }
"#;

#[test]
fn reservoir_by_hand() {
    let engine = run(&format!("{HEAD}{RESERVOIR}")).unwrap();
    // Every year: outflow = 0.1 × water at the start of the year, water = water + 20 − outflow.
    let mut water = 100.0_f64;
    let mut expected = Vec::new();
    for _ in 0..3 {
        let out = 0.1 * water;
        water = water + 20.0 - out;
        expected.push((out, water));
    }
    let (out, w) = (values(&engine, "lake.outflow"), values(&engine, "lake.water"));
    for (k, (o, v)) in expected.iter().enumerate() {
        assert_eq!(out[k][0].to_bits(), o.to_bits());
        assert_eq!(w[k][0].to_bits(), v.to_bits());
    }
    assert_eq!(values(&engine, "lake.inflow"), vec![vec![20.0]; 3]);
    assert_eq!(w[0][0], 110.0);
    // Constants are assumptions with unit, range and source.
    let a = engine.assumptions();
    assert_eq!(a.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["lake.rain", "lake.share", "lake.start"]);
    assert_eq!((a[0].unit.as_str(), a[0].range, a[0].source.as_str()), ("km3/year", Some((0.0, 40.0)), "invented"));
    assert_eq!(engine.summaries()["stock_flow"]["lake"]["stocks_at_end"]["water"], w[2][0]);
}

#[test]
fn every_stock_balances_its_flows() {
    let engine = run(&format!("{HEAD}{RESERVOIR}")).unwrap();
    let (w, i, o) = (values(&engine, "lake.water"), values(&engine, "lake.inflow"), values(&engine, "lake.outflow"));
    let mut before = 100.0;
    for k in 0..3 {
        assert_eq!(w[k][0], before + i[k][0] - o[k][0]);
        before = w[k][0];
    }
}

#[test]
fn a_constant_changes_with_an_override() {
    let overrides: toml::Table = toml::from_str("[modules.stock_flow.lake.constants]\nrain = { value = 0.0 }").unwrap();
    let scenario = Scenario::from_toml_with_overrides(&format!("{HEAD}{RESERVOIR}"), &overrides).unwrap();
    let mut engine = scenario.build_engine(&registry()).unwrap();
    engine.run_to_end().unwrap();
    assert_eq!(values(&engine, "lake.water")[0][0], 90.0);
}

/// Per region, coupled to another module: grain is eaten by the people the inputs module gives.
const GRAIN: &str = r#"
[regions]
ids = ["AAA", "BBB"]

[modules.inputs."population.total"]
unit = "people"
per_region = { AAA = 1000.0, BBB = 10.0 }
source = "invented"

[modules.stock_flow.grain]
per_region = true

[modules.stock_flow.grain.constants]
harvest_per_year = { per_region = { AAA = 200.0, BBB = 1.0 }, unit = "t/year", source = "invented" }
need = { value = 0.25, unit = "t/people/year", source = "invented" }
start = { per_region = { AAA = 50.0, BBB = 4.0 }, unit = "t", source = "invented" }

[modules.stock_flow.grain.reads]
people = { variable = "population.total", unit = "people" }

[modules.stock_flow.grain.auxiliaries]
wanted = { unit = "t/year", formula = "need * people" }
fed_share = { unit = "1", formula = "eaten / wanted", write = true }

[modules.stock_flow.grain.flows]
harvest = { unit = "t/year", formula = "harvest_per_year" }
eaten = { unit = "t/year", formula = "min(wanted, store / dt + harvest)" }

[modules.stock_flow.grain.stocks]
store = { unit = "t", initial = "start", change = "harvest - eaten", nonnegative = true }
"#;

#[test]
fn per_region_model_reads_another_module() {
    let engine = run(&format!("{HEAD}{GRAIN}")).unwrap();
    // AAA: wants 250, has 50 + 200 → eats 250, store 0; then 200 each year, fed 0.8.
    // BBB: wants 2.5, has 4 + 1 → eats 2.5, store 2.5; then 2.5 + 1 → eats 2.5, store 1; then 1 + 1 →
    // eats 2, store 0, fed 0.8.
    assert_eq!(values(&engine, "grain.store"), [vec![0.0, 2.5], vec![0.0, 1.0], vec![0.0, 0.0]]);
    assert_eq!(values(&engine, "grain.eaten"), [vec![250.0, 2.5], vec![200.0, 2.5], vec![200.0, 2.0]]);
    assert_eq!(values(&engine, "grain.fed_share"), [vec![1.0, 1.0], vec![0.8, 1.0], vec![0.8, 0.8]]);
    // Internal auxiliaries are not written.
    assert!(!engine.record().frames[0].values.contains_key("grain.wanted"));
    // Per-region constants are listed per region.
    let ids: Vec<String> = engine.assumptions().iter().map(|a| a.id.clone()).collect();
    assert!(ids.contains(&"grain.start.BBB".to_string()) && ids.contains(&"grain.need".to_string()));
    assert_eq!(engine.summaries()["stock_flow"]["grain"]["clamped_region_years"]["store"], 0);
}

#[test]
fn previous_year_reads_and_clamping() {
    // The stock reads its own module's population of the year before; no stock may go below 0.
    let text = format!(
        "{HEAD}{}",
        r#"
[modules.inputs."population.total"]
unit = "people"
value = 4.0
source = "invented"

[modules.stock_flow.box]
[modules.stock_flow.box.constants]
start = { value = 5.0, unit = "people", source = "invented" }
rate = { value = 1.0, unit = "1/year", source = "invented" }
[modules.stock_flow.box.reads]
people_before = { variable = "population.total", unit = "people", year = "previous" }
[modules.stock_flow.box.flows]
leaving = { unit = "people/year", formula = "rate * people_before" }
[modules.stock_flow.box.stocks]
stock = { unit = "people", initial = "start", change = "-leaving", nonnegative = true }
"#
    );
    let engine = run(&text).unwrap();
    assert_eq!(values(&engine, "box.stock"), [vec![1.0], vec![0.0], vec![0.0]]);
    assert_eq!(engine.summaries()["stock_flow"]["box"]["clamped_region_years"]["stock"], 2);
}

/// The model `m` with the given extra lines, checked when the engine is built or run.
fn fails(model: &str) -> String {
    let text = format!("{HEAD}[modules.stock_flow.m]\n{model}");
    match run(&text) {
        Ok(_) => panic!("no error for:\n{model}"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn mistakes_in_model_files_are_explained() {
    let c = "[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"t\", source = \"x\" }\n\
             b = { value = 2.0, unit = \"t/year\", source = \"x\" }\n";
    let stock = |change: &str, flows: &str| {
        format!(
            "{c}[modules.stock_flow.m.flows]\n{flows}\n[modules.stock_flow.m.stocks]\ns = {{ unit = \"t\", initial = \"a\", change = \"{change}\" }}\n"
        )
    };
    let cases = [
        // Units of a formula and of the flows of a stock.
        (stock("f", "f = { unit = \"t/year\", formula = \"a + b\" }"), "t and t/year"),
        (stock("f", "f = { unit = \"t/year\", formula = \"a\" }"), "gives t, but the unit is t/year"),
        (stock("f", "f = { unit = \"t\", formula = \"a\" }"), "must be in t/year"),
        // Numbers belong into constants.
        (stock("f", "f = { unit = \"t/year\", formula = \"b * 2\" }"), "[constants]"),
        // Names.
        (stock("f", "f = { unit = \"t/year\", formula = \"c\" }"), "'c' is not a name"),
        (stock("g", "f = { unit = \"t/year\", formula = \"b\" }"), "'g' is not a flow"),
        (stock("f +", "f = { unit = \"t/year\", formula = \"b\" }"), "ends with a sign"),
        (stock("f f", "f = { unit = \"t/year\", formula = \"b\" }"), "joined by + and -"),
        // A loop within one year.
        (
            stock("f", "f = { unit = \"t/year\", formula = \"g\" }\ng = { unit = \"t/year\", formula = \"f\" }"),
            "need each other",
        ),
        // Initial values only from constants, data and reads of this year.
        (
            format!("{c}[modules.stock_flow.m.flows]\nf = {{ unit = \"t/year\", formula = \"b\" }}\n[modules.stock_flow.m.stocks]\ns = {{ unit = \"t\", initial = \"f * dt\", change = \"f\" }}\n"),
            "initial value",
        ),
        // Every constant needs a source; per-region values need a per-region model.
        ("[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"t\", source = \" \" }\n".into(), "source"),
        ("[modules.stock_flow.m.constants]\na = { per_region = { AAA = 1.0 }, unit = \"t\", source = \"x\" }\n".into(), "per_region = true"),
        ("[modules.stock_flow.m.constants]\ndt = { value = 1.0, unit = \"t\", source = \"x\" }\n".into(), "not a valid name"),
        ("[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"t%\", source = \"x\" }\n".into(), "not a unit symbol"),
        ("[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"t\", source = \"x\", range = [2.0, 1.0] }\n".into(), "range"),
        ("[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"t\", sorce = \"x\" }\n".into(), "sorce"),
        ("[modules.stock_flow.m.reads]\np = { variable = \"population.total\", unit = \"people\", year = \"next\" }\n".into(), "previous"),
        ("[modules.stock_flow.m.data]\nd = { pack = \"p\", series = \"s\", unit = \"t\" }\n".into(), "per_region = true"),
        // Learned values: a known method and a sensible number of years.
        ("per_region = true\n[modules.stock_flow.m.learned]\nl = { pack = \"p\", series = \"s\", unit = \"t\", method = \"median\", years = 5 }\n".into(), "trend_end"),
        ("per_region = true\n[modules.stock_flow.m.learned]\nl = { pack = \"p\", series = \"s\", unit = \"t\", method = \"slope\", years = 1 }\n".into(), "2–50"),
        ("per_region = true\n[modules.stock_flow.m.learned]\nl = { pack = \"p\", series = \"s\", unit = \"t\", method = \"last\", years = 3 }\n".into(), "leave out"),
        // A stock in a unit that is not in the engine's list cannot be written.
        (
            "[modules.stock_flow.m.constants]\na = { value = 1.0, unit = \"kg\", source = \"x\" }\n[modules.stock_flow.m.stocks]\ns = { unit = \"kg\", initial = \"a\" }\n".into(),
            "unknown unit 'kg'",
        ),
        // A division by 0 while running names the element and the year.
        (
            format!("{c}[modules.stock_flow.m.auxiliaries]\nz = {{ unit = \"t/year\", formula = \"b - b\" }}\n[modules.stock_flow.m.flows]\nf = {{ unit = \"t/year\", formula = \"b * b / z\" }}\n[modules.stock_flow.m.stocks]\ns = {{ unit = \"t\", initial = \"a\", change = \"f\" }}\n"),
            "'f' in 2001 is inf",
        ),
    ];
    for (model, wanted) in cases {
        let message = fails(&model);
        assert!(message.contains(wanted), "expected '{wanted}' in:\n{message}\nfor:\n{model}");
    }
}
