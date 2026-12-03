//! Shared world state.
//!
//! The world is a set of named variables. Each variable has a unit, a description and one value
//! per element (e.g. one per group or region). A scalar has exactly one element and no labels.
//! Variable ids are namespaced by the writing module: `water.satisfaction`, `population.total`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::error::EngineError;

/// Description of a variable. Declared by the module that writes it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VarMeta {
    pub id: String,
    pub unit: String,
    pub description: String,
    /// One label per element. Empty for scalars.
    pub labels: Vec<String>,
}

impl VarMeta {
    pub fn scalar(id: &str, unit: &str, description: &str) -> Self {
        VarMeta { id: id.into(), unit: unit.into(), description: description.into(), labels: Vec::new() }
    }

    pub fn vector(id: &str, unit: &str, description: &str, labels: Vec<String>) -> Self {
        VarMeta { id: id.into(), unit: unit.into(), description: description.into(), labels }
    }

    /// Number of values this variable holds.
    pub fn value_count(&self) -> usize {
        self.labels.len().max(1)
    }

    pub fn is_scalar(&self) -> bool {
        self.labels.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Variable {
    meta: VarMeta,
    values: Vec<f64>,
}

/// All variables of a running simulation. Iteration order is by id (BTreeMap), never random.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct World {
    vars: BTreeMap<String, Variable>,
}

impl World {
    pub fn new() -> Self {
        World::default()
    }

    /// Adds a variable, initialised with zeros.
    pub fn register(&mut self, meta: VarMeta) -> Result<(), EngineError> {
        if self.vars.contains_key(&meta.id) {
            return Err(EngineError::Variable(format!("'{}' registered twice", meta.id)));
        }
        let values = vec![0.0; meta.value_count()];
        self.vars.insert(meta.id.clone(), Variable { meta, values });
        Ok(())
    }

    pub fn contains(&self, id: &str) -> bool {
        self.vars.contains_key(id)
    }

    pub fn get(&self, id: &str) -> Result<&[f64], EngineError> {
        self.vars
            .get(id)
            .map(|v| v.values.as_slice())
            .ok_or_else(|| EngineError::Variable(format!("unknown variable '{id}'")))
    }

    pub fn meta(&self, id: &str) -> Result<&VarMeta, EngineError> {
        self.vars.get(id).map(|v| &v.meta).ok_or_else(|| EngineError::Variable(format!("unknown variable '{id}'")))
    }

    pub fn set(&mut self, id: &str, values: &[f64]) -> Result<(), EngineError> {
        let var = self.vars.get_mut(id).ok_or_else(|| EngineError::Variable(format!("unknown variable '{id}'")))?;
        if values.len() != var.values.len() {
            return Err(EngineError::Variable(format!(
                "'{id}' expects {} value(s), got {}",
                var.values.len(),
                values.len()
            )));
        }
        var.values.copy_from_slice(values);
        Ok(())
    }

    /// All variables in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&VarMeta, &[f64])> {
        self.vars.values().map(|v| (&v.meta, v.values.as_slice()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_get_set() {
        let mut w = World::new();
        w.register(VarMeta::vector("a.x", "1", "test", vec!["p".into(), "q".into()])).unwrap();
        assert_eq!(w.get("a.x").unwrap(), &[0.0, 0.0]);
        w.set("a.x", &[1.0, 2.0]).unwrap();
        assert_eq!(w.get("a.x").unwrap(), &[1.0, 2.0]);
        assert!(w.set("a.x", &[1.0]).is_err());
        assert!(w.get("missing").is_err());
        assert!(w.register(VarMeta::scalar("a.x", "1", "dup")).is_err());
    }
}
