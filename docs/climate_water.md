# Climate and water: warming changes the renewable water and the droughts

*German translation: [de/klima_wasser.md](de/klima_wasser.md)*

The fourth coupled model. It asks: **how does the warming of the CO₂ forecast change the water of every
country by 2050?** In one scenario the CO₂ model ([climate_co2.md](climate_co2.md)) warms the Earth, and a
water model reads the warming of the same year: every degree above the warming of 2024 changes the
renewable water of every country, through its rain and through evaporation. The withdrawal of 2022 grows
with the people and the GDP of the same year (see [Withdrawal](#withdrawal)), and the water stress follows ([water_sectors.md](water_sectors.md)). The same model gives the chance of a
drought year in every country (see [Droughts](#droughts)). One direction only: the water does not
change the CO₂.

- Scenario: `scenarios/water_climate.toml` (152 countries, 2025–2050), model file `models/water_climate.toml`.
  "What if" with `--set modules.stock_flow.freshwater.constants.runoff_elasticity.value=3`,
  `--set modules.stock_flow.freshwater.constants.drought_threshold.value=-2` and all factors
  of the CO₂ model and the population model.
- Web page: section "Climate", the line "Water" with the chosen country (water and droughts) and the
  slider "How strongly runoff follows rain" ([web.md](web.md)).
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
| cleaner air, `so2_change = −0.05` | 2.32 °C | 92 | 14 → 14 | −14.2 % | +8.7 % | −18.5 % |
| less CO₂, `intensity_extra = −0.03` | 1.90 °C | 92 | 14 → 14 | −8.0 % | +4.9 % | −10.5 % |

The Mediterranean dries: Tunisia, Portugal, Malta, Lebanon, Spain and Morocco lose 10–13 % of their
renewable water by 2050; Tunisia's water stress rises from 99 % to 108 %, Spain's from 44 % to 45 %,
Egypt's from 143 % to 156 %. South Asia gets wetter: India +6 %, its water stress 67 % → 63 %. The
deserts of the Arabian Peninsula and the Sahel get much more water in percent (Oman +32 %), because a
little more rain is much compared to almost none; there, the model is least reliable (see Limits).

The number of countries above 100 % hardly changes by 2050: those that cross (Tunisia) are few, and Oman
falls below. The water stress was already above 100 % in 14 countries
in 2022; the warming makes most of the others drier, but by a tenth, not by half.

## Withdrawal
The withdrawal of 2022 is split by the shares of its sectors (World Bank WDI from FAO AQUASTAT): water for
households grows with the people of the engine's population model, water for industry (with the cooling of
power plants) with the GDP of the CO₂ model, and both need about 1 % less water every year for the same
use (Wada et al. 2016, Water Futures and Solutions: 0.3–1.2 % a year, in the middle-of-the-road scenario
0.6–1.1 %). Water for agriculture stays as in 2022, like the cereal area of the harvest models.

```
withdrawal of the year = agriculture + industry × GDP / GDP of 2022 × efficiency + households × people / people of 2022 × efficiency
```

| 2050, 152 countries | countries whose withdrawal grows | median change | Tunisia | Egypt | Germany |
|---|---|---|---|---|---|
| file values | 87 | +1.2 % | 99 → 108 % | 143 → 156 % | 35 → 28 % |
| withdrawal as in 2022, `withdrawal_growth = 0` | 0 | 0 % | 99 → 113 % | 141 → 145 % | 35 → 36 % |
| slow saving, `water_saving = −0.003` | 131 | +8.2 % | 99 → 113 % | 143 → 164 % | 35 → 33 % |
| fast saving, `water_saving = −0.012` | 77 | +0.3 % | 99 → 107 % | 143 → 154 % | 35 → 26 % |
| fewer births, `birth_rate_factor = 0.8` | 76 | +0.4 % | 99 → 106 % | 143 → 152 % | 35 → 26 % |

The last three columns are the water stress of 2025 → 2050. The withdrawal grows most where many people are
added and the economy grows fast: the Democratic Republic of the Congo and the Central African Republic
+67–69 %, Angola, Côte d'Ivoire and Benin +42–44 %, Nigeria +13 %, the USA +11 %, Egypt +7 %. Germany uses
23 % less, because saving outruns its slow growth. Tunisia withdraws 4 % less (mostly agriculture, which
stays), so its stress rises less than with the withdrawal of 2022.

## Droughts
A drought year is a year in which the drought index SPEI-12 (standardized precipitation evapotranspiration
index over 12 months, Vicente-Serrano et al. 2010) is at or below −1: a moderate drought or worse
(McKee et al. 1993). The index compares the water balance (rain minus the water a warmer air could
evaporate) with its long-term distribution; 0 is normal, every unit is one standard deviation. The same
CMIP6 country means of the World Bank give the mean SPEI-12 of every country in 1995–2014 and in
2040–2059; divided by the 1.15 °C between them, that is the change per degree: Spain −0.62, Morocco
−0.96, Egypt −1.54, Germany −0.29, India +0.14; 169 of 232 countries get drier.

The model moves the mean with the warming above that of 1995–2014 (0.85 °C) and takes the yearly values
to spread around it like a normal distribution with spread 1; the chance of a drought year is the share
of that distribution at or below −1. With a mean of 0 that is 15.4 % (about one year in six or seven).

```
mean index of the year = mean of 1995–2014 + change per degree × (warming − 0.85 °C)
chance of a drought year = share of a normal distribution (that mean, spread 1) at or below −1
```

| 2050, 152 countries | warming | countries with more drought years than in 2025 | more than one drought year in three (2025 → 2050) | Spain | Morocco | Germany | India |
|---|---|---|---|---|---|---|---|
| file values | 2.03 °C | 117 | 19 → 56 | 29 → 44 % | 45 → 70 % | 21 → 27 % | 12 → 11 % |
| severe droughts only, `drought_threshold = −1.5` | 2.03 °C | 117 | 5 → 18 | 15 → 26 % | 26 → 50 % | 10 → 14 % | 6 → 5 % |
| extreme droughts only, `drought_threshold = −2` | 2.03 °C | 117 | 0 → 7 | 7 → 13 % | 13 → 30 % | 5 → 6 % | 2 → 2 % |
| `spei_spread` 0.7 / 1.3 | 2.03 °C | 117 | 14 → 41 / 35 → 70 | 22 → 42 / 33 → 46 % | 43 → 77 / 46 → 66 % | 13 → 20 / 27 → 32 % | 6 → 5 / 18 → 16 % |
| cleaner air, `so2_change = −0.05` | 2.32 °C | 117 | 20 → 64 | 30 → 52 % | 46 → 79 % | 22 → 30 % | 12 → 10 % |
| less CO₂, `intensity_extra = −0.03` | 1.90 °C | 117 | 19 → 48 | 29 → 41 % | 45 → 66 % | 21 → 26 % | 12 → 11 % |

Already in 2025 most chances are above 15 %: the means of 1995–2014 lie below 0 in 164 of 232 countries
(the index of the World Bank is standardized against an earlier period), and 2025 is about 0.5 °C warmer
than 1995–2014. By 2050 the Mediterranean, North Africa and the Middle East get a drought year every
second year or more often (Morocco 70 %, Algeria 89 %, Jordan 91 %); Spain from about one year in three to
almost one in two. South Asia stays as it is (India 11 %).

## Limits
- **Whole countries, whole years.** A country's mean hides dry regions and dry seasons; floods are not in
  it, and droughts only as a chance per year of the whole country (not how long or where).
- **The drought index and deserts.** The SPEI counts the water a warmer air *could* evaporate. Where there
  is almost no water (Sahara, Arabian Peninsula: Egypt 71 → 93 %, Libya, Saudi Arabia), it overstates
  the drying: there is nothing left to evaporate. The drought chance of desert countries is a property of
  the index more than of their water.
- **Spread fixed at 1.** The yearly values of a country are taken to spread like a normal distribution by
  1 around the mean; that warming also makes the years more variable is left out (`spei_spread` 0.7–1.3
  shows how much it matters).
- **Droughts do not change the water here.** The water factor uses the mean change of rain and
  evaporation; drought years are shown beside it, not taken off the water or the harvest.
- **Pattern scaling.** The change per degree comes from SSP2-4.5 around 2050 and is used for every warming;
  the models agree on the sign in many places but not everywhere (the median hides the spread).
- **Runoff sensitivities** are those of large river basins (Tang and Lettenmaier 2012), used for every
  country; in deserts a few millimetres more rain give a large share but little water.
- **Withdrawal**: agriculture stays as in 2022 (no new irrigation); households and industry grow
  in proportion to people and GDP, with the same saving for every country; that water per person rises with
  income in poor countries is left out; no desalination. The water stress is the World Bank's (FAO AQUASTAT) and often older than 2022
  ([water_sectors.md](water_sectors.md)).
- **No feedback**: less water and more droughts do not change the harvest here (that is
  [climate_water_harvest.md](climate_water_harvest.md)), and nothing changes the CO₂.
