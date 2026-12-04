# Population: assumptions

*German translation: [../de/annahmen/bevoelkerung.md](../de/annahmen/bevoelkerung.md)*

All demographic numbers come from the data pack `un_wpp_2024_population` (UN WPP 2024, CC BY 3.0 IGO);
they are data, not assumptions, and are listed under `data` in every result. The model has three
assumptions, chosen in the scenario:

| Id | Value | Unit | Range | Meaning |
|---|---|---|---|---|
| `population.birth_rate_factor` | 1 | – | 0.5–1.5 (allowed 0–3) | births per person relative to the UN data |
| `population.death_rate_factor` | 1 | – | 0.5–1.5 (allowed 0–3) | deaths per person relative to the UN data |
| `population.migration_factor` | 1 | – | 0–2 (allowed −3–3) | net migration relative to the UN data (0 = none) |

Source: scenario choice. 1 means "as in the UN data". Ranges = sliders of the web page.
Formulas and limits: [../formulas/population.md](../formulas/population.md).
