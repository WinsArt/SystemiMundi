//! Deterministic execution order.
//!
//! A module that reads a current-year variable runs after the module that writes it.
//! Among modules that are ready at the same time, the smallest id runs first, so the order
//! never depends on registration order or hashing.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::EngineError;
use crate::module::Declaration;

/// Returns module indices in execution order. `modules` is a list of (id, declaration).
pub fn order(modules: &[(String, Declaration)]) -> Result<Vec<usize>, EngineError> {
    let mut ids = BTreeSet::new();
    for (id, _) in modules {
        if !ids.insert(id.as_str()) {
            return Err(EngineError::Schedule(format!("module '{id}' added twice")));
        }
    }

    // Which module writes which variable; every variable has exactly one writer.
    let mut writer: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, (id, decl)) in modules.iter().enumerate() {
        for var in &decl.writes {
            if let Some(&other) = writer.get(var.id.as_str()) {
                return Err(EngineError::Schedule(format!(
                    "variable '{}' is written by both '{}' and '{id}'",
                    var.id, modules[other].0
                )));
            }
            writer.insert(var.id.as_str(), index);
        }
    }

    // Edges writer -> reader for current-year reads; previous-year reads only need to exist.
    let mut depends_on: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); modules.len()];
    for (index, (id, decl)) in modules.iter().enumerate() {
        for var in decl.reads.iter().chain(decl.reads_previous.iter()) {
            if !writer.contains_key(var.as_str()) {
                return Err(EngineError::Schedule(format!("module '{id}' reads '{var}', but no module writes it")));
            }
        }
        for var in &decl.reads {
            let w = writer[var.as_str()];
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
    use crate::state::VarMeta;

    fn decl(writes: &[&str], reads: &[&str], previous: &[&str]) -> Declaration {
        Declaration {
            writes: writes.iter().map(|w| VarMeta::scalar(w, "1", "")).collect(),
            reads: reads.iter().map(|r| r.to_string()).collect(),
            reads_previous: previous.iter().map(|r| r.to_string()).collect(),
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
}
