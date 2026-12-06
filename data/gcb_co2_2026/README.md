# CO₂ emissions by country, 1950–2025 (Global Carbon Budget 2026)

| Series | Unit | Meaning |
|---|---|---|
| `co2` | tCO2/year | territorial CO₂ emissions from fossil fuels and cement, without international bunker fuels |

- **Source:** sheet "Territorial Emissions" of `National_Fossil_Carbon_Emissions_2026_v0.1.xlsx` of the
  Global Carbon Budget 2026 (ICOS Carbon Portal, https://doi.org/10.18160/GCP-2026). Version 0.1 is a
  first release; later versions may change values.
- **Use:** the climate model ([../../docs/climate_co2.md](../../docs/climate_co2.md)).
- **Values:** the file gives million tonnes of carbon; multiplied by 3.664 (the factor the file gives:
  1 t carbon = 3.664 t CO₂) and by 1 000 000, exact decimals. "Territorial" means emitted inside the
  country; emissions caused by imported goods are not counted here.
- **Countries:** GCB names matched to the countries of the pack `countries` (19 spellings differ, e.g.
  "USA", "Russia"; list in the tool). Regions, bunker fuels, the statistical difference and the world
  total are left out. 219 countries.
- **Region set:** `regions.csv` lists the 177 countries with CO₂ and GDP (pack `wdi_gdp_2026`) above 0 in
  every year 1990–2024. Left out for gaps in the GDP series, among others: Afghanistan, Cuba, North
  Korea, Serbia, Montenegro, Kosovo, Syria, Venezuela, Yemen, Somalia, South Sudan, Taiwan.

## Source and licence
Global Carbon Project (2025). Supplemental data of Global Carbon Budget 2026 (National Fossil Carbon
Emissions 2026 v0.1) [Data set]. ICOS Carbon Portal. https://doi.org/10.18160/GCP-2026
Licence: CC BY 4.0 (ICOS data licence, see `LICENSE`). Method: Andrew, R. M. and Peters, G. P.: The
Global Carbon Project's fossil CO2 emissions dataset (2026v11), https://zenodo.org/records/23667912.
Built with `tools/make_co2_gdp_packs.py`.
