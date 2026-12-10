# World market with a world price

*German translation: [de/weltmarkt_preise.md](de/weltmarkt_preise.md)*

The world market ([food_market.md](food_market.md)) has no prices: when grain is short, every importer gets
the same share of its wish, a poor country as much as a rich one, and countries that feed themselves give up
nothing. This model adds a world price. When the grain offered is less than the grain wanted, the price rises,
and **every** country, importer, exporter or self-sufficient, buys or eats less. Poorer countries cut more,
because they cannot pay a higher price as easily. It asks: **who carries a shortage when grain has a price?**

- Scenario: `scenarios/food_prices.toml` (132 countries, 2024–2050): `food_market` with the model file
  `cereal_prices` instead of `cereal_no_prices`. "What if" with
  `--set modules.stock_flow.cereals.constants.harvest_factor.value=0.9` (a tenth less harvest everywhere),
  `rest_of_world_factor`, or `price_response` (how strongly countries react, 0 = no price).
- Web page: section "Is there enough to eat?", "Trade: world market with a price" ([web.md](web.md)).
- New data: income per person from `wdi_gdp_2026` (World Bank, PPP), for Taiwan, Venezuela, Yemen and
  New Caledonia from `pwt_11_0` (Penn World Table); the price elasticities come from an estimate of the US
  Department of Agriculture (ERS) for 144 countries, as two constants.
- New in model files: `missing` for learned values, a second source for countries without data
  ([model_files.md](model_files.md)).
- Formulas: [formulas/food_prices.md](formulas/food_prices.md). Assumptions:
  [assumptions/food_prices.md](assumptions/food_prices.md).

## The rule
1. **Wishes at the old price.** As in the world market: every country wants the cereal supply per person of
   2014–2023 for this year's people, buys the gap abroad or offers what it has over.
2. **Is there enough?** If all offers cover all wishes, the price stays at that of 2014–2023 (1) and
   everything is as in the world market without prices.
3. **Price.** If not, the price rises until the gap is closed: every country wants less by its **price
   elasticity** times the rise of the price. Importers ask for less, exporters and self-sufficient countries
   eat and feed less and offer the rest.
4. **Elasticity from income.** A country's elasticity falls with its GDP per person: about 0.5 for the
   poorest (a 10 % higher price, 5 % less cereals), 0.3 for India, 0.23 for Egypt, 0.07 for the USA.
   It is a straight line on the logarithm of income, fitted to the ERS estimates for 2005 (R² 0.81).
5. Grain that is left after this step (a country can cut no more than everything) is shared out in
   proportion, as in the world market.

## Results (10 Dec 2026)
2024, the 132 countries: countries below 2100 kcal per person and day (people living there), the share of
import wishes met, the mean food energy (weighted by population) and the price (1 = 2014–2023):

| | below the need | wishes met | kcal | price |
|---|---|---|---|---|
| Trend harvest (with or without price) | 4 (0.11 bn) | 100 % | 2945 | 1.00 |
| A tenth less harvest, no price ([food_market.md](food_market.md)) | 18 (0.43 bn) | 65 % | 2834 | – |
| A tenth less harvest, with price | 12 (0.40 bn) | 100 % | 2822 | 1.32 |
| Rest of the world supplies nothing, with price | 6 (0.13 bn) | 100 % | 2902 | 1.07 |
| Both, no price | 29 (0.56 bn) | 40 % | 2771 | – |
| Both, with price | 18 (0.50 bn) | 100 % | 2751 | 1.54 |
| A fifth less harvest, no price | 32 (0.61 bn) | 34 % | 2699 | – |
| A fifth less harvest, with price | 24 (0.78 bn) | 100 % | 2670 | 1.79 |

With a fifth less harvest every year the price stays above 1 to 2050 (1.22); with a tenth less it is back
to 1 by then, because yields rise faster than the number of people ([food_market.md](food_market.md)).

A tenth less harvest in 2024, without and with price (kcal per person and day):

| | no price | with price | elasticity |
|---|---|---|---|
| Yemen | 1549 | 1735 | 0.50 |
| Egypt | 2753 | 2981 | 0.23 |
| Japan | 2625 | 2878 | 0.11 |
| India | 2515 | 2387 | 0.31 |
| Bangladesh | 2403 | 2338 | 0.32 |
| China | 3283 | 3219 | 0.21 |
| USA | 3816 | 3798 | 0.07 |

## What this means
- **The burden moves from importers to the poor everywhere.** Without a price the importers carry the
  whole loss: Egypt, Japan and Yemen get two thirds of what they ask for. With a price, India,
  Bangladesh and China, which feed themselves, also eat less, and exporters sell more (278 instead of
  216 million t). Fewer countries fall below the need, but in a deep shortage more people: with a fifth
  less harvest 0.78 instead of 0.61 billion, because Bangladesh and Tanzania drop below it.
- **Rich importers do well.** Japan and Egypt can pay; their food energy hardly falls.
- **The price rises steeply when there is little to spare.** A tenth less harvest everywhere raises the
  price by about a third, a fifth by four fifths. In 2007/08 and 2022 world prices of wheat, maize and
  rice rose by 50 to over 100 % with smaller shortages, because of export bans, stockpiling and
  speculation, which the model does not have.
- `price_response` changes how high the price goes, not who gets what: with all elasticities scaled
  alike, the same gap is closed by the same shares. Half the response gives a price of 1.63, twice the
  response 1.16, with the same food for every country.

## Limits
- **A price index, no dollars.** 1 is the price of 2014–2023; there are no import bills, no incomes
  that fall in a crisis and no money for aid.
- **The price closes the gap within the year** in one step: the cut is a straight line in the price, so a
  country that would cut its whole wish counts once (step 5).
- **Price only rises.** When there is more than enough, the price stays 1 and exporters keep the rest,
  as in the world market.
- **The elasticities are those of households in 2005** (ERS, unconditional, with the marginal utility of
  income held constant), applied to the whole supply, feed included. Feed is cut faster in reality, food
  more slowly. Income is fixed at 2014–2023; growth does not change it.
- **Venezuela**: the Penn World Table puts its GDP per person after the hyperinflation at about $200, so it
  gets the largest elasticity (0.50, the upper limit). **New Caledonia** is in neither source and gets
  the median of the others.
- No export bans, no stocks with prices, no trade costs; one price for all cereals.
- The limits of the world market ([food_market.md](food_market.md)) apply.
