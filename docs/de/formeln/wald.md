# Wälder und Artenvielfalt: Formeln

*Englisches Original: [../../formulas/forest.md](../../formulas/forest.md)*

`models/forest_species.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../wald.md](../wald.md).
Annahmen: [../annahmen/wald.md](../annahmen/wald.md).

## Gelernt
```
forest_start = Wald des Jahres vor dem ersten                                         (ha)
forest_gain  = Steigung des Waldes über die zehn Jahre vor dem ersten (kleinste Quadrate)   (ha/Jahr)
forest_ref   = Wald von 1993                                                          (ha)
land         = Landfläche des Jahres vor dem ersten                                   (ha)
```

## Jedes Jahr
```
forest_change   = max(−forest_level / dt, min((land − forest_level) / dt,
                      forest_gain × change_factor + planting × land))
forest_level    → max(0, forest_level + forest_change × dt)       (Bestand; beginnt bei forest_start)
forest          = forest_level + forest_change × dt               (Jahresende)
forest_share    = forest / land × 100 %
forest_vs_1993  = forest / forest_ref
species_at_risk = max(0, 1 − exp(z × ln(max(smallest, forest / forest_ref))))
```

`exp(z × ln(x))` ist x^z: Die Arten-Flächen-Beziehung S = c × A^z (Arrhenius 1921) gibt den Anteil der Arten, den
eine Fläche behält, wenn sie auf x ihrer Größe schrumpft. `smallest` (0,000001) hält den Logarithmus endlich, wenn
aller Wald verloren geht.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `forest` | ha |
| `forest_share` | % |
| `forest_vs_1993`, `species_at_risk` | 1 |

Alle stehen unter dem Abschnittsnamen des Szenarios (`forest.`).
