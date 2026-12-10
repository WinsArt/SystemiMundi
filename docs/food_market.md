# Food balance with a world market

*German translation: [de/weltmarkt.md](de/weltmarkt.md)*

The food balance ([food_balance.md](food_balance.md)) keeps each country's cereal trade as it was in
2014–2023. Then a country whose population grows buys no more than before, even if others have grain
left over. This model adds a world market without prices: every country wants as much cereals per
person as in 2014–2023, buys what its own harvest does not cover, and offers what it has left over.
It asks: **is there enough grain in the world for every country to keep its supply per person?**

- Scenario: `scenarios/food_market.toml` (132 countries, 2024–2050). "What if" with
  `--set modules.stock_flow.cereals.constants.harvest_factor.value=0.9` (a tenth less harvest
  everywhere), `rest_of_world_factor` (supply of the countries outside the set), `shock_factor` (one bad
  year everywhere in 2026, [grain_stocks.md](grain_stocks.md)) or the factors of the population model.
- Web page: section "Is there enough to eat?", "Trade: world market" ([web.md](web.md)).
- New in model files: `total(name)`, the sum over all regions ([model_files.md](model_files.md)).
- The market itself is the model file `models/cereal_world_market.toml`; the scenario includes it
  together with `cereal_harvest`, `cereal_balance` and `cereal_no_stocks` (stocks unchanged).
- Data as in the food balance, plus `un_wpp_2024_population` for the people of 2014–2023.
- Formulas: [formulas/food_market.md](formulas/food_market.md). Assumptions:
  [assumptions/food_market.md](assumptions/food_market.md).

## The rule
1. **Wish.** A country wants the cereal supply per person of 2014–2023 for this year's people.
2. **Own harvest first.** If its harvest (in balance terms) is smaller, it asks for the gap on the world
   market; if larger, it offers what is left over.
3. **Rest of the world.** The countries outside the 132 (above all Russia, Ukraine and Kazakhstan with 89 of
   the 108 million t; they have no complete harvest series since 1961) offer as much as in 2014–2023: 108 million t a year.
4. **Market.** What is traded is the smaller of all offers and all wishes. Every importer gets the
   same share of its wish; every exporter sells the same share of what it has over. Exporters keep what
   they do not sell.

Without prices and money: whoever wants grain gets a share, a poor country as much as a rich one. In
the real market, prices rise when grain is short, and poor countries can buy less.

## Check against 2024
Model 2024 against FAO 2024 for the 132 countries (FAO's 2024 values are not learned from):

| | Median | Median of the size of the error | 80 % of countries between |
|---|---|---|---|
| Food energy per person, all foods | −1.5 % | 3.1 % | −6.9 % … +4.5 % |
| Cereals as food per person | −0.8 % | 5.6 % | −12.1 % … +15.5 % |
| Cereals available (supply) | −0.5 % | 9.0 % | −15.1 % … +22.3 % |

A little closer than with fixed trade (−2.9 %, −4.3 %, −4.4 %): in 2024 countries did buy more when
their population grew.

## Results (6 Dec 2026)
Countries below 2100 kcal per person and day (people living there), share of all import wishes the
market meets, and the mean food energy of the 132 countries (weighted by population):

| | 2024 | 2050 | Wishes met 2024 / 2050 | kcal 2050 |
|---|---|---|---|---|
| Fixed trade ([food_balance.md](food_balance.md)) | 10 (0.33 bn) | 27 (1.10 bn) | – | 3069 |
| World market | 4 (0.11 bn) | 4 (0.19 bn) | 100 % / 100 % | 3033 |
| World market, births × 0.8 | 4 (0.11 bn) | 4 (0.17 bn) | 100 % / 100 % | 3142 |
| World market, births × 1.2 | 4 (0.11 bn) | 4 (0.22 bn) | 100 % / 100 % | 2938 |
| Rest of the world supplies nothing | 6 (0.13 bn) | 4 (0.19 bn) | 91 % / 100 % | 3010 |
| A tenth less harvest everywhere | 18 (0.43 bn) | 4 (0.19 bn) | 65 % / 100 % | 2915 |
| Both together | 29 (0.56 bn) | 4 (0.19 bn) | 40 % / 100 % | 2878 |
| A fifth less harvest everywhere | 32 (0.61 bn) | 13 (0.70 bn) | 34 % / 77 % | 2782 |

The four countries below the need with a working market (Lesotho, Madagascar, Mozambique, Yemen) were
below it already in 2014–2023: the market keeps their supply per person, it does not raise it.

Offers against wishes: in 2024 the offers are 1.17 times the wishes, only 0.91 times without the rest
of the world; by 2050 2.0 times, because yields go on rising on their trends and the number of people
grows more slowly.

## What this means
- **There is enough grain in the world.** If trade can grow with the need, almost every country keeps
  its food per person to 2050. The decline in the fixed-trade model comes from trade that does not
  grow, not from too little grain.
- **The margin is thin today, wider later.** In 2024 a tenth less harvest everywhere would leave a
  third of all import wishes unmet and 18 countries below the need: importers carry the whole loss,
  because every country feeds itself first. The rule copies what exporters did in 2008 and 2022, when
  some stopped exports.
- **The supply from outside matters.** Russia, Ukraine and Kazakhstan are not in the 132 countries;
  without their grain the market falls short in 2024.
- **Whether countries can pay is the open question.** The market gives every importer its share. Egypt
  would import 40 million t in 2050 (23 in 2024); whether it can pay for that is not in the model.

## Limits
- **No prices, no money, no trade costs.** Shares are given out in proportion to the wishes. With a world
  price that rises when grain is short and poorer countries that buy less: [food_prices.md](food_prices.md).
- **Wishes stay at the supply per person of 2014–2023**: no richer diets, no more feed for more meat,
  no less waste. Exporters keep what they cannot sell (more food and feed for them).
- **The rest of the world is a fixed amount** and does not react to the market; its own harvest is not
  modelled.
- **No stocks.** A bad year is not softened by grain in store; with stocks: [grain_stocks.md](grain_stocks.md).
- `harvest_factor` acts on every country in the same year in the same way; real bad years are regional.
- The limits of the food balance ([food_balance.md](food_balance.md)) apply: country means, food supply
  instead of intake, other foods fixed per person.
