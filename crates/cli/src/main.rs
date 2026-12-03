//! `systemimundi` command line tool.
//!
//! ```text
//! systemimundi run          --scenario scenarios/water_reference.toml [--seed N] [--rule veto] [--format json|csv]
//! systemimundi compare      --scenario scenarios/water_reference.toml [--runs 500] [--format table|json|csv]
//! systemimundi assumptions  --scenario scenarios/water_reference.toml [--format table|json]
//! systemimundi modules
//! ```
//!
//! `run`, `compare` and `assumptions` accept `--set key=value` (repeatable) to change single
//! values of the scenario, e.g. `--set modules.water_allocation.params.mean=90`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use systemimundi_core::{ModuleRegistry, Scenario, scenario};
use systemimundi_water_allocation as water;

#[derive(Parser)]
#[command(name = "systemimundi", version, about = "Runs SystemiMundi simulation scenarios")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Runs a scenario and prints the time series of all variables.
    Run {
        #[arg(long, default_value = "scenarios/water_reference.toml")]
        scenario: PathBuf,
        /// Overrides the scenario seed.
        #[arg(long)]
        seed: Option<u64>,
        /// Overrides the water allocation rule (majority, veto, lottery, council).
        #[arg(long)]
        rule: Option<String>,
        /// Changes one scenario value, e.g. `modules.water_allocation.params.mean=90`. Repeatable.
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Json)]
        format: Format,
        /// Write to this file instead of standard output.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Water allocation: compares all rules over seeds 1..=runs.
    Compare {
        #[arg(long, default_value = "scenarios/water_reference.toml")]
        scenario: PathBuf,
        #[arg(long, default_value_t = 500)]
        runs: u32,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
    },
    /// Lists every assumption of the scenario with value, unit, range and source.
    Assumptions {
        #[arg(long, default_value = "scenarios/water_reference.toml")]
        scenario: PathBuf,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
    },
    /// Lists the modules this build knows.
    Modules,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Table,
    Json,
    Csv,
}

/// All modules shipped with this binary. New modules are registered here.
fn registry() -> ModuleRegistry {
    let mut registry = ModuleRegistry::new();
    registry.register(water::MODULE_ID, water::factory);
    registry
}

/// Reads a scenario file and applies `--set key=value` assignments in the given order.
fn load_scenario(path: &Path, set: &[String]) -> Result<Scenario, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut overrides = toml::Table::new();
    for assignment in set {
        let one = scenario::override_from_assignment(assignment).map_err(|e| e.to_string())?;
        scenario::merge(&mut overrides, &one);
    }
    Scenario::from_toml_with_overrides(&text, &overrides).map_err(|e| format!("{}: {e}", path.display()))
}

fn output(text: &str, out: Option<&Path>) -> Result<(), String> {
    match out {
        Some(path) => std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display())),
        None => {
            println!("{text}");
            Ok(())
        }
    }
}

fn to_json(value: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Run { scenario, seed, rule, mut set, format, out } => {
            // --seed and --rule are shortcuts for --set; they are applied last and win.
            if let Some(seed) = seed {
                set.push(format!("seed={seed}"));
            }
            if let Some(rule) = rule {
                if water::Rule::parse(&rule).is_none() {
                    return Err(format!("unknown rule '{rule}' (majority, veto, lottery, council)"));
                }
                set.push(format!("modules.{}.rule=\"{rule}\"", water::MODULE_ID));
            }
            let scenario = load_scenario(&scenario, &set)?;
            let text = match format {
                Format::Csv => {
                    let mut engine = scenario.build_engine(&registry()).map_err(|e| e.to_string())?;
                    engine.run_to_end().map_err(|e| e.to_string())?;
                    engine.record().to_csv()
                }
                Format::Json | Format::Table => to_json(&scenario.run_report(&registry()).map_err(|e| e.to_string())?)?,
            };
            output(&text, out.as_deref())
        }
        Command::Compare { scenario, runs, set, format } => {
            let scenario = load_scenario(&scenario, &set)?;
            let config = scenario.modules.get(water::MODULE_ID).ok_or("scenario has no water_allocation module")?;
            let config: water::WaterConfig =
                systemimundi_core::scenario::parse_config(water::MODULE_ID, config).map_err(|e| e.to_string())?;
            let rows = water::compare(&config.params, &config.groups, scenario.years, runs);
            let text = match format {
                Format::Json => to_json(&rows)?,
                Format::Csv => {
                    let mut s = String::from("rule,name,peace,worst,lost\n");
                    for r in &rows {
                        s += &format!("{},{},{},{},{}\n", r.rule.key(), r.name, r.peace, r.worst, r.lost);
                    }
                    s
                }
                Format::Table => {
                    let mut s = format!("{runs} runs x {} years\n", scenario.years);
                    s += &format!("{:<10} {:>13} {:>16} {:>11}\n", "rule", "peaceful (%)", "worst-off (%)", "lost (%)");
                    for r in &rows {
                        s += &format!("{:<10} {:>13.1} {:>16.1} {:>11.1}\n", r.name, r.peace, r.worst, r.lost);
                    }
                    s
                }
            };
            output(&text, None)
        }
        Command::Assumptions { scenario, set, format } => {
            let scenario = load_scenario(&scenario, &set)?;
            let engine = scenario.build_engine(&registry()).map_err(|e| e.to_string())?;
            let list = engine.assumptions();
            let text = match format {
                Format::Json => to_json(&list)?,
                Format::Table | Format::Csv => {
                    let mut s = String::new();
                    for a in &list {
                        let range = a.range.map(|(lo, hi)| format!("[{lo}..{hi}]")).unwrap_or_default();
                        s += &format!("{:<45} {:>8} {:<18} {:<12} {}\n", a.id, a.value, a.unit, range, a.source);
                    }
                    s
                }
            };
            output(&text, None)
        }
        Command::Modules => output(&registry().ids().join("\n"), None),
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
