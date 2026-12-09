# Health and population (`scenarios/health_population.toml`): formulas

*German translation: [../de/formeln/gesundheit_bevoelkerung.md](../de/formeln/gesundheit_bevoelkerung.md)*

The formulas below are exactly those of the scenario file and `models/health_deaths.toml`. Results and limits:
[../health_population.md](../health_population.md).

Health: [health.md](health.md). GDP: [economy.md](economy.md), twice: `economy` with the people of the
population model, `economy_reference` with the people of the UN projection (packs `un_wpp_2024_population`,
`un_wpp_2024_ages`, series of the simulated year). For the country `r` and the year `Y`:
```
S_ref(r, Y)          = S_ref(r, Y−1) + min(max(0, sanitation_gain(r)), (100 − S_ref(r, Y−1)) / dt) · dt   S_ref(2023) = sanitation_start
m_ref(r, Y)          = mortality_start(r) · exp(mortality_income · ln(g_ref(r, Y) / gdp_pp_start(r))
                       + mortality_sanitation · (S_ref(r, Y) − sanitation_start(r)) + shift(Y))           per1000births
child_death_change(r, Y) = child_mortality(r, Y) / m_ref(r, Y) − 1                                     1
```
with `g_ref` = `economy_reference.gdp_per_person` and `shift(Y)` the yearly shift of [health.md](health.md).
In the population model ([population_ages.md](population_ages.md)):
```
deaths_0-14(r, Y) = death_rate_factor · deaths_0-14,UN(r, Y) · scale_0-14(r, Y) · max(0, 1 + child_death_change(r, Y−1))
```
with `child_death_change(r, 2023) = 0`. Order within a year: population, both growth models, health. With the
file values `m_ref` and `child_mortality` are the same operations on the same numbers, so the change is 0
bit for bit and the population equals the UN projection (`health_population.rs`).
