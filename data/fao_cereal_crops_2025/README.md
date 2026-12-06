# Wheat, rice and maize by country, 1961–2024 (FAOSTAT)

| Series | Unit | Meaning |
|---|---|---|
| `wheat_production` | t/year | wheat harvested (FAO item 15) |
| `rice_production` | t/year | rice harvested, paddy (FAO item 27) |
| `maize_production` | t/year | maize harvested (FAO item 56) |

- **Source:** FAOSTAT "Crops and livestock products" (QCL), the same bulk file as `fao_cereals_2025`.
- **Use:** the shares of the three crops in a country's cereals, for the loss of yield per degree of
  warming per crop ([../../docs/climate_harvest.md](../../docs/climate_harvest.md)).
- **Values:** tonnes per year as FAO gives them. The three are parts of FAO's cereals (item 1717, in
  `fao_cereals_2025`); the rest is barley, sorghum, millet, oats, rye and others. 2015–2024 the world's
  cereals were 25.7 % wheat, 25.7 % rice (paddy) and 38.5 % maize.
- **Written as 0:** where a country has cereal production in a year but FAO lists no row for a crop, the
  crop is not grown there (e.g. rice in most of Europe); 7717 of 31659 values. The tool checks that the
  three crops together are never more than the cereals (FAO's rounding aside).
- **Countries:** matched by M49 code; 185 countries with cereal values. Region set (`regions.csv`): that
  of `fao_cereals_2025`.
- **Licence:** CC BY 4.0 with the FAO Statistical Database Terms of Use; open profile only, like the other
  FAO packs ([../../docs/data.md](../../docs/data.md)).

## Source and licence
FAO. 2025. FAOSTAT: Crops and livestock products. Accessed on 5 December 2026.
https://www.fao.org/faostat/en/#data/QCL Licence: CC-BY-4.0, with the FAO Statistical Database Terms of
Use (see `LICENSE`). Built with `tools/make_fao_crops_pack.py`.
