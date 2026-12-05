//! Water allocation teaching model.
//!
//! Groups share a fluctuating amount of water each year. An allocation rule decides who gets
//! how much; satisfaction follows supply, and a group that stays unhappy for several years
//! wants to split off. All numbers are invented. This is a model of governance rules, not
//! of hydrology. Formulas: `docs/formulas/water.md`, assumptions: `docs/assumptions/water.md`.
//!
//! This is a bit-exact port of `reference/engine.js`. Operation order in every formula is
//! deliberately identical to the prototype; do not "simplify" arithmetic without updating the
//! reference data, or the golden tests will (rightly) fail.

mod model;
mod module;
mod sectors;
mod sweep;

pub use model::{
    Allocation, CompareRow, Group, Params, Rule, RunResult, WaterModel, YearRecord, allocate, compare, simulate,
};
pub use module::{MODULE_ID, SectorSource, WaterAllocation, WaterConfig, factory};
pub use sectors::{OLD_AFTER_YEARS, SECTOR_PACK, SECTOR_YEAR, SPREAD_SHARE, SectorSetup, sector_setup};
pub use sweep::{
    DEFAULT_TIE, Flip, Metric, Ranking, SweepPoint, SweepResult, Sweepable, rank, ranking_text, sweep, sweepable,
    with_param,
};
