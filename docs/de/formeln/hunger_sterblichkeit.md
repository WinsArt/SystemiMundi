# Hunger und Kindersterblichkeit: Formeln

*Englisches Original: [../../formulas/hunger_mortality.md](../../formulas/hunger_mortality.md)*

```
underweight_change = underweight_kcal · (min(kcal, enough_kcal) − min(all_kcal_mean, enough_kcal))
food_mortality     = exp(food_link · mortality_underweight · later_deaths · underweight_change) − 1
child_mortality    = child_mortality ohne diese Verbindung · (1 + food_mortality)
```

`kcal`: Nahrungsenergie je Person und Tag des Jahres. `all_kcal_mean`: ihr Mittel der zehn Jahre vor dem ersten, auf dem
die Kindersterblichkeit am Anfang beruht. Mit `food_link = 0` ist die Änderung genau 0.

**`mortality_underweight`** (`tools/check_food_mortality.py`): Das Gewicht der Kinder für ihr Alter folgt einer
Normalverteilung N(m, 1) in Standardabweichungen; m ist so gewählt, dass 17,6 % unter −2 liegen (Untergewicht). Mit der
Dichte φ, der Verteilung Φ und den Sterberisiken h₁ = 1,52, h₂ = 2,63, h₃ = 9,40 der Klassen unter −1, −2 und −3:

```
mortality = (1 − Φ(−1−m)) + h₁ · (Φ(−1−m) − Φ(−2−m)) + h₂ · (Φ(−2−m) − Φ(−3−m)) + h₃ · Φ(−3−m)
slope     = φ(−1−m) · (h₁ − 1) + φ(−2−m) · (h₂ − h₁) + φ(−3−m) · (h₃ − h₂)
mortality_underweight = slope / mortality / φ(−2−m) / 100 = 0,0214 je Prozentpunkt
```

**Beispiel:** 100 kcal weniger unterhalb von 2940 kcal: 0,44 Punkte mehr untergewichtige Kinder,
exp(0,0214 · 0,65 · 0,44) − 1 = 0,6 % höhere Kindersterblichkeit.
