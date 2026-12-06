//! `systemimundi` command line tool.
//!
//! ```text
//! systemimundi run          --scenario scenarios/water_reference.toml [--seed N] [--rule veto] [--format json|csv]
//! systemimundi compare      --scenario scenarios/water_reference.toml [--runs 500] [--format table|json|csv]
//! systemimundi assumptions  --scenario scenarios/water_reference.toml [--format table|json]
//! systemimundi sweep        --param mean|all [--steps 11] [--runs 200] [--metric peace|worst|lost] [--tie 0.1]
//! systemimundi modules
//! systemimundi data         [--profile open|commercial]
//! ```
//!
//! Every command takes `--data <dir>` (default `data`): the folder with the data packs
//! (docs/data.md). Scenarios that name a region set (`[regions] set = "..."`) read it from there.
//! And `--models <dir>` (default `models`): the model files scenarios include (docs/model_files.md).
//!
//! `run`, `compare` and `assumptions` accept `--set key=value` (repeatable) to change single
//! values of the scenario, e.g. `--set modules.water_allocation.params.mean=90`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use systemimundi_core::{Catalog, ModuleRegistry, Profile, Scenario, scenario};
use systemimundi_water_allocation as water;

#[derive(Parser)]
#[command(name = "systemimundi", version, about = "Runs SystemiMundi simulation scenarios")]
struct Cli {
    /// Folder with the data packs (one sub-folder per pack, see docs/data.md).
    #[arg(long, global = true, default_value = "data")]
    data: PathBuf,
    /// Folder with the model files scenarios include (`include = [...]`, docs/model_files.md).
    #[arg(long, global = true, default_value = "models")]
    models: PathBuf,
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
    /// Water allocation: varies one assumption (or each one with `--param all`) across its range
    /// and shows how the ranking of the rules changes. See docs/sensitivity.md.
    Sweep {
        #[arg(long, default_value = "scenarios/water_reference.toml")]
        scenario: PathBuf,
        /// Parameter to vary, e.g. `mean`; `all` gives an overview of every parameter.
        #[arg(long, default_value = "all")]
        param: String,
        /// Number of equal steps from the lower to the upper end of the range.
        #[arg(long, default_value_t = 11)]
        steps: u32,
        /// Seeds 1..=runs per step and rule.
        #[arg(long, default_value_t = 200)]
        runs: u32,
        /// Key figure used for the ranking: peace, worst or lost.
        #[arg(long, default_value = "peace")]
        metric: String,
        /// Rules closer than this many percentage points share a place in the ranking.
        #[arg(long, default_value_t = water::DEFAULT_TIE)]
        tie: f64,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
    },
    /// Backtest: runs the scenario and compares it with the observed values named in its
    /// `[backtest]` section (docs/backtest.md).
    Backtest {
        #[arg(long, default_value = "scenarios/population_backtest.toml")]
        scenario: PathBuf,
        #[arg(long = "set", value_name = "KEY=VALUE")]
        set: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Table)]
        format: Format,
    },
    /// Water allocation with real data: groups and water of one country from the pack
    /// `wdi_water_sectors_2026` (docs/formulas/water_sectors.md). Prints the values as JSON, or with
    /// `--overrides` as TOML text to put over a water scenario.
    WaterSectors {
        /// Country id, e.g. EGY (see data/wdi_water_sectors_2026/regions.csv).
        #[arg(long)]
        region: String,
        #[arg(long, default_value_t = water::SECTOR_YEAR)]
        year: i32,
        /// Print only the TOML override text.
        #[arg(long)]
        overrides: bool,
    },
    /// Lists the modules this build knows.
    Modules,
    /// Lists and checks the data packs in `--data`: licence, attribution and files.
    Data {
        /// Only packs usable in this licence profile (open or commercial).
        #[arg(long)]
        profile: Option<String>,
    },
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
    registry.register(systemimundi_inputs::MODULE_ID, systemimundi_inputs::factory);
    registry.register(systemimundi_population::MODULE_ID, systemimundi_population::factory);
    registry.register(systemimundi_population::ages::MODULE_ID, systemimundi_population::ages::factory);
    registry.register(systemimundi_stock_flow::MODULE_ID, systemimundi_stock_flow::factory);
    registry.register(water::MODULE_ID, water::factory);
    registry
}

/// Reads a scenario file, puts in the model files it includes (from `models`) and applies
/// `--set key=value` assignments in the given order.
fn load_scenario(path: &Path, set: &[String], models: &Path) -> Result<Scenario, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut overrides = toml::Table::new();
    for assignment in set {
        let one = scenario::override_from_assignment(assignment).map_err(|e| e.to_string())?;
        scenario::merge(&mut overrides, &one);
    }
    let models = systemimundi_core::models::read_dir(models).map_err(|e| e.to_string())?;
    Scenario::from_toml_with_models(&text, &overrides, &models).map_err(|e| format!("{}: {e}", path.display()))
}

/// The water module's configuration from the scenario (with all `--set` changes).
fn water_config(scenario: &Scenario) -> Result<water::WaterConfig, String> {
    let config = scenario.modules.get(water::MODULE_ID).ok_or("scenario has no water_allocation module")?;
    systemimundi_core::scenario::parse_config(water::MODULE_ID, config).map_err(|e| e.to_string())
}

/// Text output of a sweep over one parameter: one line per step, then the flips.
fn sweep_table(r: &water::SweepResult) -> String {
    let mut s = format!(
        "{} [{}..{}] {}, current {} | metric {}, tie margin {} | {} runs x {} years\n",
        r.param,
        r.range.0,
        r.range.1,
        r.unit,
        r.current,
        r.metric.key(),
        r.tie,
        r.runs,
        r.years
    );
    s += &format!("{:>10}", "value");
    for rule in water::Rule::ALL {
        s += &format!(" {:>9}", rule.key());
    }
    s += "  ranking\n";
    for p in &r.points {
        s += &format!("{:>10}", p.value);
        for row in &p.rows {
            s += &format!(" {:>9.1}", r.metric.of(row));
        }
        s += &format!("  {}\n", water::ranking_text(&p.ranking));
    }
    s += &format!("at current value: {}\n", water::ranking_text(&r.ranking_at_current));
    if r.flips.is_empty() {
        s += "ranking never changes across the range\n";
    }
    for f in &r.flips {
        s += &format!(
            "change between {} and {}: {}  ->  {}  [{}]\n",
            f.between.0,
            f.between.1,
            water::ranking_text(&f.before),
            water::ranking_text(&f.after),
            overtakes_text(f)
        );
    }
    s
}

/// "veto passes council" for real reversals, "tie only" when only ties formed or dissolved.
fn overtakes_text(flip: &water::Flip) -> String {
    if flip.overtakes.is_empty() {
        return "tie only".into();
    }
    flip.overtakes.iter().map(|(a, b)| format!("{} passes {}", a.key(), b.key())).collect::<Vec<_>>().join(", ")
}

fn sweep_csv(results: &[water::SweepResult]) -> String {
    let mut s = String::from("param,value,rule,peace,worst,lost,place\n");
    for r in results {
        for p in &r.points {
            for row in &p.rows {
                let place = p.ranking.iter().position(|place| place.contains(&row.rule)).map_or(0, |i| i + 1);
                s += &format!(
                    "{},{},{},{},{},{},{}\n",
                    r.param,
                    p.value,
                    row.rule.key(),
                    row.peace,
                    row.worst,
                    row.lost,
                    place
                );
            }
        }
    }
    s
}

/// One block per pack: id, title, licence, commercial use, attribution and files.
fn data_table(catalog: &Catalog, profile: Option<Profile>) -> String {
    let mut s = String::new();
    for pack in catalog.packs() {
        let m = &pack.meta;
        if profile == Some(Profile::Commercial) && !m.commercial {
            continue;
        }
        let files: Vec<&str> = pack.files.keys().map(String::as_str).collect();
        s += &format!(
            "{}
  {}
  licence {} | commercial use {} | share alike {} | retrieved {}
  source {}
  attribution: {}
  files: {}
",
            m.id,
            m.title,
            m.license,
            if m.commercial { "yes" } else { "no" },
            if m.share_alike { "yes" } else { "no" },
            m.retrieved,
            m.source,
            m.attribution,
            files.join(", ")
        );
    }
    if s.is_empty() {
        s = "no data packs found
"
        .into();
    }
    if profile == Some(Profile::Commercial) {
        // Not a licence text: a plain note on what `commercial = true` means (docs/data.md).
        s += "
Note: `commercial use yes` only means that the project, reading the licence and terms as published,
found no reason to leave the pack out of commercial use. It is no legal review. Whoever uses external
data checks its terms for their own use and is responsible for that use (docs/data.md).
";
    }
    s
}

/// One line per region: region, simulated, observed, error in the last year, mean absolute error,
/// error of the naive forecast (percent).
fn backtest_csv(b: &serde_json::Value) -> String {
    let mut s = String::from("region,simulated,observed,error_percent,mean_abs_error_percent,naive_error_percent\n");
    for r in b["regions"].as_array().into_iter().flatten() {
        s += &format!(
            "{},{},{},{},{},{}\n",
            r["region"].as_str().unwrap_or(""),
            r["simulated"],
            r["observed"],
            r["error_percent"],
            r["mean_abs_error_percent"],
            r["naive_error_percent"]
        );
    }
    s
}

/// Short text: the key figures, the total by year (every fifth year) and the largest errors.
fn backtest_table(b: &serde_json::Value) -> String {
    let f = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    let text = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    let mut s = format!(
        "{} vs {} ({}), {}-{}\n",
        text(&b["variable"]),
        text(&b["observed"]),
        text(&b["unit"]),
        b["first_year"],
        b["last_year"]
    );
    s += &format!(
        "{} regions compared ({} left out)\n",
        b["regions_compared"],
        b["regions_left_out"].as_array().map_or(0, Vec::len)
    );
    s += &format!(
        "in {}: median error {:.1} % (naive forecast: {:.1} %), within 5 %: {}, within 10 %: {}, closer than naive: {}\n",
        b["last_year"],
        f(&b["median_abs_error_percent"]),
        f(&b["naive_median_abs_error_percent"]),
        b["within_5_percent"],
        b["within_10_percent"],
        b["better_than_naive"]
    );
    s += &format!("{:>6} {:>16} {:>16} {:>9} {:>9}\n", "year", "simulated", "observed", "error %", "naive %");
    let total = b["total"].as_array().cloned().unwrap_or_default();
    for (k, y) in total.iter().enumerate() {
        if k % 5 == 0 || k + 1 == total.len() {
            s += &format!(
                "{:>6} {:>16.0} {:>16.0} {:>9.2} {:>9.2}\n",
                y["year"],
                f(&y["simulated"]),
                f(&y["observed"]),
                f(&y["error_percent"]),
                f(&y["naive_error_percent"])
            );
        }
    }
    let mut regions = b["regions"].as_array().cloned().unwrap_or_default();
    regions.sort_by(|a, c| f(&c["error_percent"]).abs().total_cmp(&f(&a["error_percent"]).abs()));
    s += "largest errors in the last year:\n";
    for r in regions.iter().take(10) {
        s += &format!("  {:<4} {:>8.1} %\n", text(&r["region"]), f(&r["error_percent"]));
    }
    s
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

/// Reads all data packs of the `--data` folder. A missing folder gives an empty catalog.
fn load_catalog(dir: &Path) -> Result<Catalog, String> {
    Catalog::load_dir(dir).map_err(|e| e.to_string())
}

fn run(cli: Cli) -> Result<(), String> {
    let catalog = load_catalog(&cli.data)?;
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
            let scenario = load_scenario(&scenario, &set, &cli.models)?;
            let text = match format {
                Format::Csv => {
                    let mut engine =
                        scenario.build_engine_with_data(&registry(), &catalog).map_err(|e| e.to_string())?;
                    engine.run_to_end().map_err(|e| e.to_string())?;
                    engine.record().to_csv()
                }
                Format::Json | Format::Table => {
                    to_json(&scenario.run_report_with_data(&registry(), &catalog).map_err(|e| e.to_string())?)?
                }
            };
            output(&text, out.as_deref())
        }
        Command::Compare { scenario, runs, set, format } => {
            let scenario = load_scenario(&scenario, &set, &cli.models)?;
            let config = water_config(&scenario)?;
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
        Command::Backtest { scenario, set, format } => {
            let scenario = load_scenario(&scenario, &set, &cli.models)?;
            let report = scenario.backtest_report(&registry(), &catalog).map_err(|e| e.to_string())?;
            let text = match format {
                Format::Json => to_json(&report)?,
                Format::Csv => backtest_csv(&report["backtest"]),
                Format::Table => backtest_table(&report["backtest"]),
            };
            output(&text, None)
        }
        Command::Assumptions { scenario, set, format } => {
            let scenario = load_scenario(&scenario, &set, &cli.models)?;
            let engine = scenario.build_engine_with_data(&registry(), &catalog).map_err(|e| e.to_string())?;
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
        Command::Sweep { scenario, param, steps, runs, metric, tie, set, format } => {
            let scenario = load_scenario(&scenario, &set, &cli.models)?;
            let config = water_config(&scenario)?;
            let metric = water::Metric::parse(&metric)
                .ok_or_else(|| format!("unknown metric '{metric}' (peace, worst, lost)"))?;
            let names: Vec<String> = if param == "all" {
                water::sweepable(&config).map_err(|e| e.to_string())?.into_iter().map(|p| p.name).collect()
            } else {
                vec![param.clone()]
            };
            let mut results = Vec::new();
            for name in &names {
                results.push(
                    water::sweep(&config, scenario.years, runs, name, steps, metric, tie).map_err(|e| e.to_string())?,
                );
            }
            let text = match format {
                // One parameter: the result object; `all`: a list of result objects.
                Format::Json if param == "all" => to_json(&results)?,
                Format::Json => to_json(&results[0])?,
                Format::Csv => sweep_csv(&results),
                Format::Table if param == "all" => {
                    let mut s = format!(
                        "{steps} steps x {runs} runs x {} years, metric {}, tie margin {tie}\n{:<20} {:<12} {:>8}  {:<42} {}\n",
                        scenario.years,
                        metric.key(),
                        "parameter",
                        "range",
                        "current",
                        "ranking at current value",
                        "reversals (a passes b, between values)"
                    );
                    for r in &results {
                        // Only real reversals; changes that merely form or dissolve a tie are left out.
                        let flips: Vec<String> = r
                            .flips
                            .iter()
                            .filter(|f| !f.overtakes.is_empty())
                            .map(|f| format!("{} @{}-{}", overtakes_text(f), f.between.0, f.between.1))
                            .collect();
                        s += &format!(
                            "{:<20} {:<12} {:>8}  {:<42} {}\n",
                            r.param,
                            format!("{}..{}", r.range.0, r.range.1),
                            r.current,
                            water::ranking_text(&r.ranking_at_current),
                            if flips.is_empty() { "none".to_string() } else { flips.join(", ") }
                        );
                    }
                    s
                }
                Format::Table => sweep_table(&results[0]),
            };
            output(&text, None)
        }
        Command::WaterSectors { region, year, overrides } => {
            let pack = catalog.get(water::SECTOR_PACK, Profile::Open).map_err(|e| e.to_string())?;
            let setup = water::sector_setup(pack, &region, year).map_err(|e| e.to_string())?;
            output(&if overrides { setup.overrides } else { to_json(&setup)? }, None)
        }
        Command::Modules => output(&registry().ids().join("\n"), None),
        Command::Data { profile } => {
            let profile = match profile.as_deref() {
                None => None,
                Some("open") => Some(Profile::Open),
                Some("commercial") => Some(Profile::Commercial),
                Some(other) => return Err(format!("unknown profile '{other}' (open, commercial)")),
            };
            output(&data_table(&catalog, profile), None)
        }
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
