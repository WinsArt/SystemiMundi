# Fisheries and aquaculture: formulas

*German translation: [../de/formeln/fischerei.md](../de/formeln/fischerei.md)*

`models/fish_production.toml`, per country, every year t (dt = 1 year). Model: [../fishery.md](../fishery.md).
Assumptions: [../assumptions/fishery.md](../assumptions/fishery.md).

## Learned
```
capture_start = wild catch of the year before the first                                    (t/year)
farm_start    = aquaculture of the year before the first                                   (t/year)
farm_gain     = slope of aquaculture over the ten years before the first (least squares)   (t/year/year)
```

## Every year
```
farm_change     = max(−farm_level / dt, farm_gain × farm_factor)
farm_level      → max(0, farm_level + farm_change × dt)          (stock; starts at farm_start)
capture         = capture_start × catch_factor
aquaculture     = farm_level + farm_change × dt                  (end of the year)
fish            = capture + aquaculture
farm_share      = aquaculture / max(smallest, fish) × 100 %
fish_per_person = fish × 1000 kg/t / people
```

`people` is the population of the population model (`population_ages.total`). `smallest` (0.001 t/year) keeps
the share at 0 instead of 0/0 when a country has neither catch nor aquaculture.

## Written variables
| Variable | Unit |
|---|---|
| `capture`, `aquaculture`, `fish` | t/year |
| `farm_share` | % |
| `fish_per_person` | kg/people/year |

All are under the section name of the scenario (`fish.`).
