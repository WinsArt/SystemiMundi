# Food balance with a world market (`scenarios/food_market.toml`): formulas

*German translation: [../de/formeln/weltmarkt.md](../de/formeln/weltmarkt.md)*

As [food_balance.md](food_balance.md), with the net imports from a world market instead of the mean of
the calibration years. The formulas below are exactly those of the scenario file. Results and limits:
[../food_market.md](../food_market.md).

For the country `r` and the year `Y`; `m(x)` is the mean of the 10 years before the first simulated
year; `Σ` is `total(...)`, the sum over the 132 countries of the region set, left to right in their
order (`num::sum`). `P`, `b`, `N` and everything after `supply` as in [food_balance.md](food_balance.md).
```
own(Y)        = P(Y) · harvest_factor · shock(Y) · b                      own harvest in balance terms, t/year
wanted(Y)     = m(domestic_supply) / m(population) · N(Y)      supply per person of the calibration
                                                                years for this year's people, t/year
                                                                (population: un_wpp_2024_population)
wish(Y)       = max(0, wanted(Y) + F(Y) − own(Y))                   asked for abroad
surplus(Y)    = max(0, own(Y) − wanted(Y) − F(Y))                   offered abroad
R             = rest_of_world_factor · Σ (m(imports) − m(exports))
                                                                net supply of the countries outside the
                                                                set (their exports to the 132)
offered(Y)    = Σ surplus(Y) + max(0, R)
asked(Y)      = Σ wish(Y) + max(0, −R)
traded(Y)     = min(offered(Y), asked(Y))
imports(Y)    = wish(Y)               if traded ≥ asked,   else wish(Y) · traded(Y) / asked(Y)
exports(Y)    = surplus(Y)            if traded ≥ offered, else surplus(Y) · traded(Y) / offered(Y)
wish_met(Y)   = 1                     if traded ≥ asked,   else traded(Y) / asked(Y)
M(Y)          = imports(Y) − exports(Y)                        net imports, t/year
supply(Y)     = max(0, own(Y) + M(Y) − In(Y) + Out(Y))
```

`shock(Y)` is 1 except in one bad year (`shock_factor`, default 1); `F`, `In` and `Out` are the refill wish,
the intake and the release of grain stocks. In `scenarios/food_market.toml` they are 0
(`models/cereal_no_stocks.toml`); with stocks see [grain_stocks.md](grain_stocks.md). In the model file `wish` and
`surplus` use `demand`, the wish at the world price; without a price (`models/cereal_no_prices.toml`, elasticity
0) `demand` = `wanted` exactly, so the formulas above hold; with a price see [food_prices.md](food_prices.md).
`harvest_factor` = 1, `rest_of_world_factor` = 1, `need` = 2100 kcal per person and day
([../assumptions/food_market.md](../assumptions/food_market.md)).

- In the calibration years the countries' net imports add up to `Σ (m(imports) − m(exports))`; what they
  import more than they export must come from the countries outside the set (or from statistical
  differences between FAO's import and export figures).
- `if(traded ≥ asked, wish, …)` makes a fully met wish exactly the wish (no rounding from `· traded /
  asked`), and only divides when `asked` is above `traded ≥ 0`.

Written to the world besides those of the food balance: `cereals.import_wish`, `cereals.surplus`,
`cereals.imports`, `cereals.exports`, `cereals.traded` (t/year, the same for every country),
`cereals.wish_met` (1, the same for every country).
