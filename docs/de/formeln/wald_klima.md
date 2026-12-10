# Wald und Klima (`scenarios/forest_climate.toml`): Formeln

*English original: [../../formulas/forest_climate.md](../../formulas/forest_climate.md)*

`models/forest_carbon.toml`, je Land, jedes Jahr (dt = 1 Jahr), nach `models/forest_species.toml` im selben
Modell. Ergebnisse und Grenzen: [../wald_klima.md](../wald_klima.md). Annahmen:
[../annahmen/wald_klima.md](../annahmen/wald_klima.md).

Wald des Szenarios: [wald.md](wald.md) (`forest_level`, `forest_change`, gelernt mit `until = 2023`).
CO₂, Erwärmung und CO₂ in der Luft: [klima_co2.md](klima_co2.md).

## Referenzwald (der Trend, Änderungsfaktor 1, keine Aufforstung)
```
reference_change = max(−reference_level / dt, min((land − reference_level) / dt, forest_gain))   (ha/Jahr)
reference_level  → reference_level + reference_change × dt          (Bestand; Start bei forest_start)
```

## Junger Wald, der seinen Kohlenstoff noch aufbaut
```
young_change           = max(0, forest_change)    − young_level / regrowth_years             (ha/Jahr)
young_reference_change = max(0, reference_change) − young_reference_level / regrowth_years   (ha/Jahr)
young_level, young_reference_level → Bestand + Änderung × dt        (Bestände; Start bei 0)
```

## CO₂ des Waldes, der von seinem Trend abweicht
```
forest_land_use = carbon_per_hectare × (max(0, −forest_change) − max(0, −reference_change))
                − carbon_per_hectare / regrowth_years × (young_level − young_reference_level)    (tCO2/Jahr)
```
Der erste Teil ist die Rodung über den Trend hinaus (im Jahr abgegeben), der zweite die Aufnahme des jungen
Waldes über die des Trends hinaus. Mit `change_factor = 1` und `planting = 0` sind beide Wälder gleich und
`forest_land_use` ist genau 0.

## Kopplung an das CO₂-Modell
Das Szenario ersetzt die Zeile `land_use` von `models/co2_land_use.toml`:
```
land_use(r, Y) = land_use_level(r, Y) + land_use_trend(r, Y) × dt + forest_co2(r, Y)            (tCO2/Jahr)
forest_co2(r, Y) = forest.forest_land_use(r, Y)                   (selbes Jahr: das Waldmodell rechnet zuerst)
```
Die Erwärmung summiert `land_use` wie bisher mit dem fossilen CO₂ auf.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `forest.forest_land_use` | tCO2/year |
| `co2.land_use` | tCO2/year |

Der Test rechnet `co2.land_use` bitgenau als Landnutzung auf dem Trend plus `forest.forest_land_use` nach
(`forest_climate.rs`).
