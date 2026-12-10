# Meat and climate (`scenarios/livestock_climate.toml`): formulas

*German translation: [../de/formeln/tierhaltung_klima.md](../de/formeln/tierhaltung_klima.md)*

`models/livestock_methane.toml`, per country, every year (dt = 1 year), after `models/livestock_meat.toml` in the
same model. Results and limits: [../livestock_climate.md](../livestock_climate.md). Assumptions:
[../assumptions/livestock_climate.md](../assumptions/livestock_climate.md).

Meat of the scenario: [livestock.md](livestock.md) (`meat_per_person`, `curve_mean`, `curve_slope`,
`curve_midpoint`, `gdp_pp_start`, `gdp_pp_gain`, `meat_pp_mean`). Methane, GWP*, warming: [climate_co2.md](climate_co2.md).

## Learned (the ten years to 2023)
```
ch4_livestock_mean = mean methane of livestock (PRIMAP-hist 3.A)                   (tCH4/year)
meat_pp_methane    = mean meat per person                                           (kg/people/year)
people_methane     = mean people                                                    (people)
```

## Reference meat (income on the line of the calibration years, no change of diet)
```
reference_gdp_change      = max(0, gdp_pp_gain)
reference_gdp_level       → reference_gdp_level + reference_gdp_change × dt     (stock; starts at gdp_pp_start)
reference_curve           = 1 / (1 + exp(−curve_slope × ln((reference_gdp_level + reference_gdp_change × dt) / curve_midpoint)))
reference_meat_per_person = meat_pp_mean × reference_curve / curve_mean
```

## Extra methane
```
meat_eaten_methane = meat_pp_methane × people_methane                                         (kg/year)
ch4_per_meat       = methane_share × total(ch4_livestock_mean) / total(meat_eaten_methane)    (tCH4/kg; all countries)
livestock_ch4      = ch4_per_meat × people × (meat_per_person − reference_meat_per_person)    (tCH4/year)
livestock_ch4_rise = (livestock_ch4 − livestock_ch4_level) / dt                               (tCH4/year/year)
livestock_ch4_level → livestock_ch4 of the year                                (stock; starts at 0)
```
With `growth_factor = 1` and `diet_change = 0` the meat equals the reference and `livestock_ch4` is exactly 0.

## Coupling to the CO₂ model
The scenario replaces two lines of `models/co2_gases.toml`:
```
ch4(r, Y)      = max(0, ch4_level + ch4_trend × dt + livestock_ch4(r, Y))                       (tCH4/year)
ch4_rise(r, Y) = (ch4 − livestock_ch4 − ch4_level) / dt + livestock_ch4_rise(r, Y)               (tCH4/year/year)
```
`ch4_rise` goes into GWP* (`gases_we`) as before. On the reference both lines give the values of `co2_gases` bit
for bit (`livestock_climate.rs`).

## Written variables
| Variable | Unit |
|---|---|
| `livestock.reference_meat_per_person` | kg/people/year |
| `livestock.livestock_ch4` | tCH4/year |
| `livestock.livestock_ch4_rise` | tCH4/year/year |
