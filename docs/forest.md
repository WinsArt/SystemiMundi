# Forests and biodiversity: how much forest, how many species at risk

*German translation: [de/wald.md](de/wald.md)*

The sixteenth coupled model. It asks: **how much forest will each country have, and what does a smaller forest
mean for the species living in it?** In 2024 the 201 countries have about 41 million km² of forest, a third of
their land: 59 % of the land in Brazil, 62 % in the Democratic Republic of the Congo, 51 % in Russia, 33 % in
Germany, 24 % in China.

- Scenario: `scenarios/forest_species.toml` (201 countries, 2024–2050) with the model file
  `models/forest_species.toml`. Ask "what if" with
  `--set modules.stock_flow.forest.constants.change_factor.value=0` (the forest area stays as in 2023) or
  `--set modules.stock_flow.forest.constants.planting.value=0.002` (new forest on 0.2 % of the land every year).
- Backtest: `scenarios/forest_backtest.toml` learns 2004–2013 and simulates 2014–2023 ([backtest.md](backtest.md)).
- Web page: section "Population", the part "What if? Forests and species" ([web.md](web.md)).
- Data: `wdi_forest_2026` (FAO forest and land area via World Bank WDI) ([data.md](data.md)). Profile `open` only,
  like the other FAO data.
- Formulas: [formulas/forest.md](formulas/forest.md). Assumptions: [assumptions/forest.md](assumptions/forest.md).

```
systemimundi --data data run --scenario scenarios/forest_species.toml --set modules.stock_flow.forest.constants.change_factor.value=0
```

## The model
```
forest (next year)  = forest + yearly change of 2014–2023 × change factor + planting × land area
species at risk     = 1 − (forest / forest of 1993)^0.25        (0 if there is more forest than in 1993)
```

- **The forest area** of each country changes every year by the slope of a straight line through its forest
  area of the ten years before (FAO). It stays between 0 and the land area.
- **Species as a view.** The species-area relationship (Arrhenius 1921) says: an area with a quarter of the size
  holds about 70 % of the species (0.25^0.25). A country with less forest than in 1993 may lose that share of its
  forest species in the long run. This happens over decades (an "extinction debt"); the model gives the share at
  risk, not species that die out in a given year. 1993 is the first year with values for all countries.

## Results (7 Dec 2026)
| 201 countries | forest 2050 | countries with > 5 % at risk | Brazil | DR Congo | Bolivia | Indonesia | China |
|---|---|---|---|---|---|---|---|
| 2024 | 41.0 million km² | 26 | 59 % (5.0 %) | 62 % (3.2 %) | 50 % (2.7 %) | 51 % (3.2 %) | 24 % (0 %) |
| file values | 40.1 million km² | 38 | 50 % (8.7 %) | 58 % (4.6 %) | 45 % (5.4 %) | 52 % (2.6 %) | 29 % (0 %) |
| no change, `change_factor = 0` | 41.1 million km² | 25 | 59 % (4.9 %) | 62 % (3.1 %) | 50 % (2.6 %) | 51 % (3.2 %) | 24 % (0 %) |
| twice as fast, `change_factor = 2` | 39.2 million km² | 48 | 41 % (13.1 %) | 54 % (6.3 %) | 39 % (8.5 %) | 53 % (2.1 %) | 34 % (0 %) |
| planting 0.2 % a year, `planting = 0.002` | 46.9 million km² | 25 | 55 % (6.3 %) | 63 % (2.5 %) | 50 % (2.7 %) | 57 % (0.2 %) | 34 % (0 %) |

Forest as % of the land area; in brackets the share of the forest species of 1993 at risk.

- **The tropics lose, the north and China gain.** The forest shrinks by about 1 million km² by 2050, the area of
  Egypt: losses in Brazil, Central Africa and Bolivia are larger than the gains in China, India, Russia and Europe.
- **Species follow the forest slowly.** In Brazil the share of forest species at risk rises from 5 % to 9 %; in
  Indonesia, where the forest area has grown slightly again since 2017 (FAO), it falls.
- **Straight lines can run out.** Nicaragua lost forest fast in 2014–2023 (FAO); on a straight line it has no
  forest left in 2050.

## Backtest (2014–2023)
The model learns the trend of 2004–2013 and simulates 2014–2023. In 2023 the median error is 0.9 % of the forest
area; keeping the forest of 2013 gives 2.0 %. 168 of the 201 countries are within 5 %, and 121 are closer than
keeping the forest. The largest errors come from small forests and from countries whose trend changed: Bahrain
(−60 %), Nicaragua (+37 %, it lost faster than before), Benin, Malta (−26 %) and Cambodia (+21 %). FAO fills the
years between its assessments every five years with straight lines, so the test is partly one of straight lines
against straight lines.

## Limits
- **No causes.** Cropland, cattle, wood and fire are not linked to the forest yet; the trend contains them all.
  A link to the cropland of the food models is the next step.
- **Carbon only in the coupled scenario.** In `forest_species.toml` a change of the forest does not change the
  warming; `forest_climate.toml` couples the forest to the CO₂ from land use ([forest_climate.md](forest_climate.md)).
- **Species are a rough view.** One exponent for all countries and forest types; the quality of the forest
  (old forest or plantation) and other habitats are not counted. The species-area relationship tends to
  overstate losses when forest is lost in pieces.
- **Missing countries:** Sudan and South Sudan (values from 2012 only).
