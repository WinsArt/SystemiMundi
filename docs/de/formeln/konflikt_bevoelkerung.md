# Geflüchtete und Bevölkerung (`scenarios/conflict_population.toml`): Formeln

*English original: [../../formulas/conflict_population.md](../../formulas/conflict_population.md)*

`models/conflict_migration.toml`, je Land, jedes Jahr (dt = 1 Jahr), nach `models/conflict_displacement.toml` im
selben Modell. Ergebnisse und Grenzen: [../konflikt_bevoelkerung.md](../konflikt_bevoelkerung.md). Annahmen:
[../annahmen/konflikt_bevoelkerung.md](../annahmen/konflikt_bevoelkerung.md).

Geflüchtete des Szenarios: [konflikt.md](konflikt.md) (`flight`, `returns`, `new_flight`, `return_rate`,
`abroad_start`, `hosted_start`).

## Referenz (Flucht und Rückkehr von 2015–2024)
```
flight_reference       = new_flight                                         (Menschen/Jahr)
returns_reference      = return_rate · abroad_reference_level               (Menschen/Jahr)
abroad_reference_level → abroad_reference_level + flight_reference − returns_reference   (Bestand; Start abroad_start, ≥ 0)
```

## Nettowanderung des Unterschieds
```
leaving_extra    = (flight − returns) − (flight_reference − returns_reference)       (Menschen/Jahr)
arriving_extra   = hosted_start / total(abroad_start) · total(leaving_extra)         (Menschen/Jahr)
migration_change = arriving_extra − leaving_extra                                    (Menschen/Jahr)
```
Mit `war_factor = other_factor = return_factor = 1` und `risk_factor = 1` sind beide Bestände gleich und
`migration_change` ist genau 0.

## Kopplung an das Bevölkerungsmodell
Das Altersgruppenmodell (Option `migration_change = "conflict.migration_change"`,
[bevoelkerung_alter.md](bevoelkerung_alter.md)):
```
net_migration_g(r, Y) = migration_factor · net_migration_g,UN(r, Y) + migration_change(r, Y−1) · population_g(r, Y−1) / population(r, Y−1)
```

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `conflict.migration_change` | people/year |
