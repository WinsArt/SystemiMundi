# Land use: cropland and irrigation by country, 1961–2024 (FAOSTAT)

| Series | Unit | Meaning |
|---|---|---|
| `cropland` | ha | arable land and permanent crops (FAO item 6620) |
| `irrigation_equipped` | ha | land area equipped for irrigation (FAO item 6690), whether irrigated in that year or not |

- **Use:** the share of cropland equipped for irrigation stands for the share of cereals that depends
  on irrigation water in the coupled model water → harvest ([../../docs/water_harvest.md](../../docs/water_harvest.md)).
- **Countries:** FAO areas are matched to the countries of the pack `countries` by their M49 code, as
  in `fao_cereals_2025`. Regions and historical units (USSR, Yugoslav SFR and others) are left out.
- **Region set:** `regions.csv` lists the 136 countries of the region set of `fao_cereals_2025` with
  both areas in every year 2014–2023 and cropland above 0 in each: the years the cereal models learn
  from. Left out for gaps: Ireland, Maldives, Nicaragua, Papua New Guinea, Vanuatu.
- **Values:** FAO publishes 1000 ha; multiplied by 1000 (exact). FAO estimates and imputes many values
  (flags E and I in the source; irrigation areas are often repeated from older AQUASTAT reports, like
  the water values in `wdi_water_sectors_2026`); these are kept as published. The equipped area can
  be larger than the cropland (irrigated pastures, different survey years).

## Source and licence
FAO. 2026. FAOSTAT: Land Use. Accessed on 5 December 2026.
https://www.fao.org/faostat/en/#data/RL Licence: CC-BY-4.0, with the FAO Statistical Database Terms
of Use (see `LICENSE`). In SystemiMundi only in the profile `open` (`commercial = false`).
Built with `tools/make_fao_land_pack.py`.
