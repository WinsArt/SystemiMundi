//! The plugin interface.
//!
//! Every topic (water, population, food, ...) is a type implementing [`Module`]. A module
//! declares which variables it writes and which it reads; the engine derives the execution
//! order from that and enforces it at runtime: a module can only touch what it declared.
//!
//! Reads come in two kinds:
//! - `reads`: value of the current year, written earlier in the same step. Creates an ordering
//!   dependency (writer runs first).
//! - `reads_previous`: value at the end of the previous year. No ordering dependency, so this
//!   is how feedback loops (A needs B, B needs A) are expressed, like delays in System Dynamics.
//!
//! Every read names the unit the module expects. The engine refuses to start if it differs from
//! the writer's unit (no automatic conversion, docs/coupling.md).

use crate::assumptions::Assumption;
use crate::data::{Catalog, DataPack, PackMeta, Profile};
use crate::error::EngineError;
use crate::rng::{Mulberry32, stream_seed};
use crate::state::{VarMeta, World};

/// A variable a module reads, with the unit it expects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub id: String,
    pub unit: String,
}

impl Read {
    pub fn new(id: &str, unit: &str) -> Self {
        Read { id: id.into(), unit: unit.into() }
    }
}

/// What a module writes and reads.
#[derive(Debug, Clone, Default)]
pub struct Declaration {
    pub writes: Vec<VarMeta>,
    pub reads: Vec<Read>,
    pub reads_previous: Vec<Read>,
}

/// A simulation module (plugin).
pub trait Module {
    /// Unique, stable id in snake_case, e.g. `water_allocation`. Used in scenario files.
    fn id(&self) -> &str;

    /// Variables this module writes and reads. Must not change during a run.
    fn declare(&self) -> Declaration;

    /// Called once before the first step, in schedule order. Set initial values here and
    /// create random streams with [`Context::rng_stream`].
    fn init(&mut self, _ctx: &mut Context) -> Result<(), EngineError> {
        Ok(())
    }

    /// Advances the module by one year.
    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError>;

    /// Model parameters with their current values, units and sources.
    fn assumptions(&self) -> Vec<Assumption> {
        Vec::new()
    }

    /// Module-specific results at the end of a run (indicators, events). JSON for flexibility.
    fn summary(&self) -> serde_json::Value {
        serde_json::Value::Null
    }
}

/// The view of the world a module gets during `init` and `step`.
pub struct Context<'a> {
    pub(crate) module_id: &'a str,
    pub(crate) declaration: &'a Declaration,
    pub(crate) world: &'a mut World,
    pub(crate) previous: &'a World,
    pub(crate) seed: u64,
    pub(crate) step: u32,
    pub(crate) steps: u32,
    pub(crate) start_year: i32,
    pub(crate) regions: &'a [String],
    pub(crate) catalog: &'a Catalog,
    pub(crate) profile: Profile,
    /// Packs used so far in this run; [`Context::data`] adds to it.
    pub(crate) used: &'a mut Vec<PackMeta>,
}

impl<'a> Context<'a> {
    /// Scenario seed. Prefer [`Context::rng_stream`] over seeding generators yourself.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Zero-based index of the current step (0 during `init` and the first step).
    pub fn step(&self) -> u32 {
        self.step
    }

    /// Total number of steps in this run.
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// Calendar year of the current step.
    pub fn year(&self) -> i32 {
        self.start_year + self.step as i32
    }

    /// Region ids of the scenario, in the order of all per-region variables. Empty if the
    /// scenario has no regions.
    pub fn regions(&self) -> &[String] {
        self.regions
    }

    /// A data pack, if the licence profile of the run allows it. Every pack read this way is
    /// listed in the output of the run with its licence and attribution. Usually called in `init`.
    pub fn data(&mut self, id: &str) -> Result<&'a DataPack, EngineError> {
        let pack = self.catalog.get(id, self.profile)?;
        if !self.used.iter().any(|m| m.id == pack.meta.id) {
            self.used.push(pack.meta.clone());
        }
        Ok(pack)
    }

    /// Independent random stream for this module, e.g. `ctx.rng_stream("weather")`.
    pub fn rng_stream(&self, label: &str) -> Mulberry32 {
        Mulberry32::new(stream_seed(self.seed, &format!("{}/{}", self.module_id, label)))
    }

    /// Current-year value of a variable declared in `reads` or `writes`.
    pub fn read(&self, id: &str) -> Result<&[f64], EngineError> {
        let allowed =
            self.declaration.reads.iter().any(|r| r.id == id) || self.declaration.writes.iter().any(|w| w.id == id);
        if !allowed {
            return Err(self.undeclared("read", id));
        }
        self.world.get(id)
    }

    /// Previous-year value of a variable declared in `reads_previous` or `writes`.
    pub fn read_previous(&self, id: &str) -> Result<&[f64], EngineError> {
        let allowed = self.declaration.reads_previous.iter().any(|r| r.id == id)
            || self.declaration.writes.iter().any(|w| w.id == id);
        if !allowed {
            return Err(self.undeclared("read_previous", id));
        }
        self.previous.get(id)
    }

    /// Element labels of a variable declared in `reads`, `reads_previous` or `writes`: group names,
    /// region ids, ... (empty labels for a scalar). Lets a module pick one element by name.
    pub fn labels(&self, id: &str) -> Result<&[String], EngineError> {
        let declared = self.declaration.reads.iter().any(|r| r.id == id)
            || self.declaration.reads_previous.iter().any(|r| r.id == id)
            || self.declaration.writes.iter().any(|w| w.id == id);
        if !declared {
            return Err(self.undeclared("read the labels of", id));
        }
        Ok(&self.world.meta(id)?.labels)
    }

    /// Writes a variable declared in `writes`.
    pub fn write(&mut self, id: &str, values: &[f64]) -> Result<(), EngineError> {
        if !self.declaration.writes.iter().any(|w| w.id == id) {
            return Err(self.undeclared("write", id));
        }
        self.world.set(id, values)
    }

    fn undeclared(&self, action: &str, id: &str) -> EngineError {
        EngineError::Variable(format!("module '{}' may not {action} '{id}': not declared", self.module_id))
    }
}
