# Sulphur dioxide by country, 1990–2023 (CEDS v_2025_03_18)

| Series | Unit | Meaning |
|---|---|---|
| `so2` | tSO2/year | sulphur dioxide emissions from all human sources |

- **Source:** `SO2_CEDS_estimates_by_country_v_2025_03_18.csv` in `CEDS_v_2025_03_18_aggregate.zip` of the
  Community Emissions Data System (Zenodo, https://doi.org/10.5281/zenodo.15059443).
- **Use:** the climate model, aerosols ([../../docs/climate_co2.md](../../docs/climate_co2.md)).
- **Values:** kilotonnes per year converted to tonnes per year, exact decimals. SO₂ mostly comes from
  burning coal and oil and from smelting metal ores; in the air it forms tiny sulphate particles that
  reflect sunlight and cool. In 2023 the world (with ships and planes) emitted 69.1 Mt, in 2019 78.2 Mt,
  in 1750 0.38 Mt.
- **Countries:** ISO codes of the source in capitals; `srb (kosovo)` is written as `XKX`. The row
  `global` (international shipping and aviation, 2.6 Mt in 2023 after the new limits for sulphur in
  ship fuel of 2020) belongs to no country and is left out; the climate model counts it in its rest.
- **Written as 0:** Andorra, Nauru and Tuvalu are in the climate region sets but not in the source. They
  are written as 0 in every year, so the climate model can learn a value for every country of its set;
  the engine never fills in a missing value itself.
- **Region set:** `regions.csv` lists all 223 countries of the file (a value in every year 1990–2023).

## Source and licence
Hoesly, R.; Smith, S. J.; Ahsan, H.; Prime, N.; O'Rourke, P.; Crippa, M.; Klimont, Z.; Guizzardi, D.;
Feng, L.; Harkins, C.; McDonald, B.; Wang, S. (2025): CEDS v_2025_03_18 Aggregate Data. zenodo.
https://doi.org/10.5281/zenodo.15059443. Licence: CC BY 4.0 (see `LICENSE`).
Method: Hoesly et al. 2018, Geosci. Model Dev. 11, 369–408, https://doi.org/10.5194/gmd-11-369-2018.
Built with `tools/make_ceds_so2_pack.py`.
