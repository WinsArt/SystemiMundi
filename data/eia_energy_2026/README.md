# Total energy consumption by country, 1980–2024 (EIA)

| Series | Unit | Meaning |
|---|---|---|
| `energy` | EJ/year | total energy consumption of all energy sources (primary energy) |

- **Source:** U.S. Energy Information Administration (EIA), International data, bulk file `INTL.zip`
  (https://www.eia.gov/opendata/bulk/INTL.zip), series "Total energy consumption" in terajoules
  (`INTL.44-2-<country>-TJ.A`), last updated 25 March 2026.
- **Use:** the climate model with energy ([../../docs/climate_co2.md](../../docs/climate_co2.md)).
- **Values:** terajoules divided by 1 000 000 to exajoules, exact decimals of the published numbers; years
  without a value ("--") are left out. Example 2024: China 180 EJ, USA 99.8 EJ, Germany 10.5 EJ.
- **Countries:** EIA's codes are ISO 3166 alpha-3, matched to the pack `countries`; aggregates (regions,
  OPEC, the world) and former states (Soviet Union, East and West Germany, Yugoslavia) are left out.
  215 countries; for the successor states of the Soviet Union, Yugoslavia and Czechoslovakia the series
  start in 1992 or 1993.
- **Region set:** `regions.csv` lists the 175 countries of the region set `gcb_co2_2026` with energy above
  0 in every year 2000–2024 (Andorra and Tuvalu have no energy series).

## Source and licence
Source: U.S. Energy Information Administration (Mar 2026), International Energy Statistics, Total energy
consumption. EIA data are U.S. government publications in the public domain; the EIA asks for an
acknowledgment with the publication date (`LICENSE`, terms in `LICENSES/LicenseRef-EIA-PublicDomain.txt`).
Built with `tools/make_eia_energy_pack.py`.
