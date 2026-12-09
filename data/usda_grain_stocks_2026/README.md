# Cereal stocks and consumption by country, market years 2010–2024 (USDA PSD)

| Series | Unit | Meaning |
|---|---|---|
| `stocks` | t | ending stocks of cereals at the end of the market year |
| `consumption` | t/year | domestic consumption of cereals in the market year (food, feed, seed, industry, waste) |

- **Source:** U.S. Department of Agriculture, Foreign Agricultural Service, Production, Supply and
  Distribution (PSD Online), bulk file `psd_grains_pulses_csv.zip`, dated 10 November 2026. USDA counts as
  stocks all grain not in use, wherever it is: on farms, in warehouses, at ports and mills, and in
  emergency reserves.
- **Use:** grain stocks as a buffer in the world market ([../../docs/grain_stocks.md](../../docs/grain_stocks.md)).
- **Cereals:** the sum of wheat, milled rice, corn, barley, sorghum, millet, oats, rye and mixed grain, like
  FAO's "Cereals - Excluding Beer" with rice as milled rice. 1000 t multiplied by 1000 (exact).
- **Years:** market years; 2023 is the season 2023/24 (for wheat in many countries July to June). The
  stocks of 2023 are those at the end of that season.
- **Countries:** PSD names matched to the pack `countries`; former states (Soviet Union, Yugoslavia,
  Czechoslovakia, EU-15) left out. 166 countries.
- **European Union:** PSD gives one value for the 27 member states. It is shared out in proportion to
  their mean cereal production 2014–2023 (pack `fao_cereals_2025`), rounded to whole tonnes, e.g.
  Germany 4.9 Mt and France 7.2 Mt of 31.7 Mt in 2023 – an assumption: the real stocks of a member state
  may differ.
- **No value:** the 11 countries of the region set `fao_food_balances_2026` that PSD does not list
  (Bahamas, Belize, Comoros, Dominica, Grenada, Maldives, New Caledonia, São Tomé and Príncipe,
  Timor-Leste, Saint Vincent and the Grenadines, Vanuatu) and Barbados after 2022 are written as 0. The
  United Kingdom is listed from 2016.
- **World:** 796 Mt of stocks at the end of 2023/24, 28 % of a year's consumption; China alone holds
  451 Mt (57 %).

## Source and licence
Source: U.S. Department of Agriculture, Foreign Agricultural Service: Production, Supply and Distribution.
Most information of the USDA is public domain; the USDA asks for credit (`LICENSE`, terms in
`LICENSES/LicenseRef-USDA-PublicDomain.txt`). The pack stays in the profile `open` because the shares of
the EU member states come from FAOSTAT. Built with `tools/make_usda_stocks_pack.py`.
