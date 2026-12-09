# Grain stocks as a buffer: assumptions

*German translation: [../de/annahmen/getreidelager.md](../de/annahmen/getreidelager.md)*

Every number of `models/cereal_stocks.toml` and of the bad year in `models/cereal_world_market.toml`, with
its source. Model: [../grain_stocks.md](../grain_stocks.md), formulas:
[../formulas/grain_stocks.md](../formulas/grain_stocks.md). The assumptions of the world market
([food_market.md](food_market.md)) apply.

| Assumption | Value | Source and reason |
|---|---|---|
| stocks at the start | per country, end of the market year 2023/24 | USDA PSD (pack `usda_grain_stocks_2026`): all grain not in use, on farms, in warehouses, at ports and mills and in emergency reserves |
| EU member states | EU stocks shared out by mean cereal production 2014–2023 | PSD gives the EU as one; FAOSTAT production (`fao_cereals_2025`) as the simplest key |
| countries not in PSD | 0 | no value known (11 small countries; Barbados after 2022) |
| `target_factor` | 1 (range 0–3) | scenario choice: every country wants to keep the stocks of 2023/24 |
| `floor_share` | 0.5 (range 0–1) | scenario choice: grain that keeps the supply chain going counts as stock in PSD but cannot be eaten; how much that is per country is not published |
| `refill_rate` | 0.25 per year (range 0.05–1) | scenario choice: a quarter of the gap each year; after 2010/11 world stocks grew by 12–101 million t a year (USDA PSD) |
| no sharing | a country's stocks only for its own shortfall | stocks are held by governments and firms of the country; in 2008 and 2022 countries kept grain at home |
| order | the market first, then the stocks; the refill gets what is left last | a country uses its stocks when imports fail; it fills them when grain is to be had |
| `shock_factor` | 1 (range 0.5–1) | scenario choice: harvest of every country in the bad year as a multiple of its trend; 1961–2024 the world cereal harvest fell at most 4.8 % below the year before (1983, FAOSTAT, `fao_cereals_2025`), regional losses are larger |
| `shock_after` | 2 (range 0–26) | scenario choice: the bad year is the third simulated year (2026) |
