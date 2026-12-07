# Forest area by country (World Bank WDI: FAO)

| Series | Unit | Meaning |
|---|---|---|
| `forest` | ha | forest area: land of more than 0.5 hectares with trees higher than 5 metres and a canopy cover of more than 10 % (FAO definition) |
| `land` | ha | land area of the country, without inland water |

- **Source:** World Bank, World Development Indicators AG.LND.FRST.K2 and AG.LND.TOTL.K2, from FAO (FAOSTAT,
  based on the Global Forest Resources Assessment).
- **Use:** forests and biodiversity ([../../docs/forest.md](../../docs/forest.md)).
- **Years:** 1990–2023. FAO assesses forests every five years and fills the years in between, so the yearly
  values lie on straight lines.
- **Converted:** square kilometres times 100 = hectares, rounded to 4 decimals.
- **Countries:** `regions.csv` lists the 201 countries with forest above 0 in 1993 and both values in every year
  1993–2023. The values of the countries of the former Soviet Union begin in 1992, those of Ethiopia and Eritrea
  in 1993, those of Sudan and South Sudan in 2012 (both are left out).

## Source and licence
World Bank, World Development Indicators, retrieved 7 December 2026, CC BY 4.0 (see `LICENSE`). Values from
FAO: profile `open` only, like the FAO packs. Built with `tools/make_wdi_forest_pack.py`.
