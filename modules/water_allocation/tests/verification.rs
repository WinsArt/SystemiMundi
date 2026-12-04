//! Verification tests: does the code compute what `docs/formulas/water.md` says?
//!
//! The golden tests (golden.rs) only show that the Rust engine equals the JavaScript prototype. If
//! the prototype had a mistake, both would share it. The tests here are independent of the
//! prototype:
//!
//! 1. Hand-calculated examples: inputs simple enough to work out on paper (or with exact
//!    fractions), compared with the engine.
//! 2. Invariants: statements that must hold for every rule, every seed and every parameter value
//!    in its documented range (e.g. nobody gets more than their demand).
//! 3. Limit cases: no water, plenty of water.
//! 4. Statistics of the weather: over many years, the average water and the share of drought years
//!    must match the formulas.
//!
//! Numbers written in decimal (0.3, 0.97 ...) are not exact in binary floating point. Where a
//! hand-calculated value is compared, the allowed difference is stated explicitly (`EPS`). This is
//! not a tolerance on results of the engine against each other – those stay bit-exact (golden tests).
//! Statistical checks use a bound of 4 standard errors; with fixed seeds they are deterministic.

use systemimundi_core::Mulberry32;
use systemimundi_water_allocation::{Group, Params, Rule, allocate, simulate};

/// Allowed difference between a decimal hand calculation and the engine.
const EPS: f64 = 1e-9;

fn close(actual: f64, expected: f64, what: &str) {
    assert!((actual - expected).abs() <= EPS, "{what}: expected {expected}, got {actual}");
}

fn groups() -> Vec<Group> {
    Group::reference() // needs 45, 30, 15, 10 (total 100); population 30, 45, 15, 10 %
}

/// Weather that is the same every year: `mean`, no spread, no droughts.
fn fixed_weather(mean: f64) -> Params {
    Params { mean, spread: 0.0, drought: 0.0, ..Params::default() }
}

fn lottery_rng() -> Mulberry32 {
    Mulberry32::from_js_seed(1)
}

// ---- 1. Hand-calculated examples -------------------------------------------------------------

#[test]
fn majority_serves_city_and_farmers_first() {
    // Coalition: City (45 %) + Farmers (30 %) = 75 % > 50 %. They need 75 of 80 units and get it.
    // The remaining 5 units go to Upstream and Fishers in proportion 15 : 10 -> 3 and 2.
    let a = allocate(Rule::Majority, 80.0, &Params::default(), &groups(), &mut lottery_rng());
    close(a.ratio[0], 1.0, "Farmers");
    close(a.ratio[1], 1.0, "City");
    close(a.ratio[2], 3.0 / 15.0, "Upstream");
    close(a.ratio[3], 2.0 / 10.0, "Fishers");
    close(a.used, 80.0, "used");
    assert!(!a.blocked);
}

#[test]
fn veto_shares_equally_and_blocks_below_threshold() {
    // 80 units for a demand of 100: everyone gets 80 %, which is above the threshold of 75 %.
    let a = allocate(Rule::Veto, 80.0, &Params::default(), &groups(), &mut lottery_rng());
    assert!(!a.blocked);
    for (i, r) in a.ratio.iter().enumerate() {
        close(*r, 0.8, &format!("group {i} at 80 units"));
    }
    // 70 units: everyone would get 70 % < 75 % -> blocked, 20 % of the water is lost,
    // the remaining 56 units are shared: 56 % each.
    let a = allocate(Rule::Veto, 70.0, &Params::default(), &groups(), &mut lottery_rng());
    assert!(a.blocked);
    for (i, r) in a.ratio.iter().enumerate() {
        close(*r, 0.56, &format!("group {i} at 70 units"));
    }
    close(a.used, 56.0, "used");
    close(a.usable, 70.0, "usable");
}

#[test]
fn council_base_share_then_open_demand() {
    // 100 units, 3 % meeting cost -> 97. Half of it (48.5) by head count:
    //   Farmers 14.55, City 21.825, Upstream 7.275, Fishers 4.85.
    // The other 48.5 by open demand (30.45 : 8.175 : 7.725 : 5.15, total 51.5).
    // Values worked out with exact fractions.
    let a = allocate(Rule::Council, 100.0, &Params::default(), &groups(), &mut lottery_rng());
    close(a.ratio[0], 0.960_582_524_271_844_7, "Farmers");
    close(a.ratio[1], 0.984_126_213_592_233, "City");
    close(a.ratio[2], 0.97, "Upstream");
    close(a.ratio[3], 0.97, "Fishers");
    close(a.used, 97.0, "used");

    // 60 units -> 58.2 after meetings; base shares 8.73, 13.095, 4.365, 2.91.
    let a = allocate(Rule::Council, 60.0, &Params::default(), &groups(), &mut lottery_rng());
    close(a.ratio[0], 0.524_812_411_847_672_8, "Farmers");
    close(a.ratio[1], 0.667_781_382_228_490_8, "City");
    close(a.ratio[2], 0.582, "Upstream");
    close(a.ratio[3], 0.582, "Fishers");
    close(a.used, 58.2, "used");
}

#[test]
fn satisfaction_and_split_off_by_hand() {
    // Always 80 units, Majority: Upstream and Fishers always get 20 % of their demand.
    // Satisfaction s = 0.7 * previous + 0.3 * target, target = 100 * 0.2 = 20, start 70:
    //   year 1: 55, year 2: 44.5, year 3: 37.15, year 4: 32.005
    // With split_at = 50 the unhappy years are 2, 3, 4 -> split-off wish in year 4.
    let params = Params { split_at: 50.0, ..fixed_weather(80.0) };
    let r = simulate(Rule::Majority, 1, &params, &groups(), 6);
    for (year, expected) in [(0, 55.0), (1, 44.5), (2, 37.15), (3, 32.005)] {
        close(r.history[year].sat[2], expected, &format!("Upstream satisfaction year {}", year + 1));
    }
    // Farmers are fully supplied: 0.7 * 70 + 0.3 * 100 = 79, then 85.3.
    close(r.history[0].sat[0], 79.0, "Farmers year 1");
    close(r.history[1].sat[0], 85.3, "Farmers year 2");
    assert_eq!(r.split, vec![None, None, Some(4), Some(4)]);
    assert!(!r.peaceful);
    close(r.worst, 0.2, "worst");
    close(r.lost, 0.0, "lost");
}

#[test]
fn voice_bonus_only_for_veto_and_council() {
    // With full supply the bonus is cut off at 100, so use 80 units: Veto gives everyone 80 %,
    // target = 80 + 5 = 85, satisfaction 0.7 * 70 + 0.3 * 85 = 74.5.
    let r = simulate(Rule::Veto, 1, &fixed_weather(80.0), &groups(), 1);
    close(r.history[0].sat[0], 74.5, "Veto with voice");
    // Majority has no bonus: Upstream gets 20 %, target 20, satisfaction 0.7 * 70 + 0.3 * 20 = 55.
    let r = simulate(Rule::Majority, 1, &fixed_weather(80.0), &groups(), 1);
    close(r.history[0].sat[2], 55.0, "Majority without voice");
}

#[test]
fn lost_water_by_hand() {
    // Veto, always 70 units: blocked every year, 14 of 70 usable units lost = 20 %.
    let r = simulate(Rule::Veto, 1, &fixed_weather(70.0), &groups(), 5);
    close(r.lost, 0.2, "veto lost");
    // Council, always 100 units: 3 of 100 usable units go to meetings = 3 %.
    let r = simulate(Rule::Council, 1, &fixed_weather(100.0), &groups(), 5);
    close(r.lost, 0.03, "council lost");
    // More water than demand: usable = demand (100); Council hands out min(97 % of 150, 100) = 100.
    let r = simulate(Rule::Council, 1, &fixed_weather(150.0), &groups(), 5);
    close(r.lost, 0.0, "council with plenty of water");
}

// ---- 2. Invariants over many seeds and parameter values --------------------------------------

/// Parameter sets drawn uniformly from the documented ranges (docs/assumptions/water.md).
fn random_params(rng: &mut Mulberry32) -> Params {
    let mut u = |lo: f64, hi: f64| lo + (hi - lo) * rng.next_f64();
    Params {
        mean: u(50.0, 130.0),
        spread: u(0.0, 50.0),
        drought: u(0.0, 60.0),
        veto_at: u(0.0, 100.0),
        veto_loss: u(0.0, 60.0),
        base: u(0.0, 100.0),
        council_loss: u(0.0, 25.0),
        voice: u(0.0, 20.0),
        split_at: u(20.0, 80.0),
        start_satisfaction: u(0.0, 100.0),
        drought_factor: u(0.0, 1.0),
        split_years: 1 + (u(0.0, 10.0) as u32).min(9),
    }
}

/// Rounding in a sum of a few numbers can overshoot an exact bound by a few units in the last
/// place; this margin allows for that and nothing more.
const ROUNDING: f64 = 1e-12;

#[test]
fn invariants_hold_for_every_rule_seed_and_parameter_set() {
    let groups = groups();
    let total: f64 = groups.iter().map(|g| g.need).sum();
    let mut rng = Mulberry32::from_js_seed(2026);
    for case in 0..300 {
        let p = random_params(&mut rng);
        let seed = 1 + case as u64;
        let mut water_by_rule: Vec<Vec<f64>> = Vec::new();
        for rule in Rule::ALL {
            let at = format!("case {case} {rule:?} {p:?}");
            let r = simulate(rule, seed, &p, &groups, 30);
            water_by_rule.push(r.history.iter().map(|y| y.water).collect());
            for (year, y) in r.history.iter().enumerate() {
                let at = format!("{at} year {}", year + 1);
                assert!(y.water >= 0.0, "{at}: negative water");
                for (i, &q) in y.ratio.iter().enumerate() {
                    assert!((0.0..=1.0 + ROUNDING).contains(&q), "{at}: group {i} got {q} of its demand");
                }
                for (i, &s) in y.sat.iter().enumerate() {
                    assert!((0.0..=100.0).contains(&s), "{at}: satisfaction {s} of group {i}");
                }
                let used: f64 = y.ratio.iter().zip(&groups).map(|(q, g)| q * g.need).sum();
                assert!(used <= y.water + ROUNDING * 100.0, "{at}: handed out {used} of {} units", y.water);
                assert!(used <= total + ROUNDING * 100.0, "{at}: handed out more than the demand");
                match rule {
                    // Majority and Lottery waste nothing: min(water, demand) is handed out.
                    Rule::Majority | Rule::Lottery => {
                        assert!((used - y.water.min(total)).abs() <= 1e-9, "{at}: water lost under {rule:?}");
                    }
                    // Unblocked veto: everyone gets the same share, at least the threshold.
                    Rule::Veto if !y.blocked => {
                        let q0 = y.ratio[0];
                        assert!(y.ratio.iter().all(|q| (q - q0).abs() <= 1e-12), "{at}: unequal shares");
                        assert!(q0 >= p.veto_at / 100.0 - 1e-12, "{at}: below threshold but not blocked");
                    }
                    _ => {}
                }
                if rule != Rule::Veto {
                    assert!(!y.blocked, "{at}: only the veto rule can block");
                }
                if rule == Rule::Majority {
                    // Members of the majority (Farmers 0, City 1) are full before others get anything.
                    // Known rounding effect (docs/verification.md): "water minus the majority's share"
                    // can leave crumbs of about 1e-17 of the demand for the others although the
                    // majority is not full. Anything above 1e-12 would be a real error.
                    if y.ratio[2] > 1e-12 || y.ratio[3] > 1e-12 {
                        assert!(
                            y.ratio[0] >= 1.0 - 1e-12 && y.ratio[1] >= 1.0 - 1e-12,
                            "{at}: minority served first: {:?} with {} units",
                            y.ratio,
                            y.water
                        );
                    }
                }
                if rule == Rule::Lottery {
                    // At most one group is served partly; everyone else gets all or nothing.
                    let partly = y.ratio.iter().filter(|&&q| q > 1e-12 && q < 1.0 - 1e-12).count();
                    assert!(partly <= 1, "{at}: {partly} groups served partly");
                }
            }
            assert!((0.0..=1.0 + ROUNDING).contains(&r.worst), "{at}: worst {}", r.worst);
            assert!((-ROUNDING..=1.0).contains(&r.lost), "{at}: lost {}", r.lost);
            assert_eq!(r.peaceful, r.split.iter().all(Option::is_none), "{at}: peaceful");
        }
        // The weather depends only on the seed: every rule faces exactly the same years.
        for w in &water_by_rule[1..] {
            assert_eq!(w, &water_by_rule[0], "case {case}: rules saw different weather");
        }
    }
}

// ---- 3. Limit cases --------------------------------------------------------------------------

#[test]
fn no_water_gives_nothing_and_no_nan() {
    for rule in Rule::ALL {
        let a = allocate(rule, 0.0, &Params::default(), &groups(), &mut lottery_rng());
        assert!(a.ratio.iter().all(|&q| q == 0.0), "{rule:?}: {:?}", a.ratio);
        assert_eq!(a.used, 0.0);
    }
    // A whole run without water: everyone ends unhappy, nothing is "lost" (nothing was usable).
    for rule in Rule::ALL {
        let r = simulate(rule, 1, &fixed_weather(0.0), &groups(), 10);
        assert_eq!(r.lost, 0.0, "{rule:?}");
        assert_eq!(r.worst, 0.0, "{rule:?}");
        assert!(!r.peaceful, "{rule:?}");
    }
}

#[test]
fn plenty_of_water_satisfies_everyone() {
    // 200 units for a demand of 100. Council keeps 97 % = 194 > 100, so everyone is full too.
    for rule in Rule::ALL {
        let r = simulate(rule, 1, &fixed_weather(200.0), &groups(), 30);
        assert!(r.peaceful, "{rule:?}");
        close(r.worst, 1.0, &format!("{rule:?} worst"));
        close(r.lost, 0.0, &format!("{rule:?} lost"));
        // Satisfaction approaches 100: 70 -> 79 -> 85.3 -> ... -> 100 - 30 * 0.7^30.
        let expected = 100.0 - 30.0 * 0.7_f64.powi(30);
        close(r.history[29].sat[0], expected, &format!("{rule:?} satisfaction after 30 years"));
    }
}

// ---- 4. Statistics of the weather ------------------------------------------------------------

/// Water of `years` years for each seed 1..=seeds (rule does not matter for the weather).
fn weather(params: &Params, seeds: u64, years: u32) -> Vec<f64> {
    (1..=seeds).flat_map(|s| simulate(Rule::Majority, s, params, &groups(), years).history).map(|y| y.water).collect()
}

fn mean_and_std_error(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    (mean, (var / n).sqrt())
}

#[test]
fn average_water_matches_the_formula() {
    // Without droughts the water is uniform in [mean - spread, mean + spread): average = mean.
    let p = Params { drought: 0.0, ..Params::default() };
    let water = weather(&p, 500, 40);
    let (avg, se) = mean_and_std_error(&water);
    assert!((avg - 85.0).abs() < 4.0 * se, "average {avg} ± {se}, expected 85");
    assert!(water.iter().all(|&w| (60.0..110.0).contains(&w)), "water outside mean ± spread");

    // With droughts: average = mean * (1 - drought/100 * (1 - drought_factor))
    //                        = 85 * (1 - 0.15 * 0.4) = 79.9
    let water = weather(&Params::default(), 500, 40);
    let (avg, se) = mean_and_std_error(&water);
    assert!((avg - 79.9).abs() < 4.0 * se, "average {avg} ± {se}, expected 79.9");
}

#[test]
fn drought_years_occur_as_often_as_assumed() {
    // Without spread, a year has either 85 (normal) or 85 * 0.6 = 51 (drought) units.
    for drought in [15.0, 40.0] {
        let p = Params { spread: 0.0, drought, ..Params::default() };
        let water = weather(&p, 500, 40);
        assert!(water.iter().all(|&w| w == 85.0 || w == 85.0 * 0.6), "unexpected water value");
        let share: Vec<f64> = water.iter().map(|&w| if w < 85.0 { 1.0 } else { 0.0 }).collect();
        let (freq, se) = mean_and_std_error(&share);
        let expected = drought / 100.0;
        assert!((freq - expected).abs() < 4.0 * se, "drought share {freq} ± {se}, expected {expected}");
    }
}

#[test]
fn lottery_gives_every_group_the_same_chance() {
    // Four equal groups and water for exactly one: each group should be first about 1/4 of the time.
    let equal: Vec<Group> = (0..4).map(|i| Group { name: format!("G{i}"), pop: 25.0, need: 25.0 }).collect();
    let mut rng = Mulberry32::from_js_seed(7);
    let mut first = [0.0; 4];
    let years = 40_000;
    for _ in 0..years {
        let a = allocate(Rule::Lottery, 25.0, &Params::default(), &equal, &mut rng);
        let winner = a.ratio.iter().position(|&q| q == 1.0).expect("one group is served");
        first[winner] += 1.0;
    }
    let se = (0.25 * 0.75 / f64::from(years)).sqrt();
    for (i, n) in first.iter().enumerate() {
        let share = n / f64::from(years);
        assert!((share - 0.25).abs() < 4.0 * se, "group {i} first in {share} of the years");
    }
}
