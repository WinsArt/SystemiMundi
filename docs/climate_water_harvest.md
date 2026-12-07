# Climate, water and harvest: heat, water shortage and droughts

*German translation: [de/klima_wasser_ernte.md](de/klima_wasser_ernte.md)*

The fifth coupled model joins the three before it: climate → harvest ([climate_harvest.md](climate_harvest.md)),
climate → water and droughts ([climate_water.md](climate_water.md)) and water → harvest
([water_harvest.md](water_harvest.md), so far for one country). It asks: **how much cereals do heat, water
shortage and more frequent droughts cost every country by 2050?** In one scenario the CO₂ model warms the
Earth; the water model reads the warming of the same year and gives every country its water stress and its
chance of a drought year; the cereal model reads all three. One direction only: the harvest does not change
the water or the CO₂.

- Scenario: `scenarios/food_water_climate.toml` (140 countries, 2025–2050). "What if" with
  `--set modules.stock_flow.cereals.constants.drought_loss.value=0.05`, `ky`, `heat_scale` and all factors
  of the CO₂, water and population models.
- Web page: section "Climate", the line "Harvest with water and droughts" with the three causes and the
  chosen country; the sliders of the harvest and water lines change it too ([web.md](web.md)).
- Data: as climate_harvest.md and climate_water.md, and `fao_land_use_2026` (cropland and land equipped
  for irrigation, FAOSTAT; profile `open` only). Its region set now lists every country with both areas in
  2014–2024 (187 instead of 136).
- Formulas: [formulas/climate_water_harvest.md](formulas/climate_water_harvest.md). Assumptions:
  [assumptions/climate_water_harvest.md](assumptions/climate_water_harvest.md).

```
systemimundi --data data run --scenario scenarios/food_water_climate.toml
```

## Three causes
```
yield = trend yield × heat factor × irrigation factor × drought factor
```
- **Heat**: as in [climate_harvest.md](climate_harvest.md): maize 7.4 %, wheat 6.0 %, rice 3.2 % per degree
  above the warming of 2024 (Zhao et al. 2017), weighted by the crops of the country.
- **Irrigation water**: as long as a country withdraws at most its renewable water (water stress at most
  100 %), its irrigation is taken as covered. Above 100 %, the share of the withdrawal that the renewable
  water still covers falls, against that of 2022 with which the yield trend was reached. On the irrigated
  share of the cropland that costs yield as in [water_harvest.md](water_harvest.md) (FAO, ky = 1).
- **Droughts**: a drought year costs a country about 10 % of its cereal harvest (Lesk et al. 2016:
  droughts 1964–2007, −10.1 % of the national production). The trend of 2015–2024 already holds the drought
  years of that climate, so only the change of the chance counts: Morocco 45 → 70 % costs 2.6 %, India
  12 → 11 % gains 0.2 %. The model gives the expected harvest of a year, not a single dry or wet year.

## Results (6 Dec 2026)
| 2050, 140 countries | warming | world (bn t) | below trend | heat alone | droughts alone | irrigation alone | Egypt | Morocco | Spain | India |
|---|---|---|---|---|---|---|---|---|---|---|
| file values | 2.03 °C | 3.67 | −4.3 % | −3.84 % | −0.46 % | −0.06 % | −14.5 % | −6.5 % | −5.7 % | −2.9 % |
| `drought_loss` 0.05 / 0.15 | 2.03 °C | 3.68 / 3.66 | −4.1 / −4.6 % | −3.84 % | −0.23 / −0.70 % | −0.06 % | −13.5 / −15.5 % | −5.3 / −7.8 % | −4.9 / −6.5 % | −3.0 / −2.9 % |
| `ky = 1.25` | 2.03 °C | 3.67 | −4.4 % | −3.84 % | −0.46 % | −0.08 % | −16.6 % | −6.5 % | −5.7 % | −2.9 % |
| half the heat losses, `heat_scale = 0.5` | 2.03 °C | 3.74 | −2.4 % | −1.92 % | −0.46 % | −0.06 % | −12.8 % | −4.6 % | −3.7 % | −1.4 % |
| withdrawal as in 2022, `withdrawal_growth = 0` | 2.03 °C | 3.67 | −4.3 % | −3.84 % | −0.46 % | −0.02 % | −8.6 % | −6.5 % | −5.7 % | −2.9 % |
| slow water saving, `water_saving = −0.003` | 2.03 °C | 3.67 | −4.4 % | −3.84 % | −0.46 % | −0.10 % | −18.6 % | −6.5 % | −5.7 % | −2.9 % |
| cleaner air, `so2_change = −0.05` | 2.32 °C | 3.60 | −6.2 % | −5.49 % | −0.68 % | −0.07 % | −17.2 % | −9.1 % | −8.2 % | −4.2 % |
| less CO₂, `intensity_extra = −0.03` | 1.90 °C | 3.70 | −3.5 % | −3.11 % | −0.37 % | −0.06 % | −13.2 % | −5.4 % | −4.6 % | −2.4 % |

"Alone": the world harvest with only that factor, against the trend. The trend is 3.83 bn t (Cape Verde,
whose yield trend is 0, counts with 0).

- **Heat costs most, everywhere.** It takes 3.8 of the 4.3 % of the world.
- **Droughts add a tenth.** Worldwide 0.5 %, but in North Africa and the Middle East 2–3 % (Morocco,
  Tunisia, Algeria, Jordan, Saudi Arabia, Egypt), where the drought chance rises most.
- **Water shortage hits few countries hard.** Only 6 countries lack irrigation water in 2050 (Egypt,
  Jordan, Turkmenistan, Algeria, Libya, Tunisia): they already withdraw more than their renewable water, and
  their towns and industry withdraw more while the water falls ([climate_water.md](climate_water.md),
  "Withdrawal"). Egypt, with 95 % of its cropland irrigated, loses 8.8 % to it; together with heat and
  droughts 14.5 %, the most of all 140 countries, then Jordan (10.2 %). For the world it is 0.06 %. With the
  withdrawal as in 2022 Egypt would lose 8.6 %; with slow water saving (0.3 % a year) 18.6 %, and 10
  countries would lack irrigation water.

## Limits
- **As in the three models it joins**: country means, pattern scaling, losses per degree without
  adaptation, agriculture withdraws as in 2022 ([climate_harvest.md](climate_harvest.md),
  [climate_water.md](climate_water.md), [water_harvest.md](water_harvest.md)).
- **Heat and drought may count twice.** Zhao et al. 2017 include studies whose warm years were also dry;
  Lesk et al. 2016 separate droughts from heat waves, but the two often come together. The sum may be a
  little too large.
- **The drought index overstates deserts** ([climate_water.md](climate_water.md)): the drought losses of
  Egypt, Libya and the Gulf states are rather upper bounds.
- **Shortage is shared evenly.** When the renewable water no longer covers the withdrawal, every sector
  gets the same share less; farmers may get less than towns (or more).
- **Irrigation water is missing only above 100 % water stress.** A country at 80 % may already lack water
  in dry regions and seasons; a country at 140 % may get by with reuse and fossil groundwater as long as its
  water does not fall. The model counts only the change against 2022.
- **Expected values.** A drought year costs 10 % in that year; the model spreads this over the years by
  the chance. Single bad years, stocks and trade are not in it ([food_market.md](food_market.md)).
