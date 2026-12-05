# Cereals: assumptions

*German translation: [../de/annahmen/getreide.md](../de/annahmen/getreide.md)*

Area, yield and production are data of the pack `fao_cereals_2025` (FAOSTAT, CC BY 4.0 with FAO's
terms; profile `open` only), listed under `data` in every result. The values the model learns from
them (mean area, yield trend) are data too, not assumptions. Fixed choices of the model:

| Choice | Value | Why |
|---|---|---|
| calibration years | 10 | as in the population backtest; 20 tried as a variation ([../food.md](../food.md)) |
| area | mean of the calibration years | constant; area trends tried, not better |
| yield | straight-line trend of the calibration years | yields grew close to straight lines (Grassini, Eskridge and Cassman 2013) |
| falling yield trend | not carried on (`max(0, …)`) | knowledge and technology are not lost; chosen after seeing the test result ([../food.md](../food.md)) |
| `cereals.kg_per_tonne` | 1000 kg/t | definition of the tonne (forecast only) |

None of these was fitted to the test period 1991–2023.
