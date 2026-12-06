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

## Land use (`models/co2_land_use.toml`)
Per country, with the mean of each bookkeeping model over the five years before the first simulated year
(`learned`, method `mean`) and the stock `L` (tCO2/year):
```
L(start)    = (luc_blue + luc_oscar + luc_luce) / land_use_models
ΔL(Y)       = land_use_change · L(Y−1)                       tCO2/year/year
land_use(Y) = L(Y−1) + ΔL(Y)                                 tCO2/year
```
`land_use_models` = 3, `land_use_change` = 0 per year ([../assumptions/climate_co2.md](../assumptions/climate_co2.md)).
The test recalculates the start values from the pack and every year with the same operations, bit for bit
(`climate_land_use.rs`).

Written to the world: `co2.land_use`.

## Methane, nitrous oxide and F-gases (`models/co2_gases.toml`)
Learned per country from the pack `primap_gases_2024`, the ten years up to `until = 2023` (the source
ends there), with M = methane (tCH4/year), N = nitrous oxide (tN2O/year) and F = F-gases (tCO2/year, CO₂
equivalent):
```
m0, dm = trend_end(M), slope(M)          the line through 2014–2023: value of 2023, change per year
n0, dn = trend_end(N), slope(N)
Lm(2024) = m0 + dm · gases_gap,   Ln(2024) = n0 + dn · gases_gap        gases_gap = 1 year
tm(Y) = dm + ch4_change · Lm(Y−1)          tn(Y) = dn + n2o_change · Ln(Y−1)
ch4(Y) = max(0, Lm(Y−1) + tm(Y))           n2o(Y) = max(0, Ln(Y−1) + tn(Y))
Lm(Y) = max(0, Lm(Y−1) + tm(Y))            Ln(Y) = max(0, Ln(Y−1) + tn(Y))
fgases(Y): as n2o, with F, fgases_change and the stock Lf
gases_we(Y) = gwp_ch4 · (gwp_star_flow · ch4(Y) + gwp_star_rise · (ch4(Y) − Lm(Y−1))) + gwp_n2o · n2o(Y) + fgases(Y)   tCO2/year
G(Y) = total(gases_we)(Y) + gwp_ch4 · gwp_star_flow · ch4_rest + gwp_n2o · n2o_rest + fgases_rest   tCO2/year
```
`ch4(Y) − Lm(Y−1)` is the change from the year before (ch4(Y−1) = Lm(Y−1)). GWP* after Smith, Cain and
Allen 2021: E* = GWP100 · (4.53 · E(t) − 4.25 · E(t−20)) = GWP100 · (0.28 · E(t) + 4.25 · (E(t) − E(t−20)));
for a straight line or a smooth path E(t) − E(t−20) = 20 years · yearly change, so `gwp_star_flow` = 0.28
and `gwp_star_rise` = 85 years. A constant rest has no change. `gwp_ch4` = 27, `gwp_n2o` = 273 tCO2 per t,
`ch4_rest` = 7.55 · 10⁶ t/year, `n2o_rest` = 2.69 · 10⁵ t/year, `fgases_rest` = 3.26 · 10⁷ tCO2/year
([../assumptions/climate_co2.md](../assumptions/climate_co2.md)). The test recalculates `ch4`, `n2o`, `fgases` and
`gases_we` bit for bit from the pack (`climate_gases.rs`).

Written to the world: `co2.ch4`, `co2.n2o`, `co2.fgases`, `co2.gases_we`.

## Aerosols (`models/co2_aerosols.toml`)
Learned per country from the pack `ceds_so2_2025` up to `until = 2023` (the source ends there), with
S = sulphur dioxide (tSO2/year):
```
s_last, s_mean, ds = last(S), mean(S), slope(S)     2023; mean and slope of the line through 2014–2023
r     = if(ds < 0, ds / s_mean, 0)                  fall per year as a share of the mean, 1/year
u     = max(0, ds)                                   rise per year, tSO2/year/year
s_start = max(0, s_last + (r · s_last + u) · so2_gap)        SO₂ of 2024, so2_gap = 1 year
Ls(2024) = s_start
ts(Y)  = (r + so2_change) · Ls(Y−1) + u
so2(Y) = max(0, Ls(Y−1) + ts(Y))          Ls(Y) = max(0, Ls(Y−1) + ts(Y))
so2_world(Y) = total(so2)(Y) + so2_rest
aerosol_warming(Y) = tcr / f2x · aerosol_erf · (total(so2)(Y) − total(s_start)) / (so2_2019 − so2_1750)   K
```
A falling country falls by a share of its mean (exponentially, never below 0), a rising one by a fixed
amount (a straight line). `tcr` = 1.8 K, `f2x` = 3.93 W/m², `aerosol_erf` = −1.3 W/m², `so2_2019` =
7.82 · 10⁷ t/year, `so2_1750` = 3.83 · 10⁵ t/year, `so2_rest` = 5.55 · 10⁶ t/year
([../assumptions/climate_co2.md](../assumptions/climate_co2.md)). The rest is constant, so it drops out of
the difference. The test recalculates `so2`, `so2_world` and `aerosol_warming` bit for bit from the pack
(`climate_aerosols.rs`).

Written to the world: `co2.so2`, `co2.so2_world`, `co2.aerosol_warming`.

## Warming (`models/co2_warming.toml`)
Only in the forecast from 2025. The same values in every country (sums over all of them):
```
E(Y)        = total(co2)(Y) + other_fossil + total(land_use)(Y) + land_use_rest   CO₂ of the whole world, tCO2/year
C(Y)        = C(Y−1) + E(Y),   C(2024) = emitted_start = 0   CO₂ emitted since the end of 2024, tCO2
H(Y)        = H(Y−1) + G(Y),   H(2024) = emitted_start = 0   methane, N₂O and F-gases since the end of 2024, CO₂-warming-equivalent, tCO2
world_co2(Y) = E(Y)
gases_warming(Y) = tcre · (H(Y−1) + G(Y)) / t_per_gt                                  K
warming(Y)  = warming_start + tcre · (C(Y−1) + E(Y)) / t_per_gt + gases_warming(Y) + aerosol_warming(Y)   K
```
`tcre` = 0.00045 K/GtCO2 (0.45 °C per 1000 Gt), `t_per_gt` = 10⁹, `warming_start` = 1.36 K,
`other_fossil` = 1.73 Gt/year, `land_use_rest` = 0.033 Gt/year, `land_use` from the section above ([../assumptions/climate_co2.md](../assumptions/climate_co2.md)).
`total(co2)` adds up the countries in the order of the region set. The test recalculates `world_co2` and
`warming` with the same operations in the same order, bit for bit (`climate_co2.rs`).

Written to the world: `co2.world_co2`, `co2.gases_warming`, `co2.warming`.

## CO₂ in the air (`models/co2_air.toml`)
With `E` and the stock `C` (CO₂ emitted since 2024) of the warming above and the stock `A` (ppm), start
`A(2024) = ppm_start`:
```
T0(Y)            = warming_start + tcre · C(Y−1) / t_per_gt                                     K
k(Y)             = max(0, 1 − sink_weakening · (T0(Y) − warming_sinks))                         1
ΔA(Y)            = E(Y) / (gtc_per_ppm · tco2_per_gtc) − sink_rate · k(Y) · (A(Y−1) − ppm_preindustrial)   ppm/year
concentration(Y) = A(Y−1) + ΔA(Y)                                                              ppm
uptake(Y)        = sink_rate · k(Y) · (A(Y−1) − ppm_preindustrial) · gtc_per_ppm · tco2_per_gtc   tCO2/year
airborne_share(Y) = 1 − uptake(Y) / E(Y)                                                       1
A(Y) = max(0, A(Y−1) + ΔA(Y))
```
`ppm_start` = 422.79 ppm, `ppm_preindustrial` = 278 ppm, `sink_rate` = 0.022 per year, `sink_weakening` =
0.14 per K, `warming_sinks` = 1.19 K, `gtc_per_ppm` =
2.124 GtC/ppm, `tco2_per_gtc` = 3.664 · 10⁹ tCO2/GtC ([../assumptions/climate_co2.md](../assumptions/climate_co2.md)).
The sinks take up CO₂ from the air at the start of the year, with the warming at the start of the year
(`T0`, the same as `warming` of the year before). The test recalculates all four bit for bit
and compares 2025 with NOAA's measurement (`climate_co2.rs`).

Written to the world: `co2.sink_strength` (k), `co2.concentration`, `co2.uptake`, `co2.airborne_share`.

## With energy (`models/co2_kaya_energy.toml`)
Learned as above, with E = energy (`eia_energy_2026`, EJ/year):
```
e0, de = trend_end(E / GDP), slope(E / GDP)          energy per dollar, EJ/USD2021PPP
c0, dc = trend_end(CO₂ / E), slope(CO₂ / E)           CO₂ per energy, tCO2/EJ
```
Stocks `G` (GDP per person) as above, `Ei(S−1) = e0`, `Ci(S−1) = c0`:
```
ΔEi(Y) = (min(0, de / e0) + efficiency_extra) · Ei(Y−1)
ΔCi(Y) = (min(0, dc / c0) + carbon_extra) · Ci(Y−1)
energy_per_dollar(Y) = Ei(Y−1) + ΔEi(Y),   co2_per_energy(Y) = Ci(Y−1) + ΔCi(Y)
gdp(Y)    = gdp_per_person(Y) · N(Y)
energy(Y) = gdp(Y) · energy_per_dollar(Y)                    EJ/year
co2(Y)    = energy(Y) · co2_per_energy(Y)                    tCO2/year
intensity(Y) = co2(Y) / gdp(Y),   co2_per_person(Y) = co2(Y) / N(Y)
energy_intensity(Y)  = energy_per_dollar(Y) · 10¹²           MJ/USD2021PPP
carbon_intensity(Y)  = co2_per_energy(Y) / 10⁶               tCO2/TJ
energy_per_person(Y) = energy(Y) · 10⁹ / N(Y)                GJ/people/year
```
`efficiency_extra` = 0 and `carbon_extra` = 0 per year. The test recalculates GDP, CO₂ per person, CO₂ per
dollar and energy per person from the written values, bit for bit (`climate_energy.rs`).
