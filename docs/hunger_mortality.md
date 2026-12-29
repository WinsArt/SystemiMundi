# Hunger and child mortality

*German translation: [de/hunger_sterblichkeit.md](de/hunger_sterblichkeit.md)*

With less food in a country more children are underweight, and underweight children die more often. The model file
`models/food_mortality.toml` adds this link to the [world model](world_model.md). **It is off by default**
(`food_link = 0`), because its size is uncertain; with 1 the full effect of the two studies is counted.

```
systemimundi --data data run --scenario scenarios/world_model.toml --set modules.stock_flow.cereals.constants.food_link.value=1.0 --set modules.stock_flow.cereals.constants.harvest_factor.value=0.8
```

Formulas: [formulas/hunger_mortality.md](formulas/hunger_mortality.md). Assumptions:
[assumptions/hunger_mortality.md](assumptions/hunger_mortality.md). On the page: the sliders "Harvest everywhere" and
"Hunger raises child mortality" of the globe.

## Results (30 Dec 2026)
Child deaths of the 159 countries, with the harvest of every country and every year as a share of its trend:

| Harvest | `food_link` | child deaths 2025 | child mortality 2025 | child deaths 2025–2050 |
|---|---|---|---|---|
| as the trend | 0 | 4.815 m | 36.45 ‰ | 98.56 m |
| as the trend | 1 | 4.816 m | 36.46 ‰ | 98.53 m |
| 10 % less | 1 | 4.855 m | 36.76 ‰ | 98.99 m |
| 20 % less | 1 | 4.909 m | 37.17 ‰ | 100.03 m |
| 20 % less | 2 | 5.006 m | 37.90 ‰ | 101.53 m |
| 30 % less | 1 | 4.965 m | 37.59 ‰ | 101.11 m |

- **With the harvests of the trend the link changes almost nothing:** the world market has enough grain, so the food per
  person stays as it was.
- **The effect is small:** 100 kcal less per person and day raise child mortality by 0.6 %. The world as a whole has
  more food than it needs; the hardest hit countries reach 4 to 6 %.

## Check against data
`tools/check_food_mortality.py` compares the size with the project's own data (174 countries, 2010–2024), with income and
sanitation held fixed. 100 kcal more go with this change of child mortality:

| Comparison | Change | 95 % range |
|---|---|---|
| this link | −0.6 % | −1.6 % to −0.1 % (food effect only) |
| within countries | −1.2 % | −3.0 % to +0.5 % |
| within countries, without the common trend of the years | −0.3 % | −1.7 % to +1.1 % |

The data fit the size of the link but cannot prove it: 0 is inside both ranges. Between countries the data say
nothing usable: over all countries more food goes with fewer deaths, among those below 2700 kcal with more.

## Limits
- **No famines.** The food is the mean of a country and a year. In a famine the poorest lose most, and many adults die
  too; the real toll is then far higher.
- **Only cereals change.** Other foods per person stay as in the calibration years, and the poor do not pay more when the
  grain price rises.
- Underweight children differ from others in more than food (poverty, illness). The hazard ratios hold little of that
  fixed, so they may overstate the effect.
