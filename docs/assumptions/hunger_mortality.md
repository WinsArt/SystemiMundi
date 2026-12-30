# Hunger and child mortality: assumptions

*German translation: [../de/annahmen/hunger_sterblichkeit.md](../de/annahmen/hunger_sterblichkeit.md)*

Every number of `models/food_mortality.toml`. Formulas: [../formulas/hunger_mortality.md](../formulas/hunger_mortality.md).

| Assumption | Value | Source and reason |
|---|---|---|
| how much is counted (`food_link`) | 0 (range 0–2) | scenario choice: off, because no study measures the whole path from food to deaths |
| food on underweight (`underweight_kcal`) | −0.0044 percentage points per kcal (range −0.0082 to −0.0006) | [Smith and Haddad 2014](https://susana.org/_resources/documents/default/3-2128-7-1420725262.pdf), IDS Working Paper 441, Table 8: underweight, country fixed effects, 532 surveys in 117 developing countries, 1970–2012, t = −2.27; the range is the 95 % interval from it |
| underweight on mortality (`mortality_underweight`) | 0.0214 per percentage point (range 0.018–0.029) | calculated from [Olofin et al. 2013](https://doi.org/10.1371/journal.pone.0064636), PLoS ONE 8(5): e64636: ten studies, 53,809 children, 1,315 deaths, hazard ratios 1.52 (mild), 2.63 (moderate), 9.40 (severe underweight); the normal distribution of width 1 is an own assumption; the range covers their confidence intervals and 5 to 40 % underweight |
| deaths after the first week (`later_deaths`) | 0.65 (range 0.5–0.8) | the studies begin at one week. [WHO](https://www.who.int/news-room/fact-sheets/detail/children-reducing-mortality): 47 % of the deaths under five in the first month; three quarters of these in the first week ([WHO Africa](https://www.afro.who.int/pt/node/576)); own calculation 1 − 0.47 × 0.75 |
| enough food (`enough_kcal`) | 2940 kcal (range 2500–3400) | Smith and Haddad 2014, Table 4: target level; own assumption that more has no effect |
| nothing counted twice | | the food per person of the world model does not depend on income, only on harvest, people and world market; the study holds water, sanitation and girls' schooling fixed, but not income |
| lag | none | food acts in the same year; the study compares surveys years apart, so a single bad year may do less |
