# World market with a world price (`scenarios/food_prices.toml`): formulas

*German translation: [../de/formeln/weltmarkt_preise.md](../de/formeln/weltmarkt_preise.md)*

As the world market ([food_market.md](food_market.md)), with the wish of every country at a world price
instead of the wish at the price of the calibration years. The formulas below are exactly those of the model
files `cereal_world_market` and `cereal_prices`. Results and limits: [../food_prices.md](../food_prices.md).

For the country `r` and the year `Y`; `m(x)` is the mean of the 10 years before the first simulated year;
`Σ` is `total(...)`, the sum over the 132 countries. `own`, `wanted`, `F`, `R` as in
[food_market.md](food_market.md).
```
I             = m(GDP / population)                  income per person, USD2021PPP (wdi_gdp_2026,
                                                     un_wpp_2024_population); without WDI values:
                                                     m(GDP / population) of pwt_11_0 · ppp_per_national;
                                                     in neither: the median of the PWT values
e             = price_response · min(e_max, max(0, s · ln(I0 / I)))      price elasticity

free_wish(Y)    = max(0, wanted(Y) + F(Y) − own(Y))          wish at the old price
free_surplus(Y) = max(0, own(Y) − wanted(Y) − F(Y))          offer at the old price
gap(Y)        = max(0, Σ free_wish(Y) + max(0, −R) − Σ free_surplus(Y) − max(0, R))
cut(Y)        = Σ e · wanted(Y)                       less wanted for a price higher by 1
p(Y)          = 1 + gap(Y) / cut(Y)        if cut(Y) > 0,   else 1        world price
demand(Y)     = max(0, wanted(Y) · (1 − e · (p(Y) − 1)))
wish(Y)       = max(0, demand(Y) + F(Y) − own(Y))
surplus(Y)    = max(0, own(Y) − demand(Y) − F(Y))
cut_share(Y)  = 1 − demand(Y) / wanted(Y)
```
Everything after `wish` and `surplus` (offered, asked, traded, imports, exports, supply) as in
[food_market.md](food_market.md).

`s` = 0.10739, `I0` = 127 460 USD2021PPP per person and year, `e_max` = 0.5024, `ppp_per_national` = 1.034,
`price_response` = 1 ([../assumptions/food_prices.md](../assumptions/food_prices.md)).

- Every country's wish falls by `e · wanted · (p − 1)`; summed over all countries that is `cut · (p − 1) = gap`,
  so the price closes the gap exactly as long as no country would cut more than its whole wish and no
  importer turns into an exporter. What is left is shared out in proportion (as in the world market).
- Scaling all elasticities by `price_response` scales `cut` by the same factor and `p − 1` by its inverse:
  every country's `e · (p − 1)` stays the same. The factor changes the price, not the shares.
- With `cereal_no_prices` (scenarios `food_market` and `food_stocks`) `e` = 0, so `cut` = 0, `p` = 1 and
  `demand` = `wanted · 1` = `wanted`: the results are those of the world market without a price, bit for bit
  (test `food_prices.rs`).

Written to the world besides those of the world market: `cereals.elasticity` (1), `cereals.world_price` (1, the
same for every country), `cereals.cut_share` (1).
