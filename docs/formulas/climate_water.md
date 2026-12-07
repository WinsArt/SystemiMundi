# Climate and water (`scenarios/water_climate.toml`): formulas

*German translation: [../de/formeln/klima_wasser.md](../de/formeln/klima_wasser.md)*

The formulas below are exactly those of `models/water_climate.toml`. Results and limits:
[../climate_water.md](../climate_water.md).

CO₂, warming, other gases, aerosols and CO₂ in the air: [climate_co2.md](climate_co2.md), with the rests of
the scenario (`other_fossil` = 2.09 Gt/year, `land_use_rest` = 0.032 Gt/year, `ch4_rest` = 1.16 · 10⁷ t/year,
`n2o_rest` = 4.39 · 10⁵ t/year, `fgases_rest` = 4.7 · 10⁷ tCO2/year, `so2_rest` = 6.25 · 10⁶ t/year).
For the country `r` and the year `Y`, with `W(Y)` = `co2.warming` of the same year (the same for every
country), `GDP(r, Y)` = `co2.gdp` and `people(r, Y)` = `population_ages.total` of the same year:
```
water_per_k(r)    = runoff_elasticity · rain_per_k(r) + runoff_heat · local_per_k(r)          1/K
water_factor(r, Y) = max(0, 1 + water_per_k(r) · (W(Y) − water_warming_start))                1
efficiency(Y)      = efficiency_level(Y−1) · (1 + water_saving · dt)   with efficiency_level(2024) = 1
g(r, Y)            = GDP(r, Y) / gdp_data(r)          p(r, Y) = people(r, Y) / people_data(r)
withdrawal_factor(r, Y) = 1 + withdrawal_growth · ((A(r) + I(r) · g · efficiency + D(r) · p · efficiency) / (A + I + D) − 1)
water_stress(r, Y) = stress(r) · withdrawal_factor(r, Y) / water_factor(r, Y)                 %
spei_mean(r, Y)    = spei_start(r) + spei_per_k(r) · (W(Y) − spei_warming_ref)                1
drought_chance(r, Y) = 1 / (1 + exp(probit_slope · (spei_mean(r, Y) − drought_threshold) / spei_spread))   1
```
`drought_chance` is the share of a normal distribution with mean `spei_mean` and spread `spei_spread` at
or below `drought_threshold`, the chance that a year is a drought year. The normal distribution is written
as a logistic curve (Haley 1952): `Φ(x) ≈ 1 / (1 + exp(−1.702 · x))`, off by less than 0.01 for every `x`;
with `x = (drought_threshold − spei_mean) / spei_spread` that is the line above. A mean of 0 gives
1 / (1 + e^1.702) = 15.4 % (normal distribution: 15.9 %).
learned per country:
- `stress(r)`: water stress of 2022 (`wdi_water_sectors_2026`, series `water_stress`, `last`, `until = 2022`);
- `A(r)`, `I(r)`, `D(r)`: shares of agriculture, industry and households in the withdrawal of 2022 (same
  pack, `water_agriculture`, `water_industry`, `water_domestic`, %);
- `gdp_data(r)`: GDP of 2022 (`wdi_gdp_2026`); `people_data(r)`: people at the end of 2022
  (`un_wpp_2024_population`);
- `rain_per_k(r)`: change of precipitation per degree of global warming, share (`cckp_cmip6_2026`, series
  `pr_per_k`, `last`, `until = 2014`);
- `local_per_k(r)`: warming of the country per degree of global warming (same pack, `tas_per_k`);
- `spei_start(r)`: mean drought index SPEI-12 of 1995–2014 (same pack, `spei_start`);
- `spei_per_k(r)`: change of the mean SPEI-12 per degree of global warming (same pack, `spei_per_k`).

In the pack (`tools/make_cckp_pack.py`), with the CMIP6 country means of precipitation `P` and temperature
`T` (median of the models, SSP2-4.5):
```
pr_per_k  = (P(2040–2059) / P(1995–2014) − 1) / 1.15 K
tas_per_k = (T(2040–2059) − T(1995–2014)) / 1.15 K
spei_start = S(1995–2014)
spei_per_k = (S(2040–2059) − S(1995–2014)) / 1.15 K
```
with `S` the country mean of the annual SPEI-12 (standardized precipitation evapotranspiration index over
12 months).
`runoff_elasticity` = 2, `runoff_heat` = −0.04 per K, `water_warming_start` = 1.36 K,
`withdrawal_growth` = 1 (0: withdrawal as in 2022), `water_saving` = −0.01 per year,
`spei_warming_ref` = 0.85 K, `drought_threshold` = −1, `spei_spread` = 1, `probit_slope` = 1.702
([../assumptions/climate_water.md](../assumptions/climate_water.md)). The water model runs after the CO₂
model every year (it reads `co2.warming` of the same year). The test recalculates `water_factor`,
`withdrawal_factor`, `water_stress`, `spei_mean`, `drought_chance` and `drought_change` from the packs bit for
bit (`climate_water.rs`).

Written to the world, besides those of the CO₂ model: `freshwater.water_factor`, `freshwater.withdrawal_factor`, `freshwater.water_stress`,
`freshwater.spei_mean`, `freshwater.drought_chance`.
