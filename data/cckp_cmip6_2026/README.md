# Precipitation, temperature and drought index per degree of global warming by country (World Bank CCKP, CMIP6)

| Series | Unit | Meaning |
|---|---|---|
| `pr_per_k` | 1/K | change of the country's precipitation per degree of global warming, share of 1995–2014 |
| `tas_per_k` | 1 | warming of the country per degree of global warming |
| `spei_start` | 1 | mean SPEI-12 of the country in 1995–2014 |
| `spei_per_k` | 1/K | change of the mean SPEI-12 per degree of global warming |

- **Source:** World Bank Climate Change Knowledge Portal (CCKP), CMIP6 climatologies averaged over the
  land of each country (0.25° grid, median of the models) of precipitation, temperature and SPEI-12
  (standardized precipitation evapotranspiration index over 12 months, annual mean: below −1 is a
  moderate drought), downloaded from its API for 1995–2014
  (historical), 2040–2059 and 2080–2099 (SSP2-4.5) and 2080–2099 (SSP5-8.5).
- **Use:** climate and water, and droughts ([../../docs/climate_water.md](../../docs/climate_water.md)).
- **Pattern scaling:** the change from 1995–2014 to 2040–2059 under SSP2-4.5, divided by the global
  warming between the two periods, 1.15 K (IPCC AR6 WG1: 2.0 °C in 2041–2060 under SSP2-4.5, 0.85 °C in
  1995–2014, both over 1850–1900). Example: Spain −4.8 % precipitation and +1.3 K per degree, India
  +6.6 %, Egypt +0.8 %. The later periods give similar values per degree (median difference 0.8 points
  for SSP2-4.5 2080–2099, 1.8 points for SSP5-8.5; `tools/make_cckp_pack.py` prints them).
  SPEI-12 per degree: Spain −0.62, Morocco −0.96, Egypt −1.54, Germany −0.29, India +0.14; 169 of the
  232 countries get drier. Median difference against the later periods 0.05 (SSP2-4.5) and 0.12
  (SSP5-8.5) per K.
- **Year:** the values belong to the climate models, not to a year; they are written for 2014 (the end of
  the reference period), so a scenario learns them with `method = "last"` and `until = 2014`.
- **climatology.csv:** the source values of all four periods (precipitation mm/year, temperature °C, SPEI-12), for
  readers; the engine does not read it.
- **Countries:** the 232 countries of `data/countries/regions.csv` that CCKP has with all values
  (the Marshall Islands and Tokelau have no SPEI-12 and are left out).
- **Profile:** `open` only for now, like the other World Bank packs.

## Source and licence
The World Bank: Climate Change Knowledge Portal, CMIP6 country climatologies, retrieved 6 December 2026.
CC BY 4.0 with the World Bank's Terms of Use for Datasets (see `LICENSE`). Built with
`tools/make_cckp_pack.py`.
