# Health and population: assumptions

*German translation: [../de/annahmen/gesundheit_bevoelkerung.md](../de/annahmen/gesundheit_bevoelkerung.md)*

Every assumption of `scenarios/health_population.toml` that is not already in [health.md](health.md) or
[economy.md](economy.md). The coupling adds no new number. Formulas:
[../formulas/health_population.md](../formulas/health_population.md).

| Assumption | Value | Source and reason |
|---|---|---|
| what changes the deaths | the ratio of child mortality on the scenario path to the reference path | the UN projection already holds a fall of child mortality; only the change of the scenario is counted, so nothing is counted twice and the file values give the UN projection |
| reference path | growth model with the UN population and the file values; sanitation as in 2014–2023 | the path the UN projection stands for as far as the health model can tell |
| which deaths | all deaths aged 0–14, in the same proportion as under-five mortality | most deaths aged 0–14 happen before five: in 2024 the 133 countries had 4.39 million deaths under five (health model, UN IGME rates) and 5.27 million aged 0–14 (UN WPP), 83 %; the population model has no smaller age group |
| delay | one year | the health and growth models read births and people of the same year; reading the year before breaks the loop |
| births | unchanged | a fall of fertility after child mortality falls is part of the UN projection, not of this coupling |
