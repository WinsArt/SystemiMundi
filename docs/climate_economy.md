# Economy and climate: CO₂ from the GDP of the growth model

*German translation: [de/klima_wirtschaft.md](de/klima_wirtschaft.md)*

A coupled model. Until now the CO₂ forecast ([climate_co2.md](climate_co2.md)) carried GDP per person on
along the straight line of 2015–2024, while the growth model ([economy.md](economy.md)) calculates GDP from
capital, workers aged 15–64, their skills and productivity. In this scenario **the CO₂ model takes the GDP
of the growth model** of the same year: CO₂ = GDP × CO₂ per dollar. So the age structure, investment and
productivity now act on the CO₂ and the warming. One direction only: the warming does not change the GDP
(the loop with climate damage: [climate_damage.md](climate_damage.md)).

- Scenario: `scenarios/climate_economy.toml` (138 countries, 2025–2050). "What if" with all constants of
  the growth model (`tfp_extra`, `investment_factor`, `skill_factor`), of the CO₂ model (`intensity_extra`,
  `tcre` …) and the factors of the population model.
- Data: `pwt_11_0`, `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`, `ceds_so2_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (profile `open` only).
- Formulas: [formulas/climate_economy.md](formulas/climate_economy.md). Assumptions:
  [assumptions/climate_economy.md](assumptions/climate_economy.md).

```
systemimundi --data data run --scenario scenarios/climate_economy.toml
systemimundi --data data run --scenario scenarios/climate_economy.toml --set modules.stock_flow.economy.constants.tfp_extra.value=0.005
```

## How the coupling is made
The scenario includes the model files `economy_growth` and `co2_kaya` unchanged and replaces two lines of
`co2_kaya` in the scenario itself (the scenario's own keys go over those of the files,
[model_files.md](model_files.md)): `gdp` is `economy.gdp`, `gdp_per_person` is that GDP per person of the
population model. CO₂ per dollar goes on as in `climate_co2.toml`. The constant `growth_factor` of
`co2_kaya` has no effect here.

The Penn World Table ends in 2023, the CO₂ data in 2024. The growth model therefore starts in 2025 like
the CO₂ model and learns its means from 2014–2023 (`until = 2023`); the capital per GDP of 2023 stands for
2024. GDP and people of 2024 come from the World Bank and the UN as usual.

## Countries
Both models must run for the same countries: the 138 of the growth model (140) that are also in the CO₂
set (177; Namibia and Serbia have no CO₂ series there). Left out are 39 countries and territories, among
them Uzbekistan, Belarus, Libya, Oman, Turkmenistan, Azerbaijan, Papua New Guinea and many small islands.
Their emissions are held constant in the rests of the scenario: CO₂ 0.513 Gt a year (with bunker fuels
and other countries `other_fossil` 2.24 Gt), land use 0.140 Gt, methane 10.6 Mt, nitrous oxide 0.241 Mt,
F-gases 16.8 Mt CO₂ eq., SO₂ 1.35 Mt (test `climate_economy.rs` recalculates them from the packs).

## Results (9 Dec 2026)
| 2050, 138 countries | GDP (trillion USD 2021 PPP) | CO₂ (Gt) | warming |
|---|---|---|---|
| straight line of GDP per person (`climate_co2.toml`, same countries) | 269 | 31.5 | 2.03 °C |
| **growth model** | **288** | **34.9** | **2.05 °C** |
| growth model, productivity +0.5 %/year (`tfp_extra = 0.005`) | 342 | 41.5 | 2.09 °C |
| growth model, productivity −0.5 %/year | 243 | 29.4 | 2.02 °C |
| growth model, CO₂ per dollar −3 %/year (`intensity_extra = -0.03`) | 288 | 15.6 | 1.91 °C |

- The growth model lets the world grow by 2.1 % a year (2025–2050), the straight line by 1.8 %. The
  difference is mostly in China (11.8 instead of 9.9 Gt in 2050) and India (5.4 instead of 4.5 Gt); the
  USA and Germany change little.
- **Fewer births act more slowly.** With births × 0.8 the CO₂ of 2050 falls by 2.8 % with the growth
  model, by 5.6 % with the straight line. On the straight line GDP is people × GDP per person, so every child
  fewer lowers GDP at once; in the growth model the children not born count only when they would have
  turned 15.
- The warming moves little (0.02 °C) by 2050, because it follows the CO₂ summed up since 2024.

## Limits
- One direction: no climate damage to GDP (that is [climate_damage.md](climate_damage.md)), no effect of energy prices.
- The growth model is learned from 2014–2023 (one year earlier than the CO₂ model) and starts from the
  real GDP of 2024; the straight line starts from the trend line. Both already differ in 2025 (173 against
  171 trillion USD).
- The 39 countries left out keep their mean emissions; their growth is not modelled.
- The growth model has no catching up of poor countries (convergence) yet ([economy.md](economy.md)).
