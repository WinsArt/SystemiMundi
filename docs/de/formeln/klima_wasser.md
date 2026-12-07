# Klima und Wasser (`scenarios/water_climate.toml`): Formeln

*Englisches Original: [../../formulas/climate_water.md](../../formulas/climate_water.md)*

Die Formeln unten sind genau die von `models/water_climate.toml`. Ergebnisse und Grenzen:
[../klima_wasser.md](../klima_wasser.md).

CO₂, Erwärmung, andere Gase, Aerosole und CO₂ in der Luft: [klima_co2.md](klima_co2.md), mit den Resten des
Szenarios (`other_fossil` = 2,09 Gt/Jahr, `land_use_rest` = 0,032 Gt/Jahr, `ch4_rest` = 1,16 · 10⁷ t/Jahr,
`n2o_rest` = 4,39 · 10⁵ t/Jahr, `fgases_rest` = 4,7 · 10⁷ tCO2/Jahr, `so2_rest` = 6,25 · 10⁶ t/Jahr).
Für das Land `r` und das Jahr `Y`, mit `W(Y)` = `co2.warming` desselben Jahres (für jedes Land gleich),
`GDP(r, Y)` = `co2.gdp` und `people(r, Y)` = `population_ages.total` desselben Jahres:
```
water_per_k(r)    = runoff_elasticity · rain_per_k(r) + runoff_heat · local_per_k(r)          1/K
water_factor(r, Y) = max(0, 1 + water_per_k(r) · (W(Y) − water_warming_start))                1
efficiency(Y)      = efficiency_level(Y−1) · (1 + water_saving · dt)   mit efficiency_level(2024) = 1
g(r, Y)            = GDP(r, Y) / gdp_data(r)          p(r, Y) = people(r, Y) / people_data(r)
withdrawal_factor(r, Y) = 1 + withdrawal_growth · ((A(r) + I(r) · g · efficiency + D(r) · p · efficiency) / (A + I + D) − 1)
water_stress(r, Y) = stress(r) · withdrawal_factor(r, Y) / water_factor(r, Y)                 %
spei_mean(r, Y)    = spei_start(r) + spei_per_k(r) · (W(Y) − spei_warming_ref)                1
drought_chance(r, Y) = 1 / (1 + exp(probit_slope · (spei_mean(r, Y) − drought_threshold) / spei_spread))   1
```
`drought_chance` ist der Anteil einer Normalverteilung mit Mittel `spei_mean` und Streuung `spei_spread` bei
oder unter `drought_threshold`, die Wahrscheinlichkeit, dass ein Jahr ein Dürrejahr ist. Die
Normalverteilung ist als logistische Kurve geschrieben (Haley 1952): `Φ(x) ≈ 1 / (1 + exp(−1,702 · x))`,
für jedes `x` um weniger als 0,01 daneben; mit `x = (drought_threshold − spei_mean) / spei_spread` ist das
die Zeile oben. Ein Mittel von 0 ergibt 1 / (1 + e^1,702) = 15,4 % (Normalverteilung: 15,9 %).
je Land gelernt:
- `stress(r)`: Wasserstress 2022 (`wdi_water_sectors_2026`, Reihe `water_stress`, `last`, `until = 2022`);
- `A(r)`, `I(r)`, `D(r)`: Anteile von Landwirtschaft, Industrie und Haushalten an der Entnahme 2022
  (dasselbe Paket, `water_agriculture`, `water_industry`, `water_domestic`, %);
- `gdp_data(r)`: BIP 2022 (`wdi_gdp_2026`); `people_data(r)`: Menschen Ende 2022 (`un_wpp_2024_population`);
- `rain_per_k(r)`: Änderung des Niederschlags je Grad globaler Erwärmung, Anteil (`cckp_cmip6_2026`, Reihe
  `pr_per_k`, `last`, `until = 2014`);
- `local_per_k(r)`: Erwärmung des Landes je Grad globaler Erwärmung (dasselbe Paket, `tas_per_k`);
- `spei_start(r)`: mittlerer Dürreindex SPEI-12 von 1995–2014 (dasselbe Paket, `spei_start`);
- `spei_per_k(r)`: Änderung des mittleren SPEI-12 je Grad globaler Erwärmung (dasselbe Paket, `spei_per_k`).

Im Paket (`tools/make_cckp_pack.py`), mit den CMIP6-Landesmitteln von Niederschlag `P` und Temperatur `T`
(Median der Modelle, SSP2-4.5):
```
pr_per_k  = (P(2040–2059) / P(1995–2014) − 1) / 1,15 K
tas_per_k = (T(2040–2059) − T(1995–2014)) / 1,15 K
spei_start = S(1995–2014)
spei_per_k = (S(2040–2059) − S(1995–2014)) / 1,15 K
```
mit `S` dem Landesmittel des jährlichen SPEI-12 (standardisierter Niederschlags-Verdunstungs-Index über
12 Monate).
`runoff_elasticity` = 2, `runoff_heat` = −0,04 je K, `water_warming_start` = 1,36 K,
`withdrawal_growth` = 1 (0: Entnahme wie 2022), `water_saving` = −0,01 pro Jahr,
`spei_warming_ref` = 0,85 K, `drought_threshold` = −1, `spei_spread` = 1, `probit_slope` = 1,702
([../annahmen/klima_wasser.md](../annahmen/klima_wasser.md)). Das Wassermodell läuft in jedem Jahr nach dem
CO₂-Modell (es liest `co2.warming` desselben Jahres). Der Test rechnet `water_factor`,
`withdrawal_factor`, `water_stress`, `spei_mean`, `drought_chance` und `drought_change` bitgenau aus den
Paketen nach (`climate_water.rs`).

In die Welt geschrieben, neben denen des CO₂-Modells: `freshwater.water_factor`, `freshwater.withdrawal_factor`, `freshwater.water_stress`,
`freshwater.spei_mean`, `freshwater.drought_chance`.
