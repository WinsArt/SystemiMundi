# Research and CO₂ per dollar (`scenarios/climate_research.toml`): formulas

*German translation: [../de/formeln/forschung_effizienz.md](../de/formeln/forschung_effizienz.md)*

`models/research_efficiency.toml`, per country, every year, after `models/co2_kaya.toml` in the same model. Results and
limits: [../research_efficiency.md](../research_efficiency.md). Assumptions:
[../assumptions/research_efficiency.md](../assumptions/research_efficiency.md).

Gain from research: [research.md](research.md) (`economy.research_gain`, same year). CO₂ per dollar:
[climate_co2.md](climate_co2.md).

```
research_saving  = efficiency_share · research_gain                                                   (1/year)
intensity_change = (min(0, intensity_gain / intensity_start) + intensity_extra − research_saving) · intensity_level
```
The growth model adds `research_gain` to the growth of productivity as in `scenarios/economy_research.toml`. With
`rd_factor = 1` the gain and the saving are exactly 0.

## Written variables
| Variable | Unit |
|---|---|
| `economy.research_gain` | 1/year |
| `co2.research_saving` | 1/year |
