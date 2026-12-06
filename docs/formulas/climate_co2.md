# CO₂ with the Kaya identity (`models/co2_kaya.toml`): formulas

*German translation: [../de/formeln/klima_co2.md](../de/formeln/klima_co2.md)*

The formulas below are exactly those of the model file. Results and limits:
[../climate_co2.md](../climate_co2.md).

For the country `r`, the first simulated year `S` and the year `Y`. Learned from the 10 years
`S−10 … S−1` (`trend_end` and `slope` of the least-squares line, [food_cereals.md](food_cereals.md)):
```
g0   = trend_end(GDP / N)        GDP per person on the line in year S−1, USD2021PPP/people/year
dg   = slope(GDP / N)            its change per year
i0   = trend_end(CO₂ / GDP)      CO₂ per dollar on the line in year S−1, tCO2/USD2021PPP
di   = slope(CO₂ / GDP)          its change per year
```
GDP / N and CO₂ / GDP are divided year by year before the line is fitted (`per` in the model file).
N = population (`un_wpp_2024_population`), GDP (`wdi_gdp_2026`), CO₂ (`gcb_co2_2026`).

Stocks (start: `G(S−1) = g0`, `I(S−1) = i0`), flows and the values of the year:
```
ΔG(Y)    = growth_factor · max(0, dg)                       change of GDP per person
ΔI(Y)    = (min(0, di / i0) + intensity_extra) · I(Y−1)     change of CO₂ per dollar
gdp_per_person(Y) = G(Y−1) + ΔG(Y)                          USD2021PPP/people/year
intensity(Y)      = I(Y−1) + ΔI(Y)                          tCO2/USD2021PPP
gdp(Y)            = gdp_per_person(Y) · N(Y)                USD2021PPP/year
co2(Y)            = gdp(Y) · intensity(Y)                   tCO2/year
co2_per_person(Y) = co2(Y) / N(Y)                           tCO2/people/year
G(Y) = max(0, G(Y−1) + ΔG(Y)),   I(Y) = max(0, I(Y−1) + ΔI(Y))
```
`growth_factor` = 1, `intensity_extra` = 0 per year ([../assumptions/climate_co2.md](../assumptions/climate_co2.md)).

- `co2 = N · (GDP/N) · (CO₂/GDP)` is the Kaya identity without energy. The test recalculates `gdp` and
  `co2` from the written values with the same operations, bit for bit (`climate_co2.rs`).
- `di / i0` is the yearly share by which CO₂ per dollar changed at the end of the calibration years; the
  stock changes by this share of itself every year (a falling share, never below 0).

Written to the world: `co2.gdp_per_person`, `co2.intensity`, `co2.gdp`, `co2.co2`, `co2.co2_per_person`.
