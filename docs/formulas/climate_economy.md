# Economy and climate (`scenarios/climate_economy.toml`): formulas

*German translation: [../de/formeln/klima_wirtschaft.md](../de/formeln/klima_wirtschaft.md)*

The formulas below are exactly those of the scenario file. Results and limits:
[../climate_economy.md](../climate_economy.md).

GDP: [economy.md](economy.md), with the means learned from 2014–2023 (`until = 2023`) and the capital per
GDP of 2023 as `capital_output_start`. CO₂, warming and CO₂ in the air: [climate_co2.md](climate_co2.md),
with the rests of [../assumptions/climate_economy.md](../assumptions/climate_economy.md). For the country `r`
and the year `Y`, with `GDP_e(r, Y)` = `economy.gdp` and `P(r, Y)` = `population_ages.total` of the same year:
```
gdp(r, Y)            = GDP_e(r, Y)                         USD2021PPP/year
gdp_per_person(r, Y) = GDP_e(r, Y) / P(r, Y)               USD2021PPP/people/year
co2(r, Y)            = gdp(r, Y) · intensity(r, Y)         tCO2/year
co2_per_person(r, Y) = co2(r, Y) / P(r, Y)                 tCO2/people/year
```
`intensity` (CO₂ per dollar) is that of `co2_kaya`. The two lines `gdp` and `gdp_per_person` of the
scenario replace those of `co2_kaya`; the straight line `gdp_pp_level` is still calculated there but no
longer used. The population model runs first, then the growth model, then the CO₂ model (each reads the one
before in the same year, [../model_files.md](../model_files.md)). The test recalculates `co2.gdp`,
`co2.gdp_per_person` and `co2.co2` bit for bit (`climate_economy.rs`).
