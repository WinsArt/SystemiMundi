# Economy, climate and water: GDP of the growth model drives CO₂ and water withdrawal

*German translation: [de/wasser_wirtschaft.md](de/wasser_wirtschaft.md)*

A coupled model. The water model ([climate_water.md](climate_water.md)) lets the industrial withdrawal grow
with the GDP that the CO₂ model passes on, which was the straight line of GDP per person. In this scenario
the CO₂ model takes **the GDP of the growth model** ([economy.md](economy.md)), as in
[climate_economy.md](climate_economy.md), and passes it on to the water model. So the GDP of the growth
model now acts twice on the water: through the industrial withdrawal and through the warming. One direction
only: the water does not change the GDP.

- Scenario: `scenarios/water_economy.toml` (131 countries, 2025–2050). "What if" with all constants of
  the growth model, the CO₂ model, the water model (`withdrawal_growth`, `water_saving` …) and the factors of
  the population model.
- Data: as [climate_economy.md](climate_economy.md), and `wdi_water_sectors_2026`, `cckp_cmip6_2026`
  (profile `open` only).
- Formulas: [formulas/water_economy.md](formulas/water_economy.md). Assumptions:
  [assumptions/water_economy.md](assumptions/water_economy.md).

```
systemimundi --data data run --scenario scenarios/water_economy.toml
```

## Countries
The 131 countries of `water_climate.toml` (152) that are also in the growth model. Left out of the 152 are
21 without growth data (e.g. Uzbekistan, Belarus, Libya, Oman, Chad, Papua New Guinea). Of the 177 CO₂
countries 46 are left out; their emissions are held in the rests: CO₂ 0.842 Gt a year (`other_fossil`
2.57 Gt), land use 0.148 Gt, methane 14.5 Mt, nitrous oxide 0.402 Mt, F-gases 30.0 Mt CO₂ eq., SO₂ 1.71 Mt
(test `water_economy.rs` recalculates them from the packs). The growth model starts in 2025 and learns from
2014–2023 as in [climate_economy.md](climate_economy.md).

## Results (9 Dec 2026)
| 2050, 131 countries | withdrawal grows in | water stress above 100 % | warming |
|---|---|---|---|
| straight line of GDP per person (`water_climate.toml`, same countries) | 74 | 11 | 2.03 °C |
| **growth model** | **72** | **11** | **2.05 °C** |
| growth model, productivity +0.5 %/year | 88 | 11 | 2.08 °C |

| 2050 | water stress, line → growth model | withdrawal against 2022 |
|---|---|---|
| Egypt | 156 → 163 % | +7 → +12 % |
| China | 42 → 44 % | +4 → +9 % |
| DR Congo | 0.4 → 0.4 % | +69 → +74 % |
| Germany | 28 → 27 % | −23 → −25 % |
| Saudi Arabia | 878 → 842 % | +4 → +1 % |

Where the growth model expects more GDP (Egypt, China), industry withdraws more; where it expects less
(Saudi Arabia), less. Agriculture, the largest user in most dry countries, does not depend on the GDP, so the
water stress changes by a few per cent only. 11 countries are above 100 % either way.

## Limits
- As [climate_water.md](climate_water.md): industry withdraws in proportion to the GDP, minus 1 % a year
  saving; agriculture stays as in 2022.
- As [climate_economy.md](climate_economy.md): no climate damage to GDP; the countries left out keep their
  mean emissions.
- The harvest is not part of this scenario ([climate_water_harvest.md](climate_water_harvest.md) uses the
  straight line).
