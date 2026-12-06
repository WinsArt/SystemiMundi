# Klima und Wasser (`scenarios/water_climate.toml`): Formeln

*Englisches Original: [../../formulas/climate_water.md](../../formulas/climate_water.md)*

Die Formeln unten sind genau die von `models/water_climate.toml`. Ergebnisse und Grenzen:
[../klima_wasser.md](../klima_wasser.md).

CO₂, Erwärmung, andere Gase, Aerosole und CO₂ in der Luft: [klima_co2.md](klima_co2.md), mit den Resten des
Szenarios (`other_fossil` = 2,09 Gt/Jahr, `land_use_rest` = 0,032 Gt/Jahr, `ch4_rest` = 1,16 · 10⁷ t/Jahr,
`n2o_rest` = 4,39 · 10⁵ t/Jahr, `fgases_rest` = 4,7 · 10⁷ tCO2/Jahr, `so2_rest` = 6,25 · 10⁶ t/Jahr).
Für das Land `r` und das Jahr `Y`, mit `W(Y)` = `co2.warming` desselben Jahres (für jedes Land gleich):
```
water_per_k(r)    = runoff_elasticity · rain_per_k(r) + runoff_heat · local_per_k(r)          1/K
water_factor(r, Y) = max(0, 1 + water_per_k(r) · (W(Y) − water_warming_start))                1
water_stress(r, Y) = stress(r) / water_factor(r, Y)                                           %
```
je Land gelernt:
- `stress(r)`: Wasserstress 2022 (`wdi_water_sectors_2026`, Reihe `water_stress`, `last`, `until = 2022`);
- `rain_per_k(r)`: Änderung des Niederschlags je Grad globaler Erwärmung, Anteil (`cckp_cmip6_2026`, Reihe
  `pr_per_k`, `last`, `until = 2014`);
- `local_per_k(r)`: Erwärmung des Landes je Grad globaler Erwärmung (dasselbe Paket, `tas_per_k`).

Im Paket (`tools/make_cckp_pack.py`), mit den CMIP6-Landesmitteln von Niederschlag `P` und Temperatur `T`
(Median der Modelle, SSP2-4.5):
```
pr_per_k  = (P(2040–2059) / P(1995–2014) − 1) / 1,15 K
tas_per_k = (T(2040–2059) − T(1995–2014)) / 1,15 K
```
`runoff_elasticity` = 2, `runoff_heat` = −0,04 je K, `water_warming_start` = 1,36 K
([../annahmen/klima_wasser.md](../annahmen/klima_wasser.md)). Das Wassermodell läuft in jedem Jahr nach dem
CO₂-Modell (es liest `co2.warming` desselben Jahres). Der Test rechnet `water_factor` und `water_stress`
bitgenau aus den Paketen nach (`climate_water.rs`).

In die Welt geschrieben, neben denen des CO₂-Modells: `freshwater.water_factor`, `freshwater.water_stress`.
