# Conflicts and displacement: formulas

*German translation: [../de/formeln/konflikt.md](../de/formeln/konflikt.md)*

`models/conflict_displacement.toml`, per country, every year t (dt = 1 year). Model:
[../conflict.md](../conflict.md). Assumptions: [../assumptions/conflict.md](../assumptions/conflict.md).

## Start values (year before the first, 2024; pack `unhcr_displacement_2026`)
- `abroad_start`: refugees + asylum-seekers from the country (0 if not listed).
- `hosted_start`: refugees + asylum-seekers in the country (0 if not listed).
- `war`: 1 if UCDP counts at least 1000 battle-related deaths in one of the years 2015–2024, else 0.
- `deaths_mean`: mean battle-related deaths 2015–2024 (0 where UCDP lists none).
- `new_flight`, computed by `tools/make_unhcr_pack.py`:
  ```
  r          = Σ returned refugees 2015–2024 / Σ people abroad a year before (all countries) = 0.025933
  new_flight = max(0, mean over 2015–2024 of (abroad_t − abroad_t−1 + r × abroad_t−1))
  ```

## Each year
```
flight            = new_flight × (war × war_factor + (1 − war) × other_factor) × risk_factor
returns           = return_rate × return_factor × abroad_level
abroad_level      → abroad_level + flight − returns          (stock, never below 0)
displaced_abroad  = max(0, abroad_level + flight × dt − returns × dt)
hosted            = hosted_start × total(displaced_abroad) / total(abroad_start)
displaced_share   = displaced_abroad / people
hosted_share      = hosted / people
battle_deaths     = deaths_mean × (war × war_factor + (1 − war)) × risk_factor
```

- `risk_factor` is 1 (`models/conflict_steady.toml`) or, in `scenarios/governance_conflict.toml`, the change
  of the chance of a war year `governance.risk_ratio` ([governance.md](governance.md)).
- `abroad_level` is the stock at the start of the year, and `displaced_abroad` is its value at the end of
  the year. The engine moves a stock by each flow in turn. The formula does the same, so `displaced_abroad`
  equals the next year's `abroad_level` bit for bit.
- `total(...)` sums over all 237 countries, so the people abroad and the hosted people are equal up to the
  difference of 2024: 39.02 million from, 39.31 million in the countries.
- With the factors 1 a country's people abroad move towards new_flight / return_rate.

## Written variables
| Variable | Unit |
|---|---|
| `flight`, `returns`, `battle_deaths` | people/year |
| `displaced_abroad`, `hosted` | people |
| `displaced_share`, `hosted_share` | 1 |

All of them are under the section name of the scenario (`conflict.`).
