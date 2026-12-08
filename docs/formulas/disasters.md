# Natural disasters: formulas

*German translation: [../de/formeln/naturkatastrophen.md](../de/formeln/naturkatastrophen.md)*

`models/disaster_displacement.toml` and `models/disaster_climate.toml`, per country, every year t.
Model: [../disasters.md](../disasters.md). Assumptions: [../assumptions/disasters.md](../assumptions/disasters.md).

## Learned
```
rate = mean over the ten years up to 2023 (at most the year before the first) of
       displaced_all(y) / population(y)                                            (1/year)
```
`displaced_all` is the IDMC series with 0 for years without a value; `population` is UN WPP 2024.

## Every year
```
displaced_same_climate = rate × people × (1 − protection)                                       (people/year)
displaced              = displaced_same_climate × (1 + weather_per_kelvin × (warming − warming_ref))
displaced_per_1000     = displaced / people × 1000                                              (per1000/year)
climate_extra          = displaced − displaced_same_climate
```

`people` is the population of the population model (`population_ages.total`), `warming` that of the climate model
(`co2.warming`). The backtest uses only `models/disaster_displacement.toml` and compares
`displaced_same_climate`.

## Written variables
| Variable | Unit |
|---|---|
| `displaced_same_climate`, `displaced`, `climate_extra` | people/year |
| `displaced_per_1000` | per1000/year |

All are under the section name of the scenario (`disaster.`).
