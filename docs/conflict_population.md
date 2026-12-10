# Refugees and population: flight beyond the trend moves people

*German translation: [de/konflikt_bevoelkerung.md](de/konflikt_bevoelkerung.md)*

A coupled model. The conflict model ([conflict.md](conflict.md)) counts refugees and asylum-seekers, but did not
move them: peace in Ukraine did not give Ukraine more people. In this scenario **people who flee or return beyond the
flight and returns of 2015–2024 change the net migration of the population model**: the country of origin has fewer
or more people, the host countries the opposite.

- Scenario: `scenarios/conflict_population.toml` (237 countries, 2025–2050): `conflict_displacement.toml` plus the
  model file `conflict_migration` and the new option `migration_change` of the age-group model
  ([formulas/population_ages.md](formulas/population_ages.md)). "What if" with `war_factor`, `other_factor` and
  `return_factor` of the conflict model and the factors of the population model.
- Data: `unhcr_displacement_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages` (UNHCR and UCDP data: profile
  `open` only).
- Formulas: [formulas/conflict_population.md](formulas/conflict_population.md). Assumptions:
  [assumptions/conflict_population.md](assumptions/conflict_population.md).

```
systemimundi --data data run --scenario scenarios/conflict_population.toml --set modules.stock_flow.conflict.constants.war_factor.value=0
systemimundi --data data run --scenario scenarios/conflict_population.toml --set modules.stock_flow.conflict.constants.war_factor.value=0 --set modules.stock_flow.conflict.constants.return_factor.value=2
```

## How the coupling is made
The net migration of the UN projection already holds people fleeing and returning. To count no one twice, the model
file `conflict_migration` follows a **reference** with the flight and returns of 2015–2024 next to the refugees of
the scenario and gives only the net migration of the **difference**:

```
leaving extra   = (flight − returns) − (flight − returns on the reference)        per country of origin
arriving extra  = share of the country of all refugees hosted in 2024 × sum of leaving extra
migration change = arriving extra − leaving extra                                   people per year
```

The population model adds the change of the year before to its net migration (the conflict model reads the people
of the same year), shared by the age groups as the people of the country. With all factors 1 the change is exactly 0
and every value is that of `conflict_displacement.toml` bit for bit.

## Results (10 Dec 2026)
| 2050 | people abroad | Ukraine | Syria | Sudan | Germany | Türkiye | world |
|---|---|---|---|---|---|---|---|
| **flight and returns as in 2015–2024** (= UN projection) | **77.6 M** | **31.8 M** | **38.0 M** | **85.9 M** | **78.2 M** | **91.2 M** | **9.685 bn** |
| peace in the countries at war (`war_factor = 0`) | 39.3 M | 40.5 M | 46.1 M | 90.5 M | 75.4 M | 88.6 M | 9.687 bn |
| peace and twice the returns (`return_factor = 2`) | 24.6 M | 41.6 M | 48.0 M | 91.0 M | 74.3 M | 87.6 M | 9.688 bn |
| wars twice as violent (`war_factor = 2`) | 115.9 M | 23.2 M | 29.8 M | 81.3 M | 80.9 M | 93.8 M | 9.683 bn |

- **Peace keeps millions at home.** Without new flight from the countries at war, Ukraine has 8.7 million more
  people in 2050, Syria 8.1 million and Sudan 4.6 million; together with their children.
- **Host countries have fewer people:** the USA, Iran and Germany each take about 3 to 3.5 million fewer
  refugees by 2050.
- **The world changes little.** People move; the world population changes only by the different births and deaths
  where they live, and because some hosts and origins are outside the UNHCR figures.

## Limits
- **The UN projection is the reference.** The model assumes the UN net migration holds the flight and returns of
  2015–2024 going on. Where the UN expect a different future (for example returns to Ukraine after the war), the
  change is measured against a reference the UN do not use.
- **Hosts keep their share** of 2024; refugees from a new war do not go to the neighbours.
- **Refugees are shared by age like the whole country;** in reality many are young adults and children.
- **People displaced inside their own country** are not counted ([conflict.md](conflict.md)).
