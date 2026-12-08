# Displacement by disasters by country (World Bank WDI: IDMC)

| Series | Unit | Meaning |
|---|---|---|
| `displaced` | people/year | new internal displacements associated with disasters (floods, storms, earthquakes, droughts, wildfires and others), number of cases a year, as published |
| `displaced_all` | people/year | the same with 0 for every year without a published value |

- **Source:** World Bank, World Development Indicators VC.IDP.NWDS, from the Internal Displacement Monitoring
  Centre (IDMC), Global Internal Displacement Database.
- **Use:** natural disasters ([../../docs/disasters.md](../../docs/disasters.md)).
- **Years:** 2008–2023.
- **Cases, not people:** a person who has to flee twice in a year counts twice. Most figures are estimates; they
  include evacuations before a storm.
- **Missing years:** IDMC records displacement event by event, so a year without a value is a year without
  recorded displacement; `displaced_all` counts it as 0. It is written for all 237 countries of
  `data/countries/regions.csv`.
- **Countries:** `regions.csv` lists the 198 countries with at least one published value 2008–2023.

## Source and licence
World Bank, World Development Indicators, retrieved 7 December 2026, CC BY 4.0 (see `LICENSE`). Profile `open`
only for now, like the other WDI packs. Built with `tools/make_wdi_disaster_pack.py`.
