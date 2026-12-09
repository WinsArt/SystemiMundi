# Economy, climate and water: assumptions

*German translation: [../de/annahmen/wasser_wirtschaft.md](../de/annahmen/wasser_wirtschaft.md)*

Every number of `scenarios/water_economy.toml` that is not already in [climate_economy.md](climate_economy.md)
(GDP into CO₂, start in 2025) or [climate_water.md](climate_water.md) (water), with its source. Formulas:
[../formulas/water_economy.md](../formulas/water_economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| GDP of the water withdrawal | the GDP of the growth model, passed on by the CO₂ model | the coupling of this scenario |
| countries | 131: those of `water_climate.toml` that are also in `pwt_11_0` | 21 water countries have no growth data |
| emissions outside the 131 | `other_fossil` 2.57 Gt, `land_use_rest` 0.181 Gt, `ch4_rest` 22.0 Mt, `n2o_rest` 0.671 Mt, `fgases_rest` 0.0626 Gt CO₂ eq., `so2_rest` 7.26 Mt per year | the rests of the model files (outside the 177 countries) plus the 46 countries left out, from the packs: CO₂ mean 2015–2024 (0.842 Gt), land use mean of the three models 2020–2024 (0.148 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (14.5 Mt, 0.402 Mt, 30.0 Mt), SO₂ 2023 (1.71 Mt); rounded to three digits and checked by `water_economy.rs` |
