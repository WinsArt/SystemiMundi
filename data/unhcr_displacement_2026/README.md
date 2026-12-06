# Refugees, asylum-seekers and battle-related deaths by country (UNHCR, UCDP)

| Series | Unit | Meaning |
|---|---|---|
| `refugees_origin`, `asylum_origin` | people | refugees and asylum-seekers from the country (UNHCR) |
| `returned` | people/year | refugees who returned to the country during the year (UNHCR) |
| `refugees_hosted`, `asylum_hosted` | people | refugees and asylum-seekers in the country (UNHCR) |
| `battle_deaths` | people/year | battle-related deaths (UCDP via World Bank WDI) |
| `displaced_abroad`, `hosted` | people | refugees + asylum-seekers from / in the country, 0 if not listed |
| `war` | 1 | 1 if at least 1000 battle-related deaths in one of the years 2015–2024 (2024 only) |
| `battle_deaths_mean` | people/year | mean battle-related deaths 2015–2024 (2024 only) |
| `new_flight` | people/year | people fleeing the country in an average year of 2015–2024 (2024 only) |

- **Sources:** UNHCR Refugee Population Statistics Database, from the UNHCR API by country of origin and of
  asylum. Its terms of use:
  https://www.unhcr.org/what-we-do/data-and-publications/data-and-statistics/terms-use-datasets. Also the
  UCDP Battle-Related Deaths Dataset (Uppsala University) through the World Bank WDI (VC.BTL.DETH).
- **Only UNHCR's own figures:** refugees, asylum-seekers and returned refugees. Not used: internally
  displaced people (IDMC), Palestine refugees (UNRWA) and others in need of international protection.
- **Use:** conflicts and displacement ([../../docs/conflict.md](../../docs/conflict.md)).
- **Years:** UNHCR 1990–2024, the complete years (the API also gives 2025). UCDP 1989–2024. Values as
  published; UCDP lists only countries and years with a conflict.
- **Countries:** the 237 of `data/countries/regions.csv`. The scenario uses this region set (`countries`).
- **Derived** (`tools/make_unhcr_pack.py`):
  - **World return rate.** Refugees who returned in 2015–2024 divided by the people abroad a year before:
    2.59 % a year (6.4 million returns).
  - **`new_flight`.** The mean of (change of the people abroad + 2.59 % of those abroad a year before) over
    2015–2024, at least 0. This is 3.03 million people a year in all, 2.01 million of them from the 21
    countries with a war.
  - **`war`.** UCDP's line for a war: 1000 battle-related deaths in a year.

## Source and licence
UNHCR Refugee Population Statistics Database and UCDP via the World Bank, retrieved 6 December 2026,
CC BY 4.0 (see `LICENSE`). Built with `tools/make_unhcr_pack.py`.
