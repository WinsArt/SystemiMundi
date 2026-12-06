# Food balance: assumptions

*German translation: [../de/annahmen/ernaehrungsbilanz.md](../de/annahmen/ernaehrungsbilanz.md)*

Model: [../food_balance.md](../food_balance.md), formulas:
[../formulas/food_balance.md](../formulas/food_balance.md). The assumptions of the cereal model
([food_cereals.md](food_cereals.md)) and of the population model ([population.md](population.md))
apply unchanged.

| Choice | Value | Why |
|---|---|---|
| `need`, food energy needed | 2100 kcal per person and day, range 1800–2500 | planning figure for a whole population in WHO, UNHCR, IFRC, WFP (2004): *Food and nutritional needs in emergencies*. FAO's minimum dietary energy requirements of countries are lower (about 1700–2000), the mean need of an active adult higher |
| `trade_factor` | 1, range 0–2 | scenario choice: 1 = net imports as in 2014–2023, 0 = no cereal trade |
| net imports | mean of 2014–2023, the same in every year | trade depends on prices, money and politics, which are not modelled; the mean of ten years evens out single years |
| stocks | unchanged (stock variation 0) | over many years stocks cannot grow or shrink without end |
| uses | food, feed and the rest the same shares of the supply as in 2014–2023 | the simplest choice; diets and feeding change slowly |
| other foods | food energy per person as in 2014–2023 | only cereals are modelled; they give about half of the world's food energy |
| energy per kg | kcal per kg of cereal food as in 2014–2023 | depends on the mix of cereals, which changes slowly |
| balance terms | balance production / harvest, mean of 2014–2023 | the two FAO data sets count rice differently (milled vs. paddy) |
| exports where FAO has none | 0, where the balance closes without them (to within 2000 t) | 37 country-years; otherwise left empty, and the country is left out if it falls in 2014–2023 (`tools/make_fao_fbs_pack.py`) |
| supply vs. intake | FAO's food supply is used as it is | it is food available at retail level, including what households waste |
