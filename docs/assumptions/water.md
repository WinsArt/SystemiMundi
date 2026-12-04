# Water allocation: assumptions

*German translation: [../de/annahmen/wasser.md](../de/annahmen/wasser.md)*

Source of all values: **invented** (prototype `reference/engine.js`). Ranges = sliders of the web page.
Current list from the code: `cargo run -p systemimundi-cli -- assumptions`.

| Id (`water_allocation.…`) | Value | Unit | Range | Meaning |
|---|---|---|---|---|
| mean | 85 | water units/year | 50–130 | mean water supply (total demand = 100) |
| spread | 25 | water units | 0–50 | random deviation ± |
| drought | 15 | % | 0–60 | probability of a drought year |
| drought_factor | 0.6 | – | 0–1 | water in a drought year is multiplied by this |
| veto_at | 75 | % of demand | 0–100 | veto threshold |
| veto_loss | 20 | % | 0–60 | water lost when blocked |
| base | 50 | % | 0–100 | council: share distributed by head count |
| council_loss | 3 | % | 0–25 | council: cost of meetings |
| voice | 5 | points | 0–20 | satisfaction bonus for having a say (veto, council) |
| split_at | 55 | points | 20–80 | split-off threshold |
| start_satisfaction | 70 | points | 0–100 | satisfaction at the start |
| split_years | 3 | years | 1–10 | unhappy years until a group wants to split off |
| weights 0.7 / 0.3 | fixed | – | – | memory of satisfaction (constant in the code) |

## Groups
Group names are the identifiers used in the scenario file. The JavaScript prototype and its reference
data (`reference/`) use the German names given in brackets; the golden tests translate them.

| Group | Population (%) | Demand (water units/year) |
|---|---|---|
| Farmers (Bauern) | 30 | 45 |
| City (Stadt) | 45 | 30 |
| Upstream (Oberlauf) | 15 | 15 |
| Fishers (Fischer) | 10 | 10 |

The "water unit" is abstract. If the model is coupled to real data, it will be replaced by km³/year
and this document extended with sources.
