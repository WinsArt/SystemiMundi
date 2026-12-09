# Economy and meat: assumptions

*German translation: [../de/annahmen/tierhaltung_wirtschaft.md](../de/annahmen/tierhaltung_wirtschaft.md)*

Every number of `scenarios/food_livestock_economy.toml` that is not already in [economy.md](economy.md)
(growth model) or [livestock.md](livestock.md) (meat, feed), with its source. Formulas:
[../formulas/livestock_economy.md](../formulas/livestock_economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| GDP per person of the meat model | GDP of the growth model / people of the population model, same year | the coupling of this scenario; replaces the straight line of 2014–2023 |
| countries | 108: those of `fao_meat_2026` that are also in `pwt_11_0` | 19 meat countries have no growth data |
| income curve | as fitted to the GDP per person of the World Bank (WDI) | the growth model starts from the GDP of the World Bank too, so curve and income use the same prices (USD 2021 PPP) |
