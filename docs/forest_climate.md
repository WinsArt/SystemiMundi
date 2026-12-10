# Forests and climate: the forest area changes the CO₂ from land use

*German translation: [de/wald_klima.md](de/wald_klima.md)*

A coupled model. Until now the forest model ([forest.md](forest.md)) and the CO₂ model
([climate_co2.md](climate_co2.md)) ran side by side: less clearing or new forest did not change the warming. In
this scenario **forest cleared or grown beyond its trend changes the CO₂ from land use** of the same year, and with
it the warming. One direction only: the warming does not change the forest.

- Scenario: `scenarios/forest_climate.toml` (171 countries, 2025–2050) with the model files `forest_species` and
  `forest_carbon` and the CO₂ files of `climate_co2.toml`. "What if" with the constants of the forest model
  (`change_factor`, `planting`), of `forest_carbon` (`carbon_per_hectare`, `regrowth_years`) and of the CO₂ model.
- Data: `wdi_forest_2026`, `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`, `ceds_so2_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (profile `open` only).
- Formulas: [formulas/forest_climate.md](formulas/forest_climate.md). Assumptions:
  [assumptions/forest_climate.md](assumptions/forest_climate.md).

```
systemimundi --data data run --scenario scenarios/forest_climate.toml --set modules.stock_flow.forest.constants.change_factor.value=0
systemimundi --data data run --scenario scenarios/forest_climate.toml --set modules.stock_flow.forest.constants.planting.value=0.002
```

## How the coupling is made
The CO₂ from land-use change of the Global Carbon Budget already holds the clearing and regrowth of the past; the
CO₂ model carries it on per country with its trend. To count no forest twice, the model file `forest_carbon`
follows a **reference forest** with the trend of 2014–2023 (change factor 1, no planting) next to the forest of the
scenario, and gives only the CO₂ of the **difference**:

- forest cleared beyond the reference emits its carbon in the year it is cleared; clearing avoided saves it;
- forest grown beyond the reference takes up the same carbon slowly: each year 1/20 of what is still missing.

On the trend both forests are the same and the CO₂ of the forest is exactly 0: the land use of every country is
then that of `climate_co2.toml` bit for bit. The scenario replaces one line of `co2_land_use`: land use = the trend
of the land use + the CO₂ of the forest. The forest model runs before the CO₂ model in the same year.

A hectare of forest holds 263 t CO₂ in its living biomass (world mean of FAO FRA 2020); soil and dead wood are not
counted.

## Countries
Both models must run for the same countries: the 171 of the CO₂ set (177) that are also in the forest pack. Left
out are Belgium, Hong Kong, Luxembourg, Macao, Nauru and Sudan (no forest area for all years). Their emissions are
held constant in the rests of the scenario, together with those outside the 177 countries (test
`forest_climate.rs` recalculates them from the packs).

## Results (10 Dec 2026)
| 2050, 171 countries | forest (million km²) | CO₂ of the forest 2025 / 2050 (Gt) | summed 2025–2050 (Gt) | warming |
|---|---|---|---|---|
| **trend of 2014–2023** (= `climate_co2.toml`) | **39.4** | **0 / 0** | **0** | **2.032 °C** |
| no change, `change_factor = 0` | 40.3 | −2.09 / −1.25 | −41 | 2.014 °C |
| twice as fast, `change_factor = 2` | 38.6 | +2.09 / +0.91 | +37 | 2.049 °C |
| planting 0.2 % of the land a year, `planting = 0.002` | 45.7 | −1.38 / −5.04 | −93 | 1.991 °C |
| no change and planting | 46.6 | −2.09 / −5.91 | −114 | 1.981 °C |
| planting, regrowth 60 years | 45.7 | −1.38 / −3.12 | −60 | 2.006 °C |

The land use of these countries is 4.4 Gt CO₂ a year on the trend.

- **Stopping the clearing saves about 2 Gt CO₂ a year at once**, almost half of the land use. Most of it is in
  Brazil (19 Gt by 2050), Angola, Tanzania and the DR Congo. Where the forest grew (China, Russia, Europe) the
  growth stops too, and the young forest it would have added takes up nothing: China emits 5 Gt more by 2050.
- **New forest acts slowly.** In the first year planting mostly offsets clearing (the model counts net area);
  the uptake of new forest grows year by year to 5 Gt in 2050.
- **The warming moves by hundredths of a degree** by 2050 (−0.04 °C with planting), because 93 Gt is little
  against the about 1060 Gt of CO₂ emitted in all from 2024 to 2050.

## Limits
- **Net area per country.** The FAO forest area is the balance of clearing and new forest. Planting in a country
  that loses forest first counts as avoided clearing with the full carbon of old forest, which overstates its
  effect in the first years.
- **One carbon value for all forests.** 263 t CO₂/ha is the world mean of living biomass; tropical forests hold
  more, boreal ones less; soil carbon and wood products are not counted.
- **Growth as a share.** New forest takes up 1/20 of the missing carbon each year (IPCC default of 20 years); real
  growth curves are slower at first.
- **One direction:** warming, fire and drought do not change the forest; cropland and wood are not linked yet.
