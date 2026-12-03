//! Time series output of a run.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Serialize;

use crate::state::{VarMeta, World};

/// All variable values after each step.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Record {
    pub variables: Vec<VarMeta>,
    pub frames: Vec<Frame>,
}

/// Values of all variables at the end of one year.
#[derive(Debug, Clone, Serialize)]
pub struct Frame {
    pub year: i32,
    pub values: BTreeMap<String, Vec<f64>>,
}

impl Record {
    pub fn new(world: &World) -> Self {
        Record { variables: world.iter().map(|(meta, _)| meta.clone()).collect(), frames: Vec::new() }
    }

    pub fn push(&mut self, year: i32, world: &World) {
        let values = world.iter().map(|(meta, v)| (meta.id.clone(), v.to_vec())).collect();
        self.frames.push(Frame { year, values });
    }

    /// Long format: `year,variable,label,value`, one row per value. Floats are printed with
    /// Rust's shortest round-trip representation, so no precision is lost.
    pub fn to_csv(&self) -> String {
        let mut out = String::from("year,variable,label,value\n");
        for frame in &self.frames {
            for meta in &self.variables {
                for (i, value) in frame.values[&meta.id].iter().enumerate() {
                    let label = meta.labels.get(i).map(String::as_str).unwrap_or("");
                    let _ = writeln!(out, "{},{},{},{}", frame.year, meta.id, csv_field(label), value);
                }
            }
        }
        out
    }
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}
