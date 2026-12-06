# Education and population: assumptions

*German translation: [../de/annahmen/bildung.md](../de/annahmen/bildung.md)*

Every number of `models/education_births.toml` and `scenarios/education_population.toml`, with its source.
Formulas: [../formulas/education.md](../formulas/education.md).

| Assumption | Value | Source and reason |
|---|---|---|
| education of the women by age and level, three paths | per country and year 2020–2100, SSP1, SSP2, SSP3 | Wittgenstein Centre Population and Human Capital Projections 2023, V15 (KC et al. 2024, IIASA Working Paper WP-24-003; pack `wic_education_2023`); SSP2 = schooling keeps spreading as it did, SSP1 = faster, SSP3 = the share of children going to school stays |
| births per woman by age and education level | those of SSP2 in 2020–2025, kept for every year | same source; in the index only the education changes; that births fall within every level is in the UN projection |
| the UN projection follows the middle path | `education_path = 0` leaves the UN births | the UN World Population Prospects 2024 expect schooling to keep spreading, like SSP2; the two projections are close but not the same |
| education path (`education_path`) | 0, range −1 (SSP3) to 1 (SSP1) | scenario choice; values between mix the gaps |
| start of the paths | 2025: the gap of a year is that of the Wittgenstein Centre five years earlier | the Wittgenstein scenarios part in 2020 (base year); a simulation from 2025 starts from the UN projection, so the faster or stalled path can start only then |
| share caused by schooling (`causal_share`) | 0.5, range 0–1 | studies of school reforms find an effect of schooling on births, but less than the difference between education levels: Osili and Long 2008 (J. Dev. Econ. 87, 57–75; Nigeria, free primary schooling: one year about 0.26 fewer births before age 25), Breierova and Duflo 2004 (NBER WP 10513; Indonesia, school building: earlier marriage and births fall), Monstad, Propper and Salvanes 2008 (Scand. J. Econ. 110, 827–852; Norway, longer compulsory schooling: births later, about as many in the end); the Wittgenstein Centre counts the whole difference (1); the middle |
| births follow the index | births × (index of the path / index of SSP2), scaled by the causal share | the index is children per woman; the births of a year are taken to change by the same share |
| women aged 20–39, upper secondary or more | shown on the page and in the results | the ages with most births; upper secondary (WIC levels e5 and e6) is the level used most in studies of fertility and education |
| countries | 200 of the Wittgenstein Centre | the UN data cover a few more small areas; they are not in this scenario |
