# Research and CO₂ per dollar: assumptions

*German translation: [../de/annahmen/forschung_effizienz.md](../de/annahmen/forschung_effizienz.md)*

Every number of `models/research_efficiency.toml` and `scenarios/climate_research.toml` that is not already in
[research.md](research.md) or [climate_economy.md](climate_economy.md), with its source. Formulas:
[../formulas/research_efficiency.md](../formulas/research_efficiency.md).

| Assumption | Value | Source and reason |
|---|---|---|
| `efficiency_share` | 1 (range 0–1) | assumption: Hicks-neutral technical change, the textbook case in which progress makes the same output with proportionally less of every input; 0 = research saves no energy. Research aimed at energy, or a rebound from cheaper energy services, would shift it either way |
| R&D to start from | `wdi_research_2026`, series `rd_reference`, given for 2023 (`until = 2023`) | the model starts in 2025 like the CO₂ model; the pack gives the starting value for 2023 |
| countries and rests | the 138 countries and the rests of `climate_economy.toml` | same regions; no rest changes |
