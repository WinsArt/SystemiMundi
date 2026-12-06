# CO₂ from land-use change by country, 1950–2025 (Global Carbon Budget 2026)

| Series | Unit | Meaning |
|---|---|---|
| `luc_blue` | tCO2/year | net CO₂ from land-use change, bookkeeping model BLUE |
| `luc_oscar` | tCO2/year | the same, bookkeeping model OSCAR |
| `luc_luce` | tCO2/year | the same, bookkeeping model LUCE |

- **Source:** sheets "BLUE", "OSCAR" and "LUCE" of `National_LandUseChange_Carbon_Emissions_2026_v0.1.xlsx`
  of the Global Carbon Budget 2026 (ICOS Carbon Portal, https://doi.org/10.18160/GCP-2026). Version 0.1
  is a first release; later versions may change values.
- **Use:** the climate model, land use per country ([../../docs/climate_co2.md](../../docs/climate_co2.md)).
- **Values:** net emissions: CO₂ released by clearing forests and other land conversion minus CO₂ taken
  up where forests grow back; negative where regrowth is larger. The file gives million tonnes of carbon;
  multiplied by 3.664 (the factor the file gives) and by 1 000 000, exact decimals. The Global Carbon
  Budget's land-use estimate is the mean of the three models; the pack keeps each model, the climate model
  takes the mean. 2015–2024 the countries sum up to 5.8 (BLUE), 4.7 (OSCAR) and 4.9 (LUCE) Gt CO₂ a year.
- **Countries:** GCB names matched to the countries of the pack `countries` (20 spellings differ, list in
  the tool). DISPUTED, OTHER (areas not assigned to a country), Global and EU27 are left out. 197
  countries from the source.
- **Written as 0:** Aruba, Bermuda, Hong Kong and Macao are in the climate region sets but not in the
  source (no land-use data of their own, almost no land). They are written as 0 in every year, so the
  climate model can learn a value for every country of its set; the engine never fills in a missing
  value itself.
- **Region set:** `regions.csv` lists all 201 countries of the file (every one has all three series in
  every year 1950–2025).

## Source and licence
Global Carbon Project (2025). Supplemental data of Global Carbon Budget 2026 (National Land-Use Change
Carbon Emissions 2026 v0.1) [Data set]. ICOS Carbon Portal. https://doi.org/10.18160/GCP-2026
Licence: CC BY 4.0 (ICOS data licence, see `LICENSE`). Methods: Friedlingstein et al. 2026; BLUE
(Hansis et al. 2015, https://doi.org/10.1002/2014gb004997), OSCAR (Gasser et al. 2020,
https://doi.org/10.5194/bg-17-4075-2020), LUCE (Qin et al. 2024,
https://doi.org/10.1016/j.oneear.2024.04.002). Built with `tools/make_gcb_land_use_pack.py`.
