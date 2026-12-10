# Climate in the world market (`scenarios/food_climate_market.toml`): formulas

*German translation: [../de/formeln/klima_weltmarkt.md](../de/formeln/klima_weltmarkt.md)*

As the world market with a world price ([food_prices.md](food_prices.md)), with the yield of every country
lowered by the heat. The formulas are exactly those of the model files `warming_path` and `cereal_heat` and of
the scenario's `yield`. Results and limits: [../food_climate_market.md](../food_climate_market.md).

For the country `r` and the year `Y`; `n(Y)` is the number of simulated years before `Y` (`years_run`, 0 in 2024);
`m(x)` is the mean of 2014–2023.
```
T(Y)      = T0 + (T2050 − T0) · n(Y) / 26                       warming, K
L         = sw · 0.06 + sr · 0.032 + sm · 0.074 + (1 − sw − sr − sm) · 0.06      loss per degree, 1/K
            sw, sr, sm = m(wheat / cereals), m(rice / cereals), m(maize / cereals)   (fao_cereal_crops_2025)
H(Y)      = max(0, 1 − heat_scale · L · max(0, T(Y) − T0))      heat factor
yield(Y)  = max(0, yield_level + yield_change · dt) · H(Y)       yield of cereal_harvest times the heat factor
```
Everything after the yield (production, market, price, supply) as in [food_prices.md](food_prices.md).

`T0` = 1.36 K (`warming_reference`), `T2050` = 2.033 K (`warming_2050`), `heat_scale` = 1
([../assumptions/food_climate_market.md](../assumptions/food_climate_market.md)).

- With `heat_scale` = 0, or with `T2050` = `T0`, `H` is 1 and `yield · 1` is the yield of `food_prices`: the
  results are those of `food_prices`, bit for bit (test `food_climate_market.rs`).
- `H` is the same as in `scenarios/food_climate.toml` with its warming replaced by the path.

Written to the world besides those of `food_prices`: `cereals.warming` (K, the same for every country),
`cereals.heat_factor` (1).
