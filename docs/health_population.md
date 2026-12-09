# Health and population: child mortality changes the deaths of children

*German translation: [de/gesundheit_bevoelkerung.md](de/gesundheit_bevoelkerung.md)*

A coupled model with a feedback loop. The health model ([health.md](health.md)) calculates under-five
mortality from income and basic sanitation, but until now the population model kept the deaths of the UN
projection. In this scenario **the change of child mortality changes the deaths aged 0–14** of the
population model; the population in turn gives the births to the health model and the workers to the growth
model.

- Scenario: `scenarios/health_population.toml` (133 countries, 2024–2050). "What if" with
  `sanitation_factor` of the health model, the constants of the growth model (`tfp_extra` …) and the factors
  of the population model.
- Data: as [health.md](health.md).
- Formulas: [formulas/health_population.md](formulas/health_population.md). Assumptions:
  [assumptions/health_population.md](assumptions/health_population.md).

```
systemimundi --data data run --scenario scenarios/health_population.toml --set modules.stock_flow.health.constants.sanitation_factor.value=3
```

## Against a reference path, so nothing counts twice
The UN projection already expects child mortality to fall. If the deaths followed the health model directly,
that fall would be counted twice, and the result would mix two different models. So the scenario counts only
**what it changes**: it calculates the child mortality twice,

- on the **scenario path**: with the GDP per person of the growth model (which reads the simulated
  population) and sanitation spreading at `sanitation_factor`;
- on the **reference path**: with the GDP per person of a second, unchanged growth model that reads the UN
  population, and sanitation spreading as in 2014–2023.

The deaths aged 0–14 are multiplied by `child_mortality / mortality_reference`. With the file values both
are the same calculation, the ratio is exactly 1 and the population is the UN projection bit for bit (test
`health_population.rs`). Every "what if" moves the population away from the UN projection only by what it
changes.

**One year later.** The health model needs the births of the year, the growth model the people of the year.
So the population model reads the change of the **year before**; in 2024 nothing changes yet. In System
Dynamics terms this is a delay that breaks the loop.

## Results (9 Dec 2026)
| 133 countries | children dead before 5, 2024–2050 | people 2050 |
|---|---|---|
| file values (= UN projection) | 89.9 million | 8.969 billion |
| sanitation spreads 3 × as fast | 79.5 million | 8.985 billion |
| sanitation as in 2023 (`sanitation_factor = 0`) | 103.4 million | 8.950 billion |
| productivity +0.5 %/year (`tfp_extra = 0.005`) | 85.6 million | 8.975 billion |
| productivity −0.5 %/year | 94.5 million | 8.963 billion |

With sanitation spreading three times as fast, 10.4 million fewer children die before five, and in 2050
there are 16 million more people (also the deaths aged 5–14 fall, and the first of the children who
survived have children themselves). The largest gain is in Nigeria (361 → 368 million).

The loop also works the other way. In Malawi sanitation reaches 100 % on both paths by 2050, so its advantage
is gone then; but the 145,000 more people of 2050 share the GDP, and the GDP per person is a little lower
(3,457 instead of 3,462 dollars: more people, the same workers until they turn 15). In 2050 its child mortality
is 0.1 % above the reference path. The effect is small, but it is the loop at work.

## Limits
- Only children: life expectancy does not yet change the deaths of adults.
- Deaths aged 5–14 change in the same proportion as under-five mortality; 83 % of the deaths aged 0–14
  happen before five.
- Fewer child deaths do not lower the births (parents having fewer children when more survive, part of the
  demographic transition): the UN fertility of the projection stays.
- As [health.md](health.md): differences between countries, not causes.
