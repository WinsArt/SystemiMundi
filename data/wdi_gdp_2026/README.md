# GDP by country, 1990–2024 (World Bank WDI)

| Series | Unit | Meaning |
|---|---|---|
| `gdp` | USD2021PPP/year | gross domestic product, converted by purchasing power parities (PPP), in constant 2021 international dollars |

- **Source:** World Development Indicators, indicator NY.GDP.MKTP.PP.KD. The World Bank names as sources
  the International Comparison Program (World Bank), Eurostat, the OECD and the IMF World Economic Outlook.
- **Use:** the climate model ([../../docs/climate_co2.md](../../docs/climate_co2.md)): GDP per person and
  CO₂ per dollar of GDP.
- **Values:** as published, not rounded; 1990–2024 (1990 is the first year of this indicator). Countries
  matched by ISO alpha-3 code; regions and income groups left out. 199 countries.
- **PPP:** a dollar of purchasing power parity buys the same in every country, so GDP of rich and poor
  countries can be compared. "Constant 2021" removes price changes over time.

## Source and licence
World Bank, World Development Indicators, GDP, PPP (constant 2021 international $) (NY.GDP.MKTP.PP.KD),
retrieved 6 December 2026. Licence: CC BY 4.0 (see `LICENSE`). In SystemiMundi for now only in the
profile `open` (`commercial = false`), like the other WDI pack. Built with `tools/make_co2_gdp_packs.py`.
