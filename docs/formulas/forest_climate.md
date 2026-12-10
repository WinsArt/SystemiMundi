# Forests and climate (`scenarios/forest_climate.toml`): formulas

*German translation: [../de/formeln/wald_klima.md](../de/formeln/wald_klima.md)*

`models/forest_carbon.toml`, per country, every year (dt = 1 year), after `models/forest_species.toml` in the same
model. Results and limits: [../forest_climate.md](../forest_climate.md). Assumptions:
[../assumptions/forest_climate.md](../assumptions/forest_climate.md).

Forest of the scenario: [forest.md](forest.md) (`forest_level`, `forest_change`, learned with `until = 2023`).
CO₂, warming and CO₂ in the air: [climate_co2.md](climate_co2.md).

## Reference forest (the trend, change factor 1, no planting)
```
reference_change = max(−reference_level / dt, min((land − reference_level) / dt, forest_gain))   (ha/year)
reference_level  → reference_level + reference_change × dt          (stock; starts at forest_start)
```

## Young forest still growing its carbon
```
young_change           = max(0, forest_change)    − young_level / regrowth_years             (ha/year)
young_reference_change = max(0, reference_change) − young_reference_level / regrowth_years   (ha/year)
young_level, young_reference_level → level + change × dt            (stocks; start at 0)
```

## CO₂ of the forest differing from its trend
```
forest_land_use = carbon_per_hectare × (max(0, −forest_change) − max(0, −reference_change))
                − carbon_per_hectare / regrowth_years × (young_level − young_reference_level)    (tCO2/year)
```
The first part is the clearing beyond the trend (emitted in the year), the second the uptake of the young forest
beyond that of the trend. With `change_factor = 1` and `planting = 0` both forests are equal and
`forest_land_use` is exactly 0.

## Coupling to the CO₂ model
The scenario replaces the line `land_use` of `models/co2_land_use.toml`:
```
land_use(r, Y) = land_use_level(r, Y) + land_use_trend(r, Y) × dt + forest_co2(r, Y)            (tCO2/year)
forest_co2(r, Y) = forest.forest_land_use(r, Y)                       (same year: the forest model runs first)
```
The warming adds up `land_use` with the fossil CO₂ as before.

## Written variables
| Variable | Unit |
|---|---|
| `forest.forest_land_use` | tCO2/year |
| `co2.land_use` | tCO2/year |

The test recalculates `co2.land_use` bit for bit as the land use on the trend plus `forest.forest_land_use`
(`forest_climate.rs`).
