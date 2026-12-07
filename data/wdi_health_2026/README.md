# Under-five mortality, life expectancy, drinking water and sanitation by country (World Bank WDI)

| Series | Unit | Meaning |
|---|---|---|
| `child_mortality` | per1000births | children dying before the age of five per 1000 live births (UN IGME) |
| `life_expectancy` | year | life expectancy at birth (UN WPP) |
| `water_basic` | % | people using at least basic drinking water services (WHO/UNICEF JMP) |
| `sanitation_basic` | % | people using at least basic sanitation services (WHO/UNICEF JMP) |

- **Source:** World Bank, World Development Indicators SH.DYN.MORT, SP.DYN.LE00.IN, SH.H2O.BASW.ZS,
  SH.STA.BASS.ZS. The data come from the UN Inter-agency Group for Child Mortality Estimation, UN World
  Population Prospects and the WHO/UNICEF Joint Monitoring Programme.
- **Use:** health ([../../docs/health.md](../../docs/health.md)).
- **Years:** 1990–2024 where published, values unchanged.
- **Countries:** `regions.csv` lists the 133 countries of the growth model (`pwt_11_0`) with under-five
  mortality, life expectancy and basic sanitation in every year 2014–2023 (left out: Angola, Argentina,
  Congo, Hong Kong, Croatia, Macao, Nicaragua).
- **Fit** (`tools/make_wdi_health_pack.py`): means 2014–2023 of the 133 countries. The logarithm of under-five
  mortality is −0.617 × ln(GDP per person) − 0.0129 × sanitation (%), R² 0.85. Life expectancy is
  +3.34 years × ln(GDP per person) + 0.134 years × sanitation (%), R² 0.83. The yearly shift the fit does
  not explain (2014–2023) is −0.74 % of child mortality and +0.11 years of life expectancy.

## Source and licence
World Bank, World Development Indicators, retrieved 6 December 2026, CC BY 4.0 (see `LICENSE`). Built with
`tools/make_wdi_health_pack.py`.
