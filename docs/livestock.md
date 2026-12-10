# Meat and feed: income raises meat per person, feed competes with food

*German translation: [de/tierhaltung.md](de/tierhaltung.md)*

The seventh coupled model. It asks: **when people get richer and eat more meat, how many cereals go to
animals instead of people?** Meat per person rises with the income, most where people eat little. More
meat needs more feed. In the food balance ([food_balance.md](food_balance.md)) the cereals of a country go
to food, feed and other uses in the shares of 2014–2023; here the feed follows the meat eaten, and what it
needs more comes out of the cereals that would otherwise be food (the harvest and the trade stay as in the
food balance).

- Scenario: `scenarios/food_livestock.toml` (127 countries, 2024–2050), model file
  `models/livestock_meat.toml` with the harvest, balance and fixed-trade model files. "What if" with
  `--set modules.stock_flow.livestock.constants.diet_change.value=-0.02` (2 % less meat every year),
  `--set modules.stock_flow.livestock.constants.growth_factor.value=0` (no growth of income) and all
  values of the food balance.
- Web page: section "Is there enough to eat?", the part "Meat and feed" with the chosen country
  ([web.md](web.md)).
- Data: `fao_meat_2026` (FAOSTAT Food Balances: meat), `fao_food_balances_2026`, `fao_cereals_2025`,
  `wdi_gdp_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages` ([data.md](data.md)); profile `open` only.
- Formulas: [formulas/livestock.md](formulas/livestock.md). Assumptions:
  [assumptions/livestock.md](assumptions/livestock.md).

```
systemimundi --data data run --scenario scenarios/food_livestock.toml --set modules.stock_flow.livestock.constants.diet_change.value=-0.02
```

## Meat and income
FAOSTAT gives the meat available as food per person in every country (carcass weight, all kinds). In
2014–2023 it ranged from about 4 kg a year (DR Congo, Bangladesh; India 7 kg) to over 100 kg (Mongolia,
USA, Australia, Argentina). Over 127 countries it follows the GDP per person along an S-shaped curve: it rises fast in poor
countries and levels off at about 100 kg. The curve is fitted to the means of 2014–2023 (a logistic curve in
the logarithm of the GDP per person, least squares; it explains 63 % of the differences between countries).
Its slope gives how much meat per person rises with one per cent more income: about 1 % at 2,000 dollars
per person, 0.66 % at 10,000, 0.23 % at 50,000.

Every country keeps its own level (culture, religion, prices: India eats far less meat than its income
would suggest, Argentina far more) and moves along the curve as its income changes. The GDP per person goes
on along the straight line of 2014–2023, as in the CO₂ model ([climate_co2.md](climate_co2.md)); with the GDP of
the growth model instead: [livestock_economy.md](livestock_economy.md).

```
meat per person of the year = meat per person of 2014–2023 × curve(GDP per person of the year) / curve(GDP per person of 2014–2023) × diet
feed of the year            = feed of 2014–2023 × meat eaten in the year / meat eaten in 2014–2023
food of the year            = cereals for food and feed (share of 2014–2023) − feed of the year
```

## Results (6 Dec 2026)
| 2050, 127 countries | meat | meat per person | cereal feed | cereal food | countries below the need (people) |
|---|---|---|---|---|---|
| 2024 | 328 Mt | 44 kg | 1000 Mt | 1331 Mt | 12 (0.36 bn) |
| feed as a fixed share of the supply ([food_balance.md](food_balance.md)) | – | – | 1188 Mt | 1760 Mt | 25 (0.99 bn) |
| file values | 398 Mt | 46 kg | 1196 Mt | 1753 Mt | 36 (1.53 bn) |
| no growth of income, `growth_factor = 0` | 342 Mt | 40 kg | 1036 Mt | 1912 Mt | 32 (1.21 bn) |
| faster growth, `growth_factor = 1.5` | 415 Mt | 48 kg | 1243 Mt | 1705 Mt | 37 (1.53 bn) |
| 2 % less meat every year, `diet_change = −0.02` | 231 Mt | 27 kg | 695 Mt | 2253 Mt | 25 (0.94 bn) |

For the world of these countries the feed of 2050 is about the same as with a fixed share (1196 against
1188 Mt). But it lands elsewhere: the feed grows with the people and their income, not with the harvest.
Where many people are added and the income grows, the feed doubles (India ×2.0, Egypt ×2.0, Nigeria ×1.6)
while the harvest grows less, so food is taken away: 11 more countries fall below the need, among them
Egypt (119 → 94 % of the need), Jordan, Laos, Saudi Arabia, Guatemala and Benin. China eats 90 instead of
71 kg of meat per person, the USA 128 instead of 122, Germany about as much as now. A slow shift of diets
(2 % less meat a year) would free about 500 Mt of cereals in 2050, a quarter more food than with a fixed
share.

## Limits
- **Feed follows all meat alike.** Poultry and pigs eat mostly cereals; cattle, sheep and goats mostly grass.
  The model uses the feed of 2014–2023 per tonne of meat of each country, so the mix of kinds stays. Milk
  and eggs, which also need feed, are taken to grow like meat.
- **Meat is eaten where it is produced.** The feed grows with the meat eaten in the country; that a country
  imports more meat (or more feed) instead is left out, and so is the harvest that would grow to feed more
  animals.
- **Feed takes from food.** With fixed trade nothing else can give: in reality prices would rise and
  countries would import more; the world market ([food_market.md](food_market.md)) is not coupled yet.
- **One curve for all.** The curve comes from differences between countries, not from how one country
  changed; rising incomes in one country may raise meat less (or more). The GDP per person follows a
  straight line; crises are not in it.
- **Methane only in the coupled scenario; no land or water from animals yet.** In `food_livestock.toml` the meat
  does not change the methane; `livestock_climate.toml` couples the meat to the methane of livestock
  ([livestock_climate.md](livestock_climate.md)).
