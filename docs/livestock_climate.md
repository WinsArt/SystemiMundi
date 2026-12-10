# Meat and climate: the meat people eat changes the methane of livestock

*German translation: [de/tierhaltung_klima.md](de/tierhaltung_klima.md)*

A coupled model. Until now the livestock model ([livestock.md](livestock.md)) and the CO₂ model
([climate_co2.md](climate_co2.md)) ran side by side: eating less meat did not change the methane. In this scenario
**meat eaten beyond its trend changes the methane of livestock** of the same year, and with it the warming. One
direction only: the warming does not change the meat.

- Scenario: `scenarios/livestock_climate.toml` (124 countries, 2025–2050) with the model files `livestock_meat` and
  `livestock_methane` and the CO₂ files of `climate_co2.toml`. "What if" with the constants of the livestock model
  (`diet_change`, `growth_factor`), of `livestock_methane` (`methane_share`) and of the CO₂ model (`ch4_change` …).
- Data: `fao_meat_2026`, `primap_gases_2024` (with the new series `ch4_livestock`), `gcb_co2_2026`,
  `gcb_land_use_2026`, `ceds_so2_2025`, `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (profile
  `open` only, like the other FAOSTAT data).
- Formulas: [formulas/livestock_climate.md](formulas/livestock_climate.md). Assumptions:
  [assumptions/livestock_climate.md](assumptions/livestock_climate.md).

```
systemimundi --data data run --scenario scenarios/livestock_climate.toml --set modules.stock_flow.livestock.constants.diet_change.value=-0.02
systemimundi --data data run --scenario scenarios/livestock_climate.toml --set modules.stock_flow.livestock.constants.growth_factor.value=0
```

## How the coupling is made
The methane of the CO₂ model carries on the straight line of 2014–2023; that line already holds the meat of a
growing income. So the model file `livestock_methane` follows a **reference meat** (income on the line of the
calibration years, no change of diet) next to the meat of the scenario and gives only the methane of the
**difference**:

```
extra methane = (meat per person − reference meat per person) × people × methane per kg of meat
```

**Methane per kg of meat** is one value for all countries: 0.6 (the share of livestock methane from meat, not milk
or eggs; FAO GLEAM) × the livestock methane of the 124 countries (PRIMAP-hist category 3.A: enteric fermentation and
manure, 98 Mt CH₄ a year in 2014–2023) ÷ the meat they ate. That gives 0.20 kg of methane per kg of meat. A value per
country would be wrong where cattle are kept for milk or work: India has much livestock methane and eats little meat.

On the reference the extra methane is exactly 0 and the methane of every country is that of `climate_co2.toml` bit
for bit. The scenario replaces two lines of `co2_gases`: methane = line + extra methane, and the change of methane
from the year before (for GWP*) = that of the line + that of the extra methane. The livestock model runs before
the CO₂ model in the same year.

## Countries
The 124 countries of the CO₂ set (177) that are also in the meat pack (127). Left out are 53 countries and
territories without meat or GDP data for all years 2014–2023, among them Russia, Ukraine, Kazakhstan, Ethiopia,
Belgium and Czechia. Their emissions are held constant in the rests of the scenario (test `livestock_climate.rs`
recalculates them from the packs). Because these countries no longer follow their trends, the warming of 2050 on
the reference is 2.015 °C, against 2.033 °C in `climate_co2.toml`.

## Results (10 Dec 2026)
| 2050, 124 countries | meat (Mt) | extra methane (Mt CH₄) | methane (Mt CH₄) | warming |
|---|---|---|---|---|
| **reference** (income on the line, no change of diet) | **400** | **0** | **330** | **2.015 °C** |
| 2 % less meat a year, `diet_change = -0.02` | 237 | −32 | 298 | 1.983 °C |
| 5 % less meat a year, `diet_change = -0.05` | 105 | −58 | 274 | 1.960 °C |
| 1 % more meat a year, `diet_change = 0.01` | 518 | +23 | 353 | 2.040 °C |
| no growth of income, `growth_factor = 0` | 345 | −11 | 319 | 2.003 °C |
| methane 3 % less a year (`ch4_change = -0.03`) | 400 | 0 | 165 | 1.836 °C |
| both: 2 % less meat and methane 3 % less | 237 | −32 | 135 | 1.813 °C |

- **Less meat cools quickly.** Methane lives about 12 years; falling methane counts as cooling under GWP*. 2 % less
  meat a year lowers the warming of 2050 by 0.03 °C, almost twice as much as stopping all clearing of forests
  (0.018 °C, [forest_climate.md](forest_climate.md)).
- **Most of the change is where much meat is eaten:** China (−9 Mt CH₄ in 2050), the USA (−4), Brazil (−2).
- **Other methane is larger.** Cutting all methane by 3 % a year (oil, gas, coal, waste, rice and animals) does
  about six times as much as 2 % less meat.

## Limits
- **One methane per kg for all meat.** Beef emits much more methane per kg than pork, chicken almost none. The
  model does not split meat by kind, so a shift from beef to chicken does not show.
- **Eaten, not produced.** The methane changes in the country where the meat is eaten, not where the animals live;
  exports (Brazil, Australia) and imports are not followed.
- **Only methane.** Nitrous oxide from manure and feed, land for pasture and feed, and the CO₂ of clearing for them
  are not linked to the meat yet.
- **Milk and eggs** are not in the livestock model; their methane (40 %) stays on the line.
