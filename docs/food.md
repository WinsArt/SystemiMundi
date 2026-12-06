# Food: cereals as a model file

*German translation: [de/nahrung.md](de/nahrung.md)*

The first model of milestone 6, written as a model file without Rust
([model_files.md](model_files.md)). Cereals – wheat, rice, maize, barley, sorghum, millet and
others harvested for dry grain – give about half of the world's food energy. The model asks: **how
much grain does every country harvest, if area and yield go on as in the years before?**

- Data: pack `fao_cereals_2025` (FAOSTAT, area harvested, yield and production 1961–2024, 141
  countries with complete series; [data.md](data.md)). Licence CC BY 4.0 with FAO's own terms of use;
  **profile `open` only** (decision of 5 Dec 2026, see the pack's `LICENSE`).
- Scenarios: `scenarios/food_cereals_backtest.toml` (backtest from 1990) and
  `scenarios/food_cereals.toml` (trends of 2014–2023 carried on to 2050, with cereals per person from
  the UN population projection) and `scenarios/food_population.toml` (the same with the engine's own
  population model, whose factors can be changed: [food_population.md](food_population.md)) and
  `scenarios/food_balance.toml` (the same put into the food balance: trade, uses and food energy per
  person: [food_balance.md](food_balance.md)).
- The harvest model itself is `models/cereal_harvest.toml`; the forecast scenarios include it
  instead of copying it ([model_files.md](model_files.md), "Model files that scenarios include").
- On the web page (build `open` only): section "Food" with country, start year and calibration
  years to choose ([web.md](web.md)).
- Formulas: [formulas/food_cereals.md](formulas/food_cereals.md). Assumptions:
  [assumptions/food_cereals.md](assumptions/food_cereals.md).

## The model
For every country, learned only from the 10 years before the first simulated year:
```
area                = mean area harvested of the 10 years
yield(start − 1)    = value of the straight-line trend of the yield in the last of the 10 years
yield gain          = slope of that line per year, not below 0
yield(Y)            = yield(Y − 1) + yield gain
production(Y)       = area × yield(Y)
```

## Backtest (start 1991, learned from 1981–1990, 5 Dec 2026)
```
systemimundi --data data backtest --scenario scenarios/food_cereals_backtest.toml
```
FAO recorded 2.81 billion tonnes for the 141 countries in 2023 (1.71 in 1990).

| Start | Model: world 2023 | Naive (as in the year before the start) | Median error of the countries (naive) | Model closer than naive |
|---|---|---|---|---|
| 1981 | −10.6 % | −52.2 % | 61.1 % (56.7 %) | 72 of 141 |
| **1991** | **−4.5 %** | **−39.3 %** | **59.8 % (52.1 %)** | **72 of 141** |
| 2001 | −3.1 % | −32.2 % | 45.1 % (42.6 %) | 79 of 141 |

Countries in 2023 (start 1991): China +5.9 %, India +5.0 %, Turkey −4.8 %, Egypt −7.5 %, USA −13.6 %,
Indonesia +14.8 %, Canada −19.8 %, Australia +19.7 %, Vietnam −23.1 %, Bangladesh −29.9 %,
Mexico −37.4 %, Pakistan −52.0 %, Brazil −58.0 %, Nigeria −59.8 %, Argentina −61.1 %,
Germany +60.6 %, France +63.3 %.

Variations (start 1991): 20 calibration years −1.4 % (median 53.1 %); without the rule "the yield
does not fall" −5.7 % (median 62.2 %; Nigeria then ends at a yield of 0); area also on its trend
line −17.0 %; area of the last year instead of the mean −5.8 %.

## What this means
- **For the world, trends of ten years go far.** The world harvest of 2023 is within 5 % (start
  1991) and 11 % (start 1981), against −39 % and −52 % for "stays as it was". Yields grew close to
  a straight line, as found in many studies (e.g. Grassini, Eskridge and Cassman 2013).
- **For single countries they do not.** In the median the model is further off than "stays as it
  was", even though it is closer in about half of the countries. Three things a trend of one
  decade cannot see:
  - **Area that grew or shrank:** compared with the 1980s, the grain area of 2023 is 78 % larger
    in Nigeria, 50 % in Argentina and 40 % in Brazil; Portugal's is four fifths smaller.
  - **Yields that rose faster:** Brazil's yield tripled from 1.8 t/ha (1990) to 5.3 t/ha (2023),
    far above the line of the 1980s.
  - **Yields that stopped rising:** Germany 6.5 t/ha in 2000, 7.0 in 2023; France 7.2 and 7.3. The
    line of the 1980s overshoots by 60 %.
  - **Decades of crisis:** Nigeria's yield fell from 1.7 to 1.1 t/ha during the 1980s; that says
    little about the decades after.
- One year is also weather: a drought changes a country's harvest by 20 % or more. The errors of
  2023 include that.
- The forecast to 2050 is therefore a **projection of trends for the world**, not a prediction for
  a country. Cereals per person come from it with the UN population projection.

## Honesty
The rule "the yield does not fall" (`max(0, yield_gain)`) was added **after** seeing Nigeria's
result of 0. It follows the idea that knowledge and technology are not lost, but it was chosen after
looking at the test period – a weak form of learning from it. Both results are shown above; the
rule changes the world by one percentage point. Start years 1981 and 2001 were run with the same
model afterwards, and nothing was changed after that. Other ideas (area on its trend line, the area
of the last year) were tried and are listed above; they were not better.

## Limits
- **Countries that split are missing:** the USSR, Yugoslavia, Czechoslovakia, Ethiopia, Sudan and
  Belgium-Luxembourg have no complete series in FAOSTAT's present-day countries. The 141 countries
  grew 87 % of the world's cereals in 1990 and 90 % in 2023.
- **Only production.** No trade, stocks, feed, seed or losses: production is not what people eat. The
  food balance model adds these from FAO's food balance sheets ([food_balance.md](food_balance.md)).
- **No link to climate, water or prices yet.** These come with the next modules, each as its own
  documented and tested connection ([PLAN.md](../PLAN.md), realism mode).
- FAO data are partly estimated or imputed (flags in the source); they are used as published.
