# Climate and water: warming changes the renewable water

*German translation: [de/klima_wasser.md](de/klima_wasser.md)*

The fourth coupled model. It asks: **how does the warming of the CO₂ forecast change the water of every
country by 2050?** In one scenario the CO₂ model ([climate_co2.md](climate_co2.md)) warms the Earth, and a
water model reads the warming of the same year: every degree above the warming of 2024 changes the
renewable water of every country, through its rain and through evaporation. With the withdrawal of 2022
the water stress follows ([water_sectors.md](water_sectors.md)). One direction only: the water does not
change the CO₂.

- Scenario: `scenarios/water_climate.toml` (152 countries, 2025–2050), model file `models/water_climate.toml`.
  "What if" with `--set modules.stock_flow.freshwater.constants.runoff_elasticity.value=3` and all factors
  of the CO₂ model and the population model.
- Web page: section "Climate", the line "Water" with the chosen country and the slider "How strongly runoff
  follows rain" ([web.md](web.md)).
- Data: `cckp_cmip6_2026` (World Bank Climate Change Knowledge Portal, CMIP6), `wdi_water_sectors_2026`,
  `wdi_gdp_2026` (profile `open` only), `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`,
  `ceds_so2_2025`, `un_wpp_2024_population`, `un_wpp_2024_ages` ([data.md](data.md)).
- Formulas: [formulas/climate_water.md](formulas/climate_water.md). Assumptions:
  [assumptions/climate_water.md](assumptions/climate_water.md).

```
systemimundi --data data run --scenario scenarios/water_climate.toml
```

## Rain and evaporation per degree
**Rain.** The CMIP6 climate models give for every country how its precipitation changes from 1995–2014
to 2040–2059 under SSP2-4.5 (the World Bank's Climate Change Knowledge Portal averages the median of the
models over the land of each country). Divided by the global warming between the two periods (1.15 °C,
IPCC AR6), that is the change per degree of global warming ("pattern scaling"): Spain −4.8 %, Morocco
−4.3 %, Tunisia −6.8 %, Germany +1.3 %, India +6.6 %, Egypt +0.8 %. The later periods give nearly the same
values per degree. Runoff, what rivers and groundwater get, changes more than rain: about 1 to 3 times as
much (Tang and Lettenmaier 2012); the model takes 2.

**Evaporation.** A warmer country loses more water to the air: at the same rain the runoff falls by about
2–6 % per degree of the country's own warming (Tang and Lettenmaier 2012); the model takes 4 %. Land
warms faster than the oceans: Spain 1.3 °C, Egypt 1.4 °C, India 1.0 °C per degree of global warming (same CMIP6 data).

```
water change per degree = 2 × rain change per degree − 4 % × the country's own warming per degree
```

## Countries
Both models must compute for the same countries. The 152 countries are those of the CO₂ set
(`gcb_co2_2026`, 177) with withdrawal shares and water stress of 2022 (`wdi_water_sectors_2026`, 166).
Left out: 25 countries (small islands and territories, and Israel, Ukraine, Lithuania, Cyprus, Bosnia and
Herzegovina, North Macedonia, Brunei without water data); their emissions are in the rests of the
scenario (`other_fossil` 2.09 Gt, `land_use_rest` 0.032 Gt, `ch4_rest` 11.6 Mt, `n2o_rest` 0.439 Mt,
`fgases_rest` 0.047 Gt, `so2_rest` 6.25 Mt), so the world's emissions stay the same. The warming in 2050
differs from `climate_co2.toml` by less than 0.001 °C (test `climate_water.rs`).

## Results (6 Dec 2026)
| 2050, 152 countries | warming | countries with less water | water stress above 100 % (2025 → 2050) | Spain | India | Tunisia |
|---|---|---|---|---|---|---|
| file values | 2.03 °C | 92 | 14 → 14 | −9.9 % | +6.1 % | −12.9 % |
| `runoff_elasticity` 1 / 3 | 2.03 °C | 134 / 80 | 14 → 15 / 14 | −6.7 / −13.2 % | +1.6 / +10.5 % | −8.3 / −17.5 % |
| `runoff_heat` −0.02 / −0.06 | 2.03 °C | 74 / 117 | 14 → 14 | −8.2 / −11.7 % | +7.5 / +4.7 % | −11.1 / −14.8 % |
| cleaner air, `so2_change = −0.05` | 2.32 °C | 92 | 14 → 15 | −14.2 % | +8.7 % | −18.5 % |
| less CO₂, `intensity_extra = −0.03` | 1.90 °C | 92 | 14 → 14 | −8.0 % | +4.9 % | −10.5 % |

The Mediterranean dries: Tunisia, Portugal, Malta, Lebanon, Spain and Morocco lose 10–13 % of their
renewable water by 2050; Tunisia's water stress rises from 99 % to 113 %, Spain's from 43 % to 48 %,
Egypt's from 141 % to 145 %. South Asia gets wetter: India +6 %, its water stress 66 % → 63 %. The
deserts of the Arabian Peninsula and the Sahel get much more water in percent (Oman +32 %), because a
little more rain is much compared to almost none; there, the model is least reliable (see Limits).

The number of countries above 100 % hardly changes by 2050: those that cross (Tunisia, with cleaner air
also Barbados) are few, and Oman falls below. The water stress was already above 100 % in 14 countries
in 2022; the warming makes most of the others drier, but by a tenth, not by half.

## Limits
- **Whole countries, whole years.** A country's mean hides dry regions and dry seasons; droughts and
  floods are not in it (they change more than the mean).
- **Pattern scaling.** The change per degree comes from SSP2-4.5 around 2050 and is used for every warming;
  the models agree on the sign in many places but not everywhere (the median hides the spread).
- **Runoff sensitivities** are those of large river basins (Tang and Lettenmaier 2012), used for every
  country; in deserts a few millimetres more rain give a large share but little water.
- **Withdrawal stays as in 2022**: no growth of people, farms and industry, no saving and no
  desalination. The water stress is the World Bank's (FAO AQUASTAT) and often older than 2022
  ([water_sectors.md](water_sectors.md)).
- **No feedback**: less water does not change the harvest here (that is [water_harvest.md](water_harvest.md),
  for one country) and nothing changes the CO₂.
