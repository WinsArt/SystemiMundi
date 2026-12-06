# Economy (`scenarios/economy_growth.toml`): formulas

*German translation: [../de/formeln/wirtschaft.md](../de/formeln/wirtschaft.md)*

The formulas below are exactly those of `models/economy_growth.toml`. Results and limits:
[../economy.md](../economy.md). Assumptions: [../assumptions/economy.md](../assumptions/economy.md).

For the country `r` and the year `Y`, with the means `x̄` over the ten calibration years (2014–2023; in the
backtest 2004–2013) of the series of the pack `pwt_11_0`, and `B` the last calibration year:
```
a(r)       = capital_share̅(r)                       capital share (1 − labour share)
δ(r)       = depreciation̅(r)                        1/year
s(r)       = investment_rate̅(r)                     investment / GDP of the year before
κ(r)       = capital_output(r, B)                    capital / GDP in B                          year
g_A(r)     = max(tfp_low, min(tfp_high, tfp_growth̅(r))) + tfp_extra                              1/year
g_h(r)     = skill_factor · human_capital_growth̅(r)                                             1/year

capital_change(r, Y) = investment_factor · s(r) · output(r, Y−1) / κ(r) − δ(r) · capital(r, Y−1)
capital(r, Y)  = capital(r, Y−1) + capital_change(r, Y) · dt,     capital(r, B) = 1
tfp(r, Y)      = tfp(r, Y−1) + g_A(r) · tfp(r, Y−1) · dt,          tfp(r, B) = 1
skills(r, Y)   = skills(r, Y−1) + g_h(r) · skills(r, Y−1) · dt,    skills(r, B) = 1
labour(r, Y)   = (age_15_49(r, Y) + age_50_64(r, Y)) / (people 15–49(r, B) + people 50–64(r, B))
output(r, Y)   = tfp(r, Y) · exp(a(r) · ln(capital(r, Y))) · exp((1 − a(r)) · ln(labour(r, Y) · skills(r, Y))),   output(r, B) = 1
gdp_growth(r, Y) = output(r, Y) / output(r, Y−1) − 1
gdp(r, Y)      = gdp(r, B) · output(r, Y)                                                  USD2021PPP/year
gdp_per_person(r, Y) = gdp(r, Y) / people(r, Y)                                            USD2021PPP/people/year
trend_gdp_per_person(r, Y) = level(r, Y−1) + max(0, gdp_pp_gain(r)) · dt,  level(B) = gdp_pp_start(r)   (as co2_kaya)
```
`age_15_49`, `age_50_64` and `people` are `population_ages.age_15_49`, `population_ages.age_50_64` and
`population_ages.total` of the same year; the people of `B` are those of the pack `un_wpp_2024_ages` at the
end of `B`, `gdp(r, B)` the GDP of `wdi_gdp_2026` in `B`.

## The series of the pack (tools/make_pwt_pack.py)
With `Y` = rgdpna, `K` = rnna, `L` = emp, `h` = hc and `δ` = delta of the Penn World Table 11.0:
```
capital_share(t)        = 1 − labsh(t)   (median of the countries with a labour share, where a country has none)
capital_output(t)       = K(t) / Y(t)
investment_rate(t)      = (K(t) − (1 − δ(t)) · K(t−1)) / Y(t−1)
human_capital_growth(t) = h(t) / h(t−1) − 1
tfp_growth(t)           = exp(r) − 1,  r = ln(Y(t)/Y(t−1)) − ā · ln(K(t)/K(t−1)) − (1 − ā) · (ln(L(t)/L(t−1)) + ln(h(t)/h(t−1))),
                          ā = (capital_share(t) + capital_share(t−1)) / 2
```
With these, the model reproduces the capital stock of the Penn World Table from the GDP of the years before,
and the growth of GDP from the growth of its parts (with employment instead of the people aged 15–64).

## Checked
`modules/stock_flow/tests/economy.rs`: every written value of every country and year recalculated bit for
bit; more investment or productivity gives more GDP, no growth of skills less; the backtest reads no data
of `pwt_11_0` and `wdi_gdp_2026` after 2013 (bit for bit equal without those rows), beats the naive
forecast and is closer to the world GDP of 2023 than the straight line. Terminal and browser:
`crates/wasm/check.mjs` (three runs and the backtest).
