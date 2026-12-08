# Natural disasters: assumptions

*German translation: [../de/annahmen/naturkatastrophen.md](../de/annahmen/naturkatastrophen.md)*

Every number of `models/disaster_displacement.toml`, `models/disaster_climate.toml`,
`scenarios/disaster_climate.toml` and `scenarios/disaster_backtest.toml`, with its source. Formulas:
[../formulas/disasters.md](../formulas/disasters.md).

| Assumption | Value | Source and reason |
|---|---|---|
| new displacements by disasters | per country and year 2008–2023 | IDMC via World Bank WDI (VC.IDP.NWDS); a year without a value counts as 0 (IDMC records event by event) |
| share displaced a year (`rate`) | per country: mean of the ten years up to 2023 | the expected value of random years; the median would leave out the big years |
| protection (`protection`) | 0 (range 0–0.9) | scenario choice; e.g. 0.3 if warnings, dikes and safer houses spare 30 % |
| growth per degree (`weather_per_kelvin`) | 0.07 per K (range 0–0.3) | assumption: like the intensity of heavy rain, about 7 % per degree (IPCC AR6 WG1, Summary for Policymakers, B.2.2; Clausius-Clapeyron); there is no measured value for displacements |
| warming of the learning years (`warming_ref`) | 1.2 K (range 1.08–1.32) | WMO, State of the Global Climate 2023: 2014–2023 was 1.20 ± 0.12 K above 1850–1900 |
| per thousand (`thousand`) | 1000 | definition |
| people | per country | population model with UN WPP 2024 ([food_population.md](../food_population.md)) |
| warming | the same for all countries | climate model ([climate_co2.md](../climate_co2.md)) |
| countries | 177 | those of the climate model (`gcb_co2_2026`); the backtest uses the 198 countries with at least one IDMC value |
