//! Deterministic execution order and the checks that go with it.
//!
//! A module that reads a current-year variable runs after the module that writes it.
//! Among modules that are ready at the same time, the smallest id runs first, so the order
//! never depends on registration order or hashing.
//!
//! Checked here as well: every variable has exactly one writer and a unit from the fixed list,
//! every read variable is written by some module, and the reader expects the writer's unit.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::EngineError;
use crate::module::Declaration;
use crate::state::VarMeta;
use crate::units;

/// Returns module indices in execution order. `modules` is a list of (id, declaration).
pub fn order(modules: &[(String, Declaration)]) -> Result<Vec<usize>, EngineError> {
    let mut ids = BTreeSet::new();
    for (id, _) in modules {
        if !ids.insert(id.as_str()) {
            return Err(EngineError::Schedule(format!("module '{id}' added twice")));
        }
    }

    // Which module writes which variable; every variable has exactly one writer and a known unit.
    let mut writer: BTreeMap<&str, (usize, &VarMeta)> = BTreeMap::new();
    for (index, (id, decl)) in modules.iter().enumerate() {
        for var in &decl.writes {
            if let Some(&(other, _)) = writer.get(var.id.as_str()) {
                return Err(EngineError::Schedule(format!(
                    "variable '{}' is written by both '{}' and '{id}'",
                    var.id, modules[other].0
                )));
            }
            units::check(&var.unit, &format!("variable '{}' of module '{id}'", var.id))?;
            writer.insert(var.id.as_str(), (index, var));
        }
    }

    // Every read exists and has the expected unit. Edges writer -> reader for current-year
    // reads; previous-year reads create no edge.
    let mut depends_on: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); modules.len()];
    for (index, (id, decl)) in modules.iter().enumerate() {
        for read in decl.reads.iter().chain(decl.reads_previous.iter()) {
            let Some(&(w, meta)) = writer.get(read.id.as_str()) else {
                return Err(EngineError::Schedule(format!(
                    "module '{id}' reads '{}', but no module writes it",
                    read.id
                )));
            };
            if meta.unit != read.unit {
                return Err(EngineError::Schedule(format!(
                    "module '{id}' expects '{}' in '{}', but module '{}' writes it in '{}' (units are never converted automatically)",
                    read.id, read.unit, modules[w].0, meta.unit
                )));
            }
        }
        for read in &decl.reads {
            let (w, _) = writer[read.id.as_str()];
            if w != index {
                depends_on[index].insert(w);
            }
        }
    }

    // Kahn's algorithm, ready set ordered by module id.
    let mut result = Vec::with_capacity(modules.len());
    let mut done = vec![false; modules.len()];
    while result.len() < modules.len() {
        let next = (0..modules.len())
            .filter(|&i| !done[i] && depends_on[i].iter().all(|&d| done[d]))
            .min_by(|&a, &b| modules[a].0.cmp(&modules[b].0));
        match next {
            Some(i) => {
                done[i] = true;
                result.push(i);
            }
            None => {
                let stuck: Vec<&str> =
                    (0..modules.len()).filter(|&i| !done[i]).map(|i| modules[i].0.as_str()).collect();
                return Err(EngineError::Schedule(format!(
                    "dependency cycle between {stuck:?}; break it by moving one read to `reads_previous`"
                )));
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::Read;

    fn decl(writes: &[&str], reads: &[&str], previous: &[&str]) -> Declaration {
        Declaration {
            writes: writes.iter().map(|w| VarMeta::scalar(w, "1", "")).collect(),
            reads: reads.iter().map(|r| Read::new(r, "1")).collect(),
            reads_previous: previous.iter().map(|r| Read::new(r, "1")).collect(),
        }
    }

    #[test]
    fn writers_run_before_readers() {
        let mods = vec![
            ("food".to_string(), decl(&["food.supply"], &["population.total"], &[])),
            ("population".to_string(), decl(&["population.total"], &[], &["food.supply"])),
        ];
        assert_eq!(order(&mods).unwrap(), vec![1, 0]);
    }

    #[test]
    fn ties_are_broken_by_id() {
        let mods = vec![("b".to_string(), decl(&["b.x"], &[], &[])), ("a".to_string(), decl(&["a.x"], &[], &[]))];
        assert_eq!(order(&mods).unwrap(), vec![1, 0]);
    }

    #[test]
    fn errors() {
        let cycle =
            vec![("a".to_string(), decl(&["a.x"], &["b.x"], &[])), ("b".to_string(), decl(&["b.x"], &["a.x"], &[]))];
        assert!(order(&cycle).is_err());
        let missing = vec![("a".to_string(), decl(&[], &["nobody.x"], &[]))];
        assert!(order(&missing).is_err());
        let double = vec![("a".to_string(), decl(&["x"], &[], &[])), ("b".to_string(), decl(&["x"], &[], &[]))];
        assert!(order(&double).is_err());
    }

    #[test]
    fn units_are_checked_not_converted() {
        let writer =
            Declaration { writes: vec![VarMeta::scalar("population.total", "people", "")], ..Default::default() };
        let reader = |unit: &str| Declaration {
            writes: vec![VarMeta::scalar("food.need", "t/year", "")],
            reads: vec![Read::new("population.total", unit)],
            ..Default::default()
        };
        let ok = vec![("population".to_string(), writer.clone()), ("food".to_string(), reader("people"))];
        assert!(order(&ok).is_ok());
        let wrong = vec![("population".to_string(), writer.clone()), ("food".to_string(), reader("t/year"))];
        let message = order(&wrong).unwrap_err().to_string();
        assert!(message.contains("food") && message.contains("population") && message.contains("people"), "{message}");
        let unknown = Declaration { writes: vec![VarMeta::scalar("a.x", "persons", "")], ..Default::default() };
        assert!(order(&[("a".to_string(), unknown)]).is_err());
    }
}
