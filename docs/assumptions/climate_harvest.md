# Climate and harvest: assumptions

*German translation: [../de/annahmen/klima_ernte.md](../de/annahmen/klima_ernte.md)*

Model: [../climate_harvest.md](../climate_harvest.md), formulas: [../formulas/climate_harvest.md](../formulas/climate_harvest.md).
The CO₂ and the harvest models keep their assumptions ([climate_co2.md](climate_co2.md), [food_cereals.md](food_cereals.md)).

| Choice | Value | Why |
|---|---|---|
| loss per degree of wheat, rice, maize (`wheat_loss`, `rice_loss`, `maize_loss`) | 0.060, 0.032, 0.074 per K, range 0–0.1 | Zhao et al. 2017, PNAS 114: each degree of global warming lowers global yields of wheat by 6.0 %, rice by 3.2 % and maize by 7.4 %, without CO₂ fertilization, effective adaptation and genetic improvement (mean of four kinds of studies) |
| loss per degree of other cereals (`other_loss`) | 0.06 per K, range 0.031–0.074 | assumption: the study gives no value for barley, sorghum, millet, oats; 6 % as wheat, the middle of the crops it gives (soybean 3.1 to maize 7.4 %) |
| shares of the crops | mean of the yearly shares of wheat, rice (paddy) and maize in the cereal production 2015–2024, per country | FAOSTAT (`fao_cereal_crops_2025`, `fao_cereals_2025`); a crop without a row in a year with cereals is not grown there (0) |
| `heat_scale` | 1, range 0–1.5 | scenario choice: share of the losses not made up by adaptation, CO₂ fertilization and breeding; 0 = all made up |
| reference (`warming_reference`) | 1.36 K, range 1.1–1.7 | Forster et al. 2025: human-induced warming in 2024, the last calibration year; the yield trend already contains the warming up to then |
| losses per crop for every country | every country loses by its crops; the temperature of the country does not count | the study's values are global means per degree of global warming; its country values are not freely available |
| countries | 158: the CO₂ set with cereal area and yield in every year 2015–2024 | both models need the same regions |
| land use outside the 158 (`land_use_rest`) | 0.048 Gt per year, constant | Global Carbon Budget 2026 v0.1, national land-use file: Global minus the 158 countries, mean of the three models 2020–2024 (0.033 Gt outside the 177 plus 0.015 Gt of the 19 left out here) |
| methane and nitrous oxide outside the 158 (`ch4_rest`, `n2o_rest`) | 8.52 Mt CH₄ and 0.287 Mt N₂O per year, constant | PRIMAP-hist v2.6: EARTH minus the 158 countries, mean 2019–2023 (tools/make_primap_gases_pack.py with scenarios/food_climate.toml as region set) |
| F-gases outside the 158 (`fgases_rest`) | 0.0403 Gt CO₂ equivalent per year, constant | PRIMAP-hist v2.6: EARTH minus the 158 countries, mean 2019–2023 (same tool) |
| SO₂ outside the 158 (`so2_rest`) | 5.78 Mt per year, constant | CEDS v_2025_03_18: world minus the 158 countries in 2023 (tools/make_ceds_so2_pack.py with scenarios/food_climate.toml as region set) |
| fossil CO₂ outside the 158 (`other_fossil`) | 1.87 Gt per year, constant, range 1.6–2.1 | Global Carbon Budget 2026 v0.1: world minus the 177 countries (1.725 Gt) plus the 19 left out here (0.145 Gt), means 2015–2024 |
| warming of the same year | the cereal model reads `co2.warming` of the year | yields react to the temperature of the season, not of the year before |
