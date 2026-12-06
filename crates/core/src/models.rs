//! Model files that scenarios include (docs/model_files.md, "Model files that scenarios include").
//!
//! A model file is a part of a module configuration kept in its own TOML file in `models/`, so that
//! several scenarios can use the same model without copying it. A scenario names the files in an
//! `include` list inside a module section:
//!
//! ```toml
//! [modules.stock_flow.cereals]
//! include = ["cereal_harvest", "cereal_balance"]
//!
//! [modules.stock_flow.cereals.reads]
//! people = { variable = "population_ages.total", unit = "people" }
//! ```
//!
//! What happens, in this order:
//! 1. The included files are put together in the order of the list. Two files may not give the same
//!    key different values: that is an error, so no file silently replaces another.
//! 2. The scenario's own keys in that section are put over the result. Here replacing is wanted: a
//!    scenario can change one formula of an included model.
//! 3. Only then come `--set` changes (overrides), so they reach included values as well.
//!
//! Model files cannot include other model files (one level only, easy to follow).
//! The command line reads `models/` from disk; the browser gets the same texts from the page build.
//! Both call [`expand`], so both see exactly the same scenario.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::EngineError;
use crate::scenario::merge;

/// Model files by name: file name without `.toml` -> text of the file.
pub type Models = BTreeMap<String, String>;

fn model_error(message: String) -> EngineError {
    EngineError::Scenario(format!("{message} (docs/model_files.md)"))
}

/// Reads all `*.toml` files of `dir`. A missing folder gives no model files (not an error), like a
/// missing data folder; a scenario that includes a file then says which one is missing.
pub fn read_dir(dir: &Path) -> Result<Models, EngineError> {
    let mut models = Models::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(models);
    };
    for entry in entries {
        let path = entry.map_err(|e| model_error(format!("{}: {e}", dir.display())))?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let text = std::fs::read_to_string(&path).map_err(|e| model_error(format!("{}: {e}", path.display())))?;
        models.insert(name.to_string(), text);
    }
    Ok(models)
}

/// Replaces every `include` list inside `table` (at any depth) by the included model files,
/// with the table's own keys put over them (see the module text above).
pub fn expand(table: &mut toml::Table, models: &Models) -> Result<(), EngineError> {
    if let Some(list) = table.remove("include") {
        let names = include_names(&list)?;
        let mut base = toml::Table::new();
        // Where each value came from, to name both files when two disagree.
        let mut origin: BTreeMap<String, String> = BTreeMap::new();
        for name in &names {
            let text = models.get(name).ok_or_else(|| {
                let known: Vec<&str> = models.keys().map(String::as_str).collect();
                model_error(format!("include: no model file '{name}' (known: {})", known.join(", ")))
            })?;
            let model: toml::Table =
                toml::from_str(text).map_err(|e| model_error(format!("model file '{name}': {e}")))?;
            if contains_include(&model) {
                return Err(model_error(format!("model file '{name}': model files cannot include other model files")));
            }
            put_together(&mut base, &model, name, "", &mut origin)?;
        }
        merge(&mut base, table);
        *table = base;
        return Ok(());
    }
    for (_, value) in table.iter_mut() {
        if let toml::Value::Table(inner) = value {
            expand(inner, models)?;
        }
    }
    Ok(())
}

/// The names of an `include` value: a list of texts.
fn include_names(list: &toml::Value) -> Result<Vec<String>, EngineError> {
    let toml::Value::Array(items) = list else {
        return Err(model_error(
            "include must be a list of model file names, e.g. include = [\"cereal_harvest\"]".into(),
        ));
    };
    let mut names = Vec::new();
    for item in items {
        match item.as_str() {
            Some(name) => names.push(name.to_string()),
            None => return Err(model_error("include must be a list of model file names (texts)".into())),
        }
    }
    Ok(names)
}

fn contains_include(table: &toml::Table) -> bool {
    table.iter().any(|(key, value)| match value {
        toml::Value::Table(inner) => key == "include" || contains_include(inner),
        _ => key == "include",
    })
}

/// Copies `model` into `base` like [`merge`], but two files may not give one key different values.
/// Equal values are fine (e.g. `per_region = true` in two files).
fn put_together(
    base: &mut toml::Table,
    model: &toml::Table,
    name: &str,
    path: &str,
    origin: &mut BTreeMap<String, String>,
) -> Result<(), EngineError> {
    for (key, value) in model {
        let here = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
        match (base.get_mut(key), value) {
            (Some(toml::Value::Table(inner)), toml::Value::Table(over)) => {
                put_together(inner, over, name, &here, origin)?;
            }
            (Some(existing), _) if existing != value => {
                let first = origin.get(&here).cloned().unwrap_or_default();
                return Err(model_error(format!(
                    "include: '{here}' is given differently in the model files '{first}' and '{name}'"
                )));
            }
            (Some(_), _) => {}
            (None, _) => {
                base.insert(key.clone(), value.clone());
                record_origin(value, &here, name, origin);
            }
        }
    }
    Ok(())
}

/// Notes `name` as the origin of `value` and of everything inside it.
fn record_origin(value: &toml::Value, path: &str, name: &str, origin: &mut BTreeMap<String, String>) {
    origin.insert(path.to_string(), name.to_string());
    if let toml::Value::Table(inner) = value {
        for (key, v) in inner {
            record_origin(v, &format!("{path}.{key}"), name, origin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn models(files: &[(&str, &str)]) -> Models {
        files.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect()
    }

    fn expanded(text: &str, files: &[(&str, &str)]) -> Result<toml::Table, EngineError> {
        let mut table: toml::Table = toml::from_str(text).unwrap();
        expand(&mut table, &models(files))?;
        Ok(table)
    }

    #[test]
    fn files_come_first_and_the_scenario_goes_over_them() {
        let a = "per_region = true\n[constants]\nk = { value = 1.0, unit = \"1\" }\n";
        let b = "per_region = true\n[auxiliaries]\nx = { unit = \"1\", formula = \"k\" }\n";
        let t = expanded(
            "[m]\ninclude = ['a', 'b']\n[m.constants]\nk = { value = 2.0 }\n[m.data]\nd = 1\n",
            &[("a", a), ("b", b)],
        )
        .unwrap();
        let want: toml::Table = toml::from_str(
            "[m]\nper_region = true\n[m.constants]\nk = { value = 2.0, unit = \"1\" }\n\
             [m.auxiliaries]\nx = { unit = \"1\", formula = \"k\" }\n[m.data]\nd = 1\n",
        )
        .unwrap();
        assert_eq!(t, want);
    }

    #[test]
    fn two_files_may_not_disagree() {
        let a = "[auxiliaries]\nx = { unit = \"1\", formula = \"1\" }\n";
        let b = "[auxiliaries]\nx = { unit = \"1\", formula = \"2\" }\n";
        let e = expanded("[m]\ninclude = ['a', 'b']\n", &[("a", a), ("b", b)]).unwrap_err().to_string();
        assert!(e.contains("auxiliaries.x.formula") && e.contains("'a'") && e.contains("'b'"), "{e}");
    }

    #[test]
    fn unknown_names_nesting_and_wrong_lists_are_errors() {
        assert!(expanded("[m]\ninclude = ['nope']\n", &[]).unwrap_err().to_string().contains("nope"));
        assert!(expanded("[m]\ninclude = 'a'\n", &[("a", "")]).is_err());
        assert!(expanded("[m]\ninclude = [1]\n", &[("a", "")]).is_err());
        let nested = expanded("[m]\ninclude = ['a']\n", &[("a", "include = ['b']\n"), ("b", "")]);
        assert!(nested.unwrap_err().to_string().contains("cannot include"));
    }
}
