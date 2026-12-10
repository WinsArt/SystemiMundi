# Methane, nitrous oxide and F-gases by country, 1990–2023 (PRIMAP-hist v2.6)

| Series | Unit | Meaning |
|---|---|---|
| `ch4` | tCH4/year | methane emissions, national total without land use, land-use change and forestry |
| `n2o` | tN2O/year | nitrous oxide emissions, the same |
| `fgases` | tCO2/year | F-gases (HFCs, PFCs, SF6, NF3) as CO2 equivalent with the GWP100 of IPCC AR6, the same |
| `ch4_livestock` | tCH4/year | methane of livestock (IPCC category 3.A: enteric fermentation and manure management); part of `ch4` |

- **Source:** `Guetschow_et_al_2024a-PRIMAP-hist_v2.6_final_13-Sep-2024.csv` of PRIMAP-hist v2.6
  (Zenodo, https://doi.org/10.5281/zenodo.13752654), scenario `HISTCR` (country-reported data first,
  third-party data such as EDGAR and FAOSTAT where a country reports none), category `M.0.EL`, entities `CH4`, `N2O` and `FGASES (AR6GWP100)`; category `3.A`, entity `CH4` (added 10 Dec 2026; the other columns stayed byte for byte the same).
- **Use:** the climate model, other greenhouse gases ([../../docs/climate_co2.md](../../docs/climate_co2.md)); livestock
  methane: [../../docs/livestock_climate.md](../../docs/livestock_climate.md).
- **Values:** gigagrams (thousand tonnes) per year converted to tonnes per year, exact decimals. The file
  gives three significant digits. Methane mostly comes from cattle, rice, waste, coal, oil and gas;
  nitrous oxide mostly from fertilised soils and manure; F-gases from cooling, insulation foams and
  electrical equipment. In 2023 the countries sum up to 317 Mt CH4, 10.5 Mt N2O and 1.55 Gt CO2 equivalent
  of F-gases (PRIMAP's world total: 317 Mt, 10.5 Mt and 1.55 Gt); livestock 118.2 Mt CH4 (118 Mt).
- **Countries:** ISO codes of the source; the groups (EARTH, ANNEXI, NONANNEXI, AOSIS, BASIC, EU27BX,
  LDC, UMBRELLA) and ANT (the former Netherlands Antilles) are left out. 205 countries from the source.
- **Written as 0:** Bermuda is in the climate region sets but not in the source. It is written as 0 in
  every year, so the climate model can learn a value for every country of its set; the engine never
  fills in a missing value itself. 44 small countries have methane and nitrous oxide but no F-gas value
  in the source (ABW AIA ATG BHS BRB BTN COK COM DJI ERI ETH FSM GMB GNB GUY HTI KGZ KIR KNA LAO LBR MAC
  MDV MHL NIU NPL NRU PLW PNG SHN SLB SLE SWZ SYC TCA TKL TLS TON TUV TZA UGA VCT VGB VUT); their F-gases
  are written as 0 in every year. PRIMAP's world total does not count them either (see above). 7 have no
  livestock methane in the source (ABW AIA MDV MHL SHN TCA VGB); it is written as 0 in every year.
- **Region set:** `regions.csv` lists all 206 countries of the file (all three series in every year 1990–2023).
- **Version:** v2.6 is the last version under CC BY 4.0; later versions have another licence.

## Source and licence
Guetschow, J.; Busch, D.; Pflueger, M. (2024): The PRIMAP-hist national historical emissions time series
v2.6 (1750-2023). zenodo. https://doi.org/10.5281/zenodo.13752654. Licence: CC BY 4.0 (see `LICENSE`).
Method: Guetschow et al. 2016, Earth Syst. Sci. Data 8, 571–603, https://doi.org/10.5194/essd-8-571-2016.
Built with `tools/make_primap_gases_pack.py`.
