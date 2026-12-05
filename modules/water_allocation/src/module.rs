//! Engine plugin wrapping [`WaterModel`].

use serde::{Deserialize, Serialize};
use systemimundi_core::scenario::parse_config;
use systemimundi_core::{Assumption, Context, Declaration, EngineError, Module, VarMeta};

use crate::model::{Group, Params, Rule, WaterModel};

pub const MODULE_ID: &str = "water_allocation";

const SUPPLY: &str = "water.supply";
const SUPPLY_RATIO: &str = "water.supply_ratio";
const SATISFACTION: &str = "water.satisfaction";
const BLOCKED: &str = "water.blocked";

/// Scenario configuration, `[modules.water_allocation]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterConfig {
    pub rule: Rule,
    #[serde(default = "Group::reference")]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub params: Params,
    /// Groups and water from data of a real country (sectors.rs); absent for the invented groups.
    #[serde(default)]
    pub sectors: Option<SectorSource>,
}

/// `[modules.water_allocation.sectors]`: where the groups and the water of a scenario come from when
/// they were taken from data (`sector_setup`). It only names the source in the list of assumptions and
/// sets the ranges for the sensitivity analysis; the values themselves are `groups` and `params`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectorSource {
    /// Country id, e.g. "EGY".
    pub region: String,
    pub year: i32,
    /// `params.mean` as computed from the data (the slider may have changed `params.mean` since).
    pub mean: f64,
    /// Attribution of the data pack.
    pub source: String,
}

/// The water allocation module.
pub struct WaterAllocation {
    config: WaterConfig,
    model: Option<WaterModel>,
}

impl WaterAllocation {
    pub fn new(config: WaterConfig) -> Result<Self, EngineError> {
        if config.groups.is_empty() {
            return Err(EngineError::module(MODULE_ID, "at least one group is required"));
        }
        if let Some(g) = config.groups.iter().find(|g| g.need.is_nan() || g.need <= 0.0) {
            return Err(EngineError::module(MODULE_ID, format!("group '{}' needs a positive demand", g.name)));
        }
        Ok(WaterAllocation { config, model: None })
    }

    /// The underlying model (available after `init`).
    pub fn model(&self) -> Option<&WaterModel> {
        self.model.as_ref()
    }

    fn labels(&self) -> Vec<String> {
        self.config.groups.iter().map(|g| g.name.clone()).collect()
    }
}

/// Factory for the module registry.
pub fn factory(config: &toml::Table) -> Result<Box<dyn Module>, EngineError> {
    let config: WaterConfig = parse_config(MODULE_ID, config)?;
    Ok(Box::new(WaterAllocation::new(config)?))
}

impl Module for WaterAllocation {
    fn id(&self) -> &str {
        MODULE_ID
    }

    fn declare(&self) -> Declaration {
        Declaration {
            writes: vec![
                VarMeta::scalar(SUPPLY, "units/year", "Water available this year (invented water units)"),
                VarMeta::per_category(SUPPLY_RATIO, "1", "Received water / demand per group", self.labels()),
                VarMeta::per_category(SATISFACTION, "points", "Satisfaction per group (0-100)", self.labels()),
                VarMeta::scalar(BLOCKED, "flag", "1 if a veto blocked the allocation"),
            ],
            ..Default::default()
        }
    }

    fn init(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        // Legacy seeding keeps results identical to the prototype (see WaterModel::new).
        let model =
            WaterModel::new(self.config.rule, self.config.params.clone(), self.config.groups.clone(), ctx.seed());
        let start = vec![self.config.params.start_satisfaction; self.config.groups.len()];
        ctx.write(SATISFACTION, &start)?;
        self.model = Some(model);
        Ok(())
    }

    fn step(&mut self, ctx: &mut Context) -> Result<(), EngineError> {
        let model = self.model.as_mut().ok_or_else(|| EngineError::module(MODULE_ID, "step before init"))?;
        let year = model.step();
        ctx.write(SUPPLY, &[year.water])?;
        ctx.write(SUPPLY_RATIO, &year.ratio)?;
        ctx.write(SATISFACTION, &year.sat)?;
        ctx.write(BLOCKED, &[if year.blocked { 1.0 } else { 0.0 }])
    }

    fn assumptions(&self) -> Vec<Assumption> {
        let p = &self.config.params;
        let invented = "invented (prototype reference/engine.js)";
        let id = |name: &str| format!("{MODULE_ID}.{name}");
        // Groups and water from data: their source, and ranges around the value from the data
        // (half to one and a half times the mean; docs/assumptions/water_sectors.md).
        let data = self.config.sectors.as_ref().map(|s| {
            let at = format!("{} Values of {} in {}.", s.source, s.region, s.year);
            (s.mean, at)
        });
        let (mean_range, spread_range, mean_source, spread_source, group_source) = match &data {
            None => ((50.0, 130.0), (0.0, 50.0), invented.to_string(), invented.to_string(), invented.to_string()),
            Some((mean, at)) => (
                (0.5 * mean, 1.5 * mean),
                (0.0, 0.6 * mean),
                format!("100 × 100 / water stress (docs/formulas/water_sectors.md). {at}"),
                format!("{} × mean, invented (docs/assumptions/water_sectors.md)", crate::sectors::SPREAD_SHARE),
                format!("Sector shares (docs/formulas/water_sectors.md). {at}"),
            ),
        };
        let mut list = vec![
            Assumption::new(
                &id("mean"),
                p.mean,
                "water units/year",
                Some(mean_range),
                &mean_source,
                "Mean water per year",
            ),
            Assumption::new(
                &id("spread"),
                p.spread,
                "water units",
                Some(spread_range),
                &spread_source,
                "Random deviation +/-",
            ),
            Assumption::new(
                &id("drought"),
                p.drought,
                "%",
                Some((0.0, 60.0)),
                invented,
                "Probability of a drought year",
            ),
            Assumption::new(&id("veto_at"), p.veto_at, "% of demand", Some((0.0, 100.0)), invented, "Veto threshold"),
            Assumption::new(&id("veto_loss"), p.veto_loss, "%", Some((0.0, 60.0)), invented, "Water lost when blocked"),
            Assumption::new(&id("base"), p.base, "%", Some((0.0, 100.0)), invented, "Council: share by head count"),
            Assumption::new(
                &id("council_loss"),
                p.council_loss,
                "%",
                Some((0.0, 25.0)),
                invented,
                "Council: cost of meetings",
            ),
            Assumption::new(
                &id("voice"),
                p.voice,
                "points",
                Some((0.0, 20.0)),
                invented,
                "Satisfaction bonus for having a say",
            ),
            Assumption::new(
                &id("split_at"),
                p.split_at,
                "points",
                Some((20.0, 80.0)),
                invented,
                "Unhappy below this satisfaction",
            ),
            Assumption::new(
                &id("start_satisfaction"),
                p.start_satisfaction,
                "points",
                Some((0.0, 100.0)),
                invented,
                "Initial satisfaction",
            ),
            Assumption::new(
                &id("drought_factor"),
                p.drought_factor,
                "1",
                Some((0.0, 1.0)),
                invented,
                "Water multiplier in drought years",
            ),
            Assumption::new(
                &id("split_years"),
                f64::from(p.split_years),
                "years",
                Some((1.0, 10.0)),
                invented,
                "Unhappy years until split wish",
            ),
        ];
        for g in &self.config.groups {
            list.push(Assumption::new(
                &id(&format!("group.{}.pop", g.name)),
                g.pop,
                "% of population",
                None,
                &group_source,
                "Population share",
            ));
            list.push(Assumption::new(
                &id(&format!("group.{}.need", g.name)),
                g.need,
                "water units/year",
                None,
                &group_source,
                "Water demand",
            ));
        }
        list
    }

    fn summary(&self) -> serde_json::Value {
        match &self.model {
            None => serde_json::Value::Null,
            Some(model) => {
                let r = model.result();
                serde_json::json!({
                    "rule": model.rule(),
                    "split": r.split,
                    "peaceful": r.peaceful,
                    "worst": r.worst,
                    "lost": r.lost,
                })
            }
        }
    }
}
