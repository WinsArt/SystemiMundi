# Climate, water and harvest (`scenarios/food_water_climate.toml`): formulas

*German translation: [../de/formeln/klima_wasser_ernte.md](../de/formeln/klima_wasser_ernte.md)*

The formulas below are exactly those of the scenario file. Results and limits:
[../climate_water_harvest.md](../climate_water_harvest.md).

CO₂, warming, other gases, aerosols and CO₂ in the air: [climate_co2.md](climate_co2.md), with the rests of
the scenario (`other_fossil` = 2.25 Gt/year, `land_use_rest` = 0.080 Gt/year, `ch4_rest` = 1.32 · 10⁷ t/year,
`n2o_rest` = 4.8 · 10⁵ t/year, `fgases_rest` = 5.46 · 10⁷ tCO2/year, `so2_rest` = 6.44 · 10⁶ t/year).
Water stress `S(r, Y)` and the change of the chance of a drought year `ΔD(r, Y)`:
[climate_water.md](climate_water.md), with

```
ΔD(r, Y) = drought_chance(r, Y) − drought_chance at the warming of 2024 (water_warming_start = 1.36 K)
```

For the country `r` and the year `Y`, with `W(Y)` = `co2.warming` of the same year:
```
heat_factor(r, Y)       = max(0, 1 − heat_scale · heat_loss(r) · max(0, W(Y) − warming_reference))
irrigated(r)            = min(1, equipped(r) / cropland(r))
irrigation_supply(r, Y) = min(1, min(1, full_use / S(r, Y)) / min(1, full_use / stress_start(r)))
irrigation_factor(r, Y) = max(0, 1 − ky · irrigated(r) · (1 − irrigation_supply(r, Y)))
drought_factor(r, Y)    = max(0, 1 − drought_loss · ΔD(r, Y))
yield(r, Y)             = yield_trend(r, Y) · heat_factor · irrigation_factor · drought_factor     t/ha
production(r, Y)        = area(r) · yield(r, Y) / dt                                             t/year
```
- `heat_loss`, `heat_factor`, `yield_trend`, `area`: as in [climate_harvest.md](climate_harvest.md)
  (losses of wheat, rice and maize per degree, Zhao et al. 2017, weighted by the crops of the country).
- `min(1, full_use / S)` is the share of the withdrawal that the renewable water after environmental flows
  covers (`full_use` = 100 %): 1 as long as the water stress is at most 100 %. Divided by the same share in
  2022 (`stress_start`), it is the share of the irrigation water with which the yield trend was reached that
  the year still has. A country that already withdrew more than its renewable water (Egypt, 141 %) keeps its
  trend as long as its water does not fall.
- `irrigation_factor` is the FAO yield response (Doorenbos and Kassam 1979) on the irrigated share, as in
  [water_harvest.md](water_harvest.md).
- `drought_factor`: a drought year costs `drought_loss` = 10 % of the harvest (Lesk et al. 2016); the
  trend of 2015–2024 already holds the drought years of the warming of 2024, so only the change of the
  chance counts. Fewer drought years (ΔD < 0) raise the harvest a little.

learned per country: the crop shares (mean 2015–2024, as in climate_harvest.md); `cropland`, `equipped`:
cropland and land equipped for irrigation in 2024 (`fao_land_use_2026`, `last`); `stress_start`: water
stress of 2022 (`wdi_water_sectors_2026`, `last`, `until = 2022`).

`ky` = 1.0, `full_use` = 100 %, `drought_loss` = 0.10, the heat constants as in climate_harvest.md
([../assumptions/climate_water_harvest.md](../assumptions/climate_water_harvest.md)). In every year the
CO₂ model runs first, then the water model, then the cereal model (each reads values of the same year).
The test recalculates the three factors and the yield bit for bit (`climate_water_harvest.rs`).

Written to the world, besides those of the CO₂ and water models: `cereals.yield_trend`,
`cereals.heat_factor`, `cereals.irrigated`, `cereals.irrigation_supply`, `cereals.irrigation_factor`,
`cereals.drought_factor`, `cereals.yield`, `cereals.production`, `cereals.production_trend`,
`cereals.per_person`; in the water model also `freshwater.drought_change` (ΔD).
