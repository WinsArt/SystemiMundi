# Urbanization: formulas

*German translation: [../de/formeln/verstaedterung.md](../de/formeln/verstaedterung.md)*

`models/urban_share.toml`, per country, every year t (dt = 1 year). Model: [../urban.md](../urban.md).
Assumptions: [../assumptions/urban.md](../assumptions/urban.md).

## Data (pack `wdi_urban_2026`)
`urban_logit` = ln(u / (100 − u)) with u the published urban share in %, i.e. ln(urban people / rural
people). It is computed by `tools/make_wdi_urban_pack.py`.

If urban people grow at the rate g_u and rural people at g_r, then ln(urban / rural) grows by g_u − g_r a
year. This is the urban-rural growth difference of the UN World Urbanization Prospects.

## Learned (the ten years before the first)
```
logit_start = urban_logit of the year before the first
logit_gain  = least-squares slope of urban_logit over the ten years before the first   (per year)
```

## Each year
```
logit_change = logit_gain × speed_factor
logit_level  → logit_level + logit_change          (stock; starts at logit_start)
urban_rural  = exp(logit_level + logit_change × dt) (urban people per rural person, end of the year)
urban_share  = urban_rural / (1 + urban_rural)
urban_percent = urban_share × 100 %
urban_people = urban_share × people
rural_people = people − urban_people
```

`urban_share` is the logistic curve 1 / (1 + e^(−x)) of x = ln(urban / rural). It is written as
`urban_rural / (1 + urban_rural)`, which is the same value and needs no minus sign.

## Written variables
| Variable | Unit |
|---|---|
| `urban_share` | 1 |
| `urban_percent` | % |
| `urban_people`, `rural_people` | people |

All of them are under the section name of the scenario (`urban.`).
