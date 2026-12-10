# Research and CO₂ per dollar

*German translation: [de/forschung_effizienz.md](de/forschung_effizienz.md)*

A coupled model. In the research model ([research.md](research.md)) more R&D raises the growth of productivity and so
the GDP. Coupled to the climate model as in [climate_economy.md](climate_economy.md), more GDP alone would mean more
CO₂. But better technology also needs less energy for the same output. In this scenario **the productivity gain from
research also lowers the CO₂ per dollar of GDP**.

- Scenario: `scenarios/climate_research.toml` (138 countries, 2025–2050): `climate_economy.toml` plus the model files
  `research_productivity` and `research_efficiency`. "What if" with `rd_factor` (R&D as a multiple of 2014–2023),
  `efficiency_share` (how much of the gain saves energy), and the constants of the growth and CO₂ models.
- Data: `wdi_research_2026` and those of [climate_economy.md](climate_economy.md) (profile `open` only).
- Formulas: [formulas/research_efficiency.md](formulas/research_efficiency.md). Assumptions:
  [assumptions/research_efficiency.md](assumptions/research_efficiency.md).

```
systemimundi --data data run --scenario scenarios/climate_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5
systemimundi --data data run --scenario scenarios/climate_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5 --set modules.stock_flow.co2.constants.efficiency_share.value=0
```

## How the coupling is made
The growth model writes `research_gain`, the extra yearly growth of productivity from R&D (own and spillover). The
model file `research_efficiency` takes the share `efficiency_share` of it as an extra yearly fall of the CO₂ per
dollar:

```
research_saving  = efficiency_share · research_gain
intensity_change = (trend share + intensity_extra − research_saving) · intensity_level
```

With `efficiency_share = 1` progress is neutral among inputs (Hicks-neutral): the same output needs that much less of
every input, energy too. With the R&D of 2014–2023 the gain is exactly 0 and every value is that of
`climate_economy.toml` (tested).

## Results (10 Dec 2026)
| 138 countries | world GDP 2050 (trillion USD) | CO₂ 2050 | CO₂ 2025–2050 | warming 2050 |
|---|---|---|---|---|
| **R&D as in 2014–2023** | **288.3** | **34.9 Gt** | **932 Gt** | **2.048 °C** |
| 50 % more R&D, saving share 1 | 338.9 | 36.1 Gt | 943 Gt | 2.053 °C |
| 50 % more R&D, share 0.5 | 338.9 | 38.3 Gt | 974 Gt | 2.067 °C |
| 50 % more R&D, no saving (share 0) | 338.9 | 40.7 Gt | 1006 Gt | 2.082 °C |
| twice the R&D, saving share 1 | 400.0 | 37.4 Gt | 955 Gt | 2.058 °C |
| twice the R&D, no saving | 400.0 | 47.6 Gt | 1091 Gt | 2.119 °C |

- **Research is mostly growth, not extra CO₂:** with the saving, 50 % more R&D raises the GDP of 2050 by 18 % and the
  CO₂ by only 3 %. Without it, the CO₂ would rise by 17 %.
- **CO₂ still rises a little,** because the higher productivity also attracts more investment: capital grows, and the
  GDP rises by more than the saving per dollar.
- **The view matters:** whether research saves energy shifts the warming of 2050 by up to 0.06 °C with twice the R&D.

## Limits
- **Hicks-neutral is an assumption.** Research can also make energy relatively cheaper to use (rebound) or target
  energy saving directly; `efficiency_share` stands for both.
- **Only CO₂ from fossil fuels and cement.** Water saving and yields do not follow research yet.
- **The limits of the research model apply:** constant returns, no lag and no cost of the R&D ([research.md](research.md)).
