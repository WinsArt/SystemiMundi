# Meat and climate: assumptions

*German translation: [../de/annahmen/tierhaltung_klima.md](../de/annahmen/tierhaltung_klima.md)*

Every number of `models/livestock_methane.toml` and `scenarios/livestock_climate.toml` that is not already in
[livestock.md](livestock.md) (meat) or [climate_co2.md](climate_co2.md) (CO₂, gases, warming), with its source.
Formulas: [../formulas/livestock_climate.md](../formulas/livestock_climate.md).

| Assumption | Value | Source and reason |
|---|---|---|
| methane of livestock | per country, mean 2014–2023 | PRIMAP-hist v2.6, category 3.A (enteric fermentation and manure management), pack `primap_gases_2024`, series `ch4_livestock`; 98 Mt CH₄ a year in the 124 countries, 118 Mt in the world in 2023 |
| share of livestock methane from meat (`methane_share`) | 0.6 (range 0.4–0.8) | Gerber et al. 2013 (FAO, GLEAM): of the emissions of livestock, beef 41 %, pig meat 9 %, buffalo, small ruminant and chicken meat together about 10 %, milk and eggs the rest. These are shares of all greenhouse gases; taken as the share of methane, which comes mostly from cattle |
| methane per kg of meat | one value for all countries: 0.20 kg CH₄ per kg | `methane_share` × livestock methane of the 124 countries ÷ the meat they ate (FAOSTAT, means 2014–2023). Per country the value would be wrong where animals are kept for milk or work (India) |
| reference meat | income on the line of the calibration years (growth factor 1), no change of diet | the methane line of 2014–2023 already holds the meat of a growing income; only the difference to it is added, so nothing is counted twice |
| change of methane for GWP* | that of the line plus that of the extra methane, against the year before | GWP* needs the change of the real emissions; the extra methane of the year before is kept as a stock (0 before the first year) |
| meat eaten, not produced | the methane changes in the country that eats the meat | the livestock model projects meat eaten; trade in meat is not modelled |
| calibration years | 2014–2023 for methane and meat (`until = 2023`); the meat curve of `livestock_meat` with 2015–2024 | PRIMAP-hist ends in 2023; the CO₂ model starts in 2025 |
| countries | 124: those of `gcb_co2_2026` that are also in `fao_meat_2026` and `primap_gases_2024` | 53 have no meat or GDP data for all years 2014–2023 (Russia, Ukraine, Kazakhstan, Ethiopia, Belgium, Czechia, many small islands) |
| emissions outside the 124 | `other_fossil` 5.15 Gt, `land_use_rest` 0.440 Gt, `ch4_rest` 44.9 Mt, `n2o_rest` 1.27 Mt, `fgases_rest` 0.155 Gt CO₂ eq., `so2_rest` 15.4 Mt per year | the rests of the model files (outside the 177 countries) plus the 53 countries left out, from the packs: CO₂ mean 2015–2024 (3.42 Gt), land use mean of the three models 2020–2024 (0.407 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (37.3 Mt, 1.00 Mt, 122.6 Mt), SO₂ 2023 (9.89 Mt); rounded to three digits and checked by `livestock_climate.rs` |

Gerber, P. J. et al. (2013): Tackling climate change through livestock – A global assessment of emissions and
mitigation opportunities. FAO, Rome.
