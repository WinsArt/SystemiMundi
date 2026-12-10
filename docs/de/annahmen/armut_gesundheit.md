# Ungleichheit und Gesundheit: Annahmen

*English original: [../../assumptions/poverty_health.md](../../assumptions/poverty_health.md)*

Jede Zahl von `models/poverty_health.toml` und `scenarios/poverty_health.toml`, die nicht schon in [armut.md](armut.md)
oder [gesundheit.md](gesundheit.md) steht, mit Quelle. Formeln: [../formeln/armut_gesundheit.md](../formeln/armut_gesundheit.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Weg | das Medianeinkommen gegenüber dem Median bei der Streuung von 2023 | Waldmann 1992 (Quarterly Journal of Economics 107, 1283–1302): Bei gleichem mittlerem Einkommen ist die Säuglingssterblichkeit höher, wo die Reichen einen größeren Teil des Einkommens haben |
| Steigung | die Einkommenssteigungen des Gesundheitsmodells (−0,617 für den Logarithmus der Kindersterblichkeit, +3,34 Jahre Lebenserwartung je Einheit des logarithmierten Einkommens) | keine eigene Schätzung für den Median; die Steigung des Mittelwerts ist der nächste geschätzte Wert (docs/assumptions/health.md) |
| Streuung zum Start | `wb_pip_2026`, Reihe `income_spread`, 2023 | wie `spread_start` von `poverty_income` |
| Länder | 118: die von `wb_pip_2026`, die auch in `wdi_health_2026` sind | Angola, Kongo, Kroatien und Nicaragua haben keine Gesundheitsdaten |
