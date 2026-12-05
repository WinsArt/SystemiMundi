# Cereals by country, 1961–2024 (FAOSTAT)

Series of FAO item 1717 "Cereals; primary": all cereals harvested for dry grain (wheat, rice, maize,
barley, sorghum, millet and others), not crops cut green for feed.

| Series | Unit | Meaning |
|---|---|---|
| `cereal_area` | ha | area harvested during the year |
| `cereal_yield` | t/ha | production per hectare harvested (FAO publishes kg/ha; divided by 1000, exact) |
| `cereal_production` | t/year | production during the year |

- **Countries:** FAO areas are matched to the countries of the pack `countries` by their M49 code.
  FAO's "China; mainland" is China (CHN); Hong Kong, Macao and Taiwan have their own rows.
- **Countries that split:** FAO reports the USSR, Yugoslavia, Czechoslovakia, Ethiopia PDR, Sudan
  (former), Belgium-Luxembourg and Serbia and Montenegro as one unit until they split. These units
  are not countries of the pack `countries` and are left out; their successors have values only from
  their first year (e.g. Russia from 1992).
- **Region set:** `regions.csv` lists the 141 countries with area, yield and production in every year
  1961–2023 and an area above 0 in each of these years. In 1990 they grew 87 % of the world's cereals
  (1.71 of 1.95 billion tonnes); most of the rest was grown in the USSR.
- **Values:** FAO estimates and imputes some values (flags E and I in the source); these are kept as
  published. An empty value means FAO has no value for this year.

## Source and licence
FAO. 2025. FAOSTAT: Crops and livestock products. Accessed on 5 December 2026.
https://www.fao.org/faostat/en/#data/QCL Licence: CC-BY-4.0, with the FAO Statistical Database Terms
of Use (see `LICENSE`). In SystemiMundi only in the profile `open` (`commercial = false`).
Built with `tools/make_fao_packs.py`.
