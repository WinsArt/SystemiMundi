# Health (`scenarios/health_economy.toml`): formulas

*German translation: [../de/formeln/gesundheit.md](../de/formeln/gesundheit.md)*

The formulas below are exactly those of `models/health_mortality.toml`. The income comes from the growth
model ([economy.md](economy.md)). Results and limits: [../health.md](../health.md).

For the country `r` and the year `Y`, with `B` the year before the first, `g(r, Y)` = `economy.gdp_per_person`
of the same year and `g(r, B)` the GDP (`wdi_gdp_2026`) per person (`un_wpp_2024_population`) of `B`:
```
sanitation_change(r, Y) = min(sanitation_factor · max(0, sanitation_gain(r)), (full_access − sanitation_level(r, Y−1)) / dt)
sanitation(r, Y)        = sanitation_level(r, Y−1) + sanitation_change(r, Y) · dt,     sanitation_level(r, B) = sanitation(r, B)
income_change(r, Y)     = ln(g(r, Y) / g(r, B))
shift_m(Y)              = shift_m(Y−1) + mortality_shift · dt,   shift_m(B) = 0
shift_l(Y)              = shift_l(Y−1) + life_shift · dt,        shift_l(B) = 0
child_mortality(r, Y)   = m(r, B) · exp(mortality_income · income_change + mortality_sanitation · (sanitation(r, Y) − sanitation(r, B)) + shift_m(Y))   per1000births
life_expectancy(r, Y)   = l(r, B) + life_income · income_change + life_sanitation · (sanitation(r, Y) − sanitation(r, B)) + shift_l(Y)            year
child_deaths(r, Y)      = child_mortality(r, Y) · births(r, Y) / 1000                                                                             people/year
```
`sanitation_gain` is the slope of the share with basic sanitation over the ten calibration years (2014–2023),
`m`, `l` and `sanitation` of `B` the values of the pack `wdi_health_2026`, `births` = `population_ages.births`.
In the model file `shift(Y)` is written as the stock of the year before plus the yearly shift times `dt`.

## The fit (tools/make_wdi_health_pack.py)
Over the 133 countries, with the means of 2014–2023 (`x̄`):
```
ln(m̄) = a + mortality_income · ln(ḡ) + mortality_sanitation · s̄      (least squares, R² 0.85)
l̄     = c + life_income · ln(ḡ) + life_sanitation · s̄                (least squares, R² 0.83)
mortality_shift = mean over the countries of (ln m(2023) − ln m(2014) − mortality_income · (ln g(2023) − ln g(2014)) − mortality_sanitation · (s(2023) − s(2014))) / 9
life_shift      = the same with l
```

## Checked
`modules/stock_flow/tests/health.rs`: the regions are the 133 of the pack; child mortality, life expectancy and
child deaths of every country and year are recalculated bit for bit from the packs and the GDP per person and
births of the year; sanitation grows evenly up to 100 %; faster sanitation or faster growth lowers mortality in
every country, none raises it. Terminal and browser: `crates/wasm/check.mjs` (three runs).
