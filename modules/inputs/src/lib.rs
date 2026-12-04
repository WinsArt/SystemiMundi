//! Inputs: variables taken straight from the scenario file.
//!
//! Some modules need a variable that no module of the scenario writes – e.g. a food module run
//! without a population module. This module writes such variables from the scenario, so every
//! module can run and be tested on its own, and "what if the population were X" becomes a change
//! of the scenario file instead of the code (docs/coupling.md).
//!
//! ```toml
//! [modules.inputs."climate.temperature_anomaly"]
//! unit = "K"
//! value = 1.2
//! source = "invented for this example"
//! range = [0.0, 3.0]            # optional, for sliders and sensitivity sweeps
//!
//! [modules.inputs."population.total"]
//! unit = "people"
//! per_region = { DEU = 84.5e6, FRA = 66.4e6 }
//! source = "UN WPP 2024, values for 2023, rounded"
//! ```
//!
//! Values given in the file are constant over all years and are listed as assumptions with unit and
//! source, like any other model number.
//!
//! Time series come from a data pack (docs/data.md); they are always per region and change every year:
//!
//! ```toml
//! [modules.inputs."population.total"]
//! unit = "people"                       # must equal the unit of the series – never converted
//! pack = "un_wpp_2024_population"
//! series = "population"
//! ```
//!
//! Pack values are data, not assumptions: they are listed with the pack's licence and attribution
//! under `data` in the output of the run. A missing year or region is an error, never filled in.

use std::collections::BTreeMap;

use serde::Deserialize;
use systemimundi_core::scenario::parse_config;
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, VarMeta};

pub const MODULE_ID: &str = "inputs";

/// One input variable as written in the scenario file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// Unit from the fixed list (`systemimundi_core::units`).
    pub unit: String,
    /// Where the number comes from: a dataset, a paper, or "invented". Required unless `pack` is given
    /// (the pack carries its own source).
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub description: Option<String>,
    /// One value for the whole world (scalar variable).
    #[serde(default)]
    pub value: Option<f64>,
    /// One value per region of the scenario (per-region variable). Must name every region once.
    #[serde(default)]
    pub per_region: Option<BTreeMap<String, f64>>,
    /// Plausible range for sliders and sensitivity analysis.
    #[serde(default)]
    pub range: Option<(f64, f64)>,
    /// Data pack with a time series per region (`series` names it).
    #[serde(default)]
    pub pack: Option<String>,
    /// Name of the series in the pack's `series.toml`.
    #[serde(default)]
    pub series: Option<String>,
}

impl Input {
    /// Per-region variable? (`per_region` or a pack series)
    fn is_per_region(&self) -> bool {
        self.per_region.is_some() || self.pack.is_some()
    }
}

/// The inputs module. Variables are kept in id order (BTreeMap), never in hash order.
pub struct Inputs {
    inputs: BTreeMap<String, Input>,
    /// Values per variable and step, each in the order they are written (scalar: one value; per
    /// region: region order). Constants have one entry that is used for every step.
    /// Filled in `init`, once the regions and years are known.
    values: BTreeMap<String, Vec<Vec<f64>>>,
}

impl Inputs {
    pub fn new(inputs: BTreeMap<String, Input>) -> Result<Self, EngineError> {
        for (id, input) in &inputs {
            if !id.contains('.') || id.starts_with('.') || id.ends_with('.') {
                return Err(error(format!("'{id}': variable ids have the form topic.name, e.g. population.total")));
            }
            match (input.value, &input.per_region, &input.pack) {
                (Some(_), None, None) | (None, Some(_), None) => {}
                (None, None, Some(_)) => {
                    if input.series.is_none() {
                        return Err(error(format!("'{id}': `pack` needs `series`, the name of the series")));
                    }
                }
                _ => return Err(error(format!("'{id}': give exactly one of `value`, `per_region` or `pack`"))),
            }
            if input.series.is_some() && input.pack.is_none() {
                return Err(error(format!("'{id}': `series` needs `pack`")));
            }
            let all_values = input.value.into_iter().chain(input.per_region.iter().flat_map(|m| m.values().copied()));
            for v in all_values {
                if !v.is_finite() {
                    return Err(error(format!("'{id}': values must be finite numbers")));
                }
            }
            if input.pack.is_none() && input.source.trim().is_empty() {
                return Err(error(format!("'{id}': every input needs a `source`")));
            }
        }
        Ok(Inputs { inputs, values: BTreeMap::new() })
    }

    fn write_all(&self, ctx: &mut Context) -> Result<(), EngineError> {
        let step = ctx.step() as usize;
        for (id, by_step) in &self.values {
            let values = by_step.get(step).unwrap_or(&by_step[0]);
            ctx.write(id, values)?;
        }
        Ok(())
    }
}

fn error(message: String) -> EngineError {
    EngineError::module(MODULE_ID, message)
}

impl Module for Inputs {
    fn id(&self) -> &str {
        MODULE_ID
    }

    fn declare(&self) -> Declaration {
        let writes = self
            .inputs
            .iter()
            .map(|(id, input)| {
                let from = input.pack.as_deref().map_or(input.source.clone(), |p| format!("data pack {p}"));
                let description =
                    input.description.clone().unwrap_or_else(|| format!("Input from the scenario ({from})"));
                if input.is_per_region() {
                    VarMeta::per_region(id, &input.unit, &description)
                } else {
                    VarMeta::scalar(id, &input.unit, &description)
                }
            })
            .collect();
        Declaration { writes, ..Default::default() }
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        for (id, input) in &self.inputs {
            let by_step = match (&input.per_region, input.value, &input.pack) {
                (None, None, Some(pack)) => {
                    let name = input.series.as_deref().unwrap_or_default();
                    let series = ctx.data(pack)?.series(name)?;
                    if series.unit != input.unit {
                        return Err(error(format!(
                            "'{id}': series '{name}' of pack '{pack}' is in '{}', the scenario says '{}'; \
                             units are never converted automatically",
                            series.unit, input.unit
                        )));
                    }
                    let first = ctx.year();
                    let mut by_step = Vec::with_capacity(ctx.steps() as usize);
                    for step in 0..ctx.steps() as i32 {
                        let year = first + step;
                        let mut values = Vec::with_capacity(regions.len());
                        for region in &regions {
                            let v = series.get(region, year).map_err(|e| error(format!("'{id}': {e}")))?;
                            values.push(v);
                        }
                        by_step.push(values);
                    }
                    by_step
                }
                (Some(by_region), _, _) => {
                    // Every region exactly once, nothing else.
                    if let Some(extra) = by_region.keys().find(|r| !regions.contains(r)) {
                        return Err(error(format!("'{id}': region '{extra}' is not in the scenario's [regions]")));
                    }
                    let mut values = Vec::with_capacity(regions.len());
                    for region in &regions {
                        let v = by_region
                            .get(region)
                            .ok_or_else(|| error(format!("'{id}': no value for region '{region}'")))?;
                        values.push(*v);
                    }
                    vec![values]
                }
                (None, Some(v), _) => vec![vec![v]],
                _ => unreachable!("checked in Inputs::new"),
            };
            self.values.insert(id.clone(), by_step);
        }
        self.write_all(ctx)
    }

    /// Constants: the same values every year; pack series: the values of the year.
    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        self.write_all(ctx)
    }

    fn assumptions(&self) -> Vec<Assumption> {
        let mut list = Vec::new();
        for (id, input) in &self.inputs {
            let description = input.description.clone().unwrap_or_else(|| format!("Input {id}"));
            if let Some(v) = input.value {
                list.push(Assumption::new(
                    &format!("{MODULE_ID}.{id}"),
                    v,
                    &input.unit,
                    input.range,
                    &input.source,
                    &description,
                ));
            }
            if let Some(by_region) = &input.per_region {
                for (region, v) in by_region {
                    list.push(Assumption::new(
                        &format!("{MODULE_ID}.{id}.{region}"),
                        *v,
                        &input.unit,
                        input.range,
                        &input.source,
                        &format!("{description} ({region})"),
                    ));
                }
            }
        }
        list
    }
}

/// Creates the module from `[modules.inputs]` (registered under [`MODULE_ID`]).
pub fn factory(config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
    let inputs: BTreeMap<String, Input> = parse_config(MODULE_ID, config)?;
    Ok(Box::new(Inputs::new(inputs)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use systemimundi_core::{ModuleRegistry, Read, Scenario};

    /// A stand-in for a future module: reads population and temperature, writes their product.
    struct Reader {
        unit: &'static str,
    }
    impl Module for Reader {
        fn id(&self) -> &str {
            "reader"
        }
        fn declare(&self) -> Declaration {
            Declaration {
                writes: vec![VarMeta::per_region("reader.result", "1", "population times temperature")],
                reads: vec![Read::new("population.total", self.unit), Read::new("climate.temperature_anomaly", "K")],
                ..Default::default()
            }
        }
        fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
            let t = ctx.read("climate.temperature_anomaly")?[0];
            let values: Vec<f64> = ctx.read("population.total")?.iter().map(|p| p * t).collect();
            ctx.write("reader.result", &values)
        }
    }

    fn registry(unit: &'static str) -> ModuleRegistry {
        let mut r = ModuleRegistry::new();
        r.register(MODULE_ID, factory);
        if unit == "people" {
            r.register("reader", |_| Ok(Box::new(Reader { unit: "people" })));
        } else {
            r.register("reader", |_| Ok(Box::new(Reader { unit: "t/year" })));
        }
        r
    }

    const SCENARIO: &str = r#"
format_version = 1
name = "inputs test"
seed = 1
years = 3
start_year = 1991

[regions]
ids = ["FRA", "DEU"]

[modules.reader]

[modules.inputs."climate.temperature_anomaly"]
unit = "K"
value = 1.5
source = "invented"
range = [0.0, 3.0]

[modules.inputs."population.total"]
unit = "people"
per_region = { DEU = 80.0, FRA = 60.0 }
source = "invented"
"#;

    #[test]
    fn writes_constants_in_region_order_for_other_modules() {
        let scenario = Scenario::from_toml(SCENARIO).unwrap();
        let mut engine = scenario.build_engine(&registry("people")).unwrap();
        assert_eq!(engine.module_ids(), vec!["inputs", "reader"]);
        engine.run_to_end().unwrap();
        let frames = &engine.record().frames;
        assert_eq!(frames.len(), 3);
        for f in frames {
            // Scenario order FRA, DEU – not alphabetical.
            assert_eq!(f.values["population.total"], vec![60.0, 80.0]);
            assert_eq!(f.values["reader.result"], vec![90.0, 120.0]);
        }
        let ids: Vec<String> = engine.assumptions().into_iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec!["inputs.climate.temperature_anomaly", "inputs.population.total.DEU", "inputs.population.total.FRA"]
        );
    }

    #[test]
    fn wrong_unit_is_refused() {
        let scenario = Scenario::from_toml(SCENARIO).unwrap();
        let message = scenario.build_engine(&registry("t/year")).err().unwrap().to_string();
        assert!(message.contains("never converted"), "{message}");
    }

    #[test]
    fn population_from_the_un_wpp_pack() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let catalog = systemimundi_core::Catalog::load_dir(&dir).unwrap();
        let text = include_str!("../../../scenarios/population_un_wpp.toml");
        let scenario = Scenario::from_toml(text).unwrap();
        let mut engine = scenario.build_engine_with_data(&registry("people"), &catalog).unwrap();
        engine.run_to_end().unwrap();
        let frames = &engine.record().frames;
        assert_eq!(frames.len(), 35);
        let deu = engine.record().variables[0].labels.iter().position(|r| r == "DEU").unwrap();
        // End of 1990 = 1 Jan 1991, end of 2024 = 1 Jan 2025 (UN file, thousands x 1000).
        assert_eq!(frames[0].values["population.total"][deu], 80_039_898.0);
        assert_eq!(frames[34].year, 2024);
        let used: Vec<&str> = engine.data_sources().iter().map(|m| m.id.as_str()).collect();
        assert_eq!(used, vec!["countries", "un_wpp_2024_population"]);
        // Pack values are data, not assumptions.
        assert!(engine.assumptions().is_empty());

        // The unit must match the series; it is never converted.
        let wrong = Scenario::from_toml(&text.replace("unit = \"people\"", "unit = \"t/year\"")).unwrap();
        let message = wrong.build_engine_with_data(&registry("people"), &catalog).err().unwrap().to_string();
        assert!(message.contains("never converted"), "{message}");
        // Years outside the pack are an error, never filled in.
        let late = Scenario::from_toml(&text.replace("start_year = 1990", "start_year = 2090")).unwrap();
        assert!(late.build_engine_with_data(&registry("people"), &catalog).is_err());
    }

    #[test]
    fn input_errors() {
        let build = |extra: &str| {
            let text = format!("format_version = 1\nname='x'\nseed=1\nyears=1\n[regions]\nids=['DEU','FRA']\n{extra}");
            Scenario::from_toml(&text).and_then(|s| s.build_engine(&registry("people"))).map(|_| ())
        };
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nvalue=1.0\nsource='x'\n").is_ok());
        // unknown unit, missing source, both value kinds, none, missing region, extra region, no dot, pack
        assert!(build("[modules.inputs.'a.b']\nunit='kelvin'\nvalue=1.0\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nvalue=1.0\nsource=''\n").is_err());
        assert!(
            build("[modules.inputs.'a.b']\nunit='K'\nvalue=1.0\nper_region={DEU=1.0,FRA=1.0}\nsource='x'\n").is_err()
        );
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nper_region={DEU=1.0}\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nper_region={DEU=1.0,FRA=1.0,POL=1.0}\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.ab]\nunit='K'\nvalue=1.0\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.'a.b']\nunit='K'\npack='un_wpp'\nsource='x'\n").is_err()); // no series
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nseries='x'\nvalue=1.0\nsource='x'\n").is_err());
        assert!(build("[modules.inputs.'a.b']\nunit='K'\npack='nope'\nseries='x'\n").is_err()); // unknown pack
        assert!(build("[modules.inputs.'a.b']\nunit='K'\nvalue=1.0\nsource='x'\ntypo=1\n").is_err());
    }
}
