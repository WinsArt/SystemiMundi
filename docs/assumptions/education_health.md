# Education and health: assumptions

*German translation: [../de/annahmen/bildung_gesundheit.md](../de/annahmen/bildung_gesundheit.md)*

Every number of `models/education_mortality.toml` and `scenarios/education_health.toml` that is not already in
[education.md](education.md), [education_economy.md](education_economy.md), [health.md](health.md) or
[health_population.md](health_population.md), with its source. Formulas:
[../formulas/education_health.md](../formulas/education_health.md).

| Assumption | Value | Source and reason |
|---|---|---|
| child mortality and the schooling of mothers (`mortality_schooling`) | −0.00693 per percentage point (range −0.012 to 0) | UNESCO 2014, EFA Global Monitoring Report 2013/4, from Demographic and Health Surveys: children of mothers with secondary education about half as likely to die before five as those of mothers without; ln(0.5) / 100 percentage points |
| share caused by schooling (`causal_share`) | 0.5 (range 0–1) | the same value as for the births ([education.md](education.md)): studies of school reforms find clear but smaller effects than the gaps between education levels; part of the gap is income and place, which the health model already has |
| measure of schooling | share of the women aged 20–39 with upper secondary schooling | the share the births model already uses; mothers of young children are mostly in this age group |
| middle path | SSP2: the fall of child mortality of 2014–2023 already holds the spread of schooling | only the gap of SSP1 or SSP3 to SSP2 changes child mortality |
| timing | gaps start in 2025 (WIC five years earlier), the deaths change from the year after | as in [education.md](education.md) and [health_population.md](health_population.md) |
| countries | 133, those of `wdi_health_2026` (as `health_population.toml`) | all are in the education pack |

UNESCO (2014): EFA Global Monitoring Report 2013/4. Teaching and learning: Achieving quality for all. Paris.
