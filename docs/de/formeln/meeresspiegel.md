# Meeresspiegel: Formeln

*Englisches Original: [../../formulas/sea_level.md](../../formulas/sea_level.md)*

`models/sea_level.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../meeresspiegel.md](../meeresspiegel.md).
Annahmen: [../annahmen/meeresspiegel.md](../annahmen/meeresspiegel.md).

## Anpassung der Konstanten (`tools/fit_sea_level.py`)
Mit h(y) dem Jahresmittel des von Satelliten gemessenen mittleren Meeresspiegels (NOAA, in Metern) und T(y) der
globalen Temperatur gegenüber 1850–1900 (NOAA-Abweichung minus ihr Mittel 1850–1900) ergibt die Anstiegsrate
dh/dt = a × (T − t0), aufsummiert ab 1993:

```
h(y) = c + a × S(y) − a × t0 × (y − 1993),     S(y) = T(1993) + … + T(y)
```

Kleinste Quadrate über 1993–2024 geben a = 0,003358 m/Jahr/K und a × t0, also t0 = −0,0758 K.

## Gelernt
```
low_share_start = low_people von 2015 (%)
```

## Jedes Jahr
```
rise_rate     = sensitivity × (warming − t0) + ice_extra          (m/Jahr, für jedes Land gleich)
rise_level    → rise_level + rise_rate                             (Bestand; beginnt bei 0 Ende 2024)
sea_rise      = rise_level + rise_rate × dt                        (Jahresende)
sea_rise_1993 = since_1993 + sea_rise
low_people    = low_share_start / 100 % × people
```

`warming` ist die vom Menschen verursachte Erwärmung des Klimamodells (`co2.warming`,
[../klima_co2.md](../klima_co2.md)), `people` die Menschen des Bevölkerungsmodells.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `rise_rate` | m/year |
| `sea_rise`, `sea_rise_1993` | m |
| `low_people` | people |

Alle stehen unter dem Abschnittsnamen des Szenarios (`sea.`).
