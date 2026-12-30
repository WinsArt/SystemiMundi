# The world model: assumptions

*German translation: [../de/annahmen/weltmodell.md](../de/annahmen/weltmodell.md)*

Every number of `scenarios/world_model.toml` that is not already in the assumptions of its parts, with its source.
Formulas: [../formulas/world_model.md](../formulas/world_model.md).

| Assumption | Value | Source and reason |
|---|---|---|
| start | 2025 | the CO₂ model needs it; the other packs reach 2024 |
| Penn World Table | means of 2014–2023 (`until = 2023`) | the table ends in 2023, as in [climate_economy.md](climate_economy.md) |
| poverty | from 2023: mean income, spread, poverty line, food line and GDP per person | the lines of the pack are those of 2023; the income of 2025 follows the growth of GDP per person since 2023 |
| countries | 159 | at least 1 million people in 2024, without Kosovo and Puerto Rico; gaps in their data: [world_estimates.md](world_estimates.md) |
| emissions outside the 159 | `other_fossil` 1.18 Gt, `land_use_rest` 3.58 Mt, `ch4_rest` 0.565 Mt, `n2o_rest` 0.0117 Mt, `fgases_rest` 2.76 Mt CO₂ eq., `so2_rest` 2.98 Mt per year | the rests of the model files (outside the 177 countries of `gcb_co2_2026`) plus the 33 of the 177 left out here, minus the 15 countries here that are not among the 177, from the packs: CO₂ mean 2015–2024, land use mean of three models 2020–2024, methane, nitrous oxide and F-gases mean 2019–2023, SO₂ 2023; rounded to three digits, checked by `world_model.rs`. Mostly ships, aircraft and small islands |
| ranges of these rests | ±10 % fossil, ±50 % land use, ±25 % methane, nitrous oxide, F-gases, ±30 % SO₂ | own choice: held constant for 25 years, although the countries will change |
| education and median income on child mortality | the factors are multiplied | assumption: both studies hold the other influence fixed only in part, so some of the effect may be counted twice |
