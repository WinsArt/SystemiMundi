# Governance: formulas

*German translation: [../de/formeln/regierungsfuehrung.md](../de/formeln/regierungsfuehrung.md)*

`models/governance_war.toml`, per country, every year t (dt = 1 year). Model: [../governance.md](../governance.md).
Assumptions: [../assumptions/governance.md](../assumptions/governance.md).

## Learned
```
rule_start = rule-of-law score of the year before the first      (points, 0-100)
```

## Every year
```
rule_change = max(−rule_level / dt, min((top − rule_level) / dt, reform))
rule_level  → max(0, rule_level + rule_change × dt)        (stock; starts at rule_start)
rule_of_law = rule_level + rule_change × dt                (end of the year)
war_risk    = 1 / (1 + exp(0 − (intercept + link × slope × (rule_of_law − centre))))
risk_start  = 1 / (1 + exp(0 − (intercept + link × slope × (rule_start − centre))))   (not written)
risk_ratio  = war_risk / risk_start                         (factor for flight and battle deaths, conflict.md)
```

## Fit of intercept and slope (`tools/fit_governance_war.py`)
For every country of `wb_wgi_2026` and every year y of 2005–2024: war(y) = 1 if UCDP counts at least 1000
battle-related deaths (`unhcr_displacement_2026`, series `battle_deaths`, no value = 0), else 0; x = rule-of-law
score of y − 1 minus 50. Logistic regression by maximum likelihood (Newton's method):
P(war) = 1 / (1 + exp(−(intercept + slope × x))). Result: intercept −3.7411, slope −0.13353 per point.

## Written variables
| Variable | Unit |
|---|---|
| `rule_of_law` | points |
| `war_risk` | 1 |
| `risk_ratio` | 1 |

All three are under the section name of the scenario (`governance.`).
