//! SystemiMundi core engine.
//!
//! This crate knows nothing about water, population or any other topic. It provides:
//!
//! - [`rng`]: a deterministic random number generator (bit-identical natively and in WebAssembly)
//! - [`num`]: float helpers that reproduce JavaScript semantics where the prototype relied on them
//! - [`state`]: the shared world state, a registry of named variables with units
//! - [`units`]: the fixed list of units variables may use (checked, never converted)
//! - [`module`]: the [`Module`] trait every topic plugin implements
//! - [`schedule`]: deterministic execution order derived from what modules read and write
//! - [`engine`]: builds and runs a simulation from a set of modules
//! - [`scenario`]: versioned scenario files (TOML) and the module registry
//! - [`models`]: model files in `models/` that scenarios include
//! - [`assumptions`]: every model parameter with unit, range and source
//! - [`data`]: data packs with source and licence, licence profiles (open / commercial)
//! - [`record`]: time series output (JSON / CSV)
//!
//! Modules never call each other. They only communicate through variables in the [`World`].
//! See `docs/architecture.md` and `docs/determinism.md`.

pub mod assumptions;
pub mod backtest;
pub mod borders;
pub mod data;
pub mod engine;
pub mod error;
pub mod history;
pub mod models;
pub mod module;
pub mod num;
pub mod record;
pub mod rng;
pub mod scenario;
pub mod schedule;
pub mod state;
pub mod units;

pub use assumptions::Assumption;
pub use data::{Catalog, DataPack, PackMeta, Profile, Series};
pub use engine::{Engine, EngineBuilder};
pub use error::EngineError;
pub use models::Models;
pub use module::{Context, Declaration, Module, Read};
pub use record::Record;
pub use rng::Mulberry32;
pub use scenario::{ModuleRegistry, Scenario};
pub use state::{VarKind, VarMeta, World};
