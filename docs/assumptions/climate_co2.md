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
