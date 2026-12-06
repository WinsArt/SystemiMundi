# Economy: assumptions

*German translation: [../de/annahmen/wirtschaft.md](../de/annahmen/wirtschaft.md)*

Every number of `models/economy_growth.toml` and `scenarios/economy_growth.toml`, with its source.
Formulas: [../formulas/economy.md](../formulas/economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| production function | Cobb-Douglas, GDP = productivity × capital^a × (workers × skills)^(1−a) | Solow (1956); the form of the growth accounting of the Penn World Table (Feenstra, Inklaar and Timmer 2015) and of most growth studies |
| capital share `a` | per country, mean of 2014–2023 | 1 − labour share of the Penn World Table 11.0; 22 countries without a labour share: median of the others in each year (0.48 in 2023) |
| depreciation | per country, mean of 2014–2023 | Penn World Table 11.0 (delta) |
| investment rate | per country, mean of 2014–2023; `investment_factor` 1 (range 0.5–1.5) | implied by the capital stock of the Penn World Table: (capital − (1 − depreciation) × capital of the year before) / GDP of the year before; scenario choice for the factor |
| capital per GDP at the start | per country, 2023 | Penn World Table 11.0 (rnna / rgdpna) |
| growth of skills | per country, mean of 2014–2023; `skill_factor` 1 (range 0–2) | human capital index of the Penn World Table (years of schooling and their returns); scenario choice for the factor |
| growth of productivity | per country, mean of 2014–2023 from growth accounting | residual of GDP growth after capital, workers and skills (`tools/make_pwt_pack.py`) |
| bounds of productivity growth (`tfp_low`, `tfp_high`) | −1.95 % and +1.27 % a year (ranges −3 % to 0 %, 0 % to +3 %) | 10th and 90th percentile of the mean of 2014–2023 over the 140 countries; a crisis or boom decade is not carried on in full; the backtest changes little with other bounds ([../economy.md](../economy.md)) |
| extra productivity growth (`tfp_extra`) | 0 a year (range −2 % to +2 %) | scenario choice (research, technology, institutions) |
| workers | people aged 15–64 of the population model, relative to the end of the last calibration year | the share of them who work stays as it is |
| GDP level | GDP of the World Bank (PPP, constant 2021 dollars) in the last calibration year | `wdi_gdp_2026`; the growth comes from the model (Penn World Table at national prices) |
| straight line for comparison | GDP per person on the trend line of 2014–2023, a falling line not carried on | as `co2_kaya` ([climate_co2.md](climate_co2.md)) |
| countries | 140 | the countries of the Penn World Table 11.0 with GDP, capital, employment, human capital and depreciation in every year 2003–2023 and GDP (World Bank) and people aged 15–64 (UN) in the same years; left out among others Venezuela, Syria, Yemen, Taiwan, Uzbekistan, Somalia, South Sudan |
