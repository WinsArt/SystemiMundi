# Towns and household water: assumptions

*German translation: [../de/annahmen/stadt_wasser.md](../de/annahmen/stadt_wasser.md)*

Every number of `models/urban_water.toml` and `scenarios/urban_water.toml` that is not already in
[climate_water.md](climate_water.md) or [urban.md](urban.md), with its source. Formulas:
[../formulas/urban_water.md](../formulas/urban_water.md).

| Assumption | Value | Source and reason |
|---|---|---|
| `urban_water_ratio` | 2 (range 1–4) | assumption from the service levels of Howard and Bartram 2003 (WHO, *Domestic water quantity, service level and health*): about 50 l a day with a tap on the plot or nearby, 100 l or more with several taps in the house; urban households have taps in the house far more often (WHO/UNICEF JMP). No data split household water by town and countryside |
| urban share of 2022 | `wdi_urban_2026`, series `urban_share` | the year of the withdrawal data of `wdi_water_sectors_2026` |
| countries | 149: those of `water_climate.toml` that are also in `wdi_urban_2026` | Bahrain, Kuwait and Singapore are all urban and have no urban-rural difference in the pack |
| emissions outside the 149 | `other_fossil` 2.27 Gt, `land_use_rest` 0.0321 Gt, `ch4_rest` 11.8 Mt, `n2o_rest` 0.446 Mt, `fgases_rest` 0.0693 Gt CO₂ eq., `so2_rest` 6.73 Mt per year | the rests of the model files (outside the 177 countries) plus the 28 countries left out, from the packs: CO₂ mean 2015–2024 (0.544 Gt), land use mean of the three models 2020–2024 (−0.001 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (4.24 Mt, 0.177 Mt, 36.7 Mt), SO₂ 2023 (1.18 Mt); rounded to three digits and checked by `urban_water.rs` |
