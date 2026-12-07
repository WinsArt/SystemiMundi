# Sea level: formulas

*German translation: [../de/formeln/meeresspiegel.md](../de/formeln/meeresspiegel.md)*

`models/sea_level.toml`, per country, every year t (dt = 1 year). Model: [../sea_level.md](../sea_level.md).
Assumptions: [../assumptions/sea_level.md](../assumptions/sea_level.md).

## Fit of the constants (`tools/fit_sea_level.py`)
With h(y) the yearly mean of the global mean sea level measured by satellites (NOAA, in metres) and T(y) the
global temperature relative to 1850–1900 (NOAA departure minus its mean of 1850–1900), the rate of rise
dh/dt = a × (T − t0) summed up from 1993 gives

```
h(y) = c + a × S(y) − a × t0 × (y − 1993),     S(y) = T(1993) + … + T(y)
```

Least squares over 1993–2024 gives a = 0.003358 m/year/K and a × t0, so t0 = −0.0758 K.

## Learned
```
low_share_start = low_people of 2015 (%)
```

## Every year
```
rise_rate     = sensitivity × (warming − t0) + ice_extra          (m/year, the same for every country)
rise_level    → rise_level + rise_rate                             (stock; starts at 0 at the end of 2024)
sea_rise      = rise_level + rise_rate × dt                        (end of the year)
sea_rise_1993 = since_1993 + sea_rise
low_people    = low_share_start / 100 % × people
```

`warming` is the human-induced warming of the climate model (`co2.warming`, [../climate_co2.md](../climate_co2.md)),
`people` the people of the population model.

## Written variables
| Variable | Unit |
|---|---|
| `rise_rate` | m/year |
| `sea_rise`, `sea_rise_1993` | m |
| `low_people` | people |

All are under the section name of the scenario (`sea.`).
