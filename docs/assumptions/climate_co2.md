# CO₂ with the Kaya identity: assumptions

*German translation: [../de/annahmen/klima_co2.md](../de/annahmen/klima_co2.md)*

Model: [../climate_co2.md](../climate_co2.md), formulas: [../formulas/climate_co2.md](../formulas/climate_co2.md).

| Choice | Value | Why |
|---|---|---|
| calibration years | the 10 years before the first simulated year (2015–2024 for the forecast) | as the cereal model; long enough for a line, short enough to show the recent direction |
| GDP per person | goes on along the straight line of the calibration years; a falling line is not carried on | a fixed amount a year is a cautious growth (its share falls as the country gets richer); a crisis is not carried on to 2050 |
| CO₂ per dollar | changes by the same share every year as at the end of the calibration years; a rising share is not carried on | carbon intensity has fallen in most countries for decades; a fixed share never reaches 0; a rising intensity (e.g. a new coal plant) is a one-off |
| `growth_factor` | 1, range 0–2 | scenario choice: growth of GDP per person as a multiple of the calibration years; 0 = no growth |
| `intensity_extra` | 0 per year, range −0.1 to +0.05 | scenario choice: extra yearly change of CO₂ per dollar, e.g. −0.03 for a faster energy transition |
| people | UN World Population Prospects 2024, medium variant | the same population as the other models |
| GDP | PPP, constant 2021 international dollars (World Bank) | comparable across countries and years |
| CO₂ | territorial, fossil fuels and cement, without bunker fuels (Global Carbon Budget 2026, version 0.1) | the standard national series; version 0.1 is a first release |
| countries | 177 with CO₂ and GDP above 0 in every year 1990–2024 | the backtest from 2000 needs 1990–1999 |
| TCRE (`tcre`) | 0.00045 K per Gt CO₂ (0.45 °C per 1000 Gt), range 0.00027–0.00063 | IPCC AR6 WG1, Summary for Policymakers D.1.1: best estimate and likely range; Forster et al. 2025 use the same value |
| warming at the end of 2024 (`warming_start`) | 1.36 K over 1850–1900, range 1.1–1.7 | Forster et al. 2025, Indicators of Global Climate Change 2024 (ESSD 17): human-induced warming in 2024; the observed 2024 was higher (1.52 °C) through natural variation |
| fossil CO₂ outside the 177 countries (`other_fossil`) | 1.73 Gt per year, constant, range 1.5–2.0 | Global Carbon Budget 2026 v0.1: world minus the 177 countries, mean 2015–2024 (1.725 Gt; about two thirds bunker fuels of ships and planes) |
| CO₂ from land use per country (`co2_land_use`) | net emissions (clearing minus regrowth), mean of the three bookkeeping models BLUE, OSCAR, LUCE | Global Carbon Budget 2026 v0.1, national land-use file; the budget's own estimate is the mean of these models |
| start of land use | mean of the 5 years before the first simulated year (2020–2024) | land use fell from 6.5 Gt (2015, a dry El Niño year with many fires) to 4.3 Gt (2024); a ten-year mean would start 15 % above the recent level |
| `land_use_change` | 0 per year, range −0.2 to +0.05 | scenario choice: yearly change of land use of every country, e.g. −0.05 for 5 % less a year; where the value is negative (more regrowth) it shrinks as well |
| land use outside the 177 countries (`land_use_rest`) | 0.033 Gt per year, constant, range 0–0.1 | Global Carbon Budget 2026 v0.1: Global minus the 177 countries, mean of the three models 2020–2024 |
| Aruba, Bermuda, Hong Kong, Macao | land use 0 | not in the source (no land-use data of their own, almost no land); written as 0 in the pack so every country of the set has a value |
| `land_use_models` | 3 | the number of bookkeeping models in the mean |
| only CO₂ after 2024 | other gases and aerosols unchanged in their effect | a first step; TCRE is defined for CO₂ |
| CO₂ in the air 2024 (`ppm_start`) | 422.79 ppm | NOAA Global Monitoring Laboratory, global annual mean (co2_annmean_gl.txt, version 2026-11; uncertainty 0.09 ppm) |
| CO₂ before industry (`ppm_preindustrial`) | 278 ppm, range 275–281 | Global Carbon Budget 2024 after Gulev et al. 2021: about 278 ppm in 1750 |
| sink rate (`sink_rate`) | 0.022 per year, range 0.018–0.026 | calibrated: ocean 2.9 and land 3.2 GtC per year in 2014–2023 (Global Carbon Budget 2024, ± 0.4 and ± 0.9) divided by the CO₂ above 278 ppm, mean of NOAA 2014–2023 408.65 ppm = 130.65 ppm = 277.5 GtC; the range follows the uncertainty of the sinks |
| sinks grow with the CO₂ above 278 ppm | a straight line, no weakening with warming | the simplest stock model that lets the concentration fall when emissions fall; the real sinks weaken in the long run |
| carbon per ppm (`gtc_per_ppm`) | 2.124 GtC | Global Carbon Budget 2024 after Ballantyne et al. 2012 |
| CO₂ per carbon (`tco2_per_gtc`) | 3.664 · 10⁹ t CO₂ per Gt C | molar masses 44.01 / 12.011 |
| energy (model with energy) | total (primary) energy consumption of the EIA, all sources | public domain, by country back to 1980; the usual alternative (Energy Institute) has terms not yet read |
| energy per dollar, CO₂ per energy | each changes by the same share every year as at the end of the calibration years; a rising share is not carried on | as CO₂ per dollar; both have fallen in most countries |
| `efficiency_extra` | 0 per year, range −0.1 to +0.05 | scenario choice: extra yearly change of energy per dollar, e.g. −0.02 for more efficiency |
| `carbon_extra` | 0 per year, range −0.2 to +0.05 | scenario choice: extra yearly change of CO₂ per energy, e.g. −0.03 for cleaner energy |
| countries (model with energy) | 175: the 177 with energy above 0 in every year 2000–2024 | Andorra and Tuvalu have no energy series; their CO₂ (0.0005 Gt) stays in `other_fossil` |
