# Meat and feed (`scenarios/food_livestock.toml`): formulas

*German translation: [../de/formeln/tierhaltung.md](../de/formeln/tierhaltung.md)*

The formulas below are exactly those of `models/livestock_meat.toml` and of the auxiliaries of
`scenarios/food_livestock.toml` that replace those of `models/cereal_balance.toml`. Harvest, trade and the
rest of the balance: [food_balance.md](food_balance.md). Results and limits: [../livestock.md](../livestock.md).

For the country `r` and the year `Y`, with `people(r, Y)` = `population_ages.total` of the same year and the
means `x̄` over the ten calibration years 2014–2023:
```
gdp_per_person(r, Y) = level(r, Y−1) + growth_factor · max(0, gdp_pp_gain(r)) · dt,  level(2023) = gdp_pp_start(r)
curve(g)             = 1 / (1 + exp(0 − curve_slope · ln(g / curve_midpoint)))
diet(Y)              = diet_level(Y−1) · (1 + diet_change · dt),  diet_level(2023) = 1
meat_per_person(r, Y) = m̄(r) · curve(gdp_per_person(r, Y)) / curve(ḡ(r)) · diet(Y)          kg/people/year
feed_factor(r, Y)    = meat_per_person(r, Y) · people(r, Y) / (m̄(r) · p̄(r))                    1

food_and_feed(r, Y)  = supply(r, Y) · (food̄(r) + feed̄(r)) / supplȳ(r)                         t/year
feed(r, Y)           = min(food_and_feed(r, Y), feed̄(r) · feed_factor(r, Y))                   t/year
feed_extra(r, Y)     = feed(r, Y) − supply(r, Y) · feed̄(r) / supplȳ(r)                         t/year
food(r, Y)           = food_and_feed(r, Y) − feed(r, Y)                                           t/year
```
Learned per country (`method = "mean"` or the trend line, `years = 10`):
- `m̄`: meat per person (`fao_meat_2026`, `meat_per_person`); `p̄`: people (`un_wpp_2024_population`);
- `ḡ`: GDP per person (`wdi_gdp_2026` per `un_wpp_2024_population`), and `gdp_pp_start`, `gdp_pp_gain` from
  its trend line (as in `co2_kaya`);
- `food̄`, `feed̄`, `supplȳ`: cereal food, feed and domestic supply (`fao_food_balances_2026`).

`curve_slope` = 1.1 and `curve_midpoint` = 14,676 USD2021PPP per person come from the fit in
`tools/make_fao_meat_pack.py`: over the 127 countries, the means 2014–2023 of meat per person `M` and GDP per
person `g`, least squares on `M = S / (1 + exp(−k (ln g − m)))`, on a grid; `S` = 102.2 kg cancels in the
ratio. The income elasticity at `g` is `k · (1 − curve(g))`. `growth_factor` = 1, `diet_change` = 0
([../assumptions/livestock.md](../assumptions/livestock.md)). The test
`modules/stock_flow/tests/food_livestock.rs` recalculates `meat_per_person`, `feed_factor`, `feed` and
`food` bit for bit from the packs.

Written to the world: `livestock.gdp_per_person`, `livestock.meat_per_person`, `livestock.feed_factor`,
`cereals.feed_extra`, and those of the food balance.
