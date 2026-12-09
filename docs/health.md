# Health: child mortality and life expectancy with income and sanitation

*German translation: [de/gesundheit.md](de/gesundheit.md)*

The tenth coupled model. It asks: **how many children survive, and how long do people live, when
countries get richer and more people have basic sanitation?** Under-five mortality and life expectancy
differ hugely between countries: in 2023 about 117 of 1000 children died before the age of five in Nigeria
and 4 in Germany. Across 133 countries, income and basic sanitation (toilets that keep human waste away from
people) explain 85 % of the differences in child mortality and 83 % of those in life expectancy. Here each
country moves with the change of its income (from the growth model, [economy.md](economy.md)) and of its
sanitation.

- Scenario: `scenarios/health_economy.toml` (133 countries, 2024–2050): the growth model and the model file
  `models/health_mortality.toml`. "What if" with
  `--set modules.stock_flow.health.constants.sanitation_factor.value=3` (sanitation spreads three times as fast
  as in 2014–2023), `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005` (faster growth) and all
  values of the growth and population models.
- Web page: section "Population", the part "What if? Health" ([web.md](web.md)).
- Data: `wdi_health_2026` (World Bank WDI: UN IGME, UN WPP, WHO/UNICEF JMP) with the packs of the growth model
  ([data.md](data.md)); profile `open` only.
- Formulas: [formulas/health.md](formulas/health.md). Assumptions: [assumptions/health.md](assumptions/health.md).

```
systemimundi --data data run --scenario scenarios/health_economy.toml --set modules.stock_flow.health.constants.sanitation_factor.value=3
```

## The model
```
ln(under-five mortality) = level of 2023 − 0.617 × change of ln(GDP per person) − 0.0129 × change of sanitation (points) − 0.0074 × years
life expectancy          = level of 2023 + 3.34 × change of ln(GDP per person) + 0.134 × change of sanitation (points) + 0.106 × years
```
The numbers are fitted over 133 countries (means of 2014–2023, least squares): 10 % more income goes with
about 6 % lower child mortality and 0.3 more years of life; 10 percentage points more people with basic
sanitation go with 12 % lower child mortality and 1.3 more years at the same income. What income and
sanitation did not explain in 2014–2023 (better medicine, vaccines, health care; for life expectancy also
Covid-19) goes on as a yearly shift. Basic sanitation spreads by the same percentage points a year as in
2014–2023, up to 100 %; the slider multiplies that speed. Child deaths = mortality × births of the
population model.

## Results (6 Dec 2026)
| 133 countries | child mortality 2050 (per 1000 births) | child deaths 2024–2050 | life expectancy 2050 | Nigeria | Niger | Ethiopia | India |
|---|---|---|---|---|---|---|---|
| 2024 | 36 | | 73.8 years | 115 | 110 | 50 | 26 |
| file values | 21 | 89.9 million | 78.6 | 68 | 44 | 23 | 11 |
| sanitation stays as in 2023, `sanitation_factor = 0` | 27 | 103.6 million | 76.9 | 99 | 51 | 26 | 14 |
| sanitation three times as fast, `sanitation_factor = 3` | 19 | 79.3 million | 79.2 | 50 | 33 | 19 | 11 |
| faster growth, `tfp_extra = 0.005` | 19 | 85.5 million | 79.2 | 61 | 38 | 21 | 10 |
| slower growth, `tfp_extra = −0.005` | 24 | 94.5 million | 78.0 | 77 | 50 | 26 | 12 |

Life expectancy and child mortality weighted by people and births. Spreading sanitation three times as fast
would save about 11 million children by 2050, more than half a percentage point of faster economic growth (4
million). The UN expects the world's life expectancy to rise from 73.3 years in 2024 to about 77.4 in 2054
(World Population Prospects 2024); the model gives 78.6 already in 2050 for these 133 countries, so it is
somewhat more hopeful than the UN.

## Limits
- **Differences between countries, not causes.** The fit shows how income and sanitation go together with
  health across countries; part of it is other things that come with them (schooling of mothers, clinics,
  vaccines, clean water, food). The yearly shift carries on the progress of 2014–2023.
- **Feedback to the population for children only.** In `health_population.toml` the change of child
  mortality against a reference path changes the deaths aged 0–14 ([health_population.md](health_population.md));
  life expectancy does not yet change the deaths of adults.
- **Drinking water is in the data but not in the model:** it rises together with sanitation and income, and
  the fit cannot separate it.
- **No heat, epidemics or wars**; no limit to life expectancy (by 2050 still far from one).
