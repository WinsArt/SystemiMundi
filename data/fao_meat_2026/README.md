# Meat by country (FAOSTAT Food Balances)

| Series | Unit | Meaning |
|---|---|---|
| `meat_per_person` | kg/people/year | meat available as food per person, all kinds (carcass weight) |
| `meat_food` | t/year | meat used as food in the country |
| `meat_production` | t/year | meat produced in the country |
| `meat_kcal` | kcal/people/day | food energy from meat per person |
| `bovine_per_person`, `mutton_goat_per_person`, `pig_per_person`, `poultry_per_person` | kg/people/year | the four main kinds per person |
| `animal_kcal` | kcal/people/day | food energy from all animal products per person |

- **Source:** FAOSTAT Food Balances (2010–), the same bulk file as `fao_food_balances_2026`, items 2943
  (meat), 2731–2734 (bovine, mutton and goat, pig, poultry) and 2941 (animal products). Example 2022:
  Germany 71 kg of meat per person, Brazil 93 kg, China 70 kg, India 7.5 kg, Niger 7.9 kg.
- **Use:** meat and feed ([../../docs/livestock.md](../../docs/livestock.md)).
- **Countries:** the region set lists the 127 countries of the food balance region set with meat per
  person, food and production above 0 and a GDP (`wdi_gdp_2026`) in every year 2014–2023 (left out: New
  Caledonia, Syria, Taiwan, Venezuela, Yemen). `meat.csv` holds every country FAO has.
- **Income curve:** `tools/make_fao_meat_pack.py` also fits meat per person against GDP per person over
  these countries (means 2014–2023): a logistic curve in the logarithm of GDP per person, saturation 102 kg,
  slope 1.1, midpoint 14,676 USD2021PPP; used in `models/livestock_meat.toml`.
- **Profile:** `open` only, like the other FAOSTAT packs.

## Source and licence
FAO. 2026. FAOSTAT: Food Balances (2010-). Accessed on 6 December 2026.
https://www.fao.org/faostat/en/#data/FBS. CC BY 4.0 with the FAO Statistical Database Terms of Use (see
`LICENSE`). Built with `tools/make_fao_meat_pack.py`.
