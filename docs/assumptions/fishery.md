# Fisheries and aquaculture: assumptions

*German translation: [../de/annahmen/fischerei.md](../de/annahmen/fischerei.md)*

Every number of `models/fish_production.toml`, `scenarios/fish_production.toml` and
`scenarios/fish_backtest.toml`, with its source. Formulas: [../formulas/fishery.md](../formulas/fishery.md).

| Assumption | Value | Source and reason |
|---|---|---|
| wild catch and aquaculture | per country | FAO via World Bank WDI (ER.FSH.CAPT.MT, ER.FSH.AQUA.MT), tonnes live weight; aquaculture includes aquatic plants |
| wild catch | per country: catch of the year before the first | world catch near 90 million tonnes a year since the 1990s (FAO); the mean of the ten years before was worse in the backtest ([../fishery.md](../fishery.md)) |
| yearly change of aquaculture | per country: slope of the ten years before the first | carried on unchanged |
| catch factor (`catch_factor`) | 1 (range 0–1.5) | scenario choice; e.g. 0.8 for a fifth less catch |
| farm factor (`farm_factor`) | 1 (range −1 to 3) | scenario choice; 0 = aquaculture stays, −1 = the change turns around |
| kilograms per tonne (`kg_per_tonne`) | 1000 kg/t | definition of the tonne |
| smallest production (`smallest`) | 0.001 t/year | definition: keeps the share of aquaculture finite when a country has no fish |
| 100 % (`hundred`) | 100 % | definition: a share of 1 is 100 % |
| people | per country | population model with UN WPP 2024 ([food_population.md](../food_population.md)) |
| countries | 204 | catch and aquaculture published in every year 2004–2024 and fish above 0 in each of these years |
