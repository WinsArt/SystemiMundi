# Architecture

*German translation: [de/architektur.md](de/architektur.md)*

## Core idea
The engine (`crates/core`) knows no subject matter. Every topic is a **module** (plugin) that implements
the `Module` interface. Modules never call each other; they read and write **variables** in a shared
world state (`World`) – like stocks and flows in system dynamics models (World3).

```
Scenario file (TOML) ──► ModuleRegistry ──► modules ──► EngineBuilder ──► Engine
                                                          │ checks dependencies
                                                          │ fixes the order
                                                          ▼
                                    year by year: module A ► module B ► ...  ──► Record (JSON/CSV)
```

## Module interface
A module declares (`declare`):
- **writes** – variables only this module writes (with unit, description, label per element)
- **reads** – values of the current year; the writing module runs first
- **reads_previous** – values of the previous year; creates no ordering and so resolves feedback
  loops (population needs food, food needs population)

The engine enforces this: reading or writing anything undeclared is an error.
Every variable has exactly one writer. Cycles without `reads_previous` are rejected.
Between equal-ranked modules the alphabetical id decides – never chance.

Other parts of a module: `init` (initial values, random streams), `step` (one year), `assumptions`
(all parameters with unit, range, source), `summary` (key figures at the end).

## Adding a module
1. Create a crate under `modules/<name>/`, implement `Module`, provide a `factory` function.
2. Add it to the workspace `Cargo.toml` and register it under `registry()` in the CLI and in
   `crates/wasm`.
3. Prefix variable names (`population.total`) and give units.
4. Assumptions in `docs/assumptions/<name>.md`, formulas in `docs/formulas/<name>.md` (German copies
   under `docs/de/`), write a data test.

## Why no runtime plugins (DLLs)?
Rust has no stable binary interface between libraries, and browsers have no DLLs. Plugins are
therefore compiled in (like in the Bevy engine). For contributions without Rust knowledge, a generic
module that loads stock-and-flow models from files (`sd_models`) is planned from milestone 4.

## Planned modules
Population → food/agriculture → energy and climate → economy; politics/conflict only as scenarios.
Before the second module: regions, units and coupling – design proposal in [coupling.md](coupling.md).
