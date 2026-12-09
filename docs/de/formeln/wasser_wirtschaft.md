# Wirtschaft, Klima und Wasser (`scenarios/water_economy.toml`): Formeln

*English original: [../../formulas/water_economy.md](../../formulas/water_economy.md)*

Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../wasser_wirtschaft.md](../wasser_wirtschaft.md).

BIP: [wirtschaft.md](wirtschaft.md), Start 2025 wie in [klima_wirtschaft.md](klima_wirtschaft.md). CO₂ mit
dem BIP des Wachstumsmodells: [klima_wirtschaft.md](klima_wirtschaft.md), mit den Resten aus
[../annahmen/wasser_wirtschaft.md](../annahmen/wasser_wirtschaft.md). Wasser: [klima_wasser.md](klima_wasser.md),
wobei das BIP `G(r, Y)` der Entnahme `co2.gdp` ist, hier also `economy.gdp` desselben Jahres:
```
g(r, Y)                 = GDP_e(r, Y) / gdp_data(r)                     (BIP gegen 2022)
withdrawal_factor(r, Y) = 1 + withdrawal_growth · ((A(r) + I(r) · g · efficiency + D(r) · p · efficiency) / (A + I + D) − 1)
```
Zuerst läuft das Bevölkerungsmodell, dann das Wachstumsmodell, das CO₂-Modell und das Wassermodell. Der
Test prüft `co2.gdp` gegen `economy.gdp` bitgenau (`water_economy.rs`).
