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
| methane and nitrous oxide per country (`co2_gases`) | national totals without land use, PRIMAP-hist v2.6, scenario HISTCR | CC BY 4.0; country-reported data first, third-party data (EDGAR, FAOSTAT) where a country reports none; v2.7 has another licence |
| their path | the straight line through 2014–2023 per country (learned up to 2023, carried one year on to 2024), never below 0 | as GDP per person; the source ends in 2023 |
| `ch4_change`, `n2o_change` | 0 per year, range −0.2 to +0.05 | scenario choice: extra yearly change as a share, e.g. −0.03 for 3 % less a year |
| GWP100 of methane (`gwp_ch4`) | 27.0, range 27.0–29.8 | IPCC AR6 WG1 Table 7.15: 27.0 non-fossil, 29.8 fossil methane; about two thirds of human methane come from farming and waste, a third from coal, oil and gas |
| GWP100 of nitrous oxide (`gwp_n2o`) | 273, range 155–391 | IPCC AR6 WG1 Table 7.15: 273 ± 118 |
| methane as warming-equivalent (GWP*) | 0.28 × amount + 85 years × yearly change, times GWP100 | Smith, Cain and Allen 2021, npj Climate and Atmospheric Science 4, 19: E* = GWP100 (4.53 E(t) − 4.25 E(t−20)); the 20-year difference as 20 × the yearly change holds for smooth paths, which the model has |
| nitrous oxide as warming-equivalent | GWP100 × amount | lives about 110 years, so it counts like CO₂ |
| gases outside the 177 countries (`ch4_rest`, `n2o_rest`) | 7.55 Mt CH₄ and 0.269 Mt N₂O per year, constant | PRIMAP-hist v2.6: EARTH minus the 177 countries, mean 2019–2023 |
| Bermuda | methane and nitrous oxide 0 | not in the source; written as 0 in the pack so every country of the set has a value |
| F-gases per country (`co2_gases`) | HFCs, PFCs, SF₆, NF₃ as CO₂ equivalent with the GWP100 of IPCC AR6, PRIMAP-hist v2.6; the straight line through 2014–2023 like methane | counted like CO₂; the most used HFCs live 15 years or less, so a steady amount warms less than counted; the line does not know the Kigali Amendment |
| `fgases_change` | 0 per year, range −0.2 to +0.05 | scenario choice, as `ch4_change` |
| F-gases outside the 177 countries (`fgases_rest`) | 0.0326 Gt CO₂ equivalent per year, constant | PRIMAP-hist v2.6: EARTH minus the 177 countries, mean 2019–2023 |
| small countries without F-gas data (44, e.g. Nauru) | F-gases 0 | not in the source; EARTH does not count them either; written as 0 in the pack |
| SO₂ per country (`co2_aerosols`) | all human sources, CEDS v_2025_03_18 | CC BY 4.0; Kosovo (`srb (kosovo)`) as XKX; Andorra, Nauru, Tuvalu not in the source, written as 0 |
| its path | falling in 2014–2023: by slope / mean of 2014–2023 per year (a share, never below 0); rising: by the slope per year (a straight line) | a share for a rise grows without limit (Bangladesh 13 % a year would be 25 times more by 2050); a straight line for a fall reaches 0 within a few years in China |
| `so2_change` | 0 per year, range −0.2 to +0.05 | scenario choice: extra yearly change as a share, e.g. −0.05 for 5 % less a year |
| SO₂ outside the 177 countries (`so2_rest`) | 5.55 Mt per year, constant | CEDS: world (with ships and planes, 2.59 Mt) minus the 177 countries in 2023; the last year, not a mean, because ships cut their SO₂ by three quarters in 2020 |
| world SO₂ 1750 / 2019 (`so2_1750`, `so2_2019`) | 0.383 / 78.2 Mt | CEDS v_2025_03_18 |
| aerosol effect 1750–2019 (`aerosol_erf`) | −1.3 W/m², range −2.0 to −0.6 | IPCC AR6 WG1 7.3.3, effective radiative forcing of all aerosols, very likely range |
| aerosol effect follows the world's SO₂ | in proportion to SO₂ of the world minus that of 1750 | assumption: sulphate is the largest part of the aerosol effect; soot, nitrate, organic particles, where SO₂ is emitted and the answer of clouds (not a straight line) are left out |
| transient climate response (`tcr`) | 1.8 K, range 1.4–2.2 | IPCC AR6 WG1 7.5.5, likely range; turns the change of the effect into degrees at once (the real answer takes years to decades) |
| effect of doubled CO₂ (`f2x`) | 3.93 W/m², range 3.46–4.40 | IPCC AR6 WG1 7.3.2 |
| ozone after 2024 | unchanged in its effect | not modelled yet |
| CO₂ in the air 2024 (`ppm_start`) | 422.79 ppm | NOAA Global Monitoring Laboratory, global annual mean (co2_annmean_gl.txt, version 2026-11; uncertainty 0.09 ppm) |
| CO₂ before industry (`ppm_preindustrial`) | 278 ppm, range 275–281 | Global Carbon Budget 2024 after Gulev et al. 2021: about 278 ppm in 1750 |
| sink rate (`sink_rate`) | 0.022 per year, range 0.018–0.026 | calibrated: ocean 2.9 and land 3.2 GtC per year in 2014–2023 (Global Carbon Budget 2024, ± 0.4 and ± 0.9) divided by the CO₂ above 278 ppm, mean of NOAA 2014–2023 408.65 ppm = 130.65 ppm = 277.5 GtC; the range follows the uncertainty of the sinks |
| sinks grow with the CO₂ above 278 ppm | a straight line, one speed | the simplest stock model that lets the concentration fall when emissions fall; no slow deep ocean |
| sinks weaken with warming (`sink_weakening`) | 0.14 per K above `warming_sinks`, range 0–0.25 | calibrated: climate change reduced the land sink by 0.87 ± 0.56 and the ocean sink by 0.17 ± 0.05 GtC per year in 2014–2023 (Global Carbon Budget 2024, Friedlingstein et al. 2025, ESSD 17), 1.04 of 6.1 GtC at 1.19 °C: 1.04 / 6.1 / 1.19 = 0.143; a straight line in the warming; 0 gives sinks that do not weaken |
| warming of the calibration years (`warming_sinks`) | 1.19 K, range 1.0–1.4 | Forster et al. 2024, Indicators of Global Climate Change 2023, ESSD 16: human-induced warming 2014–2023 over 1850–1900 |
| warming the sinks feel | that at the start of the year (from `co2_warming`) | the sinks of a year work during the year; the warming of its end is not known yet when the flow is calculated |
| carbon per ppm (`gtc_per_ppm`) | 2.124 GtC | Global Carbon Budget 2024 after Ballantyne et al. 2012 |
| CO₂ per carbon (`tco2_per_gtc`) | 3.664 · 10⁹ t CO₂ per Gt C | molar masses 44.01 / 12.011 |
| energy (model with energy) | total (primary) energy consumption of the EIA, all sources | public domain, by country back to 1980; the usual alternative (Energy Institute) has terms not yet read |
| energy per dollar, CO₂ per energy | each changes by the same share every year as at the end of the calibration years; a rising share is not carried on | as CO₂ per dollar; both have fallen in most countries |
| `efficiency_extra` | 0 per year, range −0.1 to +0.05 | scenario choice: extra yearly change of energy per dollar, e.g. −0.02 for more efficiency |
| `carbon_extra` | 0 per year, range −0.2 to +0.05 | scenario choice: extra yearly change of CO₂ per energy, e.g. −0.03 for cleaner energy |
| countries (model with energy) | 175: the 177 with energy above 0 in every year 2000–2024 | Andorra and Tuvalu have no energy series; their CO₂ (0.0005 Gt) stays in `other_fossil` |
