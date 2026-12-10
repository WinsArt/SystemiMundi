# Towns and household water (`scenarios/urban_water.toml`): formulas

*German translation: [../de/formeln/stadt_wasser.md](../de/formeln/stadt_wasser.md)*

`models/urban_water.toml`, per country, every year, after `models/water_climate.toml` in the same model. Results and
limits: [../urban_water.md](../urban_water.md). Assumptions: [../assumptions/urban_water.md](../assumptions/urban_water.md).

Urban share u(r, Y): [urban.md](urban.md) (`urban.urban_share`, same year). Water: [climate_water.md](climate_water.md).

```
domestic_scale = (1 + (urban_water_ratio − 1) · u) / (1 + (urban_water_ratio − 1) · urban_data / 100)
```
`urban_data` is the urban share of 2022 in %, the year of the withdrawal data. In `withdrawal_factor` the household
part becomes

```
domestic_share · people · domestic_scale / people_data · efficiency
```
With `urban_water_ratio = 1` the scale is exactly 1.

## Written variables
| Variable | Unit |
|---|---|
| `freshwater.domestic_scale` | 1 |
