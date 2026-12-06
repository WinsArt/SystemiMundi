# Climate, water and harvest: assumptions

*German translation: [../de/annahmen/klima_wasser_ernte.md](../de/annahmen/klima_wasser_ernte.md)*

Every number of `scenarios/food_water_climate.toml` that is not already in
[climate_harvest.md](climate_harvest.md) (heat losses) or [climate_water.md](climate_water.md) (water and
droughts), with its source. Formulas: [../formulas/climate_water_harvest.md](../formulas/climate_water_harvest.md).

| Assumption | Value | Source and reason |
|---|---|---|
| a drought year costs (`drought_loss`) | 10 % of the cereal harvest, range 5–15 % | Lesk et al. 2016, Nature 529, 84–87: droughts of 1964–2007 lowered the national cereal production of the countries hit by 10.1 % on average (yield 5.1 %, harvested area 4.1 %); the model keeps the area and takes all of it off the yield; 5 % = the yield part only |
| only the change of the drought chance counts | against the chance at the warming of 2024 (1.36 K) | the yield trend of 2015–2024 already holds the drought years of that climate |
| yield response to missing irrigation water (`ky`) | 1.0, range 0.9–1.25 | Doorenbos and Kassam 1979, FAO Irrigation and Drainage Paper 33 (as [water_harvest.md](water_harvest.md)) |
| irrigated share | land equipped for irrigation / cropland in 2024, at most 1 | FAOSTAT Land Use (pack `fao_land_use_2026`); stands for the share of cereals that needs irrigation water |
| when irrigation water is missing (`full_use`) | water stress above 100 % | SDG 6.4.2: above 100 % the withdrawal is larger than the renewable water after environmental flows; below, the model takes all withdrawals as covered |
| irrigation water of the trend | that of 2022 | the water stress of 2022 (World Bank WDI from FAO AQUASTAT) is the one the yield trend was reached with; a country above 100 % keeps its trend as long as its water does not fall (reuse, groundwater) |
| countries | 140: those of `food_climate.toml` and `water_climate.toml` with cropland and irrigated land in every year 2014–2024 | 37 of the 177 CO₂ countries left out (small countries and territories, and e.g. Ireland, Iceland, Israel, Ukraine, Papua New Guinea) |
| emissions outside the 140 | `other_fossil` 2.25 Gt, `land_use_rest` 0.080 Gt, `ch4_rest` 13.2 Mt, `n2o_rest` 0.480 Mt, `fgases_rest` 0.0546 Gt CO₂ eq., `so2_rest` 6.44 Mt per year | the rests of the model files plus the 37 countries: CO₂ mean 2015–2024 (0.524 Gt); land use Global minus the 140, mean 2020–2024; gases with `tools/make_primap_gases_pack.py`, SO₂ with `tools/make_ceds_so2_pack.py`, land use with `tools/make_gcb_land_use_pack.py`, this scenario as region set |
