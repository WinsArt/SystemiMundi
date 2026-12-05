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

## Age groups (module `population_ages`)
Data: packs `un_wpp_2024_ages` and `un_wpp_2024_population` (UN WPP 2024). Same three factors, same
values and ranges, applied to every age group:

| Id | Value | Unit | Range | Meaning |
|---|---|---|---|---|
| `population_ages.birth_rate_factor` | 1 | – | 0.5–1.5 (allowed 0–3) | births per person aged 15–49 relative to the UN data |
| `population_ages.death_rate_factor` | 1 | – | 0.5–1.5 (allowed 0–3) | deaths per person of each age group relative to the UN data |
| `population_ages.migration_factor` | 1 | – | 0–2 (allowed −3–3) | net migration of each age group relative to the UN data (0 = none) |

Choices of the method, not numbers of a scenario (documented in
[../formulas/population_ages.md](../formulas/population_ages.md)):
- age groups 0–14, 15–49, 50–64, 65+; births scaled by the group 15–49;
- people turning 15, 50, 65 estimated from single ages with the Lexis approximation (half of the deaths
  at that age);
- migration by age as the remainder of the balance.

Backtest only (`calibration_years` set, [../backtest.md](../backtest.md)):

| Id | Value | Unit | Range | Meaning |
|---|---|---|---|---|
| `population_ages.calibration_years` | 10 | years | 5–20 (allowed 1–50) | years before the start from which fixed rates per person are learned |

| `population_ages.fertility_band` | 0.5 | children/woman | – | width of the level bands of the fertility curve |
| `population_ages.fertility_onset_drop` | 0.5 | children/woman | – | a country is in decline once this far below its highest value so far |
| `population_ages.mortality_band` | 0.25 | 1 (ln of a rate) | – | width of the level bands of the mortality curves |
| `population_ages.curve_min_cases` | 20 | country-years | – | fewer cases in a band: change 0 |

Source: method choices, fixed before the test and not fitted to it; the onset rule is the usual
definition (Alkema et al. 2011). The rates and curves themselves are computed from the UN data up to
the year before the start. The curves learn from 1950 on (the first year of the data).
