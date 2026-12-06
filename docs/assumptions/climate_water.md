# Climate and water: assumptions

*German translation: [../de/annahmen/klima_wasser.md](../de/annahmen/klima_wasser.md)*

Every number of `models/water_climate.toml` and `scenarios/water_climate.toml`, with its source.
Formulas: [../formulas/climate_water.md](../formulas/climate_water.md).

| Assumption | Value | Source and reason |
|---|---|---|
| precipitation change per degree (`rain_per_k`) | per country, from CMIP6 (SSP2-4.5, 2040–2059 against 1995–2014, median of the models), divided by 1.15 K | World Bank Climate Change Knowledge Portal (pack `cckp_cmip6_2026`); pattern scaling: the change per degree of global warming is taken to be the same for every warming; 2080–2099 under SSP2-4.5 and SSP5-8.5 give values within 1–2 points per degree (median over countries) |
| global warming between the periods | 1.15 K | IPCC AR6 WG1: 2.0 °C in 2041–2060 under SSP2-4.5 (Table SPM.1) minus 0.85 °C in 1995–2014 (Cross-Chapter Box 2.3), both over 1850–1900 |
| warming of the country per degree (`local_per_k`) | per country, same data | land warms faster than the oceans (e.g. Spain 1.3, India 1.0) |
| runoff elasticity (`runoff_elasticity`) | 2, range 1–3 | Tang and Lettenmaier 2012, Geophys. Res. Lett. 39, L06403: the ratio of runoff change to precipitation change of major river basins is about one to three; the middle |
| runoff per degree of the country's warming (`runoff_heat`) | −0.04 per K, range −0.06 to −0.02 | Tang and Lettenmaier 2012: runoff falls by about 2–6 % per degree of local warming over most basins of North America and the middle and high latitudes of Eurasia; the middle, used for every country |
| renewable water follows the runoff | the change of runoff is the change of the renewable water after environmental flows | the denominator of the water stress (SDG 6.4.2) |
| warming in the water data (`water_warming_start`) | 1.36 K | the water stress of 2022 stands for the warming of 2024 (Forster et al. 2025); the 0.05 °C between them are left out |
| withdrawal | as in 2022 | World Bank WDI (FAO AQUASTAT), often older ([water_sectors.md](../water_sectors.md)) |
| countries | 152: the 177 of `gcb_co2_2026` with water data of 2022 | 25 left out (no water data) |
| emissions outside the 152 | `other_fossil` 2.09 Gt, `land_use_rest` 0.032 Gt, `ch4_rest` 11.6 Mt, `n2o_rest` 0.439 Mt, `fgases_rest` 0.047 Gt CO₂ eq., `so2_rest` 6.25 Mt per year | the rests of the model files plus the 25 countries: CO₂ mean 2015–2024 (0.363 Gt) and land use mean 2020–2024 (−0.001 Gt) of the packs; gases with `tools/make_primap_gases_pack.py`, SO₂ with `tools/make_ceds_so2_pack.py`, this scenario as region set |
