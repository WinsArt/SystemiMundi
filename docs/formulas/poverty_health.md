# Inequality and health (`scenarios/poverty_health.toml`): formulas

*German translation: [../de/formeln/armut_gesundheit.md](../de/formeln/armut_gesundheit.md)*

`models/poverty_health.toml`, per country, every year, after `models/health_mortality.toml` in the same model. Results
and limits: [../poverty_health.md](../poverty_health.md). Assumptions:
[../assumptions/poverty_health.md](../assumptions/poverty_health.md).

Incomes of the poverty model: [poverty.md](poverty.md) (`poverty.mean_income`, `poverty.median_income`, same year).
Health: [health.md](health.md).

```
median_reference = poverty_mean · exp(−spread_reference² / 2)
income_gap       = ln(poverty_median / median_reference)
```
`spread_reference` is the spread of the year before the first (2023), as `spread_start` of the poverty model. The
scenario adds the gap to the health model:

```
child_mortality = mortality_start · exp(mortality_income · income_change + … + mortality_income · income_gap)
life_expectancy = life_start + life_income · income_change + … + life_income · income_gap
```
With `spread_factor = 1` the poverty model's median equals `median_reference` exactly and `income_gap` is 0.

## Written variables
| Variable | Unit |
|---|---|
| `health.income_gap` | 1 |
