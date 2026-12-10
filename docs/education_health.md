# Education and health: schooling of mothers changes child mortality

*German translation: [de/bildung_gesundheit.md](de/bildung_gesundheit.md)*

A coupled model. The education path of the Wittgenstein Centre already changes the births
([education.md](education.md)) and the skills of workers ([education_economy.md](education_economy.md)). In this
scenario it **also changes under-five mortality**, and child mortality changes the deaths aged 0–14 of the
population model as in [health_population.md](health_population.md). So schooling acts on children in three ways:
fewer births, more income (which lowers mortality in the health model), and mothers who know more about health.

- Scenario: `scenarios/education_health.toml` (133 countries, 2024–2050): `health_population.toml` plus the model
  files `education_births`, `education_skills` and `education_mortality`. "What if" with `education_path`
  (1 = SSP1, faster schooling; −1 = SSP3, stalled), `causal_share`, `mortality_schooling` and the constants of the
  health and growth models.
- Data: `wic_education_2023`, `wdi_health_2026`, `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`;
  `wdi_gdp_2026` (profile `open` only).
- Formulas: [formulas/education_health.md](formulas/education_health.md). Assumptions:
  [assumptions/education_health.md](assumptions/education_health.md).

```
systemimundi --data data run --scenario scenarios/education_health.toml --set modules.stock_flow.education.constants.education_path.value=1
systemimundi --data data run --scenario scenarios/education_health.toml --set modules.stock_flow.education.constants.education_path.value=-1
```

## How the coupling is made
Children of mothers with secondary schooling die before the age of five about half as often as those of mothers
without schooling (UNESCO 2014, from household surveys). Part of that gap comes from income and place, which the
health model already has; as for the births, only `causal_share` (0.5) of it is taken as caused by schooling:

```
change of child mortality = exp(0.5 × ln(0.5)/100 × (women with upper secondary on the path − on SSP2)) − 1
```

with the share of women aged 20–39 with upper secondary schooling in percentage points. The health model carries on
the fall of child mortality of 2014–2023, about the middle path SSP2, so on the middle path the change is exactly 0
and the scenario is `health_population.toml` bit for bit. The faster or stalled path starts in 2025 as in
[education.md](education.md), so child mortality changes from 2026. The reference path of `health_deaths` does not
have the change, so it reaches the deaths aged 0–14.

## Results (10 Dec 2026)
| 133 countries | under-five mortality 2050 (per 1000 births) | children dying 2024–2050 | people 2050 | Niger 2050 |
|---|---|---|---|---|
| **middle path SSP2** (= `health_population.toml`) | **21.4** | **89.9 million** | **8.969 billion** | **43.8** |
| faster schooling SSP1 (`education_path = 1`) | 18.6 | 81.2 million | 8.907 billion | 34.6 |
| SSP1 without the mortality link (`mortality_schooling = 0`) | 19.8 | 84.7 million | 8.902 billion | 38.4 |
| SSP1, all of the gap caused by schooling (`causal_share = 1`) | 17.0 | 75.5 million | 8.842 billion | 30.6 |
| stalled schooling SSP3 (`education_path = -1`) | 23.2 | 93.4 million | 9.009 billion | 48.1 |

Under-five mortality of the world weighted by births.

- **Faster schooling saves 8.7 million children by 2050.** 5.2 million come from fewer births and more income,
  3.5 million from the mortality link of this scenario.
- **More children survive, but fewer are born.** With SSP1 there are 62 million fewer people in 2050; without the
  mortality link 67 million fewer.
- **Stalled schooling costs 3.5 million children**; in Niger 48 instead of 44 of 1000 children die before five.

## Limits
- **Not all of the gap is caused by schooling.** Mothers with more schooling are also richer and live in towns; the
  share taken as caused (0.5) is an assumption, the same as for the births. Studies of school reforms find clear
  but smaller effects than the gaps between education levels.
- **One effect for all countries.** The effect of a mother's schooling is larger where mortality is high; the model
  uses one value per percentage point.
- **Only young women's upper secondary schooling.** Primary schooling also lowers child mortality; it changes
  little between the paths by 2050.
- **Adults:** education does not change the deaths of adults or life expectancy yet.
