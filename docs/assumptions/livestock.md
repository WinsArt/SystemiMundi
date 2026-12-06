# Meat and feed: assumptions

*German translation: [../de/annahmen/tierhaltung.md](../de/annahmen/tierhaltung.md)*

Every number of `models/livestock_meat.toml` and `scenarios/food_livestock.toml`, with its source.
Formulas: [../formulas/livestock.md](../formulas/livestock.md). The harvest, trade and balance:
[food_balance.md](food_balance.md).

| Assumption | Value | Source and reason |
|---|---|---|
| meat per person of 2014–2023 | per country, mean | FAOSTAT Food Balances, item 2943 "Meat", carcass weight (pack `fao_meat_2026`) |
| income curve (`curve_slope`, `curve_midpoint`) | 1.1 (range 0.8–1.4), 14,676 USD2021PPP per person (range 10,000–20,000) | fitted over the 127 countries: meat per person against GDP per person (World Bank WDI, UN WPP), means 2014–2023, logistic curve in the logarithm of the GDP per person, least squares, R² 0.63, saturation 102 kg (`tools/make_fao_meat_pack.py`); income elasticity 0.99 at 2,000, 0.66 at 10,000, 0.23 at 50,000 USD per person; meat rises less with income in rich countries, as in the studies of meat demand |
| each country keeps its own level | the curve gives the change, not the level | meat per person differs by culture, religion and prices at the same income (India, Argentina) |
| GDP per person | on the straight line of 2014–2023; `growth_factor` 1 (range 0–2) | as in `co2_kaya` ([climate_co2.md](climate_co2.md)); a falling line is not carried on |
| change of diets (`diet_change`) | 0 per year (range −5 % to +2 %) | scenario choice |
| feed follows the meat eaten | feed of 2014–2023 × meat eaten / meat eaten in 2014–2023 | the feed per tonne of meat and the mix of kinds stay as in 2014–2023; milk and eggs grow like meat; meat eaten in the country is also produced there (as in 2014–2023) |
| food and feed together | their share of the supply of 2014–2023; feed at most all of it | with fixed trade the extra feed can only come out of food; other uses (seed, losses, processing) keep their share |
| countries | 127 | the 132 of the food balance with meat per person, food and production above 0 and a GDP in every year 2014–2023 (left out: New Caledonia, Syria, Taiwan, Venezuela, Yemen) |
