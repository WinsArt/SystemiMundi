# Sensitivity (milestone 2b)

*German translation: [de/sensitivitaet.md](de/sensitivitaet.md)*

All numbers in the water model are invented. A result like "council keeps the peace best" is only
worth something if it does not hinge on one invented number. The sensitivity sweep varies one
assumption at a time across its documented range and shows **where the ranking of the rules
changes**.

## Command

```
systemimundi sweep --param mean --metric peace           # one parameter, table
systemimundi sweep --param all --metric worst --runs 1000 --steps 21   # overview of all parameters
systemimundi sweep --param drought --format csv --set modules.water_allocation.params.mean=70
```

| Option | Meaning | Default |
|---|---|---|
| `--param` | name of an assumption with a range (`systemimundi assumptions` lists them), or `all` | `all` |
| `--steps` | equal steps from the lower to the upper end of the range | 11 |
| `--runs` | seeds `1..=runs` per step and rule | 200 |
| `--metric` | `peace`, `worst` or `lost` (see [formulas/water.md](formulas/water.md)) | `peace` |
| `--tie` | rules closer than this many percentage points share a place | 0.1 |
| `--set` | change other assumptions first (same as `run`) | – |

The web page (expert view, section "Sensitivity") calls the same function with 21 steps, 500 runs
and tie margin 0.1, and shows the matching terminal command. Its result is identical byte for byte
(checked by `crates/wasm/check.mjs`).

## Method

- **Values:** step `i` of `n` uses `lo + (hi - lo) · i / (n - 1)`. Whole-number parameters (e.g.
  `split_years`) are rounded and duplicate values are dropped.
- **Same seeds everywhere:** every step and every rule uses seeds `1..=runs`. Differences between
  steps therefore come from the parameter, not from different random numbers (common random numbers).
- **Ranking:** rules are sorted by the metric (higher is better for `peace` and `worst`, lower is
  better for `lost`). A place starts at its best rule; every following rule whose value lies within
  the **tie margin** of that first value shares the place. Without a margin, values that differ only
  by rounding residues (about 1e-16) would look like different places. The margin is explicit, has a
  default and is printed with every result – it is never applied silently.
- **Reversals vs. ties:** between two neighbouring values the tool reports a *change* when the
  ranking differs. It lists separately the **reversals** ("a passes b": a was behind b and is now
  ahead). A change where two rules only start or stop sharing a place is marked "tie only".

Formula for the values and the ranking: [formulas/water.md](formulas/water.md#sensitivity-sweep).

## Limits

- One parameter at a time. Interactions (two assumptions changed together) are not covered; use
  `--set` to sweep around a different starting point.
- Monte Carlo noise: with 200 runs one peace share step is 0.5 percentage points. Reversals near the
  tie margin can disappear with more runs. Check a finding with `--runs 1000` before relying on it.
- The ranges themselves are assumptions ([assumptions/water.md](assumptions/water.md)).

## Findings for the reference scenario (4 Dec 2026)

`scenarios/water_reference.toml`, 1000 runs, 21 steps, tie margin 0.1. Ranking at the default values:

| Metric | Ranking |
|---|---|
| peace | council > veto > lottery > majority |
| worst | veto > council > majority > lottery |
| lost | majority = lottery > council > veto |

Real reversals across the ranges (all others are stable or tie changes only):

| Metric | Parameter | Reversal (between values) |
|---|---|---|
| peace | `council_loss` | veto passes council, 8.75 → 10 |
| peace | `split_at` | veto passes council, 71 → 74 |
| peace | `start_satisfaction` | council passes veto, 15 → 20 |
| worst | `veto_at` | council passes veto, 75 → 80 |
| worst | `veto_loss` | council passes veto, 21 → 24 |
| worst | `base` | veto passes council, 40 → 45 |
| worst | `council_loss` | veto passes council, 1.25 → 2.5 |
| lost | `spread` | council passes veto, 10 → 12.5 |
| lost | `veto_at` | council passes veto, 60 → 65 |
| lost | `veto_loss` | council passes veto, 6 → 9 |
| lost | `council_loss` | veto passes council, 6.25 → 7.5 |

Reading: the top places are always decided between **council and veto**; majority and lottery never
reach the top. Which of the two wins depends on invented numbers – above all the blocking loss
(`council_loss`, `veto_loss`) and the thresholds (`veto_at`, `split_at`). This is exactly the
weakness named in [formulas/water.md](formulas/water.md#known-weaknesses-deliberately-unchanged-from-the-prototype):
statements like "council is best" are only valid together with these numbers.

Reproduce:

```
systemimundi sweep --param all --metric peace --runs 1000 --steps 21
systemimundi sweep --param all --metric worst --runs 1000 --steps 21
systemimundi sweep --param all --metric lost --runs 1000 --steps 21
```
