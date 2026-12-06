# Klima, Wasser und Ernte (`scenarios/food_water_climate.toml`): Formeln

*Englisches Original: [../../formulas/climate_water_harvest.md](../../formulas/climate_water_harvest.md)*

Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../klima_wasser_ernte.md](../klima_wasser_ernte.md).

CO₂, Erwärmung, andere Gase, Aerosole und CO₂ in der Luft: [klima_co2.md](klima_co2.md), mit den Resten des
Szenarios (`other_fossil` = 2,25 Gt/Jahr, `land_use_rest` = 0,080 Gt/Jahr, `ch4_rest` = 1,32 · 10⁷ t/Jahr,
`n2o_rest` = 4,8 · 10⁵ t/Jahr, `fgases_rest` = 5,46 · 10⁷ tCO2/Jahr, `so2_rest` = 6,44 · 10⁶ t/Jahr).
Wasserstress `S(r, Y)` und die Änderung der Wahrscheinlichkeit eines Dürrejahres `ΔD(r, Y)`:
[klima_wasser.md](klima_wasser.md), mit

```
ΔD(r, Y) = drought_chance(r, Y) − drought_chance bei der Erwärmung von 2024 (water_warming_start = 1,36 K)
```

Für das Land `r` und das Jahr `Y`, mit `W(Y)` = `co2.warming` desselben Jahres:
```
heat_factor(r, Y)       = max(0, 1 − heat_scale · heat_loss(r) · max(0, W(Y) − warming_reference))
irrigated(r)            = min(1, equipped(r) / cropland(r))
irrigation_supply(r, Y) = min(1, min(1, full_use / S(r, Y)) / min(1, full_use / stress_start(r)))
irrigation_factor(r, Y) = max(0, 1 − ky · irrigated(r) · (1 − irrigation_supply(r, Y)))
drought_factor(r, Y)    = max(0, 1 − drought_loss · ΔD(r, Y))
yield(r, Y)             = yield_trend(r, Y) · heat_factor · irrigation_factor · drought_factor     t/ha
production(r, Y)        = area(r) · yield(r, Y) / dt                                             t/Jahr
```
- `heat_loss`, `heat_factor`, `yield_trend`, `area`: wie in [klima_ernte.md](klima_ernte.md) (Verluste von
  Weizen, Reis und Mais je Grad, Zhao u. a. 2017, gewichtet mit den Fruchtarten des Landes).
- `min(1, full_use / S)` ist der Anteil der Entnahme, den das erneuerbare Wasser nach Umweltabflüssen
  deckt (`full_use` = 100 %): 1, solange der Wasserstress höchstens 100 % beträgt. Geteilt durch denselben
  Anteil 2022 (`stress_start`) ist es der Anteil des Bewässerungswassers, mit dem der Ertragstrend erreicht
  wurde, den das Jahr noch hat. Ein Land, das schon mehr als sein erneuerbares Wasser entnahm (Ägypten,
  141 %), behält seinen Trend, solange sein Wasser nicht sinkt.
- `irrigation_factor` ist die Ertragsreaktion der FAO (Doorenbos und Kassam 1979) auf den bewässerten
  Anteil, wie in [wasser_ernte.md](wasser_ernte.md).
- `drought_factor`: Ein Dürrejahr kostet `drought_loss` = 10 % der Ernte (Lesk u. a. 2016); der Trend von
  2015–2024 enthält die Dürrejahre der Erwärmung von 2024 schon, daher zählt nur die Änderung der
  Wahrscheinlichkeit. Weniger Dürrejahre (ΔD < 0) heben die Ernte ein wenig.

je Land gelernt: die Anteile der Fruchtarten (Mittel 2015–2024, wie in klima_ernte.md); `cropland`,
`equipped`: Ackerland und für Bewässerung ausgestattete Fläche 2024 (`fao_land_use_2026`, `last`);
`stress_start`: Wasserstress 2022 (`wdi_water_sectors_2026`, `last`, `until = 2022`).

`ky` = 1,0, `full_use` = 100 %, `drought_loss` = 0,10, die Hitzekonstanten wie in klima_ernte.md
([../annahmen/klima_wasser_ernte.md](../annahmen/klima_wasser_ernte.md)). In jedem Jahr rechnet zuerst das
CO₂-Modell, dann das Wassermodell, dann das Getreidemodell (jedes liest Werte desselben Jahres). Der Test
rechnet die drei Faktoren und den Ertrag bitgenau nach (`climate_water_harvest.rs`).

In die Welt geschrieben, neben denen des CO₂- und des Wassermodells: `cereals.yield_trend`,
`cereals.heat_factor`, `cereals.irrigated`, `cereals.irrigation_supply`, `cereals.irrigation_factor`,
`cereals.drought_factor`, `cereals.yield`, `cereals.production`, `cereals.production_trend`,
`cereals.per_person`; im Wassermodell außerdem `freshwater.drought_change` (ΔD).
