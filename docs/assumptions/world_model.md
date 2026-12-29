# The world model: assumptions

*German translation: [../de/annahmen/weltmodell.md](../de/annahmen/weltmodell.md)*

Every number of `scenarios/world_model.toml` that is not already in the assumptions of its parts, with its source.
Formulas: [../formulas/world_model.md](../formulas/world_model.md).

| Assumption | Value | Source and reason |
|---|---|---|
| start | 2025 | the CO₂ model needs it; the other packs reach 2024 |
| Penn World Table | means of 2014–2023 (`until = 2023`) | the table ends in 2023, as in [climate_economy.md](climate_economy.md) |
| poverty | from 2023: mean income, spread, poverty line, food line and GDP per person | the lines of the pack are those of 2023; the income of 2025 follows the growth of GDP per person since 2023 |
| countries | 87 | those of `gcb_co2_2026` with data in every other pack and in `food_water_climate.toml` |
| emissions outside the 87 | `other_fossil` 7.52 Gt, `land_use_rest` 0.841 Gt, `ch4_rest` 74.2 Mt, `n2o_rest` 2.01 Mt, `fgases_rest` 0.281 Gt CO₂ eq., `so2_rest` 21.6 Mt per year | the rests of the model files (outside the 177 countries) plus the 90 countries left out, from the packs: CO₂ mean 2015–2024 (5.80 Gt), land use mean of three models 2020–2024 (0.808 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (66.7 Mt, 1.74 Mt, 249 Mt), SO₂ 2023 (16.1 Mt); rounded to three digits, checked by `world_model.rs` |
| ranges of these rests | ±10 % fossil, ±50 % land use, ±25 % methane, nitrous oxide, F-gases, ±30 % SO₂ | own choice: held constant for 25 years, although the countries will change |
| education and median income on child mortality | the factors are multiplied | assumption: both studies hold the other influence fixed only in part, so some of the effect may be counted twice |
