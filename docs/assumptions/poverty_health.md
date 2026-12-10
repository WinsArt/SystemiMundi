# Inequality and health: assumptions

*German translation: [../de/annahmen/armut_gesundheit.md](../de/annahmen/armut_gesundheit.md)*

Every number of `models/poverty_health.toml` and `scenarios/poverty_health.toml` that is not already in
[poverty.md](poverty.md) or [health.md](health.md), with its source. Formulas:
[../formulas/poverty_health.md](../formulas/poverty_health.md).

| Assumption | Value | Source and reason |
|---|---|---|
| channel | the median income against the median at the spread of 2023 | Waldmann 1992 (Quarterly Journal of Economics 107, 1283–1302): at the same mean income, infant mortality is higher where the rich hold a larger share of income |
| slope | the income slopes of the health model (−0.617 for the log of child mortality, +3.34 years of life expectancy per unit of log income) | no separate estimate for the median; the slope of the mean is the nearest fitted value (docs/assumptions/health.md) |
| spread at the start | `wb_pip_2026`, series `income_spread`, 2023 | as `spread_start` of `poverty_income` |
| countries | 118: those of `wb_pip_2026` that are also in `wdi_health_2026` | Angola, Congo, Croatia and Nicaragua have no health data |
