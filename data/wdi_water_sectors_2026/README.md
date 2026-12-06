# Water withdrawal and employment by sector, 2000–2022 (World Bank WDI)

Seven World Development Indicators in one file `sectors.csv`, all in percent:

| Series | World Bank code | Meaning | Original source |
|---|---|---|---|
| `water_agriculture` | ER.H2O.FWAG.ZS | freshwater withdrawal for agriculture (irrigation, livestock, aquaculture), % of total withdrawal | FAO AQUASTAT |
| `water_industry` | ER.H2O.FWIN.ZS | withdrawal for industry, including cooling of power plants, % of total | FAO AQUASTAT |
| `water_domestic` | ER.H2O.FWDM.ZS | withdrawal for municipal use (households, public services), % of total | FAO AQUASTAT |
| `water_stress` | ER.H2O.FWST.ZS | level of water stress (SDG 6.4.2): withdrawal as % of renewable freshwater minus environmental flow requirements | FAO AQUASTAT |
| `jobs_agriculture` | SL.AGR.EMPL.ZS | employment in agriculture, % of total employment | ILO modelled estimates |
| `jobs_industry` | SL.IND.EMPL.ZS | employment in industry, % of total employment | ILO modelled estimates |
| `jobs_services` | SL.SRV.EMPL.ZS | employment in services, % of total employment | ILO modelled estimates |

- **Countries:** World Bank codes are matched to the ids of the pack `countries` (ISO 3166 alpha-3);
  regions, income groups and other aggregates are left out.
- **Rows:** one row per country and year 2000–2022 when all seven values exist; 172 countries.
- **Values:** copied as published, not rounded. AQUASTAT reports withdrawals only every few years;
  the World Bank repeats the latest value in the years between, so many water values stay the same
  for several years. Water stress above 100 % means more is withdrawn than renewable water minus
  environmental flows: the rest comes from groundwater that is not refilled, desalination or the water
  rivers need.
- **Region set:** `regions.csv` lists the 166 countries with a row in 2022 whose three withdrawal
  shares add up to 100 ± 5 % and whose water stress is above 0. Left out: Cyprus, Lithuania and North
  Macedonia (shares adding up to 106, 94 and 22 %).

## Source and licence
World Bank, World Development Indicators, retrieved 5 December 2026, licence CC BY 4.0 (see
`LICENSE`); water values from FAO AQUASTAT, employment from ILO modelled estimates (ILOSTAT). In
SystemiMundi only in the profile `open` (`commercial = false`) for now (owner's decision of 6 Dec 2026); the terms of
FAO and the World Bank were read on 6 Dec 2026 (`docs/data.md`). Built with `tools/make_wdi_water_pack.py`.
