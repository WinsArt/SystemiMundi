# Population and food: cereals per person with the engine's own population

*German translation: [de/nahrung_bevoelkerung.md](de/nahrung_bevoelkerung.md)*

The second coupled model ([water_harvest.md](water_harvest.md) is the first). The cereal forecast
([food.md](food.md)) divides the harvest by the number of people. Until now that number came from the
UN series; here it comes from the engine's own age-group population model
([formulas/population_ages.md](formulas/population_ages.md)), which runs in the same scenario and
writes `population_ages.total`. The cereal model reads it:
`people = { variable = "population_ages.total", unit = "people" }` ([model_files.md](model_files.md)).

- Scenario: `scenarios/food_population.toml` (141 countries, 2024–2050); "what if" with
  `--set modules.population_ages.birth_rate_factor=0.8` (also `death_rate_factor`, `migration_factor`).
- Web page: food section, "What if fewer or more people share the harvest?" ([web.md](web.md)).
- Data: `fao_cereals_2025` (profile `open` only), `un_wpp_2024_population`, `un_wpp_2024_ages`.

```
per_person(r, Y) = production(r, Y) · 1000 kg/t / population_ages.total(r, Y)
```
The population model runs first in every year; the harvest does not depend on the population (one
direction only). With all factors 1 the age-group model gives the UN projection exactly, and cereals
per person are bit-identical to `scenarios/food_cereals.toml` (test `food_population.rs`).

## Results (6 Dec 2026)
Cereals per person in 2050, kg per year, with the births of the UN projection multiplied by a factor
(all other factors 1). In 2024 every column is the same as the UN column within 2 kg.

| | Births × 0.8 | UN projection (× 1) | Births × 1.2 |
|---|---|---|---|
| People in the 141 countries, 2050 | 8.21 billion | 8.93 billion | 9.68 billion |
| 141 countries together | 433 | 398 | 367 |
| Egypt | 157 | 142 | 129 |
| Nigeria | 105 | 91 | 81 |
| Pakistan | 237 | 209 | 186 |
| India | 379 | 351 | 327 |
| Germany | 570 | 542 | 516 |

(2024: 369 kg per person for the 141 countries together.)

## What this means
- **Fewer births do not change the harvest, only how many share it.** With a fifth fewer births the
  141 countries would have 0.7 billion fewer people in 2050 and about 9 % more cereals per person.
- **Where the population grows fast, the effect is largest.** Egypt and Nigeria gain about 11 % and
  15 % per person; Germany 5 %.
- **Egypt's cereals per person fall in every column** (192 kg in 2024): the harvest trend does not keep
  up with the population.

## Limits
- **One direction.** The harvest does not act on the population (no hunger, no change in births); such
  a link is disputed and would come only as a selectable view (PLAN.md, rules for the realism mode).
- **Production, not food.** Cereals per person is the harvest divided by the people; trade, feed, seed
  and losses are added by the food balance model ([food_balance.md](food_balance.md)).
- **The factors are "what if"**, not forecasts; the limits of the population model and the cereal
  trends apply ([formulas/population_ages.md](formulas/population_ages.md), [food.md](food.md)).
