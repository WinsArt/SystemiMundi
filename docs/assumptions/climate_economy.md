# Economy and climate: assumptions

*German translation: [../de/annahmen/klima_wirtschaft.md](../de/annahmen/klima_wirtschaft.md)*

Every number of `scenarios/climate_economy.toml` that is not already in [economy.md](economy.md) (growth
model) or [climate_co2.md](climate_co2.md) (CO₂, gases, warming), with its source. Formulas:
[../formulas/climate_economy.md](../formulas/climate_economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| GDP of the CO₂ model | the GDP of the growth model of the same year | the coupling of this scenario; replaces the straight line of GDP per person of 2015–2024 |
| calibration years of the growth model | 2014–2023 (`until = 2023`), start in 2025 | the Penn World Table 11.0 ends in 2023; the CO₂ model needs the start in 2025 (CO₂ data to 2024) |
| capital per GDP at the start | that of 2023, standing for 2024 | no 2024 value in the Penn World Table; it changed by about 1 % a year in the median of the 140 countries in 2013–2023 (+0.7 % with the sign, 1.2 % without), so one year makes little difference |
| countries | 138: those of `pwt_11_0` that are also in `gcb_co2_2026` | Namibia and Serbia have no CO₂ series in the pack; 39 of the 177 CO₂ countries have no growth data |
| emissions outside the 138 | `other_fossil` 2.24 Gt, `land_use_rest` 0.173 Gt, `ch4_rest` 18.2 Mt, `n2o_rest` 0.510 Mt, `fgases_rest` 0.0494 Gt CO₂ eq., `so2_rest` 6.90 Mt per year | the rests of the model files (outside the 177 countries) plus the 39 countries left out, from the packs: CO₂ mean 2015–2024 (0.513 Gt), land use mean of the three models 2020–2024 (0.140 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (10.6 Mt, 0.241 Mt, 16.8 Mt), SO₂ 2023 (1.35 Mt); rounded to three digits and checked by `climate_economy.rs`. The range of `land_use_rest` is 0.10–0.30 Gt |
