# People and land near sea level by country (World Bank WDI: CIESIN LECZ v3)

| Series | Unit | Meaning |
|---|---|---|
| `low_people` | % | people living where the land is 5 metres or less above sea level, % of the population |
| `low_land` | % | land 5 metres or less above sea level, % of the land area |

- **Source:** World Bank, World Development Indicators EN.POP.EL5M.ZS and AG.LND.EL5M.ZS, from CIESIN and
  CIDR, Low Elevation Coastal Zone (LECZ) Urban-Rural Population and Land Area Estimates, Version 3.
- **Use:** sea level ([../../docs/sea_level.md](../../docs/sea_level.md)).
- **Years:** 1990, 2000 and 2015, the years published; values unchanged.
- **Countries:** `regions.csv` lists the 215 countries with both values in 2015. Countries without a
  coast have 0: only low land connected to the coast counts.

## Source and licence
World Bank, World Development Indicators, retrieved 7 December 2026, CC BY 4.0 (see `LICENSE`). Built with
`tools/make_wdi_coast_pack.py`.
