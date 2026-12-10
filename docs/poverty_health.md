# Inequality and health

*German translation: [de/armut_gesundheit.md](de/armut_gesundheit.md)*

A coupled model. The health model ([health.md](health.md)) moves child mortality and life expectancy with the GDP
per person, a mean. But at the same mean income, a country where income is spread more unequally has a poorer
typical household, and more of its children die (Waldmann 1992). In this scenario **the median income of the poverty
model ([poverty.md](poverty.md)) moves child mortality and life expectancy** when inequality changes.

- Scenario: `scenarios/poverty_health.toml` (118 countries, 2024–2050): `poverty_economy.toml` plus the health model
  of `health_economy.toml` and the model file `poverty_health`. "What if" with `spread_factor` of the poverty model
  (inequality), the constants of the growth model and of the health model.
- Data: `wb_pip_2026`, `wdi_health_2026`, `wdi_gdp_2026`, `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`
  (profile `open` only).
- Formulas: [formulas/poverty_health.md](formulas/poverty_health.md). Assumptions:
  [assumptions/poverty_health.md](assumptions/poverty_health.md).

```
systemimundi --data data run --scenario scenarios/poverty_health.toml --set modules.stock_flow.poverty.constants.spread_factor.value=0.8
systemimundi --data data run --scenario scenarios/poverty_health.toml --set modules.stock_flow.poverty.constants.spread_factor.value=1.2
```

## How the coupling is made
The model file `poverty_health` compares the median income of the poverty model with the median it would have at the
same mean income and the spread of 2023:

```
income_gap = ln(median income / median income at the spread of 2023)
```

The scenario adds `income_gap` to the income change of the health model, with the same slopes: −0.617 for the log of
child mortality and +3.34 years of life expectancy per unit of log income. With `spread_factor = 1` the gap is exactly
0 and every value is that of the scenario without the coupling (tested). The GDP channel of the health model stays as
it is; the gap adds only what a different spread changes at the same mean.

## Countries
The 118 countries of the poverty pack (122) that are also in the health pack (133). Left out: Angola, Congo,
Croatia and Nicaragua (no health data).

## Results (10 Dec 2026)
| 118 countries | child deaths 2025–2050 | below $3.00 a day 2050 | Nigeria: child mortality 2050 | South Africa | Brazil | DR Congo | South Africa: life expectancy 2050 |
|---|---|---|---|---|---|---|---|
| inequality as in 2023 | 81.4 million | 782 million | 68.3 ‰ | 24.7 ‰ | 11.8 ‰ | 61.0 ‰ | 70.9 years |
| 20 % less unequal (`spread_factor = 0.8`) | 76.9 million | 609 million | 65.3 ‰ | 21.5 ‰ | 10.6 ‰ | 55.9 ‰ | 71.7 years |
| 20 % more unequal (`spread_factor = 1.2`) | 87.3 million | 1015 million | 72.2 ‰ | 29.2 ‰ | 13.4 ‰ | 67.9 ‰ | 70.0 years |

‰ = deaths before the age of five per 1000 live births.

- **Less inequality saves 4.5 million children** by 2050 at the same economic growth; more inequality costs 6.0
  million.
- **Unequal countries gain most:** in South Africa, Brazil and DR Congo a 20 % smaller spread raises the median income
  by 15 to 25 % and lowers child mortality by 8 to 13 %.

## Limits
- **The slope of the mean is used for the median.** The health model was fitted on GDP per person; the model assumes
  the same slope holds for the income of the typical household. Waldmann (1992) found inequality matters at the same
  mean, but not this exact slope.
- **Inequality does not change by itself:** `spread_factor` is a choice ([poverty.md](poverty.md)).
- **Births and population do not follow** the child mortality here (as in [health_population.md](health_population.md)).
- **Hunger is not a separate path:** the cost of a healthy diet does not reach health.
