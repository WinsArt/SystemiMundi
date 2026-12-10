# World market with a world price: assumptions

*German translation: [../de/annahmen/weltmarkt_preise.md](../de/annahmen/weltmarkt_preise.md)*

Model: [../food_prices.md](../food_prices.md), formulas: [../formulas/food_prices.md](../formulas/food_prices.md).
The assumptions of the world market ([food_market.md](food_market.md)) apply.

| Choice | Value | Why |
|---|---|---|
| price elasticity of cereals | ERS (Muhammad, Seale, Meade and Regmi 2011, *International Evidence on Food Consumption Patterns: An Update Using 2005 International Comparison Program Data*, USDA ERS TB-1929): unconditional own-price elasticity of cereals, 144 countries, 2005 (marginal utility of income held constant); public domain (US government) | the only set of estimates for nearly all countries from one method; it shows the poorest countries cutting about 0.5 % per % of price, the richest almost nothing |
| elasticity from income | `s · ln(I0 / I)`, `s` = 0.10739 (range 0.08–0.135), `I0` = 127 460 USD2021PPP per person (range 80 000–200 000) | own least-squares fit of the ERS values of 134 countries on the logarithm of GDP per person in 2005 (WDI GDP PPP 2021 $, UN WPP 2024 population; R² 0.81, error 0.064); Djibouti, Taiwan, Venezuela and Yemen have no WDI GDP for 2005, the USA and Luxembourg no number in ERS (positive, near 0). Lets the elasticity follow income where ERS has no value (32 of the 132 countries, e.g. USA, United Kingdom, Afghanistan) |
| upper limit | `e_max` = 0.5024 (range 0.4–0.6) | the largest value of ERS (DR Congo); the line is not carried below the poorest country estimated |
| income | mean GDP per person 2014–2023 (WDI, PPP, 2021 $) | the years the wishes come from; fixed, so growth does not lower the elasticity |
| second source of income | Penn World Table 11.0, real GDP at constant 2021 national prices per person, × `ppp_per_national` = 1.034 (range 0.91–1.16) | WDI has no GDP for Taiwan, Venezuela, Yemen (and New Caledonia) in these years; PWT has the first three. In 2021 WDI over PWT is 1.034 in the median of 178 countries (80 % between 0.91 and 1.16), so PWT's 2021 level is near purchasing power. Venezuela's PWT value (about $200 per person) is distorted by the hyperinflation; it reaches the upper limit |
| no income at all | median of the PWT values of the other countries | New Caledonia only; a small importer |
| `price_response` | 1, range 0–2 | scenario choice; 0 = no price, as `cereal_no_prices`. It changes the height of the price, not the shares ([formulas](../formulas/food_prices.md)) |
| price only above 1 | when there is enough, the price is that of 2014–2023 | the model has no supply that grows with the price; exporters keep what is not sold, as in the world market |
| whole supply | the elasticity acts on food and feed together | the balance has one supply per country; feed is in reality more elastic, food less |
| one step | the price is set once a year, from the gap at the old price | a closed formula without iteration; the rest is shared out in proportion |
