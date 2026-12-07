# Public finances: formulas

*German translation: [../de/formeln/staatsfinanzen.md](../de/formeln/staatsfinanzen.md)*

`models/finance_debt.toml`, per country, every year t (dt = 1 year). Model: [../finance.md](../finance.md).
Assumptions: [../assumptions/finance.md](../assumptions/finance.md).

## Data (pack `imf_weo_fiscal_2026`)
With b the debt as a share of GDP, p the primary balance as a share of GDP and g the real growth of GDP as a
share, all as the IMF published them, `tools/make_imf_weo_pack.py` derives for every year t:

```
effective_rate(t) = (b(t) + p(t)) × (1 + g(t)) / b(t−1) − 1
```

This is the rate that makes the debt equation below hold exactly for year t: the real interest plus every
other change of the debt (the "stock-flow adjustment").

## Learned (the ten years before the first)
```
debt_start    = debt_share of the year before the first
primary_start = primary_share of the year before the first      (per year)
rate_learned  = median of effective_rate over the ten years before the first   (per year)
```

The median sorts the ten values and takes the mean of the two middle ones (`method = "median"`,
[../model_files.md](../model_files.md)).

## Every year
```
rate            = max(rate_low, min(rate_high, rate_learned)) + rate_extra
primary_balance = primary_start + primary_extra + reaction × (debt_level − debt_start)
debt_change     = debt_level × (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
debt_level      → max(0, debt_level + debt_change × dt)          (stock; starts at debt_start)
steady_balance  = debt_level × (rate − gdp_growth / dt) / (1 + gdp_growth)
debt_share      = max(0, debt_level + debt_change × dt)          (end of the year)
debt_percent    = debt_share × 100 %
```

`gdp_growth` is the growth of GDP from the year before, written by the growth model (`economy.gdp_growth`,
[../economy.md](../economy.md)). With dt = 1 the change is the debt equation
b(t) = b(t−1) × (1 + rate) / (1 + g) − p, written as b(t−1) × (rate − g) / (1 + g) − p.

## Written variables
| Variable | Unit |
|---|---|
| `rate`, `primary_balance`, `steady_balance` | 1/year (share of GDP per year) |
| `debt_share` | 1 |
| `debt_percent` | % |

All are under the section name of the scenario (`finance.`).
