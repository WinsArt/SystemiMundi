//! The model itself, independent of the engine. `WaterAllocation` (module.rs) wraps it.

use serde::{Deserialize, Serialize};
use systemimundi_core::Mulberry32;
use systemimundi_core::num::{js_max, js_min, js_min_all, sum, truthy};

/// A group of water users.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub name: String,
    /// Share of the total population in percent (all groups should sum to 100).
    pub pop: f64,
    /// Water demand per year, in water units (reference: total demand of all groups = 100).
    pub need: f64,
}

impl Group {
    /// The four groups of the prototype. The prototype named them in German (Bauern, Stadt,
    /// Oberlauf, Fischer); names are labels only and do not enter any calculation.
    pub fn reference() -> Vec<Group> {
        [("Farmers", 30.0, 45.0), ("City", 45.0, 30.0), ("Upstream", 15.0, 15.0), ("Fishers", 10.0, 10.0)]
            .into_iter()
            .map(|(name, pop, need)| Group { name: name.into(), pop, need })
            .collect()
    }
}

/// How water is divided when it is scarce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rule {
    /// The majority coalition is served first, the rest gets what is left.
    Majority,
    /// Proportional to demand; any group below the veto threshold blocks, which wastes water.
    Veto,
    /// Random order each year; each group takes its full demand while water lasts.
    Lottery,
    /// A base share by head count, the remainder by open demand; meetings cost some water.
    Council,
}

impl Rule {
    pub const ALL: [Rule; 4] = [Rule::Majority, Rule::Veto, Rule::Lottery, Rule::Council];

    pub fn key(self) -> &'static str {
        match self {
            Rule::Majority => "majority",
            Rule::Veto => "veto",
            Rule::Lottery => "lottery",
            Rule::Council => "council",
        }
    }

    /// Display name in English. (The prototype and its reference data use German names:
    /// Mehrheit, Veto, Los, Nutzerrat.)
    pub fn name(self) -> &'static str {
        match self {
            Rule::Majority => "Majority",
            Rule::Veto => "Veto",
            Rule::Lottery => "Lottery",
            Rule::Council => "Council",
        }
    }

    pub fn parse(key: &str) -> Option<Rule> {
        Rule::ALL.into_iter().find(|r| r.key() == key)
    }

    /// Rules that give groups a say (satisfaction bonus `voice`).
    fn has_voice(self) -> bool {
        matches!(self, Rule::Veto | Rule::Council)
    }
}

/// Model parameters. Field names match the scenario file; camelCase aliases match the prototype.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Params {
    /// Mean water per year, in water units (= percent of total demand in the reference).
    pub mean: f64,
    /// Maximum random deviation from the mean, +/- water units.
    pub spread: f64,
    /// Probability of a drought year, percent.
    pub drought: f64,
    /// Veto threshold: a group supplied below this percentage of its demand blocks.
    #[serde(alias = "vetoAt")]
    pub veto_at: f64,
    /// Water lost in a blocked year, percent.
    #[serde(alias = "vetoLoss")]
    pub veto_loss: f64,
    /// Council: percentage of water distributed by head count first.
    pub base: f64,
    /// Council: percentage of water consumed by the decision process.
    #[serde(alias = "councilLoss")]
    pub council_loss: f64,
    /// Satisfaction bonus for rules with a say (veto, council), points.
    pub voice: f64,
    /// Satisfaction below this many points counts as an unhappy year.
    #[serde(alias = "splitAt")]
    pub split_at: f64,
    /// Satisfaction of every group before the first year, points.
    pub start_satisfaction: f64,
    /// Water in a drought year is multiplied by this factor.
    pub drought_factor: f64,
    /// Consecutive unhappy years after which a group wants to split off.
    pub split_years: u32,
}

impl Default for Params {
    /// The default parameters of the prototype (`reference/referenz.json`).
    fn default() -> Self {
        Params {
            mean: 85.0,
            spread: 25.0,
            drought: 15.0,
            veto_at: 75.0,
            veto_loss: 20.0,
            base: 50.0,
            council_loss: 3.0,
            voice: 5.0,
            split_at: 55.0,
            start_satisfaction: 70.0,
            drought_factor: 0.6,
            split_years: 3,
        }
    }
}

/// Satisfaction is a moving average: this weight for last year's value ...
const SATISFACTION_MEMORY: f64 = 0.7;
/// ... and this weight for this year's supply. Kept as two literals (not 1 - 0.7) because
/// 1.0 - 0.7 is not exactly 0.3 in binary floating point.
const SATISFACTION_UPDATE: f64 = 0.3;

/// Result of dividing one year's water.
#[derive(Debug, Clone, PartialEq)]
pub struct Allocation {
    /// Received water / demand, per group.
    pub ratio: Vec<f64>,
    /// Water actually handed out.
    pub used: f64,
    /// Water that could have been used: min(available, total demand).
    pub usable: f64,
    /// Whether a veto blocked the allocation.
    pub blocked: bool,
}

/// Divides `water` proportionally to `needs`, capped at each need.
fn proportional(water: f64, needs: &[f64]) -> Vec<f64> {
    let total = sum(needs);
    needs.iter().map(|&x| if truthy(total) { js_min(x, water * x / total) } else { 0.0 }).collect()
}

/// Groups that form the majority: largest first (by population, ties by order) until they hold
/// more than half of the population. Reference: City + Farmers (75 %).
fn majority_coalition(groups: &[Group]) -> Vec<bool> {
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by(|&a, &b| groups[b].pop.total_cmp(&groups[a].pop));
    let total = sum(&groups.iter().map(|g| g.pop).collect::<Vec<_>>());
    let mut member = vec![false; groups.len()];
    let mut acc = 0.0;
    for i in order {
        if acc * 2.0 > total {
            break;
        }
        member[i] = true;
        acc += groups[i].pop;
    }
    member
}

/// Divides one year's water according to `rule`. `rng` is only used by the lottery.
pub fn allocate(rule: Rule, water: f64, params: &Params, groups: &[Group], rng: &mut Mulberry32) -> Allocation {
    let need: Vec<f64> = groups.iter().map(|g| g.need).collect();
    let total = sum(&need);
    let mut blocked = false;

    let got: Vec<f64> = match rule {
        Rule::Majority => {
            let member = majority_coalition(groups);
            let winners: Vec<f64> = need.iter().zip(&member).map(|(&n, &m)| if m { n } else { 0.0 }).collect();
            let others: Vec<f64> = need.iter().zip(&member).map(|(&n, &m)| if m { 0.0 } else { n }).collect();
            let first = proportional(water, &winners);
            // Subtract in index order like the prototype (non-members subtract an exact 0).
            let rest = js_max(0.0, first.iter().fold(water, |left, &x| left - x));
            let second = proportional(rest, &others);
            first.iter().zip(&second).map(|(a, b)| a + b).collect()
        }
        Rule::Veto => {
            let got = proportional(water, &need);
            blocked = got.iter().zip(&need).any(|(x, n)| x / n < params.veto_at / 100.0);
            if blocked { proportional(water * (1.0 - params.veto_loss / 100.0), &need) } else { got }
        }
        Rule::Lottery => {
            // Fisher-Yates shuffle, exactly as in the prototype.
            let mut order: Vec<usize> = (0..groups.len()).collect();
            for i in (1..order.len()).rev() {
                let j = (rng.next_f64() * (i + 1) as f64).floor() as usize;
                order.swap(i, j);
            }
            let mut left = water;
            let mut got = vec![0.0; groups.len()];
            for i in order {
                got[i] = js_min(need[i], left);
                left -= got[i];
            }
            got
        }
        Rule::Council => {
            let w = water * (1.0 - params.council_loss / 100.0);
            let base: Vec<f64> =
                need.iter().zip(groups).map(|(&n, g)| js_min(n, w * params.base / 100.0 * g.pop / 100.0)).collect();
            let open: Vec<f64> = need.iter().zip(&base).map(|(n, b)| n - b).collect();
            let rest = proportional(js_max(0.0, w - sum(&base)), &open);
            base.iter().zip(&rest).map(|(a, b)| a + b).collect()
        }
    };

    Allocation {
        ratio: got.iter().zip(&need).map(|(g, n)| g / n).collect(),
        used: sum(&got),
        usable: js_min(water, total),
        blocked,
    }
}

/// What happened in one year.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct YearRecord {
    pub water: f64,
    pub ratio: Vec<f64>,
    pub sat: Vec<f64>,
    pub blocked: bool,
}

/// Outcome of a whole run.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunResult {
    pub history: Vec<YearRecord>,
    /// Per group: year (1-based) in which it first wanted to split off, if ever.
    pub split: Vec<Option<u32>>,
    /// No group wanted to split off.
    pub peaceful: bool,
    /// Average over years of the worst-supplied group's ratio (0..1).
    pub worst: f64,
    /// Share of usable water that was not handed out (0..1).
    pub lost: f64,
}

/// One run of the model, advanced year by year.
#[derive(Debug, Clone)]
pub struct WaterModel {
    rule: Rule,
    params: Params,
    groups: Vec<Group>,
    weather_rng: Mulberry32,
    lottery_rng: Mulberry32,
    sat: Vec<f64>,
    unhappy_years: Vec<u32>,
    split: Vec<Option<u32>>,
    worst_sum: f64,
    lost_sum: f64,
    usable_sum: f64,
    history: Vec<YearRecord>,
}

impl WaterModel {
    /// Seeds like the prototype: weather from `seed`, lottery from `seed * 7919 + 13`.
    /// Weather therefore depends only on the seed, so all rules face the same years.
    pub fn new(rule: Rule, params: Params, groups: Vec<Group>, seed: u64) -> Self {
        let n = groups.len();
        WaterModel {
            rule,
            weather_rng: Mulberry32::from_js_seed(seed),
            lottery_rng: Mulberry32::from_js_seed(seed.wrapping_mul(7919).wrapping_add(13)),
            sat: vec![params.start_satisfaction; n],
            unhappy_years: vec![0; n],
            split: vec![None; n],
            worst_sum: 0.0,
            lost_sum: 0.0,
            usable_sum: 0.0,
            history: Vec::new(),
            params,
            groups,
        }
    }

    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// Water available this year: random around the mean, reduced in drought years, never negative.
    fn next_water(&mut self) -> f64 {
        let p = &self.params;
        let mut w = p.mean + (self.weather_rng.next_f64() * 2.0 - 1.0) * p.spread;
        if self.weather_rng.next_f64() < p.drought / 100.0 {
            w *= p.drought_factor;
        }
        js_max(0.0, w)
    }

    /// Simulates one year and returns its record.
    pub fn step(&mut self) -> &YearRecord {
        let year = self.history.len() as u32;
        let water = self.next_water();
        let a = allocate(self.rule, water, &self.params, &self.groups, &mut self.lottery_rng);
        let voice = if self.rule.has_voice() { self.params.voice } else { 0.0 };

        for (i, &q) in a.ratio.iter().enumerate() {
            let target = js_max(0.0, js_min(100.0, 100.0 * q + voice));
            self.sat[i] = SATISFACTION_MEMORY * self.sat[i] + SATISFACTION_UPDATE * target;
            self.unhappy_years[i] = if self.sat[i] < self.params.split_at { self.unhappy_years[i] + 1 } else { 0 };
            if self.unhappy_years[i] >= self.params.split_years && self.split[i].is_none() {
                self.split[i] = Some(year + 1);
            }
        }

        self.worst_sum += js_min_all(&a.ratio);
        self.lost_sum += a.usable - a.used;
        self.usable_sum += a.usable;
        self.history.push(YearRecord { water, ratio: a.ratio, sat: self.sat.clone(), blocked: a.blocked });
        self.history.last().expect("just pushed")
    }

    pub fn history(&self) -> &[YearRecord] {
        &self.history
    }

    pub fn split(&self) -> &[Option<u32>] {
        &self.split
    }

    /// Summary over all simulated years so far.
    pub fn result(&self) -> RunResult {
        let years = self.history.len() as f64;
        RunResult {
            history: self.history.clone(),
            split: self.split.clone(),
            peaceful: self.split.iter().all(Option::is_none),
            worst: self.worst_sum / years,
            lost: if truthy(self.usable_sum) { self.lost_sum / self.usable_sum } else { 0.0 },
        }
    }
}

/// Runs one rule for `years` years.
pub fn simulate(rule: Rule, seed: u64, params: &Params, groups: &[Group], years: u32) -> RunResult {
    let mut model = WaterModel::new(rule, params.clone(), groups.to_vec(), seed);
    for _ in 0..years {
        model.step();
    }
    model.result()
}

/// Averages of one rule over many seeds, in percent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompareRow {
    pub rule: Rule,
    pub name: String,
    /// Runs without any split wish.
    pub peace: f64,
    /// Supply of the worst-off group.
    pub worst: f64,
    /// Usable water lost.
    pub lost: f64,
}

/// Runs every rule on seeds 1..=runs. All rules see the same weather.
pub fn compare(params: &Params, groups: &[Group], years: u32, runs: u32) -> Vec<CompareRow> {
    Rule::ALL
        .into_iter()
        .map(|rule| {
            let (mut peace, mut worst, mut lost) = (0.0, 0.0, 0.0);
            for seed in 1..=runs {
                let r = simulate(rule, u64::from(seed), params, groups, years);
                peace += if r.peaceful { 1.0 } else { 0.0 };
                worst += r.worst;
                lost += r.lost;
            }
            let runs = f64::from(runs);
            CompareRow {
                rule,
                name: rule.name().to_string(),
                peace: 100.0 * peace / runs,
                worst: 100.0 * worst / runs,
                lost: 100.0 * lost / runs,
            }
        })
        .collect()
}
