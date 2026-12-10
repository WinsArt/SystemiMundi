# Städte und Haushaltswasser (`scenarios/urban_water.toml`): Formeln

*English original: [../../formulas/urban_water.md](../../formulas/urban_water.md)*

`models/urban_water.toml`, je Land, jedes Jahr, nach `models/water_climate.toml` im selben Modell. Ergebnisse und
Grenzen: [../stadt_wasser.md](../stadt_wasser.md). Annahmen: [../annahmen/stadt_wasser.md](../annahmen/stadt_wasser.md).

Stadtanteil u(r, Y): [verstaedterung.md](verstaedterung.md) (`urban.urban_share`, dasselbe Jahr). Wasser:
[klima_wasser.md](klima_wasser.md).

```
domestic_scale = (1 + (urban_water_ratio − 1) · u) / (1 + (urban_water_ratio − 1) · urban_data / 100)
```
`urban_data` ist der Stadtanteil von 2022 in %, dem Jahr der Entnahmedaten. In `withdrawal_factor` wird der
Haushaltsteil zu

```
domestic_share · people · domestic_scale / people_data · efficiency
```
Mit `urban_water_ratio = 1` ist der Faktor genau 1.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `freshwater.domestic_scale` | 1 |
