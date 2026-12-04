# Water allocation: formulas

*German translation: [../de/formeln/wasser.md](../de/formeln/wasser.md)*

Code: `modules/water_allocation/src/model.rs`. All numbers are invented; the model shows how allocation
rules work, not how water flows in nature.

## Water per year
```
w = mean + (r1 · 2 − 1) · spread          r1, r2 uniform in [0, 1)
if r2 < drought/100:  w = w · drought_factor
water = max(0, w)
```

## Allocation rules
Demand `need_i`, total demand `N = Σ need_i`. "Proportional" means: `min(need_i, W · need_i / Σ need)`.

- **Majority:** the largest groups (by population) form the majority until they hold > 50 %
  (reference: City + Farmers = 75 %). They are served proportionally first; the rest goes
  proportionally to the others.
- **Veto:** proportional to all. If a group is below `veto_at` % of its demand, it blocks:
  then only `W · (1 − veto_loss/100)` is distributed proportionally.
- **Lottery:** random order each year (Fisher–Yates); each group takes `min(need_i, rest)`.
- **Council:** `W' = W · (1 − council_loss/100)`. Base share `b_i = min(need_i, W' · base/100 · pop_i/100)`,
  remainder `max(0, W' − Σ b_i)` proportionally by open demand `need_i − b_i`.

## Satisfaction and split-off
```
supply        q_i = received_i / need_i
target        z_i = clamp(100 · q_i + voice, 0, 100)      voice only for veto and council
satisfaction  s_i = 0.7 · s_i(previous year) + 0.3 · z_i   start: start_satisfaction
```
If `s_i` stays below `split_at` for `split_years` years in a row, the group wants to split off.

## Key figures (rule comparison over many seeds)
- **peace:** share of runs without any split wish
- **worst:** mean over the years of the supply of the worst-off group
- **lost:** usable water not handed out / usable water, usable = `min(water, N)`

## Sensitivity sweep
Code: `modules/water_allocation/src/sweep.rs`. Method and findings: [sensitivity.md](../sensitivity.md).
```
value of step i   x_i = lo + (hi - lo) · i / (n - 1),   i = 0 … n-1   (whole numbers: rounded, duplicates dropped)
ranking           sort rules by metric (peace, worst: high first; lost: low first)
place             starts at its first rule with value v; a following rule joins while |value - v| <= tie
reversal          rule a was placed behind b at x_i and is placed ahead of b at x_(i+1)
```
Every step and rule uses the same seeds `1..=runs`.

## Known weaknesses (deliberately unchanged from the prototype)
- "Majority" always serves small groups last; a variant with minority protection is missing.
- Groups do not react strategically.
- The voice bonus and the blocking loss shape the result strongly (see [sensitivity.md](../sensitivity.md): council or veto wins depending on these numbers).
