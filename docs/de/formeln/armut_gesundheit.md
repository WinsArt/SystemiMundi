# Ungleichheit und Gesundheit (`scenarios/poverty_health.toml`): Formeln

*English original: [../../formulas/poverty_health.md](../../formulas/poverty_health.md)*

`models/poverty_health.toml`, je Land, jedes Jahr, nach `models/health_mortality.toml` im selben Modell. Ergebnisse
und Grenzen: [../armut_gesundheit.md](../armut_gesundheit.md). Annahmen:
[../annahmen/armut_gesundheit.md](../annahmen/armut_gesundheit.md).

Einkommen des Armutsmodells: [armut.md](armut.md) (`poverty.mean_income`, `poverty.median_income`, dasselbe Jahr).
Gesundheit: [gesundheit.md](gesundheit.md).

```
median_reference = poverty_mean · exp(−spread_reference² / 2)
income_gap       = ln(poverty_median / median_reference)
```
`spread_reference` ist die Streuung des Jahres vor dem ersten (2023), wie `spread_start` des Armutsmodells. Das
Szenario addiert die Lücke im Gesundheitsmodell:

```
child_mortality = mortality_start · exp(mortality_income · income_change + … + mortality_income · income_gap)
life_expectancy = life_start + life_income · income_change + … + life_income · income_gap
```
Mit `spread_factor = 1` ist der Median des Armutsmodells genau `median_reference` und `income_gap` ist 0.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `health.income_gap` | 1 |
