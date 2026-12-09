# Grain stocks as a buffer (`scenarios/food_stocks.toml`): formulas

*German translation: [../de/formeln/getreidelager.md](../de/formeln/getreidelager.md)*

As the world market ([food_market.md](food_market.md)), with the model file `models/cereal_stocks.toml`
instead of `models/cereal_no_stocks.toml`. The formulas below are exactly those of the model files. Results
and limits: [../grain_stocks.md](../grain_stocks.md).

## Learned (year before the first, pack `usda_grain_stocks_2026`)
```
stocks_start = cereal stocks at the end of the market year 2023/24          (t)
```

## Each year
`wanted`, `import_wish` and `imports` are those of the world market; `S` is the stock at the start of
the year (`grain_stock`).
```
stock_target  = target_factor × stocks_start                                    t
refill_wish   = refill_rate × max(0, stock_target − S)                          t/year
short         = max(0, import_wish − imports)                                   what the market did not deliver
stock_intake  = max(0, refill_wish − short)                                     t/year
stock_release = min(max(0, S − floor_share × stock_target) / dt, max(0, short − refill_wish))
S             → S + stock_intake − stock_release                                (stock, never below 0)
stocks        = max(0, S + stock_intake × dt − stock_release × dt)              end of the year
stock_share   = stocks / (wanted × dt)        (0 if wanted is 0)                share of a year's wish
```
In the world market (`models/cereal_world_market.toml`) the refill is part of the wish, and what goes in
or comes out changes the supply:
```
import_wish = max(0, wanted + refill_wish − own)
surplus     = max(0, own − wanted − refill_wish)
supply      = max(0, own + net_imports − stock_intake + stock_release)
```
With `models/cereal_no_stocks.toml` the three stock terms are `0 × wanted` = 0, so the world market runs
bit for bit as before.

`target_factor` = 1, `floor_share` = 0.5, `refill_rate` = 0.25 per year
([../assumptions/grain_stocks.md](../assumptions/grain_stocks.md)).

- `short` is 0 when the market meets the wish in full: then `imports` is exactly `import_wish`. So a
  country that gets what it wants never takes grain from its stocks, not even a rounding difference.
- What the market does not deliver hits the refill first (`refill_wish − short`); only the rest is taken
  from the stocks.
- At the start `S = stock_target`, so `refill_wish` = 0 and without a bad year nothing changes.

## The bad year (`models/cereal_world_market.toml`, also without stocks)
```
years_run → years_run + 1                    (stock: 0 in the first year, 1 in the second, …)
shock     = shock_factor   if years_run = shock_after,   else 1
own       = P · harvest_factor · shock · b
```
`shock_factor` = 1 (no bad year), `shock_after` = 2 (2026 when the first year is 2024).

## Written variables
| Variable | Unit |
|---|---|
| `refill_wish`, `stock_intake`, `stock_release` | t/year |
| `stocks` | t |
| `stock_share` | 1 |

All are under the section name of the scenario (`cereals.`).
