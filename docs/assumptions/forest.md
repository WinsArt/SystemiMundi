# Forests and biodiversity: assumptions

*German translation: [../de/annahmen/wald.md](../de/annahmen/wald.md)*

Every number of `models/forest_species.toml`, `scenarios/forest_species.toml` and
`scenarios/forest_backtest.toml`, with its source. Formulas: [../formulas/forest.md](../formulas/forest.md).

| Assumption | Value | Source and reason |
|---|---|---|
| forest and land area | per country | FAO via World Bank WDI (AG.LND.FRST.K2, AG.LND.TOTL.K2), FAO definition of forest |
| yearly change of the forest | per country: slope of the ten years before the first | carried on unchanged; FAO fills the years between its five-yearly assessments with straight lines |
| change factor (`change_factor`) | 1 (range −1 to 2) | scenario choice; 0 = the forest stays, −1 = the change turns around |
| planting (`planting`) | 0 (range 0–1 % of the land a year) | scenario choice |
| exponent of the species-area relationship (`z`) | 0.25 (range 0.15–0.35) | Arrhenius (1921); values of 0.15–0.35 are common for areas within a continent, 0.25 is the usual middle value |
| reference year | 1993 | the first year with forest values for all 201 countries (the former Soviet Union from 1992, Ethiopia and Eritrea from 1993) |
| smallest forest share (`smallest`) | 0.000001 | definition: keeps the logarithm finite |
| 100 % (`hundred`) | 100 % | definition: a share of 1 is 100 % |
| countries | 201 | forest above 0 in 1993 and forest and land in every year 1993–2023 (Sudan and South Sudan left out) |

Arrhenius, O. (1921): Species and area. Journal of Ecology 9, 95–99.
