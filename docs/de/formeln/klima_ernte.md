# Klima und Ernte (`scenarios/food_climate.toml`): Formeln

*Englisches Original: [../../formulas/climate_harvest.md](../../formulas/climate_harvest.md)*

Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../klima_ernte.md](../klima_ernte.md).

CO₂, Erwärmung und CO₂ in der Luft: [klima_co2.md](klima_co2.md), mit `other_fossil` = 1,87 Gt/Jahr.
Ernte: [getreide.md](getreide.md), gelernt aus 2015–2024. Für das Land `r` und das Jahr `Y`, mit
`W(Y)` = `co2.warming` desselben Jahres (für jedes Land gleich):
```
yield_trend(r, Y)      = max(0, yield_level(r, Y−1) + yield_change(r))           t/ha
heat_factor(Y)         = max(0, 1 − heat_loss · max(0, W(Y) − warming_reference))  1
yield(r, Y)            = yield_trend(r, Y) · heat_factor(Y)                        t/ha
production(r, Y)       = area(r) · yield(r, Y) / dt                                t/year
production_trend(r, Y) = area(r) · yield_trend(r, Y) / dt                          t/year
```
`heat_loss` = 0,06 je K, `warming_reference` = 1,36 K ([../annahmen/klima_ernte.md](../annahmen/klima_ernte.md)).
Der Bestand `yield_level` geht auf seinem Trend weiter; der Hitzefaktor ändert nur den Ertrag des Jahres,
nicht den Trend. Das CO₂-Modell läuft in jedem Jahr vor dem Getreidemodell (es schreibt `co2.warming`, das
das Getreidemodell liest, [../modelldateien.md](../modelldateien.md)). Der Test rechnet `heat_factor` und
`yield` bitgenau nach (`climate_harvest.rs`).

In die Welt geschrieben, neben denen des CO₂- und des Erntemodells: `cereals.yield_trend`,
`cereals.heat_factor`, `cereals.production_trend`.
