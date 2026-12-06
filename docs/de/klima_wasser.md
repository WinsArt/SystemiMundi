# Klima und Wasser: Die Erwärmung ändert das erneuerbare Wasser

*Englisches Original: [../climate_water.md](../climate_water.md)*

Das vierte gekoppelte Modell. Es fragt: **Wie ändert die Erwärmung der CO₂-Vorausschau bis 2050 das Wasser
jedes Landes?** In einem Szenario erwärmt das CO₂-Modell ([klima_co2.md](klima_co2.md)) die Erde, und ein
Wassermodell liest die Erwärmung desselben Jahres: Jedes Grad über der Erwärmung von 2024 ändert das
erneuerbare Wasser jedes Landes, über seinen Regen und über die Verdunstung. Mit der Entnahme von 2022
folgt der Wasserstress ([wasser_sektoren.md](wasser_sektoren.md)). Nur eine Richtung: Das Wasser ändert
das CO₂ nicht.

- Szenario: `scenarios/water_climate.toml` (152 Länder, 2025–2050), Modelldatei `models/water_climate.toml`.
  „Was wäre, wenn“ mit `--set modules.stock_flow.freshwater.constants.runoff_elasticity.value=3` und allen
  Faktoren des CO₂- und des Bevölkerungsmodells.
- Webseite: Abschnitt „Climate“, die Zeile „Water“ mit dem gewählten Land und der Regler „How strongly
  runoff follows rain“ ([web.md](web.md)).
- Daten: `cckp_cmip6_2026` (Climate Change Knowledge Portal der Weltbank, CMIP6), `wdi_water_sectors_2026`,
  `wdi_gdp_2026` (nur Profil `open`), `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`,
  `ceds_so2_2025`, `un_wpp_2024_population`, `un_wpp_2024_ages` ([daten.md](daten.md)).
- Formeln: [formeln/klima_wasser.md](formeln/klima_wasser.md). Annahmen:
  [annahmen/klima_wasser.md](annahmen/klima_wasser.md).

```
systemimundi --data data run --scenario scenarios/water_climate.toml
```

## Regen und Verdunstung je Grad
**Regen.** Die CMIP6-Klimamodelle geben für jedes Land an, wie sich sein Niederschlag von 1995–2014 bis
2040–2059 unter SSP2-4.5 ändert (das Climate Change Knowledge Portal der Weltbank mittelt den Median der
Modelle über die Landfläche jedes Landes). Geteilt durch die globale Erwärmung zwischen beiden Zeiträumen
(1,15 °C, IPCC AR6) ist das die Änderung je Grad globaler Erwärmung („Pattern Scaling“): Spanien −4,8 %,
Marokko −4,3 %, Tunesien −6,8 %, Deutschland +1,3 %, Indien +6,6 %, Ägypten +0,8 %. Die späteren Zeiträume
ergeben je Grad fast dieselben Werte. Der Abfluss, also was Flüsse und Grundwasser bekommen, ändert sich
stärker als der Regen: etwa 1- bis 3-mal so stark (Tang und Lettenmaier 2012); das Modell nimmt 2.

**Verdunstung.** Ein wärmeres Land verliert mehr Wasser an die Luft: Bei gleichem Regen fällt der Abfluss
um etwa 2–6 % je Grad der eigenen Erwärmung des Landes (Tang und Lettenmaier 2012); das Modell nimmt 4 %.
Land erwärmt sich schneller als die Meere: Spanien 1,3 °C, Ägypten 1,4 °C, Indien 1,0 °C je Grad globaler
Erwärmung (dieselben CMIP6-Daten).

```
Wasseränderung je Grad = 2 × Regenänderung je Grad − 4 % × eigene Erwärmung des Landes je Grad
```

## Länder
Beide Modelle müssen für dieselben Länder rechnen. Die 152 Länder sind die der CO₂-Menge (`gcb_co2_2026`,
177) mit Entnahmeanteilen und Wasserstress von 2022 (`wdi_water_sectors_2026`, 166). Es fehlen 25 Länder
(kleine Inseln und Gebiete sowie Israel, Ukraine, Litauen, Zypern, Bosnien und Herzegowina,
Nordmazedonien, Brunei ohne Wasserdaten); ihr Ausstoß steckt in den Resten des Szenarios (`other_fossil`
2,09 Gt, `land_use_rest` 0,032 Gt, `ch4_rest` 11,6 Mt, `n2o_rest` 0,439 Mt, `fgases_rest` 0,047 Gt,
`so2_rest` 6,25 Mt), sodass der Ausstoß der Welt gleich bleibt. Die Erwärmung 2050 weicht von
`climate_co2.toml` um weniger als 0,001 °C ab (Test `climate_water.rs`).

## Ergebnisse (6. Dez. 2026)
| 2050, 152 Länder | Erwärmung | Länder mit weniger Wasser | Wasserstress über 100 % (2025 → 2050) | Spanien | Indien | Tunesien |
|---|---|---|---|---|---|---|
| Werte der Datei | 2,03 °C | 92 | 14 → 14 | −9,9 % | +6,1 % | −12,9 % |
| `runoff_elasticity` 1 / 3 | 2,03 °C | 134 / 80 | 14 → 15 / 14 | −6,7 / −13,2 % | +1,6 / +10,5 % | −8,3 / −17,5 % |
| `runoff_heat` −0.02 / −0.06 | 2,03 °C | 74 / 117 | 14 → 14 | −8,2 / −11,7 % | +7,5 / +4,7 % | −11,1 / −14,8 % |
| sauberere Luft, `so2_change = −0.05` | 2,32 °C | 92 | 14 → 15 | −14,2 % | +8,7 % | −18,5 % |
| weniger CO₂, `intensity_extra = −0.03` | 1,90 °C | 92 | 14 → 14 | −8,0 % | +4,9 % | −10,5 % |

Der Mittelmeerraum trocknet aus: Tunesien, Portugal, Malta, Libanon, Spanien und Marokko verlieren bis 2050
10–13 % ihres erneuerbaren Wassers; der Wasserstress Tunesiens steigt von 99 % auf 113 %, der Spaniens von
43 % auf 48 %, der Ägyptens von 141 % auf 145 %. Südasien wird feuchter: Indien +6 %, sein Wasserstress
66 % → 63 %. Die Wüsten der Arabischen Halbinsel und des Sahel bekommen in Prozent viel mehr Wasser (Oman
+32 %), weil ein wenig mehr Regen viel ist gegenüber fast keinem; dort ist das Modell am wenigsten
verlässlich (siehe Grenzen).

Die Zahl der Länder über 100 % ändert sich bis 2050 kaum: Wenige überschreiten die Grenze (Tunesien, mit
sauberer Luft auch Barbados), und Oman fällt darunter. Der Wasserstress lag schon 2022 in 14 Ländern über
100 %; die Erwärmung macht die meisten anderen trockener, aber um ein Zehntel, nicht um die Hälfte.

## Grenzen
- **Ganze Länder, ganze Jahre.** Das Mittel eines Landes verdeckt trockene Gegenden und trockene
  Jahreszeiten; Dürren und Hochwasser sind nicht darin (sie ändern sich stärker als das Mittel).
- **Pattern Scaling.** Die Änderung je Grad stammt aus SSP2-4.5 um 2050 und gilt für jede Erwärmung; die
  Modelle sind sich vielerorts über das Vorzeichen einig, aber nicht überall (der Median verdeckt die
  Streuung).
- **Abfluss-Empfindlichkeiten** sind die großer Flusseinzugsgebiete (Tang und Lettenmaier 2012), für jedes
  Land verwendet; in Wüsten ergeben wenige Millimeter mehr Regen einen großen Anteil, aber wenig Wasser.
- **Die Entnahme bleibt wie 2022**: kein Wachstum von Bevölkerung, Landwirtschaft und Industrie, kein
  Sparen und keine Entsalzung. Der Wasserstress ist der der Weltbank (FAO AQUASTAT) und oft älter als 2022
  ([wasser_sektoren.md](wasser_sektoren.md)).
- **Keine Rückwirkung**: Weniger Wasser ändert hier die Ernte nicht (das ist [wasser_ernte.md](wasser_ernte.md),
  für ein Land), und nichts ändert das CO₂.
