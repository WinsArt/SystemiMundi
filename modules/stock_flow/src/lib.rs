//! Stock-and-flow models written as text, without Rust (docs/model_files.md).
//!
//! A model is a section `[modules.stock_flow.<name>]` of the scenario file. It lists
//!
//! - `constants`: every number of the model, with unit, range and source (listed as assumptions),
//! - `data`: time series from a data pack (value of the simulated year, or of the year before),
//! - `learned`: values learned from a series of a data pack in the years before the first simulated
//!   year (last value, mean, slope, end of the trend line) – for forecasts and backtests,
//! - `reads`: variables of other modules (this year, or the year before; one named element of a
//!   variable with groups, e.g. the group "Agriculture" of `water.supply_ratio`),
//! - `auxiliaries`: values calculated with a formula, internal unless `write = true`,
//! - `flows`: amounts per year calculated with a formula,
//! - `stocks`: amounts that change only through flows.
//!
//! Every year, for every region (or once, if the model is not per region):
//!
//! ```text
//! 1. auxiliaries and flows, each with its formula, in an order where every name is known first
//!    (stocks have their value from the end of the year before);
//! 2. stock(Y) = stock(Y-1) ± flow × dt ± ...   in the order written in `change`, dt = 1 year.
//! ```
//!
//! Stocks and flows are written to the world as `<name>.<element>` (e.g. `grain.store`) and appear in
//! the results (unless `write = false`); their units must be in the engine's unit list. Formulas are checked for units before
//! the first year: `t/year + t` is an error, never a silent result.

pub mod dims;
pub mod formula;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use systemimundi_core::num::{js_max, sum};
use systemimundi_core::scenario::parse_config;
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, Read, VarMeta};

use dims::Dim;
use formula::Expr;

pub const MODULE_ID: &str = "stock_flow";

/// Names that formulas use for functions or the time step; no element may be called this way.
const RESERVED: &[&str] = &["dt", "min", "max", "if", "exp", "ln", "normal"];

// ---- The file format -------------------------------------------------------------------------

/// One model, `[modules.stock_flow.<name>]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSpec {
    #[serde(default)]
    pub description: String,
    /// One value per region of the scenario (true) or one value for the whole world (false).
    #[serde(default)]
    pub per_region: bool,
    /// Optional: a data pack with replacement values for `learned` (docs/model_files.md). A region without
    /// a value in one of the years gets the value of the series `<model>.<learned value>` of this pack for
    /// the year before the first simulated year. The summary counts them (`estimated_values`).
    #[serde(default)]
    pub estimates: Option<String>,
    #[serde(default)]
    pub constants: BTreeMap<String, ConstantSpec>,
    #[serde(default)]
    pub data: BTreeMap<String, DataSpec>,
    #[serde(default)]
    pub learned: BTreeMap<String, LearnedSpec>,
    #[serde(default)]
    pub reads: BTreeMap<String, ReadSpec>,
    #[serde(default)]
    pub auxiliaries: BTreeMap<String, AuxiliarySpec>,
    #[serde(default)]
    pub flows: BTreeMap<String, FlowSpec>,
    #[serde(default)]
    pub stocks: BTreeMap<String, StockSpec>,
}

/// A number of the model: `{ value = 3.0, unit = "t/ha/year", range = [1.0, 8.0], source = "..." }`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstantSpec {
    #[serde(default)]
    pub value: Option<f64>,
    /// One value per region instead of `value` (per-region models only); must name every region.
    #[serde(default)]
    pub per_region: Option<BTreeMap<String, f64>>,
    pub unit: String,
    #[serde(default)]
    pub range: Option<(f64, f64)>,
    pub source: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// A series of a data pack: `{ pack = "...", series = "births", unit = "people/year" }`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataSpec {
    pub pack: String,
    pub series: String,
    /// Must equal the unit of the series; never converted.
    pub unit: String,
    /// "current" (default): the value of the simulated year; "previous": of the year before.
    #[serde(default)]
    pub year: Option<String>,
}

/// A value learned from a series of a data pack, from the `years` years before the first simulated
/// year only (nothing later is read):
/// `{ pack = "...", series = "cereal_yield", unit = "t/ha/year", method = "slope", years = 10 }`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LearnedSpec {
    pub pack: String,
    pub series: String,
    /// The unit of the result: the unit of the series, or for `slope` the unit of the series per year.
    pub unit: String,
    /// "last": the value of the year before the first; "mean": the mean over `years`; "median": the
    /// middle value over `years` (the mean of the two middle ones for an even number); "slope": the
    /// slope of the straight line through `years` (least squares, per year); "trend_end": the value of
    /// that line in the year before the first.
    pub method: String,
    /// How many years before the first simulated year (1–50; at least 2 for a line).
    #[serde(default)]
    pub years: Option<u32>,
    /// Optional: learn from `series` divided by this series, year by year, e.g. GDP per person:
    /// `per = { pack = "un_wpp_2024_population", series = "population" }`. The unit is then the unit
    /// of `series` divided by the unit of `per`.
    #[serde(default)]
    pub per: Option<PerSpec>,
    /// Optional: the last year to learn from, for a series that ends before the year before the first
    /// simulated year (e.g. a source that ends in 2023 for a run from 2025). The years end at `until`
    /// or at the year before the first, whichever is earlier, so nothing from the first simulated year
    /// on is ever read.
    #[serde(default)]
    pub until: Option<i32>,
    /// Optional: what a region gets that has no value in one of the years. "median": the median of the
    /// learned values of the other regions (sorted, so the order of the regions does not matter); or the
    /// name of another learned value from a second source (which itself may only use "median"), times
    /// the constant `missing_factor` that converts its unit into this one. Without it a missing value
    /// is an error.
    #[serde(default)]
    pub missing: Option<String>,
    /// With `missing` naming another learned value: the name of a constant whose unit is this unit
    /// divided by the unit of the other value (e.g. 1 international dollar per dollar).
    #[serde(default)]
    pub missing_factor: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// The series a learned value is divided by (`per` of [`LearnedSpec`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerSpec {
    pub pack: String,
    pub series: String,
}

/// A variable of another module: `{ variable = "population.total", unit = "people" }`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadSpec {
    pub variable: String,
    pub unit: String,
    /// "current" (default): this year's value, the other module runs first; "previous": the value at
    /// the end of the year before (for feedback loops).
    #[serde(default)]
    pub year: Option<String>,
    /// Only this element of the variable, by its label (e.g. the group "Agriculture" of
    /// `water.supply_ratio`): one value for all regions.
    #[serde(default)]
    pub element: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuxiliarySpec {
    pub unit: String,
    pub formula: String,
    /// Also write it to the world (and the results) as `<model>.<name>`; its unit must then be in
    /// the engine's unit list.
    #[serde(default)]
    pub write: bool,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlowSpec {
    /// Unit of a stock per year, e.g. `t/year` for a stock in `t`.
    pub unit: String,
    pub formula: String,
    /// Written to the world and the results (default). `false` keeps it internal; its unit then
    /// need not be in the engine's unit list.
    #[serde(default = "yes")]
    pub write: bool,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StockSpec {
    pub unit: String,
    /// Formula for the value at the end of the year before the first simulated year. May use
    /// constants, data (of that year) and reads of the current year.
    pub initial: String,
    /// The flows that change the stock, with their signs, e.g. `"births - deaths + migration"`.
    /// Applied in this order: stock + births × dt − deaths × dt + migration × dt.
    #[serde(default)]
    pub change: String,
    /// Never below 0: a smaller result is set to 0 and counted in the summary.
    #[serde(default)]
    pub nonnegative: bool,
    /// Written to the world and the results (default); `false` keeps it internal.
    #[serde(default = "yes")]
    pub write: bool,
    #[serde(default)]
    pub description: Option<String>,
}

fn yes() -> bool {
    true
}

// ---- A model, checked and ready to run --------------------------------------------------------

/// What a name of the model stands for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    TimeStep,
    Constant,
    Data,
    Learned,
    Read,
    Stock,
    Auxiliary,
    Flow,
}

/// One stock with its initial formula and its flows (slot and sign: +1 or −1).
struct Stock {
    slot: usize,
    initial: Expr,
    change: Vec<(f64, usize)>,
    nonnegative: bool,
    /// Region-years set to 0 because the result was below 0.
    clamped: u32,
}

/// A series of a data pack and its values, filled in `init`.
struct DataSlot {
    slot: usize,
    spec: DataSpec,
    /// 1 if the value of the year before the current one is wanted.
    back: i32,
    /// Used in the initial value of a stock, so also needed for the year before the first.
    in_initial: bool,
    /// First year in `rows`.
    first_year: i32,
    /// Values per year (from `first_year`) and region.
    rows: Vec<Vec<f64>>,
}

/// A variable of another module read into a slot.
#[derive(Clone)]
struct ReadSlot {
    slot: usize,
    variable: String,
    /// The value at the end of the year before (feedback loops).
    previous: bool,
    /// Only the element with this label (one value for all regions).
    element: Option<String>,
}

/// A learned value and the years it comes from.
struct LearnedSlot {
    slot: usize,
    spec: LearnedSpec,
    years: u32,
}

struct Model {
    name: String,
    spec: ModelSpec,
    /// Name, kind and unit of every slot; slot 0 is `dt`.
    names: Vec<String>,
    kinds: Vec<Kind>,
    dims: Vec<Dim>,
    /// Current values of every slot: one per region, or one for the whole world (scalars, constants
    /// with one value).
    slots: Vec<Vec<f64>>,
    data: Vec<DataSlot>,
    learned: Vec<LearnedSlot>,
    /// The variables of other modules this model reads.
    reads: Vec<ReadSlot>,
    stocks: Vec<Stock>,
    /// Auxiliaries and flows in calculation order.
    order: Vec<(usize, Expr)>,
    /// Slots written to the world, with their variable id.
    writes: Vec<(usize, String)>,
    /// Learned values taken from the pack `estimates` (regions x learned values).
    estimated: u32,
}

fn error(model: &str, message: String) -> EngineError {
    EngineError::module(MODULE_ID, format!("model '{model}': {message}"))
}

fn valid_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// "current" or "previous" → 0 or 1.
fn year_back(year: &Option<String>) -> Result<i32, String> {
    match year.as_deref() {
        None | Some("current") => Ok(0),
        Some("previous") => Ok(1),
        Some(other) => Err(format!("year = \"{other}\": use \"current\" or \"previous\"")),
    }
}

impl Model {
    /// Checks the model completely: names, formulas, units, order. Nothing is calculated yet.
    fn new(name: &str, spec: ModelSpec) -> Result<Model, EngineError> {
        let fail = |m: String| error(name, m);
        if !valid_name(name) {
            return Err(fail("model names use only a-z, 0-9 and _ and start with a letter".into()));
        }
        let mut model = Model {
            name: name.to_string(),
            spec: spec.clone(),
            names: vec!["dt".into()],
            kinds: vec![Kind::TimeStep],
            dims: vec![Dim::year()],
            slots: Vec::new(),
            data: Vec::new(),
            learned: Vec::new(),
            reads: Vec::new(),
            stocks: Vec::new(),
            order: Vec::new(),
            writes: Vec::new(),
            estimated: 0,
        };
        let unit = |element: &str, text: &str| Dim::parse(text).map_err(|e| fail(format!("'{element}': {e}")));

        // Every name once, in a fixed order of kinds.
        let add = |model: &mut Model, element: &str, kind: Kind, dim: Dim| -> Result<usize, EngineError> {
            if !valid_name(element) || RESERVED.contains(&element) {
                return Err(fail(format!("'{element}' is not a valid name (a-z, 0-9, _; not one of {RESERVED:?})")));
            }
            if model.names.iter().any(|n| n == element) {
                return Err(fail(format!("the name '{element}' is used twice")));
            }
            model.names.push(element.to_string());
            model.kinds.push(kind);
            model.dims.push(dim);
            Ok(model.names.len() - 1)
        };
        for (element, c) in &spec.constants {
            match (c.value, &c.per_region) {
                (Some(_), None) => {}
                (None, Some(_)) if spec.per_region => {}
                (None, Some(_)) => {
                    return Err(fail(format!("constant '{element}': per_region values need `per_region = true`")));
                }
                _ => return Err(fail(format!("constant '{element}': give exactly one of `value` or `per_region`"))),
            }
            let values = c.value.into_iter().chain(c.per_region.iter().flat_map(|m| m.values().copied()));
            if values.into_iter().any(|v| !v.is_finite()) {
                return Err(fail(format!("constant '{element}': values must be finite numbers")));
            }
            if c.source.trim().is_empty() {
                return Err(fail(format!("constant '{element}': every constant needs a `source`")));
            }
            if let Some((lo, hi)) = c.range
                && (lo.is_nan() || hi.is_nan() || lo > hi)
            {
                return Err(fail(format!("constant '{element}': range must be [low, high]")));
            }
            let dim = unit(element, &c.unit)?;
            add(&mut model, element, Kind::Constant, dim)?;
        }
        for (element, d) in &spec.data {
            if !spec.per_region {
                return Err(fail(format!("data '{element}': data series are per region; set `per_region = true`")));
            }
            let back = year_back(&d.year).map_err(|e| fail(format!("data '{element}': {e}")))?;
            let dim = unit(element, &d.unit)?;
            let slot = add(&mut model, element, Kind::Data, dim)?;
            model.data.push(DataSlot {
                slot,
                spec: d.clone(),
                back,
                in_initial: false,
                first_year: 0,
                rows: Vec::new(),
            });
        }
        for (element, l) in &spec.learned {
            let at = |m: &str| fail(format!("learned '{element}': {m}"));
            if !spec.per_region {
                return Err(at("data series are per region; set `per_region = true`"));
            }
            let years = match (l.method.as_str(), l.years) {
                ("last", None | Some(1)) => 1,
                ("last", Some(_)) => return Err(at("`last` uses one year; leave out `years`")),
                ("mean" | "median", Some(k @ 1..=50)) | ("slope" | "trend_end", Some(k @ 2..=50)) => k,
                ("mean" | "median" | "slope" | "trend_end", _) => {
                    return Err(at("`years` must be 1–50 for a mean or median and 2–50 for a line"));
                }
                (other, _) => {
                    return Err(at(&format!(
                        "method \"{other}\": use \"last\", \"mean\", \"median\", \"slope\" or \"trend_end\""
                    )));
                }
            };
            match (l.missing.as_deref(), l.missing_factor.as_deref()) {
                (None | Some("median"), None) => {}
                (None | Some("median"), Some(_)) => {
                    return Err(at("`missing_factor` only with `missing` naming another learned value"));
                }
                (Some(other), factor) => {
                    let Some(o) = spec.learned.get(other) else {
                        return Err(at(&format!(
                            "missing = \"{other}\": use \"median\" or the name of another learned value"
                        )));
                    };
                    if !matches!(o.missing.as_deref(), None | Some("median")) {
                        return Err(at(&format!("missing = \"{other}\": that value itself may only use \"median\"")));
                    }
                    let Some(f) = factor.and_then(|f| spec.constants.get(f)) else {
                        return Err(at(&format!(
                            "missing = \"{other}\" needs `missing_factor`, the name of a constant in {} per {}",
                            l.unit, o.unit
                        )));
                    };
                    let need = unit(element, &l.unit)?.divided_by(&unit(other, &o.unit)?);
                    if unit(element, &f.unit)? != need {
                        return Err(at(&format!(
                            "missing_factor: the constant is in {}, but must be in {need}",
                            f.unit
                        )));
                    }
                }
            }
            let dim = unit(element, &l.unit)?;
            let slot = add(&mut model, element, Kind::Learned, dim)?;
            model.learned.push(LearnedSlot { slot, spec: l.clone(), years });
        }
        // A learned value that falls back on another one is learned after it.
        model.learned.sort_by_key(|l| matches!(l.spec.missing.as_deref(), Some(m) if m != "median"));
        for (element, r) in &spec.reads {
            if !r.variable.contains('.') {
                return Err(fail(format!("read '{element}': variables have the form topic.name")));
            }
            let back = year_back(&r.year).map_err(|e| fail(format!("read '{element}': {e}")))?;
            let dim = unit(element, &r.unit)?;
            let slot = add(&mut model, element, Kind::Read, dim)?;
            model.reads.push(ReadSlot {
                slot,
                variable: r.variable.clone(),
                previous: back == 1,
                element: r.element.clone(),
            });
        }
        for (element, s) in &spec.stocks {
            let dim = unit(element, &s.unit)?;
            add(&mut model, element, Kind::Stock, dim)?;
        }
        for (element, a) in &spec.auxiliaries {
            let dim = unit(element, &a.unit)?;
            add(&mut model, element, Kind::Auxiliary, dim)?;
        }
        for (element, f) in &spec.flows {
            let dim = unit(element, &f.unit)?;
            add(&mut model, element, Kind::Flow, dim)?;
        }

        // Formulas: read, resolve names, check units.
        let slot_of = |n: &str| model.names.iter().position(|x| x == n);
        let unit_of = |n: &str| slot_of(n).map(|s| model.dims[s].clone()).unwrap_or_default();
        let compile = |element: &str, text: &str, want: &Dim| -> Result<Expr, EngineError> {
            let at = |e: String| fail(format!("'{element}' = {text:?}: {e}"));
            let mut expr = formula::parse(text).map_err(at)?;
            expr.resolve(&slot_of).map_err(at)?;
            let got = expr.unit(&unit_of).map_err(at)?;
            if &got != want {
                return Err(at(format!("the formula gives {got}, but the unit is {want}")));
            }
            Ok(expr)
        };
        let mut formulas: BTreeMap<usize, Expr> = BTreeMap::new();
        for (element, a) in &spec.auxiliaries {
            let slot = slot_of(element).expect("added above");
            formulas.insert(slot, compile(element, &a.formula, &model.dims[slot])?);
        }
        for (element, f) in &spec.flows {
            let slot = slot_of(element).expect("added above");
            formulas.insert(slot, compile(element, &f.formula, &model.dims[slot])?);
        }
        let mut stocks = Vec::new();
        for (element, s) in &spec.stocks {
            let slot = slot_of(element).expect("added above");
            let initial = compile(element, &s.initial, &model.dims[slot])?;
            for used in initial.names() {
                let s = slot_of(&used).expect("resolved");
                let previous_read = model.reads.iter().any(|r| r.slot == s && r.previous);
                let allowed = matches!(model.kinds[s], Kind::Constant | Kind::Data | Kind::Learned | Kind::Read)
                    && !previous_read;
                if !allowed {
                    return Err(fail(format!(
                        "stock '{element}': the initial value may use constants, data, learned values and reads \
                         of the current year, not '{used}'"
                    )));
                }
            }
            // `change`: flows with signs, e.g. "births - deaths + migration".
            let flow_unit = model.dims[slot].divided_by(&Dim::year());
            let mut change = Vec::new();
            let text = s.change.replace('+', " + ").replace('-', " - ");
            let mut sign = 1.0;
            let mut expect_flow = true;
            for word in text.split_whitespace() {
                match (word, expect_flow) {
                    ("+", false) => (sign, expect_flow) = (1.0, true),
                    ("-", false) => (sign, expect_flow) = (-1.0, true),
                    ("-", true) if change.is_empty() && sign == 1.0 => sign = -1.0,
                    (flow, true) if !["+", "-"].contains(&flow) => {
                        let f = slot_of(flow).filter(|f| model.kinds[*f] == Kind::Flow).ok_or_else(|| {
                            fail(format!(
                                "stock '{element}': change = {:?}: '{flow}' is not a flow of this model",
                                s.change
                            ))
                        })?;
                        if model.dims[f] != flow_unit {
                            return Err(fail(format!(
                                "stock '{element}' is in {}, so its flows must be in {flow_unit}; '{flow}' is in {}",
                                model.dims[slot], model.dims[f]
                            )));
                        }
                        change.push((sign, f));
                        expect_flow = false;
                    }
                    _ => {
                        return Err(fail(format!(
                            "stock '{element}': change = {:?} must be flows joined by + and -, e.g. \"in - out\"",
                            s.change
                        )));
                    }
                }
            }
            if expect_flow && !change.is_empty() {
                return Err(fail(format!("stock '{element}': change = {:?} ends with a sign", s.change)));
            }
            for used in initial.names() {
                if let Some(d) = model.data.iter_mut().find(|d| model.names[d.slot] == used) {
                    d.in_initial = true;
                }
            }
            stocks.push(Stock { slot, initial, change, nonnegative: s.nonnegative, clamped: 0 });
        }
        model.stocks = stocks;

        // Calculation order: a formula runs after the auxiliaries and flows it uses. Among those that
        // are ready, the alphabetically first name goes first – never chance.
        let mut waiting: BTreeMap<String, (usize, BTreeSet<usize>)> = BTreeMap::new();
        for (slot, expr) in &formulas {
            let needs = expr
                .names()
                .iter()
                .map(|n| slot_of(n).expect("resolved"))
                .filter(|s| matches!(model.kinds[*s], Kind::Auxiliary | Kind::Flow))
                .collect();
            waiting.insert(model.names[*slot].clone(), (*slot, needs));
        }
        let mut done: BTreeSet<usize> = BTreeSet::new();
        while !waiting.is_empty() {
            let ready = waiting.iter().find(|(_, (_, needs))| needs.is_subset(&done)).map(|(n, _)| n.clone());
            let Some(next) = ready else {
                let names: Vec<&String> = waiting.keys().collect();
                return Err(fail(format!(
                    "these formulas need each other in the same year: {names:?}; break the loop with a stock \
                     or a read of the previous year"
                )));
            };
            let (slot, _) = waiting.remove(&next).expect("found");
            done.insert(slot);
            model.order.push((slot, formulas.remove(&slot).expect("compiled")));
        }

        // What other modules and the results see.
        for (slot, kind) in model.kinds.iter().enumerate() {
            let written = match kind {
                Kind::Stock => spec.stocks[&model.names[slot]].write,
                Kind::Flow => spec.flows[&model.names[slot]].write,
                Kind::Auxiliary => spec.auxiliaries[&model.names[slot]].write,
                _ => false,
            };
            if written {
                model.writes.push((slot, format!("{name}.{}", model.names[slot])));
            }
        }
        Ok(model)
    }

    fn description(&self, slot: usize) -> String {
        let element = &self.names[slot];
        let given = match self.kinds[slot] {
            Kind::Stock => self.spec.stocks[element].description.clone(),
            Kind::Flow => self.spec.flows[element].description.clone(),
            Kind::Auxiliary => self.spec.auxiliaries[element].description.clone(),
            Kind::Constant => self.spec.constants[element].description.clone(),
            Kind::Learned => self.spec.learned[element].description.clone(),
            _ => None,
        };
        given.unwrap_or_else(|| format!("'{element}' of the model '{}' (scenario file)", self.name))
    }

    fn unit_text(&self, slot: usize) -> String {
        let element = &self.names[slot];
        match self.kinds[slot] {
            Kind::Stock => self.spec.stocks[element].unit.clone(),
            Kind::Flow => self.spec.flows[element].unit.clone(),
            Kind::Auxiliary => self.spec.auxiliaries[element].unit.clone(),
            Kind::Constant => self.spec.constants[element].unit.clone(),
            Kind::Data => self.spec.data[element].unit.clone(),
            Kind::Learned => self.spec.learned[element].unit.clone(),
            Kind::Read => self.spec.reads[element].unit.clone(),
            Kind::TimeStep => "year".into(),
        }
    }

    /// Values of a variable of another module, checked against the size of this model.
    fn read_values(&self, values: &[f64], variable: &str, n: usize) -> Result<Vec<f64>, EngineError> {
        if values.len() == 1 || values.len() == n {
            Ok(values.to_vec())
        } else {
            Err(error(
                &self.name,
                format!(
                    "'{variable}' has {} values; this model needs one {}",
                    values.len(),
                    if self.spec.per_region { "per region or one for all" } else { "for the whole world" }
                ),
            ))
        }
    }

    /// Calculates `expr` for all `n` regions and checks the result.
    fn calculate(
        &self,
        expr: &Expr,
        n: usize,
        element: &str,
        year: i32,
        regions: &[String],
    ) -> Result<Vec<f64>, EngineError> {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let v = expr.eval(&self.slots, i, n);
            if !v.is_finite() {
                let place = regions.get(i).map(|r| format!(", region {r}")).unwrap_or_default();
                return Err(error(
                    &self.name,
                    format!("'{element}' in {year}{place} is {v} (not a finite number) – check divisions and ln"),
                ));
            }
            out.push(v);
        }
        Ok(out)
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        if self.spec.per_region && regions.is_empty() {
            return Err(error(&self.name, "`per_region = true` needs a [regions] section in the scenario".into()));
        }
        let n = if self.spec.per_region { regions.len() } else { 1 };
        let start = ctx.year();
        let last = start + ctx.steps() as i32 - 1;
        self.slots = vec![vec![0.0; n]; self.names.len()];
        self.slots[0] = vec![1.0]; // dt = 1 year

        for (slot, element) in self.names.clone().iter().enumerate() {
            if self.kinds[slot] != Kind::Constant {
                continue;
            }
            let c = &self.spec.constants[element];
            self.slots[slot] = match (&c.per_region, c.value) {
                (Some(by_region), _) => {
                    if let Some(extra) = by_region.keys().find(|r| !regions.contains(r)) {
                        return Err(error(
                            &self.name,
                            format!("constant '{element}': region '{extra}' is not in [regions]"),
                        ));
                    }
                    let mut values = Vec::with_capacity(n);
                    for region in &regions {
                        let v = by_region.get(region).ok_or_else(|| {
                            error(&self.name, format!("constant '{element}': no value for region '{region}'"))
                        })?;
                        values.push(*v);
                    }
                    values
                }
                (None, Some(v)) => vec![v],
                (None, None) => unreachable!("checked in Model::new"),
            };
        }

        // Data: every year that will be asked for, read now – and no other, so a series may start
        // just where the model needs it. A missing value is an error, never filled in.
        for d in &mut self.data {
            let series = ctx.data(&d.spec.pack)?.series(&d.spec.series)?;
            if series.unit != d.spec.unit {
                return Err(error(
                    &self.name,
                    format!(
                        "series '{}' of pack '{}' is in '{}', the model says '{}'; units are never converted",
                        d.spec.series, d.spec.pack, series.unit, d.spec.unit
                    ),
                ));
            }
            d.first_year = start - d.back - i32::from(d.in_initial);
            d.rows.clear();
            for year in d.first_year..=last - d.back {
                let mut row = Vec::with_capacity(n);
                for region in &regions {
                    let v = series.get(region, year).map_err(|e| {
                        error(&self.name, format!("data series '{}' of pack '{}': {e}", d.spec.series, d.spec.pack))
                    })?;
                    row.push(v);
                }
                d.rows.push(row);
            }
        }
        self.learn(ctx, start, &regions)?;
        self.load_year(ctx, start - 1, n, true)?;

        // Stocks: their values at the end of the year before the first simulated year.
        for k in 0..self.stocks.len() {
            let slot = self.stocks[k].slot;
            let values = self.calculate(&self.stocks[k].initial, n, &self.names[slot], start - 1, &regions)?;
            self.slots[slot] = values;
        }
        // Before the first year there are no flows yet: written ones start at 0.
        for (slot, id) in &self.writes {
            if self.kinds[*slot] == Kind::Stock {
                ctx.write(id, &self.slots[*slot])?;
            } else {
                ctx.write(id, &vec![0.0; n])?;
            }
        }
        Ok(())
    }

    /// Learned values from the `years` years up to `start - 1` (or up to `until`) of their series; nothing later.
    fn learn(&mut self, ctx: &mut Context, start: i32, regions: &[String]) -> Result<(), EngineError> {
        for k in 0..self.learned.len() {
            let (slot, years) = (self.learned[k].slot, self.learned[k].years);
            let spec = self.learned[k].spec.clone();
            let at = |m: String| error(&self.name, format!("learned '{}': {m}", self.names[slot]));
            // The last year learned from: the year before the first, or an earlier `until`.
            let end = match spec.until {
                Some(until) => until.min(start - 1),
                None => start - 1,
            };
            let series = ctx.data(&spec.pack)?.series(&spec.series)?;
            let mut series_dim = Dim::parse(&series.unit).map_err(at)?;
            // `per`: the values are divided by a second series of the same region and year.
            let per = match &spec.per {
                Some(p) => {
                    let per = ctx.data(&p.pack)?.series(&p.series)?;
                    series_dim = series_dim.divided_by(&Dim::parse(&per.unit).map_err(at)?);
                    Some(per)
                }
                None => None,
            };
            let want = if spec.method == "slope" { series_dim.divided_by(&Dim::year()) } else { series_dim.clone() };
            if want != self.dims[slot] {
                return Err(at(format!(
                    "series '{}'{} is in {series_dim}, so `{}` gives {want}, but the unit is {}",
                    spec.series,
                    spec.per.as_ref().map(|p| format!(" per '{}'", p.series)).unwrap_or_default(),
                    spec.method,
                    self.dims[slot]
                )));
            }
            // Replacement values of the pack `estimates`; a pack need not have a series for every learned value.
            let estimates = match &self.spec.estimates {
                Some(pack) => {
                    let (pack, name) = (ctx.data(pack)?, format!("{}.{}", self.name, self.names[slot]));
                    if pack.has_series(&name)? { Some(pack.series(&name)?) } else { None }
                }
                None => None,
            };
            if let Some(e) = &estimates
                && Dim::parse(&e.unit).map_err(at)? != self.dims[slot]
            {
                return Err(at(format!("the estimates are in {}, but the unit is {}", e.unit, self.dims[slot])));
            }
            let mut values = Vec::with_capacity(regions.len());
            // Regions without a value in one of the years (only with `missing`), filled in below.
            let mut gaps: Vec<usize> = Vec::new();
            'regions: for (i, region) in regions.iter().enumerate() {
                let mut ys = Vec::with_capacity(years as usize);
                for year in end + 1 - years as i32..=end {
                    let got = series.get(region, year).and_then(|y| match (&per, &spec.per) {
                        (Some(per), Some(_)) => per.get(region, year).map(|d| (y, Some(d))),
                        _ => Ok((y, None)),
                    });
                    let estimate = estimates.as_ref().and_then(|e| e.get(region, start - 1).ok());
                    if let (Err(_), Some(estimate)) = (&got, estimate) {
                        self.estimated += 1;
                        values.push(estimate);
                        continue 'regions;
                    }
                    if got.is_err() && spec.missing.is_some() {
                        gaps.push(i);
                        values.push(f64::NAN);
                        continue 'regions;
                    }
                    let mut y = series.get(region, year).map_err(|e| at(format!("series '{}': {e}", spec.series)))?;
                    if let (Some(per), Some(p)) = (&per, &spec.per) {
                        let d = per.get(region, year).map_err(|e| at(format!("series '{}': {e}", p.series)))?;
                        y /= d;
                        if !y.is_finite() {
                            return Err(at(format!(
                                "{region} {year}: '{}' / '{}' is not a number",
                                spec.series, p.series
                            )));
                        }
                    }
                    ys.push(y);
                }
                values.push(learn_value(&spec.method, &ys));
            }
            if !gaps.is_empty() {
                let fill: Vec<f64> = match spec.missing.as_deref() {
                    Some("median") => {
                        let mut known: Vec<f64> =
                            values.iter().enumerate().filter(|(i, _)| !gaps.contains(i)).map(|(_, v)| *v).collect();
                        if known.is_empty() {
                            return Err(at("no region has a value for the median".to_string()));
                        }
                        known.sort_by(f64::total_cmp);
                        let k = known.len();
                        let m = if k % 2 == 1 { known[k / 2] } else { (known[k / 2 - 1] + known[k / 2]) / 2.0 };
                        vec![m; regions.len()]
                    }
                    // The other learned value (learned before this one, sorted in `new`) times the factor.
                    Some(other) => {
                        let slot_of =
                            |name: &str| self.names.iter().position(|n| n == name).expect("checked in Model::new");
                        let from = &self.slots[slot_of(other)];
                        let factor_name = spec.missing_factor.as_deref().expect("checked in Model::new");
                        let factor = &self.slots[slot_of(factor_name)];
                        (0..regions.len()).map(|i| from[i] * factor[if factor.len() == 1 { 0 } else { i }]).collect()
                    }
                    None => unreachable!("gaps only with `missing`"),
                };
                for i in gaps {
                    values[i] = fill[i];
                }
            }
            self.slots[slot] = values;
        }
        Ok(())
    }

    /// Puts the data and reads of `year` into their slots. In `init` only current-year reads exist.
    fn load_year(&mut self, ctx: &Context, year: i32, n: usize, init: bool) -> Result<(), EngineError> {
        for d in &self.data {
            if init && !d.in_initial {
                continue; // not used before the first year
            }
            let row = &d.rows[(year - d.back - d.first_year) as usize];
            self.slots[d.slot] = row.clone();
        }
        for r in self.reads.clone() {
            if init && r.previous {
                continue;
            }
            let values = if r.previous { ctx.read_previous(&r.variable)? } else { ctx.read(&r.variable)? };
            self.slots[r.slot] = match &r.element {
                None => self.read_values(values, &r.variable, n)?,
                // One element by its label: the same value for every region.
                Some(label) => {
                    let labels = ctx.labels(&r.variable)?;
                    let Some(i) = labels.iter().position(|l| l == label) else {
                        return Err(error(
                            &self.name,
                            format!("'{}' has no element '{label}'; it has: {}", r.variable, labels.join(", ")),
                        ));
                    };
                    vec![values[i]]
                }
            };
        }
        Ok(())
    }

    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let regions = ctx.regions().to_vec();
        let n = if self.spec.per_region { regions.len() } else { 1 };
        let year = ctx.year();
        self.load_year(ctx, year, n, false)?;
        for k in 0..self.order.len() {
            let slot = self.order[k].0;
            let values = self.calculate(&self.order[k].1, n, &self.names[slot], year, &regions)?;
            self.slots[slot] = values;
        }
        // Stocks: each from its own value of the year before and the flows of this year.
        for stock in &mut self.stocks {
            let mut next = self.slots[stock.slot].clone();
            for (i, value) in next.iter_mut().enumerate() {
                for (sign, flow) in &stock.change {
                    let f = &self.slots[*flow];
                    // flow × dt with dt = 1 year: the amount equals the flow exactly.
                    let amount = if f.len() == 1 { f[0] } else { f[i] };
                    *value = if *sign > 0.0 { *value + amount } else { *value - amount };
                }
                if stock.nonnegative && *value < 0.0 {
                    stock.clamped += 1;
                }
                if stock.nonnegative {
                    *value = js_max(0.0, *value);
                }
            }
            self.slots[stock.slot] = next;
        }
        for (slot, id) in &self.writes {
            ctx.write(id, &self.slots[*slot])?;
        }
        Ok(())
    }
}

/// One learned value from the values of consecutive years (oldest first). The median sorts a copy
/// (total order, so the result never depends on the order of equal values). For a line, the years are
/// numbered 0, 1, … and the least-squares slope is Σ(x − x̄)(y − ȳ) / Σ(x − x̄)², summed left to right.
fn learn_value(method: &str, ys: &[f64]) -> f64 {
    let k = ys.len();
    let mean = sum(ys) / k as f64;
    match method {
        "last" => ys[k - 1],
        "mean" => mean,
        "median" => {
            let mut sorted = ys.to_vec();
            sorted.sort_by(f64::total_cmp);
            if k % 2 == 1 { sorted[k / 2] } else { (sorted[k / 2 - 1] + sorted[k / 2]) / 2.0 }
        }
        _ => {
            let x_mean = (k - 1) as f64 / 2.0;
            let dx: Vec<f64> = (0..k).map(|j| j as f64 - x_mean).collect();
            let top: Vec<f64> = dx.iter().zip(ys).map(|(d, y)| d * (y - mean)).collect();
            let bottom: Vec<f64> = dx.iter().map(|d| d * d).collect();
            let slope = sum(&top) / sum(&bottom);
            if method == "slope" { slope } else { mean + slope * x_mean }
        }
    }
}

// ---- The module ------------------------------------------------------------------------------

/// All models of a scenario, by name.
pub struct StockFlow {
    models: Vec<Model>,
}

impl StockFlow {
    pub fn new(specs: BTreeMap<String, ModelSpec>) -> Result<Self, EngineError> {
        let models = specs.into_iter().map(|(name, spec)| Model::new(&name, spec)).collect::<Result<_, _>>()?;
        Ok(StockFlow { models: run_order(models)? })
    }
}

/// Puts the models in the order they run each year. A model that reads a variable of this year written
/// by another model of this module runs after it (e.g. `cereals` reads `co2.warming`, so `co2` runs
/// first). Otherwise the models keep their alphabetical order. Reads of the year before set no order.
fn run_order(mut waiting: Vec<Model>) -> Result<Vec<Model>, EngineError> {
    let mut ordered: Vec<Model> = Vec::new();
    while !waiting.is_empty() {
        // The first waiting model that reads nothing this year from another waiting model.
        let ready = waiting.iter().position(|m| {
            !m.reads.iter().any(|r| {
                !r.previous
                    && waiting
                        .iter()
                        .any(|other| other.name != m.name && other.writes.iter().any(|(_, id)| *id == r.variable))
            })
        });
        match ready {
            Some(i) => ordered.push(waiting.remove(i)),
            None => {
                let names: Vec<&str> = waiting.iter().map(|m| m.name.as_str()).collect();
                return Err(EngineError::Scenario(format!(
                    "module 'stock_flow': the models {names:?} read each other's values of the same year; \
                     read one of them from the year before (year = \"previous\")"
                )));
            }
        }
    }
    Ok(ordered)
}

impl Module for StockFlow {
    fn id(&self) -> &str {
        MODULE_ID
    }

    fn declare(&self) -> Declaration {
        let mut declaration = Declaration::default();
        let (mut reads, mut previous) = (BTreeSet::new(), BTreeSet::new());
        for m in &self.models {
            for (slot, id) in &m.writes {
                let (unit, description) = (m.unit_text(*slot), m.description(*slot));
                declaration.writes.push(if m.spec.per_region {
                    VarMeta::per_region(id, &unit, &description)
                } else {
                    VarMeta::scalar(id, &unit, &description)
                });
            }
            for ReadSlot { slot, variable, previous: back, .. } in &m.reads {
                let entry = (variable.clone(), m.unit_text(*slot));
                if *back {
                    previous.insert(entry)
                } else {
                    reads.insert(entry)
                };
            }
        }
        declaration.reads = reads.iter().map(|(v, u)| Read::new(v, u)).collect();
        declaration.reads_previous = previous.iter().map(|(v, u)| Read::new(v, u)).collect();
        declaration
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        self.models.iter_mut().try_for_each(|m| m.init(ctx))
    }

    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        self.models.iter_mut().try_for_each(|m| m.step(ctx))
    }

    fn assumptions(&self) -> Vec<Assumption> {
        let mut list = Vec::new();
        for m in &self.models {
            for (element, c) in &m.spec.constants {
                let slot = m.names.iter().position(|n| n == element).expect("added in new");
                let description = m.description(slot);
                let id = format!("{}.{element}", m.name);
                if let Some(v) = c.value {
                    list.push(Assumption::new(&id, v, &c.unit, c.range, &c.source, &description));
                }
                for (region, v) in c.per_region.iter().flatten() {
                    let text = format!("{description} ({region})");
                    list.push(Assumption::new(&format!("{id}.{region}"), *v, &c.unit, c.range, &c.source, &text));
                }
            }
        }
        list
    }

    /// Per model: every stock summed over the regions at the end, and how often a stock was set to 0.
    fn summary(&self) -> serde_json::Value {
        let mut out = serde_json::Map::new();
        for m in &self.models {
            let mut at_end = serde_json::Map::new();
            let mut clamped = serde_json::Map::new();
            for s in &m.stocks {
                let name = m.names[s.slot].clone();
                let values = m.slots.get(s.slot).cloned().unwrap_or_default();
                at_end.insert(name.clone(), serde_json::json!(sum(&values)));
                if s.nonnegative {
                    clamped.insert(name, serde_json::json!(s.clamped));
                }
            }
            let mut entry = serde_json::json!({ "stocks_at_end": at_end, "clamped_region_years": clamped });
            if m.spec.estimates.is_some() {
                entry["estimated_values"] = serde_json::json!(m.estimated);
            }
            out.insert(m.name.clone(), entry);
        }
        serde_json::Value::Object(out)
    }
}

/// Creates the module from `[modules.stock_flow]` (registered under [`MODULE_ID`]).
pub fn factory(config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
    let specs: BTreeMap<String, ModelSpec> = parse_config(MODULE_ID, config)?;
    Ok(Box::new(StockFlow::new(specs)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_values_by_hand() {
        let ys = [1.0, 2.0, 4.0];
        assert_eq!(learn_value("last", &ys), 4.0);
        assert_eq!(learn_value("mean", &ys), 7.0 / 3.0);
        // x = 0, 1, 2; x̄ = 1; slope = ((−1)(1 − 7/3) + 0 + (1)(4 − 7/3)) / 2 = 1.5
        let mean = 7.0 / 3.0;
        let slope = (-(1.0 - mean) + 0.0 * (2.0 - mean) + (4.0 - mean)) / 2.0;
        assert_eq!(learn_value("slope", &ys), slope);
        assert!((slope - 1.5).abs() < 1e-15);
        assert_eq!(learn_value("trend_end", &ys), mean + slope * 1.0);
        // A straight line is found exactly.
        assert_eq!(learn_value("slope", &[3.0, 5.0, 7.0, 9.0]), 2.0);
        assert_eq!(learn_value("trend_end", &[3.0, 5.0, 7.0, 9.0]), 9.0);
        // The median: the middle value, or the mean of the two middle ones.
        assert_eq!(learn_value("median", &[5.0, 1.0, 4.0]), 4.0);
        assert_eq!(learn_value("median", &[5.0, 1.0, 4.0, 2.0]), 3.0);
    }
}
