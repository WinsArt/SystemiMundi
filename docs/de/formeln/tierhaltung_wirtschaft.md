# Wirtschaft und Fleisch (`scenarios/food_livestock_economy.toml`): Formeln

*English original: [../../formulas/livestock_economy.md](../../formulas/livestock_economy.md)*

Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../tierhaltung_wirtschaft.md](../tierhaltung_wirtschaft.md).

BIP: [wirtschaft.md](wirtschaft.md). Fleisch, Futter und Nahrung: [tierhaltung.md](tierhaltung.md). Für das
Land `r` und das Jahr `Y`, mit `GDP_e(r, Y)` = `economy.gdp` und `P(r, Y)` = `population_ages.total`
desselben Jahres:
```
gdp_per_person(r, Y) = GDP_e(r, Y) / P(r, Y)               USD2021PPP/people/year
```
Diese Zeile ersetzt die Gerade von `livestock_meat`; `meat_per_person`, `feed_factor`, `feed` und `food`
werden daraus wie in [tierhaltung.md](tierhaltung.md) berechnet. Zuerst läuft das Bevölkerungsmodell, dann
das Wachstumsmodell, dann die Fleisch- und Getreidemodelle. Der Test rechnet `livestock.gdp_per_person`
bitgenau nach und prüft, dass die Ernte die von `food_livestock.toml` ist (`livestock_economy.rs`).
