# Climate in the world market: assumptions

*German translation: [../de/annahmen/klima_weltmarkt.md](../de/annahmen/klima_weltmarkt.md)*

Model: [../food_climate_market.md](../food_climate_market.md), formulas:
[../formulas/food_climate_market.md](../formulas/food_climate_market.md). The assumptions of the world market
with a price ([food_prices.md](food_prices.md)) and of climate and harvest ([climate_harvest.md](climate_harvest.md))
apply.

| Choice | Value | Why |
|---|---|---|
| warming as a path | straight line from `warming_reference` in 2024 to `warming_2050` | the climate model needs CO₂ and GDP data of every country, and 8 of the 132 market countries have none in its packs; leaving them out would change the market. The model's own path bends a little: 1.68 °C in 2035 against 1.64 °C on the line |
| `warming_reference` | 1.36 K (range 1.1–1.7) | Forster et al. 2025: human-induced warming in 2024, the first simulated year; taken as already in the yield trends of 2014–2023 (they contain the warming to about 2023, 0.03 K less) |
| `warming_2050` | 2.033 K (range 1.36–3.5) | the 2050 warming of `scenarios/climate_co2.toml` with its file values ([climate_co2.md](../climate_co2.md)); IPCC AR6 gives for 2041–2060 about 2.4 K (very likely 1.9–3.0 K) with very high emissions (SSP5-8.5); 3.5 K is a stress test beyond that |
| `years_to_2050` | 26 | 2024 to 2050 |
| losses per degree | maize 7.4 %, wheat 6.0 %, rice 3.2 %, other cereals 6 % | Zhao et al. 2017, as in [climate_harvest.md](climate_harvest.md) |
| crop shares | mean of 2014–2023 (FAOSTAT) | the years the yield trends come from |
| `heat_scale` | 1 (range 0–1.5) | scenario choice, as in [climate_harvest.md](climate_harvest.md): 0 = all made up by adaptation |
| heat only | no water shortage, no droughts | those need water data per country (152 countries in `water_climate`); they add about 0.5 % of the world harvest by 2050 ([climate_water_harvest.md](../climate_water_harvest.md)) |
