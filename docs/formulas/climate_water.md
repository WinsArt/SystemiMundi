# Climate and water (`scenarios/water_climate.toml`): formulas

*German translation: [../de/formeln/klima_wasser.md](../de/formeln/klima_wasser.md)*

The formulas below are exactly those of `models/water_climate.toml`. Results and limits:
[../climate_water.md](../climate_water.md).

CO₂, warming, other gases, aerosols and CO₂ in the air: [climate_co2.md](climate_co2.md), with the rests of
the scenario (`other_fossil` = 2.09 Gt/year, `land_use_rest` = 0.032 Gt/year, `ch4_rest` = 1.16 · 10⁷ t/year,
`n2o_rest` = 4.39 · 10⁵ t/year, `fgases_rest` = 4.7 · 10⁷ tCO2/year, `so2_rest` = 6.25 · 10⁶ t/year).
For the country `r` and the year `Y`, with `W(Y)` = `co2.warming` of the same year (the same for every
country):
```
water_per_k(r)    = runoff_elasticity · rain_per_k(r) + runoff_heat · local_per_k(r)          1/K
water_factor(r, Y) = max(0, 1 + water_per_k(r) · (W(Y) − water_warming_start))                1
water_stress(r, Y) = stress(r) / water_factor(r, Y)                                           %
```
learned per country:
- `stress(r)`: water stress of 2022 (`wdi_water_sectors_2026`, series `water_stress`, `last`, `until = 2022`);
- `rain_per_k(r)`: change of precipitation per degree of global warming, share (`cckp_cmip6_2026`, series
  `pr_per_k`, `last`, `until = 2014`);
- `local_per_k(r)`: warming of the country per degree of global warming (same pack, `tas_per_k`).

In the pack (`tools/make_cckp_pack.py`), with the CMIP6 country means of precipitation `P` and temperature
`T` (median of the models, SSP2-4.5):
```
pr_per_k  = (P(2040–2059) / P(1995–2014) − 1) / 1.15 K
tas_per_k = (T(2040–2059) − T(1995–2014)) / 1.15 K
```
`runoff_elasticity` = 2, `runoff_heat` = −0.04 per K, `water_warming_start` = 1.36 K
([../assumptions/climate_water.md](../assumptions/climate_water.md)). The water model runs after the CO₂
model every year (it reads `co2.warming` of the same year). The test recalculates `water_factor` and
`water_stress` from the packs bit for bit (`climate_water.rs`).

Written to the world, besides those of the CO₂ model: `freshwater.water_factor`, `freshwater.water_stress`.
