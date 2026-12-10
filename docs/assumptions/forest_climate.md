# Forests and climate: assumptions

*German translation: [../de/annahmen/wald_klima.md](../de/annahmen/wald_klima.md)*

Every number of `models/forest_carbon.toml` and `scenarios/forest_climate.toml` that is not already in
[forest.md](forest.md) (forest model) or [climate_co2.md](climate_co2.md) (CO₂, gases, warming), with its source.
Formulas: [../formulas/forest_climate.md](../formulas/forest_climate.md).

| Assumption | Value | Source and reason |
|---|---|---|
| CO₂ in the living biomass of a hectare of forest (`carbon_per_hectare`) | 263 t CO₂/ha (range 150–600) | FAO Global Forest Resources Assessment 2020: 662 Gt carbon in the forests of the world, 44 % in living biomass, on 4.06 billion ha = 72 t C/ha = 263 t CO₂/ha. Boreal forests hold less, tropical forests up to about 600. Soil, litter and dead wood are not counted |
| time new forest takes to grow its carbon (`regrowth_years`) | 20 years (range 10–60) | IPCC 2006 Guidelines, Volume 4: default transition period of 20 years for land converted to another use; fast plantations about 10, boreal forests longer. Each year the young forest takes up 1/20 of the carbon still missing |
| reference forest | trend of 2014–2023 (change factor 1, no planting) | the CO₂ from land use of the Global Carbon Budget already holds the clearing and regrowth of the trend; only the difference to it is added, so nothing is counted twice |
| cleared forest | emits all its carbon in the year it is cleared | burning and decay are faster than regrowth; wood products that keep carbon are not counted |
| net area | forest area of FAO is the balance of clearing and new forest per country | FAO gives no gross clearing per country and year; planting in a country that loses forest first offsets clearing |
| calibration years of the forest model | 2014–2023 (`until = 2023`), forest of 2023 at the start | the forest data end in 2023, the CO₂ model starts in 2025 (CO₂ data to 2024) |
| countries | 171: those of `gcb_co2_2026` that are also in `wdi_forest_2026` | Belgium, Hong Kong, Luxembourg, Macao, Nauru and Sudan have no forest area for all years |
| emissions outside the 171 | `other_fossil` 1.885 Gt, `land_use_rest` 0.0513 Gt, `ch4_rest` 10.5 Mt, `n2o_rest` 0.394 Mt, `fgases_rest` 0.0389 Gt CO₂ eq., `so2_rest` 5.66 Mt per year | the rests of the model files (outside the 177 countries) plus the 6 countries left out, from the packs: CO₂ mean 2015–2024 (0.160 Gt), land use mean of the three models 2020–2024 (0.018 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (2.99 Mt, 0.125 Mt, 6.3 Mt), SO₂ 2023 (0.11 Mt); rounded to three digits and checked by `forest_climate.rs` |

FAO (2020): Global Forest Resources Assessment 2020, Main report. Rome. IPCC (2006): 2006 IPCC Guidelines for
National Greenhouse Gas Inventories, Volume 4: Agriculture, Forestry and Other Land Use.
