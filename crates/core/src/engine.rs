//! Builds and runs a simulation.
//!
//! ```ignore
//! let mut engine = EngineBuilder::new(seed, years)
//!     .add_module(WaterAllocation::new(config))
//!     .build()?;
//! engine.run_to_end()?;
//! ```

use std::collections::BTreeMap;

use crate::assumptions::Assumption;
use crate::data::{Catalog, PackMeta, Profile};
use crate::error::EngineError;
use crate::module::{Context, Declaration, Module};
use crate::record::Record;
use crate::schedule;
use crate::state::{VarKind, World};

pub struct EngineBuilder {
    seed: u64,
    steps: u32,
    start_year: i32,
    regions: Vec<String>,
    data_sources: Vec<PackMeta>,
    catalog: Catalog,
    profile: Profile,
    modules: Vec<Box<dyn Module>>,
}

impl EngineBuilder {
    /// `steps` is the number of simulated years.
    pub fn new(seed: u64, steps: u32) -> Self {
        EngineBuilder {
            seed,
            steps,
            start_year: 1,
            regions: Vec::new(),
            data_sources: Vec::new(),
            catalog: Catalog::new(),
            profile: Profile::Open,
            modules: Vec::new(),
        }
    }

    /// Region ids (e.g. ISO 3166-1 alpha-3 codes). Their order is the order of the values of
    /// every per-region variable. Default: no regions.
    pub fn regions(mut self, ids: Vec<String>) -> Self {
        self.regions = ids;
        self
    }

    /// Calendar year of the first step (default 1).
    pub fn start_year(mut self, year: i32) -> Self {
        self.start_year = year;
        self
    }

    /// Data packs this run uses; listed in the output with their attribution.
    pub fn data_sources(mut self, packs: Vec<PackMeta>) -> Self {
        self.data_sources = packs;
        self
    }

    /// Data packs modules may read (`Context::data`) and the licence profile that limits them.
    pub fn data(mut self, catalog: Catalog, profile: Profile) -> Self {
        self.catalog = catalog;
        self.profile = profile;
        self
    }

    pub fn add_module(self, module: impl Module + 'static) -> Self {
        self.add_boxed(Box::new(module))
    }

    pub fn add_boxed(mut self, module: Box<dyn Module>) -> Self {
        self.modules.push(module);
        self
    }

    /// Checks dependencies, orders modules, registers variables and calls `init`.
    pub fn build(self) -> Result<Engine, EngineError> {
        check_regions(&self.regions)?;
        let mut declared: Vec<(String, Declaration)> =
            self.modules.iter().map(|m| (m.id().to_string(), m.declare())).collect();
        // Per-region variables get the scenario's region ids as labels.
        for (id, decl) in &mut declared {
            for meta in &mut decl.writes {
                if meta.kind == VarKind::PerRegion {
                    if self.regions.is_empty() {
                        return Err(EngineError::Scenario(format!(
                            "module '{id}' writes '{}' per region, but the scenario has no [regions]",
                            meta.id
                        )));
                    }
                    meta.labels = self.regions.clone();
                }
            }
        }
        let order = schedule::order(&declared)?;

        let mut world = World::new();
        for (_, decl) in &declared {
            for meta in &decl.writes {
                world.register(meta.clone())?;
            }
        }

        let mut slots: Vec<Option<(Box<dyn Module>, Declaration)>> =
            self.modules.into_iter().zip(declared).map(|(m, (_, d))| Some((m, d))).collect();
        let mut modules = Vec::with_capacity(slots.len());
        for index in order {
            modules.push(slots[index].take().expect("schedule returns each index once"));
        }

        let mut engine = Engine {
            seed: self.seed,
            steps: self.steps,
            start_year: self.start_year,
            regions: self.regions,
            data_sources: self.data_sources,
            catalog: self.catalog,
            profile: self.profile,
            step: 0,
            previous: world.clone(),
            record: Record::new(&world),
            world,
            modules,
        };
        engine.call_all(true)?;
        engine.previous = engine.world.clone();
        Ok(engine)
    }
}

pub struct Engine {
    seed: u64,
    steps: u32,
    start_year: i32,
    regions: Vec<String>,
    data_sources: Vec<PackMeta>,
    catalog: Catalog,
    profile: Profile,
    step: u32,
    modules: Vec<(Box<dyn Module>, Declaration)>,
    world: World,
    previous: World,
    record: Record,
}

impl Engine {
    /// Runs one year. Returns `false` once all steps are done.
    pub fn step(&mut self) -> Result<bool, EngineError> {
        if self.is_finished() {
            return Ok(false);
        }
        self.call_all(false)?;
        let year = self.start_year + self.step as i32;
        self.record.push(year, &self.world);
        self.previous = self.world.clone();
        self.step += 1;
        Ok(true)
    }

    pub fn run_to_end(&mut self) -> Result<(), EngineError> {
        while self.step()? {}
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.step >= self.steps
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Module ids in execution order.
    pub fn module_ids(&self) -> Vec<String> {
        self.modules.iter().map(|(m, _)| m.id().to_string()).collect()
    }

    pub fn assumptions(&self) -> Vec<Assumption> {
        self.modules.iter().flat_map(|(m, _)| m.assumptions()).collect()
    }

    /// Data packs used by this run (source, licence, attribution).
    pub fn data_sources(&self) -> &[PackMeta] {
        &self.data_sources
    }

    pub fn summaries(&self) -> BTreeMap<String, serde_json::Value> {
        self.modules.iter().map(|(m, _)| (m.id().to_string(), m.summary())).collect()
    }

    fn call_all(&mut self, init: bool) -> Result<(), EngineError> {
        for (module, decl) in &mut self.modules {
            let id = module.id().to_string();
            let mut ctx = Context {
                module_id: &id,
                declaration: decl,
                world: &mut self.world,
                previous: &self.previous,
                seed: self.seed,
                step: self.step,
                steps: self.steps,
                start_year: self.start_year,
                regions: &self.regions,
                catalog: &self.catalog,
                profile: self.profile,
                used: &mut self.data_sources,
            };
            if init { module.init(&mut ctx)? } else { module.step(&mut ctx)? }
        }
        Ok(())
    }
}

/// Region ids must be non-empty, unique and simple (letters, digits, `_`, `-`), so they work as
/// labels in CSV files and as keys in scenario files.
fn check_regions(ids: &[String]) -> Result<(), EngineError> {
    for (i, id) in ids.iter().enumerate() {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(EngineError::Scenario(format!("invalid region id '{id}'")));
        }
        if ids[..i].contains(id) {
            return Err(EngineError::Scenario(format!("region '{id}' listed twice")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::VarMeta;

    /// Grows by a fixed rate each year.
    struct Counter;
    impl Module for Counter {
        fn id(&self) -> &str {
            "counter"
        }
        fn declare(&self) -> Declaration {
            Declaration { writes: vec![VarMeta::scalar("counter.value", "1", "")], ..Default::default() }
        }
        fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
            ctx.write("counter.value", &[1.0])
        }
        fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
            let v = ctx.read_previous("counter.value")?[0];
            ctx.write("counter.value", &[v * 2.0])
        }
    }

    /// Reads the counter of the same year.
    struct Doubler;
    impl Module for Doubler {
        fn id(&self) -> &str {
            "a_doubler"
        }
        fn declare(&self) -> Declaration {
            Declaration {
                writes: vec![VarMeta::scalar("doubler.value", "1", "")],
                reads: vec![crate::module::Read::new("counter.value", "1")],
                ..Default::default()
            }
        }
        fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
            let v = ctx.read("counter.value")?[0];
            ctx.write("doubler.value", &[v * 2.0])?;
            // Writing a variable of another module must fail.
            assert!(ctx.write("counter.value", &[0.0]).is_err());
            Ok(())
        }
    }

    #[test]
    fn runs_in_dependency_order_and_records() {
        let mut engine =
            EngineBuilder::new(1, 3).start_year(2000).add_module(Doubler).add_module(Counter).build().unwrap();
        assert_eq!(engine.module_ids(), vec!["counter", "a_doubler"]);
        engine.run_to_end().unwrap();
        let record = engine.record();
        assert_eq!(record.frames.len(), 3);
        assert_eq!(record.frames[2].year, 2002);
        assert_eq!(record.frames[2].values["counter.value"], vec![8.0]);
        assert_eq!(record.frames[2].values["doubler.value"], vec![16.0]);
        assert!(!engine.step().unwrap());
    }

    /// Writes one value per region: its position in the region list.
    struct PerRegion;
    impl Module for PerRegion {
        fn id(&self) -> &str {
            "per_region"
        }
        fn declare(&self) -> Declaration {
            Declaration { writes: vec![VarMeta::per_region("test.index", "1", "")], ..Default::default() }
        }
        fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
            let values: Vec<f64> = (0..ctx.regions().len()).map(|i| i as f64).collect();
            ctx.write("test.index", &values)
        }
    }

    #[test]
    fn per_region_variables_get_the_scenario_regions() {
        let regions = vec!["DEU".to_string(), "FRA".to_string(), "POL".to_string()];
        let mut engine = EngineBuilder::new(1, 1).regions(regions.clone()).add_module(PerRegion).build().unwrap();
        engine.run_to_end().unwrap();
        assert_eq!(engine.record().variables[0].labels, regions);
        assert_eq!(engine.record().frames[0].values["test.index"], vec![0.0, 1.0, 2.0]);
        // Without regions, or with bad ids, the engine refuses to start.
        assert!(EngineBuilder::new(1, 1).add_module(PerRegion).build().is_err());
        let twice = vec!["DEU".to_string(), "DEU".to_string()];
        assert!(EngineBuilder::new(1, 1).regions(twice).add_module(PerRegion).build().is_err());
        let bad = vec!["D E".to_string()];
        assert!(EngineBuilder::new(1, 1).regions(bad).add_module(PerRegion).build().is_err());
    }
}
