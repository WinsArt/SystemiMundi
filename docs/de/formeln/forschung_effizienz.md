# Forschung und CO₂ je Dollar (`scenarios/climate_research.toml`): Formeln

*English original: [../../formulas/research_efficiency.md](../../formulas/research_efficiency.md)*

`models/research_efficiency.toml`, je Land, jedes Jahr, nach `models/co2_kaya.toml` im selben Modell. Ergebnisse und
Grenzen: [../forschung_effizienz.md](../forschung_effizienz.md). Annahmen:
[../annahmen/forschung_effizienz.md](../annahmen/forschung_effizienz.md).

Gewinn aus Forschung: [forschung.md](forschung.md) (`economy.research_gain`, dasselbe Jahr). CO₂ je Dollar:
[klima_co2.md](klima_co2.md).

```
research_saving  = efficiency_share · research_gain                                                   (1/Jahr)
intensity_change = (min(0, intensity_gain / intensity_start) + intensity_extra − research_saving) · intensity_level
```
Das Wachstumsmodell addiert `research_gain` zum Wachstum der Produktivität wie in `scenarios/economy_research.toml`.
Mit `rd_factor = 1` sind Gewinn und Einsparung genau 0.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `economy.research_gain` | 1/year |
| `co2.research_saving` | 1/year |
