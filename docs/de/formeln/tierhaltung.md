# Fleisch und Futter (`scenarios/food_livestock.toml`): Formeln

*Englisches Original: [../../formulas/livestock.md](../../formulas/livestock.md)*

Die Formeln unten sind genau die von `models/livestock_meat.toml` und der Hilfsgrößen von
`scenarios/food_livestock.toml`, die die von `models/cereal_balance.toml` ersetzen. Ernte, Handel und der Rest
der Bilanz: [ernaehrungsbilanz.md](ernaehrungsbilanz.md). Ergebnisse und Grenzen: [../tierhaltung.md](../tierhaltung.md).

Für das Land `r` und das Jahr `Y`, mit `people(r, Y)` = `population_ages.total` desselben Jahres und den
Mitteln `x̄` über die zehn Lernjahre 2014–2023:
```
gdp_per_person(r, Y) = level(r, Y−1) + growth_factor · max(0, gdp_pp_gain(r)) · dt,  level(2023) = gdp_pp_start(r)
curve(g)             = 1 / (1 + exp(0 − curve_slope · ln(g / curve_midpoint)))
diet(Y)              = diet_level(Y−1) · (1 + diet_change · dt),  diet_level(2023) = 1
meat_per_person(r, Y) = m̄(r) · curve(gdp_per_person(r, Y)) / curve(ḡ(r)) · diet(Y)          kg/people/year
feed_factor(r, Y)    = meat_per_person(r, Y) · people(r, Y) / (m̄(r) · p̄(r))                    1

food_and_feed(r, Y)  = supply(r, Y) · (food̄(r) + feed̄(r)) / supplȳ(r)                         t/year
feed(r, Y)           = min(food_and_feed(r, Y), feed̄(r) · feed_factor(r, Y))                   t/year
feed_extra(r, Y)     = feed(r, Y) − supply(r, Y) · feed̄(r) / supplȳ(r)                         t/year
food(r, Y)           = food_and_feed(r, Y) − feed(r, Y)                                           t/year
```
Je Land gelernt (`method = "mean"` oder die Trendgerade, `years = 10`):
- `m̄`: Fleisch je Person (`fao_meat_2026`, `meat_per_person`); `p̄`: Menschen (`un_wpp_2024_population`);
- `ḡ`: BIP je Person (`wdi_gdp_2026` je `un_wpp_2024_population`), dazu `gdp_pp_start`, `gdp_pp_gain` aus
  seiner Trendgeraden (wie in `co2_kaya`);
- `food̄`, `feed̄`, `supplȳ`: Getreide als Nahrung, Futter und Inlandsangebot (`fao_food_balances_2026`).

`curve_slope` = 1,1 und `curve_midpoint` = 14 676 USD2021PPP je Person stammen aus der Anpassung in
`tools/make_fao_meat_pack.py`: über die 127 Länder, die Mittel 2014–2023 von Fleisch je Person `M` und BIP je
Person `g`, kleinste Quadrate auf `M = S / (1 + exp(−k (ln g − m)))`, auf einem Gitter; `S` = 102,2 kg kürzt
sich im Verhältnis heraus. Die Einkommenselastizität bei `g` ist `k · (1 − curve(g))`. `growth_factor` = 1,
`diet_change` = 0 ([../annahmen/tierhaltung.md](../annahmen/tierhaltung.md)). Der Test
`modules/stock_flow/tests/food_livestock.rs` rechnet `meat_per_person`, `feed_factor`, `feed` und `food`
bitgenau aus den Paketen nach.

In die Welt geschrieben: `livestock.gdp_per_person`, `livestock.meat_per_person`, `livestock.feed_factor`,
`cereals.feed_extra` und die der Ernährungsbilanz.
