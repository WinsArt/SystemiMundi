# Sea level: how high the sea rises

*German translation: [de/meeresspiegel.md](de/meeresspiegel.md)*

The fifteenth coupled model. It asks: **how high will the sea rise with the warming of the climate model, and
how many people live close to sea level?** Satellites measured a rise of the global mean sea level of 10 cm
from 1993 to 2024, at 3.0 mm a year in 1993–2003 and 4.1 mm a year in 2014–2024. About 320 million people of the
177 countries live where the land is 5 metres or less above sea level.

- Scenario: `scenarios/climate_sea_level.toml` (177 countries, 2025–2050): the population model, the climate
  model ([climate_co2.md](climate_co2.md)) and the model file `models/sea_level.toml`. Ask "what if" with
  `--set modules.stock_flow.sea.constants.ice_extra.value=0.005` (the ice sheets add 5 mm a year more) or
  `--set modules.stock_flow.co2.constants.intensity_extra.value=-0.03` (CO₂ per dollar falls 3 % a year faster).
- Web page: section "Population", the part "What if? Sea level" ([web.md](web.md)).
- Data: `wdi_coast_2026` (World Bank WDI from CIESIN LECZ v3) ([data.md](data.md)), profile `open` only. The two
  constants of the sea level are fitted to NOAA data with `tools/fit_sea_level.py`; those data are read, not
  kept in the repository.
- Formulas: [formulas/sea_level.md](formulas/sea_level.md). Assumptions:
  [assumptions/sea_level.md](assumptions/sea_level.md).

```
systemimundi --data data run --scenario scenarios/climate_sea_level.toml --set modules.stock_flow.sea.constants.ice_extra.value=0.005
```

## The model
Warmer oceans expand, and glaciers and ice sheets melt. The semi-empirical model of Rahmstorf (2007) sums this up
in one line: the sea rises the faster, the warmer the world is above a temperature at which it would stay still.

```
rise per year = sensitivity × (warming − t0) + extra melt of the ice sheets
```

- **Sensitivity and t0** are fitted to the sea level measured by satellites 1993–2024 (NOAA Laboratory for
  Satellite Altimetry) and the global temperature (NOAA NCEI): 3.36 mm a year for every degree of warming above
  −0.08 °C (relative to 1850–1900). Rahmstorf found 3.4 mm a year per degree for 1880–2001.
- **The warming** comes from the climate model: CO₂, methane, nitrous oxide, F-gases and aerosols.
- **The extra melt** is a scenario choice for ice sheets that lose ice faster than so far.
- **People near sea level:** every country keeps its share of 2015 of the people living 5 metres or less above
  sea level (only land connected to the coast); the people come from the population model.

## Results (7 Dec 2026)
| | warming 2050 | rise 2025–2050 | since 1993 | rise per year 2050 |
|---|---|---|---|---|
| file values | 2.03 °C | 16 cm | 26 cm | 7.1 mm |
| ice sheets 5 mm a year more, `ice_extra = 0.005` | 2.03 °C | 29 cm | 39 cm | 12.1 mm |
| CO₂ per dollar 3 % a year faster down, `intensity_extra = -0.03` | 1.90 °C | 15 cm | 25 cm | 6.6 mm |

- **The rise speeds up** from 4.9 mm a year in 2025 to 7.1 mm in 2050, because the world keeps warming.
- **Against the IPCC:** relative to 1995–2014 the model gives 23 cm in 2050. The IPCC (AR6 Synthesis Report,
  Figure 3.4) gives a likely range of 15–23 cm in the lowest emission scenario and 20–29 cm in the highest.
- **Less CO₂ hardly changes the sea by 2050:** the sea follows the warming with a delay, and the warming follows
  the summed-up CO₂. The difference grows after 2050.
- **People 5 metres or less above sea level** grow from 322 million in 2025 to 352 million in 2050: China 69 →
  61 million (fewer people), India 28 → 32, Vietnam 30 → 33, Egypt 20 → 27, Bangladesh 15 → 18, Nigeria 9 → 13,
  the Netherlands 10 → 10 (54 % of the people).

## No backtest
The satellite record is 32 years long. Fitted to 1993–2013 alone, the sensitivity even comes out below 0: year-to-
year swings (El Niño, La Niña) are too large for half of the record. So the fit uses all years, and the model is
checked against the IPCC projections instead.

## Limits
- **One line for the whole sea.** The sea rises differently along every coast (land that sinks or rises,
  currents, the pull of the ice sheets). The model has the global mean only.
- **Ice sheets.** A semi-empirical model learns from the past; a faster loss of the ice sheets of Greenland and
  Antarctica is only the `ice_extra` slider. After 2050 this uncertainty grows fast.
- **People near sea level are not people in danger.** Dikes protect many of them (the Netherlands), and the
  share of 2015 stays as it is. Coastal floods follow the sea level only in [disaster_sea.md](disaster_sea.md); moving away is not modelled.
- **Temperatures.** The fit uses the measured temperature, the model the human-induced warming of the climate
  model; they differ by natural swings.
