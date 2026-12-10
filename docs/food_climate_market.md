# Climate in the world market

*German translation: [de/klima_weltmarkt.md](de/klima_weltmarkt.md)*

The heat of a warmer world lowers cereal yields ([climate_harvest.md](climate_harvest.md)), and the world market
with a world price shares out a shortage, poorer countries giving up more ([food_prices.md](food_prices.md)).
This model puts the two together. It asks: **does the warming make the world short of grain by 2050, and what
does it do to a bad year?**

- Scenario: `scenarios/food_climate_market.toml` (132 countries, 2024–2050): `food_prices` with the model files
  `cereal_heat` (losses per degree, as `food_climate`) and `warming_path`. "What if" with
  `--set modules.stock_flow.cereals.constants.warming_2050.value=3.0` (warming reached in 2050), `heat_scale`
  (share of the losses not made up by adaptation), or a bad year (`shock_factor`, `shock_after`).
- Web page: section "Is there enough to eat?", "Trade: world market, climate and price" ([web.md](web.md)).
- Formulas: [formulas/food_climate_market.md](formulas/food_climate_market.md). Assumptions:
  [assumptions/food_climate_market.md](assumptions/food_climate_market.md).

## The rule
1. **Warming path.** From 1.36 °C in 2024 in a straight line to the warming of 2050. Its default, 2.03 °C, is the
   2050 warming of the climate model with all its file values ([climate_co2.md](climate_co2.md)); its path
   bends a little (1.68 °C in 2035, the line gives 1.64 °C).
2. **Heat.** Every degree above 2024 lowers the cereal yield of a country by the losses of its crops: maize
   7.4 %, wheat 6.0 %, rice 3.2 %, other cereals 6 % per degree (Zhao et al. 2017), weighted by their shares in
   its harvest of 2014–2023.
3. **Market with a price.** As in [food_prices.md](food_prices.md): when the grain offered is short of the
   grain wanted, a world price rises and every country cuts by its price elasticity.

Why not the climate model itself: it needs CO₂ and GDP data per country, and 8 of the 132 countries of the
market have none in its packs (Afghanistan, Namibia, New Caledonia, Syria, Timor-Leste, Taiwan, Venezuela,
Yemen). Leaving them out would change the market; so the warming comes as a path, and the CO₂ sliders of the
climate section do not reach it.

## Results (10 Dec 2026)
2050 without a bad year: cereals lost against the trends, offers (with the rest of the world) as a multiple of all
import wishes, and the price. Then a bad year in 2045 with a tenth or a fifth less harvest everywhere: the price
and the countries below 2100 kcal per person and day (people living there):

| Warming 2050 | Cereals lost 2050 | Offers / wishes 2050 | Bad year −10 %: price, below the need | Bad year −20 %: price, below the need |
|---|---|---|---|---|
| none beyond 2024 (1.36 °C, = `food_prices`) | 0 % | 2.04 | 1.00, 4 (0.18 bn) | 1.36, 12 (0.64 bn) |
| 2.03 °C (climate model) | 3.8 % | 1.74 | 1.00, 4 (0.18 bn) | 1.48, 15 (0.75 bn) |
| 2.5 °C | 6.5 % | 1.54 | 1.09, 6 (0.20 bn) | 1.57, 18 (0.79 bn) |
| 3.0 °C | 9.3 % | 1.35 | 1.19, 7 (0.23 bn) | 1.66, 20 (0.80 bn) |
| 3.5 °C | 12.2 % | 1.17 | 1.30, 11 (0.62 bn) | 1.75, 24 (1.18 bn) |

In every case the price is back at 1 in 2050 without a bad year. Losses per country in 2050 at 2.03 °C: USA
4.8 %, Brazil 4.6 %, Germany 4.1 %, Egypt and Nigeria 3.9 %, China 3.8 %, India 3.1 %, Bangladesh 2.4 %
(mostly rice).

## What this means
- **The warming alone does not make grain short by 2050.** Yields go on rising on their trends faster than the
  number of people, so the offers stay larger than the wishes even at 3.5 °C.
- **It eats the margin for bad years.** At 2.03 °C the offers are 1.74 instead of 2.04 times the wishes; a bad
  year that the market would absorb without warming now costs more: with a fifth less harvest in 2045 the price
  rises to 1.48 instead of 1.36 and 15 instead of 12 countries fall below the need. At 3 °C even a tenth less
  harvest raises the price.
- **Maize countries lose most**, but the price passes the loss on to whoever is poorest, wherever they live.

## Limits
- **The warming is a path, not the climate model.** It does not answer the CO₂ sliders; it bends less than the
  model's own warming.
- **Heat only.** Water shortage and droughts are not in it; in [climate_water_harvest.md](climate_water_harvest.md)
  they add about half a per cent of the world harvest by 2050. No CO₂ fertilization, no adaptation unless
  `heat_scale` is lowered.
- One loss per degree for every country (global crop values of Zhao et al.); in reality hot countries lose more.
- The yield trends of 2014–2023 already contain the warming up to about 2023; the model counts the warming above
  that of 2024.
- The limits of the world market with a price ([food_prices.md](food_prices.md)) apply.
