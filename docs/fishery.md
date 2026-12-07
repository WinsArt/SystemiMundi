# Fisheries and aquaculture: wild catch, fish farms and fish per person

*German translation: [de/fischerei.md](de/fischerei.md)*

The seventeenth coupled model. It asks: **how much fish will each country catch and farm, and how much is that
per person?** In 2024 the 204 countries caught 93.5 million tonnes of wild fish and other aquatic animals and
farmed 141.0 million tonnes (fish, mussels, shrimp and seaweed), together about 29 kg per person. Wild catch
has hardly changed since the 1990s; aquaculture has grown eightfold since 1990. Counting seaweed it has produced
more than the catch since 2013; aquatic animals alone overtook the catch in 2022 (FAO).

- Scenario: `scenarios/fish_production.toml` (204 countries, 2025–2050) with the model file
  `models/fish_production.toml` and the people of the population model. Ask "what if" with
  `--set modules.stock_flow.fish.constants.catch_factor.value=0.8` (a fifth less wild catch) or
  `--set modules.stock_flow.fish.constants.farm_factor.value=0` (aquaculture stays as in 2024).
- Backtest: `scenarios/fish_backtest.toml` learns 2004–2013 and simulates 2014–2023 ([backtest.md](backtest.md)).
- Web page: section "Population", the part "What if? Fish" ([web.md](web.md)).
- Data: `wdi_fish_2026` (FAO capture and aquaculture production via World Bank WDI) ([data.md](data.md)). Profile
  `open` only, like the other FAO data.
- Formulas: [formulas/fishery.md](formulas/fishery.md). Assumptions: [assumptions/fishery.md](assumptions/fishery.md).

```
systemimundi --data data run --scenario scenarios/fish_production.toml --set modules.stock_flow.fish.constants.catch_factor.value=0.8
```

## The model
```
wild catch          = catch of 2024 × catch factor
aquaculture (next)  = aquaculture + yearly change of 2015–2024 × farm factor        (never below 0)
fish per person     = (wild catch + aquaculture) / people
```

- **Wild catch stays.** The world catch has stayed near 90 million tonnes a year since the 1990s, and FAO
  counts more than a third of the fish stocks as overfished. Every country keeps its catch of the year before
  the first. The slider can lower it, e.g. so that overfished stocks recover; the model does not say how fast
  stocks recover or collapse.
- **Aquaculture follows its trend.** Every country changes its aquaculture each year by the slope of a straight
  line through its production of the ten years before the first.
- **Per person.** The people come from the population model ([food_population.md](food_population.md)). The result is
  production per person, not food eaten: part of the fish is exported or becomes fishmeal and oil, and
  aquaculture counts seaweed by its wet weight.

## Results (7 Dec 2026)
| 204 countries in 2050 | fish | farmed | per person | China | India | Indonesia | Peru | Nigeria |
|---|---|---|---|---|---|---|---|---|
| 2025 | 238.6 Mt | 61 % | 29.2 kg | 69 kg | 13 kg | 82 kg | 169 kg | 4.6 kg |
| file values | 339.5 Mt | 72 % | 35.6 kg | 125 kg | 23 kg | 67 kg | 147 kg | 2.6 kg |
| a fifth less catch, `catch_factor = 0.8` | 320.7 Mt | 77 % | 33.6 kg | 123 kg | 22 kg | 62 kg | 118 kg | 2.1 kg |
| aquaculture stays, `farm_factor = 0` | 234.6 Mt | 60 % | 24.6 kg | 76 kg | 11 kg | 73 kg | 145 kg | 3.1 kg |
| aquaculture twice as fast, `farm_factor = 2` | 445.6 Mt | 79 % | 46.7 kg | | | | | |

Mt = million tonnes a year; kg = kilograms produced per person and year.

- **Fish farms carry the growth.** On the straight line of 2015–2024 aquaculture grows by about 4 million
  tonnes a year, to 246 million tonnes in 2050; three quarters of all fish are then farmed. Most of it is in
  Asia: China alone farms 84 million tonnes in 2025 and 144 in 2050.
- **Without growth, less per person.** If aquaculture stays as in 2024, fish per person falls from 29 to 25 kg
  by 2050, because there are 1.4 billion more people.
- **Countries with shrinking farms.** In 30 countries aquaculture fell in 2015–2024; on a straight line it
  reaches 0 by 2050, among them Italy and Israel. Japan falls from 0.8 to 0.1 million tonnes.
- **Compared with FAO.** FAO projects 94 million tonnes of wild catch in 2032 and aquaculture of aquatic animals
  growing by 1.6 % a year in 2022–2032, less than half the 4.0 % of 2012–2022 (The State of World Fisheries
  and Aquaculture 2024). The model has 93.5 million tonnes of catch and keeps the absolute growth of 2015–2024,
  so its aquaculture of 2032 (173 million tonnes with seaweed) is probably above FAO's outlook.

## Backtest (2014–2023)
The model takes the catch of 2013 and the aquaculture trend of 2004–2013 and simulates 2014–2023. For all
countries together the fish of 2023 is off by only −0.04 %; keeping 2013 gives −18.3 %. For single countries the
median error in 2023 is 21.6 %, keeping 2013 gives 24.2 %; 116 of 204 countries are closer than keeping. The
largest errors come from small countries whose catch changed a lot (Saint Vincent and the Grenadines, Saint
Kitts and Nevis) and from Ukraine, whose catch fell after 2014. The mean catch of the ten years before the
first was tried first instead of the catch of the year before: 27.8 % per country, worse than keeping; the model
file uses the year before.

## Limits
- **No fish stocks.** The model does not know how much fish is in the sea; overfishing, recovery, warming
  water and acidification are not in it. The catch is a choice of the scenario.
- **No feed.** Many farmed fish eat fishmeal and soy; aquaculture is not yet linked to the catch or to the
  cropland of the food models.
- **Production, not food.** Trade, fishmeal, losses and seaweed are not separated; FAO's apparent consumption is
  about 21 kg per person (2022), lower than the production per person here.
- **Straight lines** carry growth and decline on unchanged, also in countries where aquaculture has only just
  begun.
- **Missing countries:** Serbia and Montenegro (values from 2006), Sudan and South Sudan (from 2012), and
  countries with no fish in some year 2004–2024, e.g. Mongolia.
