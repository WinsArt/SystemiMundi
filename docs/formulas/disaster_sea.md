# Sea level and natural disasters (`scenarios/disaster_sea.toml`): formulas

*German translation: [../de/formeln/naturkatastrophen_meer.md](../de/formeln/naturkatastrophen_meer.md)*

`models/disaster_sea.toml`, per country, every year, after `models/disaster_climate.toml` in the same model. Results
and limits: [../disaster_sea.md](../disaster_sea.md). Assumptions: [../assumptions/disaster_sea.md](../assumptions/disaster_sea.md).

Sea-level rise since the start: [sea_level.md](sea_level.md) (`sea.sea_rise`, same year). Displacements:
[disasters.md](disasters.md).

```
sea_factor        = exp(ln 2 · sea_rise / flood_doubling)                                  (= 2 ^ (sea_rise / flood_doubling))
sea_multiplier    = 1 + sea_effect · coastal_share / 100 · (sea_factor − 1)
displaced_weather = displaced_same_climate · (1 + weather_per_kelvin · (warming − warming_ref))
displaced         = displaced_weather · sea_multiplier
sea_extra         = displaced − displaced_weather
```
`coastal_share` is the share of the people living 5 metres or less above sea level in 2015, in %. With
`sea_effect = 0` the multiplier is exactly 1.

## Written variables
| Variable | Unit |
|---|---|
| `disaster.sea_factor` | 1 |
| `disaster.sea_extra` | people/year |
