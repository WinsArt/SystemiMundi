# Food balance (`scenarios/food_balance.toml`): formulas

*German translation: [../de/formeln/ernaehrungsbilanz.md](../de/formeln/ernaehrungsbilanz.md)*

The cereal model of [food_cereals.md](food_cereals.md) with the population of the age-group model
([../food_population.md](../food_population.md)), followed by the food balance. The formulas below are
exactly those of the scenario file. Results and limits: [../food_balance.md](../food_balance.md).

For the country `r` and the year `Y`; `m(x)` is the mean of the series `x` over the 10 years before
the first simulated year `S` (S−10 … S−1), from the pack `fao_food_balances_2026` unless noted:
```
P(Y)          = A · yield(Y) / dt                         harvest, t/year (food_cereals.md)
N(Y)          = population_ages.total(Y)                  people (age-group model, same year)
b             = m(production) / m(cereal_production)      balance terms per tonne harvested;
                                                          cereal_production from fao_cereals_2025
M             = trade_factor · (m(imports) − m(exports))  net imports, t/year
supply(Y)     = max(0, P(Y) · b + M)                      cereals available, t/year
food(Y)       = supply(Y) · m(food) / m(domestic_supply)  t/year
feed(Y)       = supply(Y) · m(feed) / m(domestic_supply)  t/year
q(Y)          = food(Y) · 1000 kg/t / N(Y)                cereals as food, kg per person per year
e_c(Y)        = q(Y) · m(food_kcal) / m(food_per_person)  food energy from cereals, kcal/person/day
e(Y)          = e_c(Y) + m(all_food_kcal) − m(food_kcal)  food energy from all foods, kcal/person/day
covered(Y)    = e(Y) / need                               share of the need (1 = exactly the need)
```
`trade_factor` = 1, `need` = 2100 kcal per person and day ([../assumptions/food_balance.md](../assumptions/food_balance.md)).

Why these steps:
- `b` corrects for what the two FAO data sets count differently: the harvest counts rice as paddy,
  the balance as milled rice (about two thirds of the weight); `b` is below 1 in rice countries and
  close to 1 elsewhere.
- FAO's balance is `domestic supply = production + imports − exports − stock variation`, with stock
  variation above 0 when stocks grow. The model leaves stocks unchanged (stock variation 0).
- `m(food_kcal) / m(food_per_person)` is the food energy per kg of the country's cereal food (it
  depends on the mix of wheat, rice, maize …); FAO's population cancels out of the ratio.
- `m(all_food_kcal) − m(food_kcal)` is the food energy of all other foods per person, held fixed.

Written to the world (with the harvest values of the cereal model): `cereals.net_imports`,
`cereals.supply`, `cereals.food`, `cereals.feed` (t/year), `cereals.food_per_person` (kg/people/year),
`cereals.cereal_kcal`, `cereals.kcal` (kcal/people/day), `cereals.need_covered` (1).
