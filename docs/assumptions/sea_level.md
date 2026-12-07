# Sea level: assumptions

*German translation: [../de/annahmen/meeresspiegel.md](../de/annahmen/meeresspiegel.md)*

Every number of `models/sea_level.toml` and `scenarios/climate_sea_level.toml`, with its source. Formulas:
[../formulas/sea_level.md](../formulas/sea_level.md).

| Assumption | Value | Source and reason |
|---|---|---|
| sensitivity (`sensitivity`) | 0.003358 m a year per K (range 0.002–0.0056) | fit to the global mean sea level measured by satellites 1993–2024 (NOAA Laboratory for Satellite Altimetry) and the global temperature (NOAA NCEI NOAAGlobalTemp), `tools/fit_sea_level.py`; Rahmstorf (2007) found 3.4 mm a year per K for 1880–2001. Range: scenario choice |
| temperature at which the sea stays still (`t0`) | −0.0758 K relative to 1850–1900 | same fit |
| extra melt of the ice sheets (`ice_extra`) | 0 (range 0–20 mm a year) | scenario choice; 0 = the ice sheets react to warming as in 1993–2024 |
| rise 1993–2024 (`since_1993`) | 0.1013 m | NOAA Laboratory for Satellite Altimetry: mean of 2024 minus mean of 1993 |
| rise at the start (`rise_start`) | 0 | definition: counted from the end of 2024, where the warming of the climate model starts |
| people 5 m or less above sea level | per country, share of 2015 | World Bank WDI EN.POP.EL5M.ZS from CIESIN and CIDR, LECZ v3; the share stays as in 2015 |
| 100 % (`hundred`) | 100 % | definition: a share of 1 is 100 % |
| warming and people | climate model, population model | [../climate_co2.md](../climate_co2.md) |
| countries | 177 | the countries of the climate model (`gcb_co2_2026`); all have a value for 2015 |

Rahmstorf, S. (2007): A semi-empirical approach to projecting future sea-level rise. Science 315, 368–370.
IPCC (2023): AR6 Synthesis Report, Figure 3.4 (projected global mean sea level rise relative to 1995–2014).
