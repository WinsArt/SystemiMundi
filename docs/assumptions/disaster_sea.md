# Sea level and natural disasters: assumptions

*German translation: [../de/annahmen/naturkatastrophen_meer.md](../de/annahmen/naturkatastrophen_meer.md)*

Every number of `models/disaster_sea.toml` and `scenarios/disaster_sea.toml` that is not already in
[disasters.md](disasters.md) or [sea_level.md](sea_level.md), with its source. Formulas:
[../formulas/disaster_sea.md](../formulas/disaster_sea.md).

| Assumption | Value | Source and reason |
|---|---|---|
| `flood_doubling` | 0.15 m (range 0.05–0.5) | Vitousek et al. 2017, Scientific Reports 7, 1399: 10–20 cm of sea-level rise doubles the frequency of extreme water levels in the tropics; the middle, and a wide range for coasts with larger tides and storms, where more rise is needed |
| coastal share of the displacements | the share of the people living 5 metres or less above sea level, 2015 (`wdi_coast_2026`, CIESIN LECZ v3) | the displacement data are not split by hazard or place; the people near the coast stand in for the coastal part |
| `sea_effect` | 1 (range 0–1) | scenario choice; 0 switches the coupling off |
| countries | the 177 of `gcb_co2_2026`, as `disaster_climate.toml` | `wdi_coast_2026` has all of them |
