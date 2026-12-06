# Food balance: is there enough to eat?

*German translation: [de/ernaehrungsbilanz.md](de/ernaehrungsbilanz.md)*

The cereal forecast ([food.md](food.md), [food_population.md](food_population.md)) says how much grain
a country harvests per person. That is not what people eat: a country also buys and sells grain, feeds
animals, keeps seed, loses some on the way and makes beer or fuel from it. FAO's food balance sheets
record all of that for every country and year. This model puts the forecast harvest into the balance
of 2014–2023 and asks: **how much food energy per person is there, and is it enough?**

- Scenario: `scenarios/food_balance.toml` (132 countries, 2024–2050). "What if" with
  `--set modules.stock_flow.cereals.constants.trade_factor.value=0` (no cereal trade) or the factors
  of the population model (`--set modules.population_ages.birth_rate_factor=0.8`).
- Web page: section "Is there enough to eat?" with sliders for trade, births and the need
  ([web.md](web.md)).
- Data: `fao_food_balances_2026` (FAOSTAT Food Balances 2010–2024, new), `fao_cereals_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`. FAOSTAT: profile `open` only ([data.md](data.md)).
- Formulas: [formulas/food_balance.md](formulas/food_balance.md). Assumptions:
  [assumptions/food_balance.md](assumptions/food_balance.md).

## The model in short
For each country, everything learned from the means of 2014–2023:
1. The harvest of the cereal model is turned into balance terms (rice milled instead of paddy).
2. Net imports (imports − exports) stay as in 2014–2023, times `trade_factor`; stocks do not change.
   Harvest + net imports = cereals available in the country (`supply`).
3. The supply is shared out as in 2014–2023: food, feed, and the rest (seed, losses, processing,
   other uses).
4. Food per person (with the engine's population) gives the food energy from cereals, at the kcal per
   kg of 2014–2023. The food energy from all other foods stays per person as in 2014–2023.
5. Food energy per person is compared with **2100 kcal per person and day**, the planning figure of
   WHO, UNHCR, IFRC and WFP for feeding a whole population.

The 132 countries are those of the cereal forecast (141) with a complete balance 2014–2023. Left out
for gaps in FAO's balance: Bhutan, Brunei, Burundi, Central African Republic, Cuba, Nicaragua,
North Korea, Puerto Rico, Somalia.

## Check against 2024
FAO already has the balance of 2024, which the model does not learn from. For the 132 countries:

| Model 2024 vs. FAO 2024 | Median | Median of the size of the error | 80 % of countries between |
|---|---|---|---|
| Food energy per person, all foods | −2.9 % | 3.3 % | −9.2 % … +2.3 % |
| Cereals as food per person | −4.3 % | 8.0 % | −18.2 % … +9.4 % |
| Cereals available (supply) | −4.4 % | 9.3 % | −21.1 % … +16.8 % |

The model tends to be a little low: in 2024 many countries imported more than their mean of
2014–2023. The total food energy is closer than the cereals because other foods are held at their
recent level.

## Results (6 Dec 2026)
Food energy per person and day, kcal, all foods. The 132 countries are weighted by their population.

| | FAO 2024 | Model 2024 | 2050 | 2050 births × 0.8 | 2050 births × 1.2 | 2050 without cereal trade |
|---|---|---|---|---|---|---|
| 132 countries | 3034 | 2970 | 3069 | 3203 | 2949 | 2962 |
| Egypt | 3194 | 2967 | 2503 | 2638 | 2385 | 1922 |
| Nigeria | 2443 | 2444 | 2195 | 2288 | 2118 | 2094 |
| Kenya | 2190 | 2104 | 1836 | 1925 | 1760 | 1522 |
| Pakistan | 2517 | 2540 | 2629 | 2796 | 2489 | 2726 |
| India | 2717 | 2670 | 3277 | 3439 | 3131 | 3369 |
| Japan | 2933 | 2946 | 3161 | 3222 | 3103 | 2182 |
| Germany | 3632 | 3548 | 3610 | 3652 | 3570 | 3619 |
| Yemen | 1701 | 1754 | 1361 | 1442 | 1293 | 858 |
| Madagascar | 1952 | 1749 | 1351 | 1437 | 1279 | 1230 |

Countries below 2100 kcal per person and day (people living there):

| | 2024 | 2050 | births × 0.8 | births × 1.2 | without cereal trade |
|---|---|---|---|---|---|
| Countries | 10 | 27 | 21 | 30 | 55 |
| People | 0.33 billion | 1.10 billion | 0.79 billion | 1.50 billion | 2.02 billion |

Of the cereals available in the 132 countries, 47 % are food and 34 % feed (2024).

## What this means
- **On average there is enough, and more than enough.** The 132 countries have about 3000 kcal per
  person and day, far above the need. Hunger is a question of distribution between and within
  countries, not of the world total.
- **Where the population grows faster than the harvest, food per person falls.** In 27 countries with
  1.1 billion people in 2050 (Egypt, Kenya, Madagascar, Yemen and many countries of Africa south of
  the Sahara), the mean food energy per person would be below the need if trade stayed as it was.
  A country's mean says little about single people: not everyone in a country below 2100 kcal is
  hungry, and many people are hungry in countries above it.
- **Trade feeds many countries.** Egypt imports almost half of its cereals, Japan more than two
  thirds, Yemen nine tenths. Without cereal trade, 55 countries with 2 billion people would be below
  the need in 2050. Exporters (India, Pakistan) would have more.
- **Fewer births help in exactly the countries that need it.** With a fifth fewer births, 6 countries
  fewer and 0.3 billion people fewer would be below the need in 2050.

## Limits
- **Trade is fixed, not modelled** (a world market: [food_market.md](food_market.md)). Net imports stay at their mean of 2014–2023: a country that needs
  more does not buy more, and prices play no part. `trade_factor` changes all countries at once.
- **Shares fixed.** Feed, seed, losses and other uses stay the same share of the supply; more meat
  (more feed) or less waste is not in the model.
- **Other foods fixed per person.** Roots, pulses, oils, meat and everything else give the same food
  energy per person as in 2014–2023, whatever happens to the cereals, and `trade_factor` does not
  touch them.
- **Supply is not intake.** FAO's food supply is food available at retail level; what households waste
  is still in it. The mean of a country hides how food is shared within it. FAO's own measure of
  undernourishment uses the spread of intake within a country; this model does not.
- **The need is one number for all countries.** 2100 kcal is a planning figure; the real need depends on
  age, body size and work (range 1800–2500 in the assumptions).
- The limits of the cereal trends ([food.md](food.md)) and the population model
  ([food_population.md](food_population.md)) apply.
