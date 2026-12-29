# The world model (`scenarios/world_model.toml`): formulas

*German translation: [../de/formeln/weltmodell.md](../de/formeln/weltmodell.md)*

No new relation. Results and limits: [../world_model.md](../world_model.md). Assumptions:
[../assumptions/world_model.md](../assumptions/world_model.md). For country r and year Y:

```
births, deaths aged 0-14: with birth_change(r, Y − 1) and child_death_change(r, Y − 1)
skills(r, Y)         = (skill_level + skill_change · dt) · (1 + education_skills)
output(r, Y)         = tfp · capital^a · (labour · skills)^(1 − a) · damage_factor(warming(Y − 1))
gdp(r, Y)            = gdp_start · output;   co2(r, Y) = gdp · intensity
yield(r, Y)          = yield_trend · heat_factor · irrigation_factor · drought_factor
child_mortality(r, Y) = mortality_start · exp(mortality_income · income_change
                        + mortality_sanitation · (sanitation − sanitation_start) + shift
                        + mortality_income · income_gap) · (1 + education_mortality) · (1 + food_mortality)
child_death_change   = child_mortality / mortality_reference − 1
debt_change(r, Y)    = debt_level · (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
```

`child_mortality` puts the factors of [education_health.md](education_health.md) and
[poverty_health.md](poverty_health.md) together. `food_mortality` is 0 unless switched on
([hunger_mortality.md](hunger_mortality.md)). `mortality_reference` uses a second growth model with the people of
the UN projection, the file values and no damage.

Parts: [education.md](education.md), [economy.md](economy.md), [climate_damage.md](climate_damage.md),
[climate_co2.md](climate_co2.md), [climate_water.md](climate_water.md),
[climate_water_harvest.md](climate_water_harvest.md), [food_market.md](food_market.md),
[food_prices.md](food_prices.md), [poverty.md](poverty.md), [health.md](health.md), [finance.md](finance.md).

**Order in a year:** people, education, economy (and its reference), CO₂ and warming, water, cereals, poverty, health,
debt. Two links would be loops and therefore use the year before: warming → GDP and child mortality → people (also
births, as in [education_health.md](education_health.md)).

**World numbers on the page** (`worldNumbers` in `web/world.js`): sums over the 159 countries; child mortality is
weighted by births, income per person by people, debt by GDP.
