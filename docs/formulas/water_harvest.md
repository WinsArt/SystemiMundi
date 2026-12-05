# Water and harvest (`scenarios/water_harvest_egypt.toml`): formulas

*German translation: [../de/formeln/wasser_ernte.md](../de/formeln/wasser_ernte.md)*

The cereal model of [food_cereals.md](food_cereals.md) (trend yield, area, production) with the water
of the year. The formulas below are exactly those of the scenario file. Results and limits:
[../water_harvest.md](../water_harvest.md).

For the country `r` of the scenario and the year `Y`:
```
w(Y)          = water.supply_ratio of the group "Agriculture"    received / demand, 0…1 (water model)
I             = min(1, E / C)                                   E, C: land equipped for irrigation and
                                                                cropland in S−1 (learned: last)
f(Y)          = max(0, 1 − ky · I · max(0, 1 − w(Y)))            yield relative to the trend
yield(Y)      = yield_trend(Y) · f(Y)                           t/ha
P(Y)          = A · yield(Y) / dt                                production, t/year
P_trend(Y)    = A · yield_trend(Y) / dt                          production with all the water needed
per_person(Y) = P(Y) · 1000 kg/t / N(Y)                          kg per person per year
```
`yield_trend`, `A` and `N` as in [food_cereals.md](food_cereals.md); `ky` = 1.0. The water model
runs first in every year (the cereal model reads its value of the same year).

`f` is the yield response of FAO Irrigation and Drainage Paper 33 (Doorenbos and Kassam 1979),
`1 − Ya/Ym = ky · (1 − ETa/ETm)`, applied to the irrigated share only: the evapotranspiration deficit
`1 − ETa/ETm` is taken as the deficit of irrigation water `1 − w`.
