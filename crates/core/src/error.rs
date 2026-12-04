//! Error type shared by the engine and all modules.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum EngineError {
    /// The scenario file is malformed or inconsistent.
    Scenario(String),
    /// A module reported a problem (bad configuration, invalid state, ...).
    Module { module: String, message: String },
    /// Module dependencies cannot be resolved (missing writer, duplicate writer, cycle).
    Schedule(String),
    /// A variable was accessed that does not exist or that the module did not declare.
    Variable(String),
    /// A data pack is missing, malformed or not allowed in the chosen licence profile.
    Data(String),
}

impl EngineError {
    pub fn module(module: &str, message: impl Into<String>) -> Self {
        EngineError::Module { module: module.to_string(), message: message.into() }
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Scenario(m) => write!(f, "scenario error: {m}"),
            EngineError::Module { module, message } => write!(f, "module '{module}': {message}"),
            EngineError::Schedule(m) => write!(f, "schedule error: {m}"),
            EngineError::Variable(m) => write!(f, "variable error: {m}"),
            EngineError::Data(m) => write!(f, "data error: {m}"),
        }
    }
}

impl std::error::Error for EngineError {}
