# Refugees and population: assumptions

*German translation: [../de/annahmen/konflikt_bevoelkerung.md](../de/annahmen/konflikt_bevoelkerung.md)*

Every number of `models/conflict_migration.toml` and `scenarios/conflict_population.toml` that is not already in
[conflict.md](conflict.md), with its source. Formulas: [../formulas/conflict_population.md](../formulas/conflict_population.md).

| Assumption | Value | Source and reason |
|---|---|---|
| reference | flight and returns of 2015–2024 going on (all factors 1) | the net migration of the UN projection already holds people fleeing and returning; only the difference to the reference is added, so no one is counted twice |
| where extra refugees go | to the host countries by their share of all refugees hosted in 2024 | as `hosted` of the conflict model; UNHCR 2024 |
| age of refugees | shared by age like the people of the country | the UN publish no migration by age; refugees are often younger, so the change of births is likely understated |
| timing | the change of the year before | the conflict model reads the people of the same year; in the first year the change is 0 |
| countries | 237, the region set `countries` (as `conflict_displacement.toml`) | every country of the UNHCR figures |
