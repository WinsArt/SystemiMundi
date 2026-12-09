# Wirtschaft und Klima (`scenarios/climate_economy.toml`): Formeln

*English original: [../../formulas/climate_economy.md](../../formulas/climate_economy.md)*

Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../klima_wirtschaft.md](../klima_wirtschaft.md).

BIP: [wirtschaft.md](wirtschaft.md), mit Mittelwerten aus 2014–2023 (`until = 2023`) und dem Kapital je BIP
von 2023 als `capital_output_start`. CO₂, Erwärmung und CO₂ in der Luft: [klima_co2.md](klima_co2.md), mit
den Resten aus [../annahmen/klima_wirtschaft.md](../annahmen/klima_wirtschaft.md). Für das Land `r` und das
Jahr `Y`, mit `GDP_e(r, Y)` = `economy.gdp` und `P(r, Y)` = `population_ages.total` desselben Jahres:
```
gdp(r, Y)            = GDP_e(r, Y)                         USD2021PPP/year
gdp_per_person(r, Y) = GDP_e(r, Y) / P(r, Y)               USD2021PPP/people/year
co2(r, Y)            = gdp(r, Y) · intensity(r, Y)         tCO2/year
co2_per_person(r, Y) = co2(r, Y) / P(r, Y)                 tCO2/people/year
```
`intensity` (CO₂ je Dollar) ist die von `co2_kaya`. Die beiden Zeilen `gdp` und `gdp_per_person` des
Szenarios ersetzen die von `co2_kaya`; die Gerade `gdp_pp_level` wird dort weiter berechnet, aber nicht
mehr genutzt. Zuerst läuft das Bevölkerungsmodell, dann das Wachstumsmodell, dann das CO₂-Modell (jedes
liest das vorige im selben Jahr, [../modelldateien.md](../modelldateien.md)). Der Test rechnet `co2.gdp`,
`co2.gdp_per_person` und `co2.co2` bitgenau nach (`climate_economy.rs`).
