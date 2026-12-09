# Economy, climate and water (`scenarios/water_economy.toml`): formulas

*German translation: [../de/formeln/wasser_wirtschaft.md](../de/formeln/wasser_wirtschaft.md)*

The formulas below are exactly those of the scenario file. Results and limits:
[../water_economy.md](../water_economy.md).

GDP: [economy.md](economy.md), started in 2025 as in [climate_economy.md](climate_economy.md). CO₂ with the
GDP of the growth model: [climate_economy.md](climate_economy.md), with the rests of
[../assumptions/water_economy.md](../assumptions/water_economy.md). Water: [climate_water.md](climate_water.md),
where the GDP `G(r, Y)` of the withdrawal is `co2.gdp`, which here is `economy.gdp` of the same year:
```
g(r, Y)                 = GDP_e(r, Y) / gdp_data(r)                     (GDP against 2022)
withdrawal_factor(r, Y) = 1 + withdrawal_growth · ((A(r) + I(r) · g · efficiency + D(r) · p · efficiency) / (A + I + D) − 1)
```
The population model runs first, then the growth model, the CO₂ model and the water model. The test checks
`co2.gdp` against `economy.gdp` bit for bit (`water_economy.rs`).
