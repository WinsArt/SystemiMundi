# Naturkatastrophen: Formeln

*Englisches Original: [../../formulas/disasters.md](../../formulas/disasters.md)*

`models/disaster_displacement.toml` und `models/disaster_climate.toml`, je Land, jedes Jahr t.
Modell: [../naturkatastrophen.md](../naturkatastrophen.md). Annahmen:
[../annahmen/naturkatastrophen.md](../annahmen/naturkatastrophen.md).

## Gelernt
```
rate = Mittel über die zehn Jahre bis 2023 (höchstens bis zum Jahr vor dem ersten) von
       displaced_all(y) / population(y)                                            (1/year)
```
`displaced_all` ist die IDMC-Reihe mit 0 für Jahre ohne Wert; `population` ist UN WPP 2024.

## Jedes Jahr
```
displaced_same_climate = rate × people × (1 − protection)                                       (people/year)
displaced              = displaced_same_climate × (1 + weather_per_kelvin × (warming − warming_ref))
displaced_per_1000     = displaced / people × 1000                                              (per1000/year)
climate_extra          = displaced − displaced_same_climate
```

`people` ist die Bevölkerung des Bevölkerungsmodells (`population_ages.total`), `warming` die Erwärmung des
Klimamodells (`co2.warming`). Der Rückwärtstest nutzt nur `models/disaster_displacement.toml` und vergleicht
`displaced_same_climate`.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `displaced_same_climate`, `displaced`, `climate_extra` | people/year |
| `displaced_per_1000` | per1000/year |

Alle stehen unter dem Abschnittsnamen des Szenarios (`disaster.`).
