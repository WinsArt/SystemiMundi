# Research and development expenditure by country (World Bank WDI, UNESCO UIS)

| Series | Unit | Meaning |
|---|---|---|
| `rd_share` | % | gross domestic expenditure on R&D in % of GDP, as published (years 1996–2024 where there is a value) |
| `rd_reference` | 1 | R&D per GDP to start from, as a share (only in 2023) |
| `rd_reference_rule` | 1 | how `rd_reference` was found: 1, 2 or 3 (only in 2023) |

- **Source:** World Bank, World Development Indicators, GB.XPD.RSDV.GD.ZS; collected by the UNESCO Institute
  for Statistics (business enterprise, government, higher education and private non-profit R&D).
- **Use:** research and productivity ([../../docs/research.md](../../docs/research.md)).
- **Reference share** for the 197 countries with a GDP and people in 2023: (1) the mean of the published
  values of 2014–2023 (132 countries), else (2) the latest value of 1996–2013 (16), else (3) the median of
  the countries of rules 1–2 in the same quarter of GDP per person 2023 (49): 0.23 %, 0.25 %, 0.40 % and
  1.45 % from the poorest to the richest quarter. Rule 3 is a rough guess for countries that report nothing,
  mostly poor ones, where R&D is small.
- **Countries:** matched by ISO alpha-3 code to `data/countries/regions.csv`; aggregates left out.

## Source and licence
World Bank, World Development Indicators, Research and development expenditure (% of GDP),
https://data.worldbank.org/indicator/GB.XPD.RSDV.GD.ZS, retrieved 6 December 2026, CC BY 4.0 (see `LICENSE`);
source: UNESCO Institute for Statistics. Built with `tools/make_wdi_research_pack.py`.
