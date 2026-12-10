# Education and health (`scenarios/education_health.toml`): formulas

*German translation: [../de/formeln/bildung_gesundheit.md](../de/formeln/bildung_gesundheit.md)*

`models/education_mortality.toml`, per country, every year, after `models/education_births.toml` in the same model.
Results and limits: [../education_health.md](../education_health.md). Assumptions:
[../assumptions/education_health.md](../assumptions/education_health.md).

Births: [education.md](education.md). Skills: [education_economy.md](education_economy.md). Child mortality and the
deaths aged 0–14: [health.md](health.md), [health_population.md](health_population.md).

For the country `r` and the year `Y`, with `women_upper_secondary` and `upper_ssp2` of `education_births` (share of
the women aged 20–39 with upper secondary schooling on the path and on SSP2, %):
```
mortality_change(r, Y) = exp(causal_share · mortality_schooling · (women_upper_secondary − upper_ssp2)) − 1
child_mortality(r, Y)  = mortality_start · exp(mortality_income · income_change
                          + mortality_sanitation · (sanitation − sanitation_start)
                          + mortality_shift_level + mortality_drift · dt) · (1 + mortality_change)
```
The line `child_mortality` of the scenario replaces that of `health_mortality`. `health_deaths` compares it with its
reference mortality, which has no education change, and gives `child_death_change` to the population model (read
from the year before). The births change and the skills as in `education_economy.toml`.

With `education_path = 0` every gap is 0, `mortality_change` is exactly 0 and every value equals
`health_population.toml` bit for bit (`education_health.rs`).

## Written variables
| Variable | Unit |
|---|---|
| `education.mortality_change` | 1 |
