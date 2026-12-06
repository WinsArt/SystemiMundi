# Climate and harvest (`scenarios/food_climate.toml`): formulas

*German translation: [../de/formeln/klima_ernte.md](../de/formeln/klima_ernte.md)*

The formulas below are exactly those of the scenario file. Results and limits:
[../climate_harvest.md](../climate_harvest.md).

CO₂, warming and CO₂ in the air: [climate_co2.md](climate_co2.md), with `other_fossil` = 1.87 Gt/year.
Harvest: [food_cereals.md](food_cereals.md), learned from 2015–2024. For the country `r` and the year `Y`,
with `W(Y)` = `co2.warming` of the same year (the same for every country):
```
yield_trend(r, Y)      = max(0, yield_level(r, Y−1) + yield_change(r))           t/ha
heat_factor(Y)         = max(0, 1 − heat_loss · max(0, W(Y) − warming_reference))  1
yield(r, Y)            = yield_trend(r, Y) · heat_factor(Y)                        t/ha
production(r, Y)       = area(r) · yield(r, Y) / dt                                t/year
production_trend(r, Y) = area(r) · yield_trend(r, Y) / dt                          t/year
```
`heat_loss` = 0.06 per K, `warming_reference` = 1.36 K ([../assumptions/climate_harvest.md](../assumptions/climate_harvest.md)).
The stock `yield_level` goes on along its trend; the heat factor changes only the yield of the year,
not the trend. The CO₂ model runs before the cereal model in every year (it writes `co2.warming`, which
the cereal model reads, [../model_files.md](../model_files.md)). The test recalculates `heat_factor` and
`yield` bit for bit (`climate_harvest.rs`).

Written to the world, besides those of the CO₂ and the harvest models: `cereals.yield_trend`,
`cereals.heat_factor`, `cereals.production_trend`.
