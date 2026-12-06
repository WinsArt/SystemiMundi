# Poverty: assumptions

*German translation: [../de/annahmen/armut.md](../de/annahmen/armut.md)*

Every number of `models/poverty_income.toml` and `scenarios/poverty_economy.toml`, with its source.
Formulas: [../formulas/poverty.md](../formulas/poverty.md). The growth model: [economy.md](economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| mean income, spread, survey type of 2023 | per country | World Bank PIP, release 20260922, 2021 PPP, lineup estimates (national); spread from mean and median of a log-normal distribution |
| income distribution | log-normal | a common simple form for incomes; in 2023 it gives the published share below $3.00 a day with a median error of 0.8 percentage points, below $8.30 1.5 points (`tools/make_wb_pip_pack.py`) |
| poverty line (`poverty_line`) | per country, median $3.00 (10th–90th percentile $2.29–12.97) | the line at which the log-normal distribution gives the published share below $3.00 a day of 2023 (World Bank international poverty line since June 2025); stands in for the shape of the real distribution near the bottom |
| food line (`food_line`) | per country | the line at which the log-normal distribution of 2021 gives the published share who cannot afford a healthy diet in 2021 (Food Prices for Nutrition 5.0); the cost of a healthy diet is a median 47 % of it, close to the 52 % of income the UN SOFI reports use |
| passthrough for consumption surveys (`pass_consumption`) | 0.7 (range 0.5–1) | World Bank PIP methodology handbook, edition 2026-09, section 5.1: "a passthrough rate of 0.7 for consumption aggregates" |
| passthrough for income surveys (`pass_income`) | 1 (range 0.5–1) | same section: 1 (full passthrough) for income aggregates |
| spread of incomes (`spread_factor`) | 1 = as in 2023 (range 0.7–1.3) | scenario choice; the mean stays, the Gini index follows |
| real price of a healthy diet (`food_price_factor`) | 1 = as in 2021 (range 0.5–2) | scenario choice; prices relative to incomes in 2021 PPP |
| √2 (`root_two`) | 1.4142135623730951 | mathematics: Gini index of a log-normal distribution = 2 Φ(σ / √2) − 1 |
| GDP per person | from the growth model | [economy.md](economy.md); 2023 from World Bank WDI and UN WPP 2024 |
| countries | 122 | the 140 of the growth model with PIP mean, median and spread in 2021 and 2023 and a share who cannot afford a healthy diet in 2021 (left out: Argentina, Bahrain, Barbados, Brunei, Hong Kong, Cambodia, Kuwait, Macao, Myanmar, New Zealand, Saudi Arabia, Sudan, Singapore, El Salvador, Thailand, Tajikistan, Ukraine, Zimbabwe) |
