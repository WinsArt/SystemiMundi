# Wasser und Ernte (`scenarios/water_harvest_egypt.toml`): Formeln

*Englisches Original: [../../formulas/water_harvest.md](../../formulas/water_harvest.md)*

Das Getreidemodell aus [getreide.md](getreide.md) (Trendertrag, Fläche, Ernte) mit dem Wasser des
Jahres. Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../wasser_ernte.md](../wasser_ernte.md).

Für das Land `r` des Szenarios und das Jahr `Y`:
```
w(Y)          = water.supply_ratio der Gruppe „Agriculture“      erhalten / Bedarf, 0…1 (Wassermodell)
I             = min(1, E / C)                                   E, C: Fläche mit Bewässerungsanlagen und
                                                                Ackerland in S−1 (gelernt: last)
f(Y)          = max(0, 1 − ky · I · max(0, 1 − w(Y)))            Ertrag im Verhältnis zum Trend
yield(Y)      = yield_trend(Y) · f(Y)                           t/ha
P(Y)          = A · yield(Y) / dt                                Ernte, t/Jahr
P_trend(Y)    = A · yield_trend(Y) / dt                          Ernte mit allem nötigen Wasser
per_person(Y) = P(Y) · 1000 kg/t / N(Y)                          kg je Person und Jahr
```
`yield_trend`, `A` und `N` wie in [getreide.md](getreide.md); `ky` = 1,0. Das Wassermodell rechnet in
jedem Jahr zuerst (das Getreidemodell liest seinen Wert desselben Jahres).

`f` ist die Ertragsreaktion aus FAO Irrigation and Drainage Paper 33 (Doorenbos und Kassam 1979),
`1 − Ya/Ym = ky · (1 − ETa/ETm)`, nur auf den bewässerten Anteil angewandt: Das Defizit der
Verdunstung `1 − ETa/ETm` wird als Defizit des Bewässerungswassers `1 − w` genommen.
