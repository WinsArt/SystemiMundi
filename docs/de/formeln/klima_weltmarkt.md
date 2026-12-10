# Klima im Weltmarkt (`scenarios/food_climate_market.toml`): Formeln

*Englische Fassung (Hauptsprache): [../../formulas/food_climate_market.md](../../formulas/food_climate_market.md)*

Wie der Weltmarkt mit Weltmarktpreis ([weltmarkt_preise.md](weltmarkt_preise.md)), mit dem Ertrag jedes Landes,
gesenkt durch die Hitze. Die Formeln sind genau die der Modelldateien `warming_path` und `cereal_heat` und des
`yield` im Szenario. Ergebnisse und Grenzen: [../klima_weltmarkt.md](../klima_weltmarkt.md).

Für das Land `r` und das Jahr `Y`; `n(Y)` ist die Zahl der simulierten Jahre vor `Y` (`years_run`, 0 im Jahr 2024);
`m(x)` ist der Mittelwert von 2014–2023.
```
T(Y)      = T0 + (T2050 − T0) · n(Y) / 26                       Erwärmung, K
L         = sw · 0,06 + sr · 0,032 + sm · 0,074 + (1 − sw − sr − sm) · 0,06      Verlust je Grad, 1/K
            sw, sr, sm = m(Weizen / Getreide), m(Reis / Getreide), m(Mais / Getreide)   (fao_cereal_crops_2025)
H(Y)      = max(0, 1 − heat_scale · L · max(0, T(Y) − T0))      Hitzefaktor
yield(Y)  = max(0, yield_level + yield_change · dt) · H(Y)       Ertrag aus cereal_harvest mal Hitzefaktor
```
Alles nach dem Ertrag (Ernte, Markt, Preis, Versorgung) wie in [weltmarkt_preise.md](weltmarkt_preise.md).

`T0` = 1,36 K (`warming_reference`), `T2050` = 2,033 K (`warming_2050`), `heat_scale` = 1
([../annahmen/klima_weltmarkt.md](../annahmen/klima_weltmarkt.md)).

- Mit `heat_scale` = 0 oder mit `T2050` = `T0` ist `H` 1 und `yield · 1` der Ertrag von `food_prices`: Die Ergebnisse
  sind bitgleich die von `food_prices` (Test `food_climate_market.rs`).
- `H` ist derselbe wie in `scenarios/food_climate.toml`, mit der Erwärmung durch den Pfad ersetzt.

Zusätzlich zu denen von `food_prices` in die Welt geschrieben: `cereals.warming` (K, für jedes Land gleich),
`cereals.heat_factor` (1).
