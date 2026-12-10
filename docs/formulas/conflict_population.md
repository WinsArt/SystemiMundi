# Refugees and population (`scenarios/conflict_population.toml`): formulas

*German translation: [../de/formeln/konflikt_bevoelkerung.md](../de/formeln/konflikt_bevoelkerung.md)*

`models/conflict_migration.toml`, per country, every year (dt = 1 year), after `models/conflict_displacement.toml` in
the same model. Results and limits: [../conflict_population.md](../conflict_population.md). Assumptions:
[../assumptions/conflict_population.md](../assumptions/conflict_population.md).

Refugees of the scenario: [conflict.md](conflict.md) (`flight`, `returns`, `new_flight`, `return_rate`,
`abroad_start`, `hosted_start`).

## Reference (flight and returns of 2015–2024)
```
flight_reference       = new_flight                                         (people/year)
returns_reference      = return_rate · abroad_reference_level               (people/year)
abroad_reference_level → abroad_reference_level + flight_reference − returns_reference   (stock; starts at abroad_start, ≥ 0)
```

## Net migration of the difference
```
leaving_extra    = (flight − returns) − (flight_reference − returns_reference)       (people/year)
arriving_extra   = hosted_start / total(abroad_start) · total(leaving_extra)         (people/year)
migration_change = arriving_extra − leaving_extra                                    (people/year)
```
With `war_factor = other_factor = return_factor = 1` and `risk_factor = 1` both stocks are equal and
`migration_change` is exactly 0.

## Coupling to the population model
The age-group model (option `migration_change = "conflict.migration_change"`, [population_ages.md](population_ages.md)):
```
net_migration_g(r, Y) = migration_factor · net_migration_g,UN(r, Y) + migration_change(r, Y−1) · population_g(r, Y−1) / population(r, Y−1)
```

## Written variables
| Variable | Unit |
|---|---|
| `conflict.migration_change` | people/year |
