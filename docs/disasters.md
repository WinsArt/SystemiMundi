# Natural disasters: how many people floods, storms and earthquakes drive from their homes

*German translation: [de/naturkatastrophen.md](de/naturkatastrophen.md)*

The eighteenth coupled model. It asks: **how many people will disasters drive from their homes each year, and
how much do population growth, protection and the warming change that?** In 2014–2023 floods, storms,
earthquakes, droughts and wildfires caused about 24 million new internal displacements a year in the world
(IDMC), 22 million of them in the 177 countries of the climate model. Most are evacuations before a storm or a
flood; many people return within days, others never.

- Scenario: `scenarios/disaster_climate.toml` (177 countries, 2025–2050) with the model files
  `models/disaster_displacement.toml` and `models/disaster_climate.toml`, the people of the population model and
  the warming of the climate model ([climate_co2.md](climate_co2.md)). Ask "what if" with
  `--set modules.stock_flow.disaster.constants.protection.value=0.3` (protection spares 30 % of the
  displacements) or `--set modules.stock_flow.disaster.constants.weather_per_kelvin.value=0` (the warming changes
  nothing).
- Backtest: `scenarios/disaster_backtest.toml` learns 2008–2017 and gives 2018–2023 ([backtest.md](backtest.md)).
- Web page: section "Population", the part "What if? Natural disasters" ([web.md](web.md)).
- Data: `wdi_disaster_2026` (IDMC via World Bank WDI) ([data.md](data.md)). Profile `open` only for now, like the
  other World Bank packs.
- Formulas: [formulas/disasters.md](formulas/disasters.md). Assumptions:
  [assumptions/disasters.md](assumptions/disasters.md).

```
systemimundi --data data run --scenario scenarios/disaster_climate.toml --set modules.stock_flow.disaster.constants.protection.value=0.3
```

## The model
```
expected displacements = mean share displaced a year 2014–2023 × people × (1 − protection)
                         × (1 + 0.07 per K × (warming − 1.2 K))
```

- **Expected, not actual.** Disasters come at random: the Philippines had 2.2 to 5.9 million displacements a year
  in 2014–2023, Türkiye 4 million in the earthquake year 2023 and at most 84,000 in each of the nine years before. The model gives the
  expected number a year: every country keeps the mean share of its people displaced in 2014–2023 (years without
  a recorded displacement count as 0), applied to the people of the population model.
- **Protection** (warnings, dikes, safer houses) spares a share of the displacements; 0 in the file. Early
  warnings also cause evacuations, so better warning can raise the count while it saves lives; the model does not
  separate this.
- **Warming as an assumption.** Heavy rain gets about 7 % more intense with every degree of warming (IPCC AR6).
  The model lets the displacements grow by the same share per degree above the warming of 2014–2023 (1.2 K above
  1850–1900, WMO). It is applied to all disasters, also to earthquakes, which do not depend on the climate.

## Results (7 Dec 2026)
| 177 countries | 2025 | 2050 | from the warming in 2050 | warming in 2050 |
|---|---|---|---|---|
| file values | 23.6 M | 28.7 M | 1.6 M | 2.03 K |
| protection 30 %, `protection = 0.3` | 16.5 M | 20.1 M | 1.1 M | 2.03 K |
| warming changes nothing, `weather_per_kelvin = 0` | 23.3 M | 27.1 M | 0 | 2.03 K |
| 20 % per degree, `weather_per_kelvin = 0.2` | 24.2 M | 31.6 M | 4.5 M | 2.03 K |
| less CO₂ per dollar, `co2…intensity_extra = -0.03` | 23.6 M | 28.4 M | 1.3 M | 1.90 K |

M = million expected new displacements a year.

- **People count most.** Of the 5 million more displacements a year by 2050, 3.8 million come from more people in
  the countries that are hit often (Philippines 4.6 → 5.5 million, Bangladesh 1.6 → 2.0, Pakistan 1.3 → 1.9,
  Nigeria 0.4 → 0.7); 1.6 million come from the warming.
- **Small islands are hit hardest.** Per 1000 people a year in 2050: Vanuatu 87, Dominica 56, Tuvalu 54,
  Philippines 41, Bangladesh 9, Germany 0.0.
- **Protection works more than climate policy here.** Sparing 30 % of the displacements lowers 2050 by 8.6
  million; reducing CO₂ per dollar by 3 % a year more lowers it by 0.3 million, because the warming of 2050 is
  mostly settled by past emissions.

## Backtest (2018–2023)
The model learns the mean share of 2008–2017 and gives the expected displacements of 2018–2023. The 198 countries
together expect 26.8 million a year; IDMC recorded a mean of 26.0 million (+2.7 %). Keeping 2017 gives 18.7
million (−28.4 %). Single years and single countries cannot be foreseen: compared with the mean of 2018–2023 the
median error per country is 85 % (keeping 2017: 99 %), and 85 of 188 countries are closer than keeping. The
yearly backtest of the command line (`systemimundi backtest --scenario scenarios/disaster_backtest.toml`) leaves
out the 117 countries with a year without recorded displacement in 2017–2023; for the other 81 the median error
in 2023 is 87.5 % (keeping: 89.2 %).

## Limits
- **No losses.** Damage, deaths, harvest and GDP losses are not in the model yet. EM-DAT, the usual source for
  them, is for non-commercial use and needs a registration.
- **Cases, not people.** A person displaced twice counts twice; most figures are estimates.
- **No random years.** The expected value hides the big years; a later step could draw disaster years at random
  (`Context::rng_stream`).
- **One factor for all disasters.** Floods, storms, droughts and earthquakes are not separated; the WDI series
  has only the total.
- **Sea level and coasts** are linked only in [disaster_sea.md](disaster_sea.md).
