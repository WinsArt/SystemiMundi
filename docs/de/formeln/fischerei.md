# Fischerei und Aquakultur: Formeln

*Englisches Original: [../../formulas/fishery.md](../../formulas/fishery.md)*

`models/fish_production.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../fischerei.md](../fischerei.md).
Annahmen: [../annahmen/fischerei.md](../annahmen/fischerei.md).

## Gelernt
```
capture_start = Wildfang des Jahres vor dem ersten                                           (t/year)
farm_start    = Aquakultur des Jahres vor dem ersten                                         (t/year)
farm_gain     = Steigung der Aquakultur über die zehn Jahre vor dem ersten (kleinste Quadrate)   (t/year/year)
```

## Jedes Jahr
```
farm_change     = max(−farm_level / dt, farm_gain × farm_factor)
farm_level      → max(0, farm_level + farm_change × dt)          (Bestand; beginnt bei farm_start)
capture         = capture_start × catch_factor
aquaculture     = farm_level + farm_change × dt                  (Jahresende)
fish            = capture + aquaculture
farm_share      = aquaculture / max(smallest, fish) × 100 %
fish_per_person = fish × 1000 kg/t / people
```

`people` ist die Bevölkerung des Bevölkerungsmodells (`population_ages.total`). `smallest` (0,001 t/Jahr) hält
den Anteil bei 0 statt 0/0, wenn ein Land weder Fang noch Aquakultur hat.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `capture`, `aquaculture`, `fish` | t/year |
| `farm_share` | % |
| `fish_per_person` | kg/people/year |

Alle stehen unter dem Abschnittsnamen des Szenarios (`fish.`).
