# Conflicts and displacement: assumptions

*German translation: [../de/annahmen/konflikt.md](../de/annahmen/konflikt.md)*

Every number of `models/conflict_displacement.toml` and `scenarios/conflict_displacement.toml`, with its
source. Formulas: [../formulas/conflict.md](../formulas/conflict.md).

| Assumption | Value | Source and reason |
|---|---|---|
| people abroad and hosted in 2024 | per country | UNHCR Refugee Population Statistics Database: refugees under UNHCR's mandate + asylum-seekers, by country of origin and of asylum |
| yearly flight (`new_flight`) | per country, 3.03 million a year in all | mean of 2015–2024 of the change of the people abroad plus the returns at the world rate, at least 0 (`tools/make_unhcr_pack.py`); includes changes of counting (e.g. the jump for Afghanistan in 2022) |
| return rate (`return_rate`) | 2.59 % a year (range 1–10 %) | UNHCR: 6.4 million refugees returned in 2015–2024, divided by the people abroad a year before, whole world |
| war | 21 countries | UCDP Battle-Related Deaths Dataset (via World Bank WDI): at least 1000 battle-related deaths in one of the years 2015–2024, UCDP's line for a war |
| battle-related deaths | mean of 2015–2024 per country, 118,000 a year in all | UCDP via World Bank WDI; years without an entry count as 0 |
| war factor (`war_factor`) | 1 = as in 2015–2024 (range 0–3) | scenario choice: flight from and battle deaths in the countries with a war |
| other factor (`other_factor`) | 1 = as in 2015–2024 (range 0–3) | scenario choice: flight from the other countries |
| return factor (`return_factor`) | 1 = as in 2015–2024 (range 0–5) | scenario choice |
| hosts | share of 2024 of all people abroad | simplest rule; in reality new refugees go mostly to neighbouring countries |
| people | UN WPP 2024 | the age-group population model (`population_ages`), only for the shares of the people |
| countries | 237 | all countries of `data/countries/regions.csv` (region set `countries`) |
