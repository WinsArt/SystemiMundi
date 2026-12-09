# Economy and meat (`scenarios/food_livestock_economy.toml`): formulas

*German translation: [../de/formeln/tierhaltung_wirtschaft.md](../de/formeln/tierhaltung_wirtschaft.md)*

The formulas below are exactly those of the scenario file. Results and limits:
[../livestock_economy.md](../livestock_economy.md).

GDP: [economy.md](economy.md). Meat, feed and food: [livestock.md](livestock.md). For the country `r` and
the year `Y`, with `GDP_e(r, Y)` = `economy.gdp` and `P(r, Y)` = `population_ages.total` of the same year:
```
gdp_per_person(r, Y) = GDP_e(r, Y) / P(r, Y)               USD2021PPP/people/year
```
This line replaces the straight line of `livestock_meat`; `meat_per_person`, `feed_factor`, `feed` and
`food` are calculated from it as in [livestock.md](livestock.md). The population model runs first, then the
growth model, then the meat and cereal models. The test recalculates `livestock.gdp_per_person` bit for bit
and checks that the harvest is that of `food_livestock.toml` (`livestock_economy.rs`).
