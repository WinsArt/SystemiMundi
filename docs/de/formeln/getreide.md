# Getreide (`scenarios/food_cereals*.toml`): Formeln

*Englisches Original: [../../formulas/food_cereals.md](../../formulas/food_cereals.md)*

Eine Modelldatei ([../modelldateien.md](../modelldateien.md)); die Formeln unten sind genau die der
Szenariodateien. Daten: Paket `fao_cereals_2025`. Ergebnisse und Grenzen: [../nahrung.md](../nahrung.md).

Für jedes Land `r` und Jahr `Y`, mit `S` dem ersten simulierten Jahr und `k` = 10 Kalibrierjahren
(`S−k … S−1`):
```
A          = (1/k) · Σ Fläche(y)                       y = S−k … S−1   gelernt: Mittel
b          = Σ (x − x̄)(Ertr(y) − Ē) / Σ (x − x̄)²       x = 0 … k−1     gelernt: Steigung (t/ha pro Jahr)
Y0         = Ē + b · x̄                                                  gelernt: Trendgerade in S−1
g          = max(0, b)                                  ein fallender Trend wird nicht fortgeschrieben
L(S−1)     = Y0                                         Bestand yield_level (t/ha)
Ertrag(Y)  = max(0, L(Y−1) + g · dt)                    t/ha
L(Y)       = L(Y−1) + g · dt                            (nie unter 0)
P(Y)       = A · Ertrag(Y) / dt                         Ernte, t/Jahr
```
In der Vorhersage (`food_cereals.toml`) zusätzlich, mit der UN-Bevölkerung `N(Y)` des Jahres:
```
je_Person(Y) = P(Y) · 1000 kg/t / N(Y)                  Kilogramm pro Person und Jahr
```
`dt` = 1 Jahr. Summen von links nach rechts; die Steigung wie in `modules/stock_flow/src/lib.rs` (`learn_value`).
