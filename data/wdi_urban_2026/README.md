# Urban population by country (World Bank WDI: UN World Urbanization Prospects)

| Series | Unit | Meaning |
|---|---|---|
| `urban_share` | % | people living in urban areas, national definitions |
| `urban_logit` | 1 | ln(urban share / rural share), derived |

- **Source:** World Bank, World Development Indicators SP.URB.TOTL.IN.ZS, from the UN Population Division's
  World Urbanization Prospects. Each country uses its own definition of "urban".
- **Use:** urbanization ([../../docs/urban.md](../../docs/urban.md)).
- **Years:** 1960–2025, values unchanged. The values after the last census of a country are UN estimates
  and projections: the curves are smooth.
- **Derived:** `urban_logit` = ln(u / (100 − u)) where 0 < u < 100. Its yearly change is the urban-rural
  growth difference, which the UN use to project urbanization.
- **Countries:** `regions.csv` lists the 204 countries with 0 < u < 100 in every year 2004–2024. Left out:
  places that count as fully urban (Singapore, Hong Kong, Macao, Kuwait, Monaco, Nauru, Bermuda, Cayman
  Islands, Gibraltar, Sint Maarten, Saint-Martin, Bahrain).

## Source and licence
World Bank, World Development Indicators, retrieved 7 December 2026, CC BY 4.0 (see `LICENSE`). Built with
`tools/make_wdi_urban_pack.py`.
