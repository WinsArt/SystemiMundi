# Hunger and child mortality: formulas

*German translation: [../de/formeln/hunger_sterblichkeit.md](../de/formeln/hunger_sterblichkeit.md)*

```
underweight_change = underweight_kcal · (min(kcal, enough_kcal) − min(all_kcal_mean, enough_kcal))
food_mortality     = exp(food_link · mortality_underweight · later_deaths · underweight_change) − 1
child_mortality    = child_mortality without this link · (1 + food_mortality)
```

`kcal`: food energy per person and day of the year. `all_kcal_mean`: its mean of the ten years before the first, on which
the child mortality at the start rests. With `food_link = 0` the change is exactly 0.

**`mortality_underweight`** (`tools/check_food_mortality.py`): the weights of children for their age follow a normal
distribution N(m, 1) in standard deviations; m is set so that 17.6 % lie below −2 (underweight). With the density φ, the
distribution Φ and the hazard ratios h₁ = 1.52, h₂ = 2.63, h₃ = 9.40 of the classes below −1, −2 and −3:

```
mortality = (1 − Φ(−1−m)) + h₁ · (Φ(−1−m) − Φ(−2−m)) + h₂ · (Φ(−2−m) − Φ(−3−m)) + h₃ · Φ(−3−m)
slope     = φ(−1−m) · (h₁ − 1) + φ(−2−m) · (h₂ − h₁) + φ(−3−m) · (h₃ − h₂)
mortality_underweight = slope / mortality / φ(−2−m) / 100 = 0.0214 per percentage point
```

**Example:** 100 kcal less below 2940 kcal: 0.44 points more underweight children,
exp(0.0214 · 0.65 · 0.44) − 1 = 0.6 % higher child mortality.
