# Replacement values for gaps in the world model (own estimates)

**Not measured data.** Start values of `scenarios/world_model.toml` that the sources lack, for 52 of its 159 countries.
Methods and choices: [../../docs/assumptions/world_estimates.md](../../docs/assumptions/world_estimates.md).

- `values.csv`: one line per value: country, model, name, value, unit, method (`published`, `similar`, `set`) and what
  it was made from.
- `estimates.csv`, `series.toml`: the same values as series `<model>.<name>` for the engine; year 2024 = the year before
  the first simulated year. Six significant digits.
- `regions.csv`: the 159 countries.

Built with `tools/make_world_estimates_pack.py <folder>` from the other packs and files downloaded on 29 December 2026:

- `maddison.csv`: Maddison Project Database 2023 (Bolt and van Zanden 2024, CC BY 4.0), copy of Our World in Data:
  https://ourworldindata.org/grapher/gdp-per-capita-maddison-project-database.csv?csvType=full&useColumnShortNames=true
- `water_<indicator>.json`: World Bank WDI (CC BY 4.0), https://api.worldbank.org/v2/country/UKR;ISR;PSE/indicator/<indicator>?format=json&per_page=3000&date=2005:2024
  with ER.H2O.FWST.ZS, ER.H2O.FWAG.ZS, ER.H2O.FWIN.ZS and ER.H2O.FWDM.ZS

Licence: CC BY 4.0 (`LICENSE`). Only in the profile `open`, as the World Bank, FAO and IMF packs it is made from.
