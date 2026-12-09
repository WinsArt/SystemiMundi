# Food balance with a world market: assumptions

*German translation: [../de/annahmen/weltmarkt.md](../de/annahmen/weltmarkt.md)*

Model: [../food_market.md](../food_market.md), formulas:
[../formulas/food_market.md](../formulas/food_market.md). The assumptions of the food balance
([food_balance.md](food_balance.md)) apply, except that net imports come from the market.

| Choice | Value | Why |
|---|---|---|
| wish | cereal supply per person of 2014–2023 × this year's people | keeps the diet and the uses of the calibration years; a country that grows wants more |
| own harvest first | a country sells only what it has over its wish | exporters protect their own supply in short years (export bans 2008, 2022) |
| shares | all importers the same share of their wish, all exporters the same share of their surplus | the simplest rule without prices; no country is preferred |
| no prices, no money | every wish counts the same | prices and purchasing power are not modelled; the result is what trade could do at most |
| rest of the world | net supply as in 2014–2023 (108 million t a year), times `rest_of_world_factor` (1, range 0–2) | the countries outside the set have no harvest model here; 0 asks "what if they supply nothing" |
| `harvest_factor` | 1, range 0.5–1.5 | scenario choice: every country's harvest as a multiple of its trend in every year, e.g. 0.9 for a bad year everywhere |
| unsold grain | stays with the exporter as supply | stocks unchanged (`cereal_no_stocks`); with stocks: [grain_stocks.md](grain_stocks.md) |
