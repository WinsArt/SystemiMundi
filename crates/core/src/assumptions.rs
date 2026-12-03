//! Assumption register.
//!
//! Every number that shapes a result must be visible: its value, unit, sensible range and
//! where it comes from. Modules report their assumptions through `Module::assumptions`;
//! the CLI and later the web UI list them, and sensitivity analysis varies them within `range`.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Assumption {
    /// Stable id, e.g. `water_allocation.veto_at`.
    pub id: String,
    pub value: f64,
    pub unit: String,
    /// Plausible range (min, max) for sliders and sensitivity analysis.
    pub range: Option<(f64, f64)>,
    /// Where the value comes from: a dataset, a paper, or "invented".
    pub source: String,
    pub description: String,
}

impl Assumption {
    pub fn new(id: &str, value: f64, unit: &str, range: Option<(f64, f64)>, source: &str, description: &str) -> Self {
        Assumption {
            id: id.into(),
            value,
            unit: unit.into(),
            range,
            source: source.into(),
            description: description.into(),
        }
    }
}
