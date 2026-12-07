# Forests and biodiversity: formulas

*German translation: [../de/formeln/wald.md](../de/formeln/wald.md)*

`models/forest_species.toml`, per country, every year t (dt = 1 year). Model: [../forest.md](../forest.md).
Assumptions: [../assumptions/forest.md](../assumptions/forest.md).

## Learned
```
forest_start = forest of the year before the first                                  (ha)
forest_gain  = slope of the forest over the ten years before the first (least squares)   (ha/year)
forest_ref   = forest of 1993                                                        (ha)
land         = land area of the year before the first                                (ha)
```

## Every year
```
forest_change   = max(−forest_level / dt, min((land − forest_level) / dt,
                      forest_gain × change_factor + planting × land))
forest_level    → max(0, forest_level + forest_change × dt)       (stock; starts at forest_start)
forest          = forest_level + forest_change × dt               (end of the year)
forest_share    = forest / land × 100 %
forest_vs_1993  = forest / forest_ref
species_at_risk = max(0, 1 − exp(z × ln(max(smallest, forest / forest_ref))))
```

`exp(z × ln(x))` is x^z: the species-area relationship S = c × A^z (Arrhenius 1921) gives the share of species
an area keeps when it shrinks to x of its size. `smallest` (0.000001) keeps the logarithm finite if all forest is
lost.

## Written variables
| Variable | Unit |
|---|---|
| `forest` | ha |
| `forest_share` | % |
| `forest_vs_1993`, `species_at_risk` | 1 |

All are under the section name of the scenario (`forest.`).
