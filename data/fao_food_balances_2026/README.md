# Cereals: food balance by country, 2010–2024, and food energy per person (FAOSTAT)

| Series | Unit | Meaning (FAO element) |
|---|---|---|
| `production` | t/year | cereals produced, in balance terms: rice as milled rice (5511) |
| `imports`, `exports` | t/year | cereals imported and exported (5611, 5911) |
| `stock_variation` | t/year | change of the stocks; above 0 means stocks grew (5072) |
| `domestic_supply` | t/year | production + imports − exports − stock variation (5301) |
| `food`, `feed`, `seed`, `losses` | t/year | uses: food for people, animal feed, seed, losses after the harvest (5142, 5521, 5527, 5123) |
| `processing`, `other_uses`, `tourist_consumption`, `residuals` | t/year | further uses and what the balance cannot assign (5131, 5154, 5171, 5170) |
| `food_per_person` | kg/people/year | cereals available as food per person (645) |
| `food_kcal` | kcal/people/day | food energy from cereals per person and day (664) |
| `all_food_kcal` | kcal/people/day | food energy from all foods per person and day (item 2901 "Grand Total", 664) |

- **Item:** 2905 "Cereals - Excluding Beer" (wheat, rice, maize, barley and the other cereals with
  their products, without beer). One file `cereals_balance.csv`.
- **Use:** the food balance model ([../../docs/food_balance.md](../../docs/food_balance.md)).
- **Countries:** FAO areas are matched to the countries of the pack `countries` by their M49 code, as
  in `fao_cereals_2025`. Regions and historical units are left out.
- **Region set:** `regions.csv` lists the 132 countries of the region set of `fao_cereals_2025` with
  every value the model learns from in every year 2014–2023 (production, imports, exports, domestic
  supply, food, feed and the three values per person), and domestic supply, food and food per person
  above 0. Left out for gaps: Bhutan, Brunei, Burundi, Central African Republic, Cuba, Nicaragua,
  North Korea, Puerto Rico, Somalia.
- **Values:** FAO publishes 1000 t; multiplied by 1000 (exact). Values per person use FAO's population.
  An empty cell means FAO publishes no value. **One change:** where FAO publishes no export and the
  balance closes without it (production + imports − stock variation equals the domestic supply to
  within 2000 t, the rounding of the published values), the export is written as 0 (37 country-years).
  Elsewhere the balance closes to within rounding in most rows; FAO's domestic supply is kept as
  published where it does not (e.g. Viet Nam, Indonesia, Venezuela: up to 0.3 Mt).

## Source and licence
FAO. 2026. FAOSTAT: Food Balances (2010-). Accessed on 6 December 2026.
https://www.fao.org/faostat/en/#data/FBS Licence: CC-BY-4.0, with the FAO Statistical Database Terms
of Use (see `LICENSE`). In SystemiMundi only in the profile `open` (`commercial = false`).
Built with `tools/make_fao_fbs_pack.py`.
