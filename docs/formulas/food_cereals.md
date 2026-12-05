# Cereals (`scenarios/food_cereals*.toml`): formulas

*German translation: [../de/formeln/getreide.md](../de/formeln/getreide.md)*

A model file ([../model_files.md](../model_files.md)); the formulas below are exactly those of the
scenario files. Data: pack `fao_cereals_2025`. Results and limits: [../food.md](../food.md).

For every country `r` and year `Y`, with `S` the first simulated year and `k` = 10 calibration years
(`S−k … S−1`):
```
A          = (1/k) · Σ area(y)                         y = S−k … S−1   learned: mean
b          = Σ (x − x̄)(Yld(y) − Ȳ) / Σ (x − x̄)²        x = 0 … k−1     learned: slope (t/ha per year)
Y0         = Ȳ + b · x̄                                                  learned: trend line in S−1
g          = max(0, b)                                  a falling trend is not carried on
L(S−1)     = Y0                                         stock yield_level (t/ha)
yield(Y)   = max(0, L(Y−1) + g · dt)                    t/ha
L(Y)       = L(Y−1) + g · dt                            (never below 0)
P(Y)       = A · yield(Y) / dt                          production, t/year
```
In the forecast (`food_cereals.toml`) also, with the UN population `N(Y)` of the year:
```
per_person(Y) = P(Y) · 1000 kg/t / N(Y)                 kg per person per year
```
`dt` = 1 year. Sums left to right; the slope as in `modules/stock_flow/src/lib.rs` (`learn_value`).
