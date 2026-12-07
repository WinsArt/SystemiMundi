# Urbanization: assumptions

*German translation: [../de/annahmen/verstaedterung.md](../de/annahmen/verstaedterung.md)*

Every number of `models/urban_share.toml`, `scenarios/urban_population.toml` and
`scenarios/urban_backtest.toml`, with its source. Formulas: [../formulas/urban.md](../formulas/urban.md).

| Assumption | Value | Source and reason |
|---|---|---|
| urban share of the year before the first | per country | World Bank WDI SP.URB.TOTL.IN.ZS from the UN World Urbanization Prospects, national definitions |
| urban-rural growth difference | per country: slope of ln(urban / rural) over the ten years before the first | the UN project urbanization with this difference; here it stays constant (the UN let it move towards a world pattern) |
| speed factor (`speed_factor`) | 1 = as in the ten years before the first (range 0–3) | scenario choice |
| 100 % (`hundred`) | 100 % | definition: a share of 1 is 100 % |
| people | UN WPP 2024 | the age-group population model (`population_ages`) |
| countries | 204 | all countries with an urban share between 0 and 100 % in every year 2004–2024 (left out: Singapore, Hong Kong, Macao, Kuwait, Bahrain, Monaco, Nauru, Bermuda, Cayman Islands, Gibraltar, Sint Maarten, Saint-Martin) |
