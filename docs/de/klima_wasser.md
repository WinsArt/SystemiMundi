# Klima und Wasser: Die Erwärmung ändert das erneuerbare Wasser und die Dürren

*Englisches Original: [../climate_water.md](../climate_water.md)*

Das vierte gekoppelte Modell. Es fragt: **Wie ändert die Erwärmung der CO₂-Vorausschau bis 2050 das Wasser
jedes Landes?** In einem Szenario erwärmt das CO₂-Modell ([klima_co2.md](klima_co2.md)) die Erde, und ein
Wassermodell liest die Erwärmung desselben Jahres: Jedes Grad über der Erwärmung von 2024 ändert das
erneuerbare Wasser jedes Landes, über seinen Regen und über die Verdunstung. Die Entnahme von 2022 wächst
mit den Menschen und dem BIP desselben Jahres (siehe [Entnahme](#entnahme)), und es folgt der Wasserstress ([wasser_sektoren.md](wasser_sektoren.md)). Dasselbe Modell gibt die
Wahrscheinlichkeit eines Dürrejahres in jedem Land (siehe [Dürren](#dürren)). Nur eine Richtung: Das Wasser ändert
das CO₂ nicht.

- Szenario: `scenarios/water_climate.toml` (152 Länder, 2025–2050), Modelldatei `models/water_climate.toml`.
  „Was wäre, wenn“ mit `--set modules.stock_flow.freshwater.constants.runoff_elasticity.value=3`,
  `--set modules.stock_flow.freshwater.constants.drought_threshold.value=-2` und allen
  Faktoren des CO₂- und des Bevölkerungsmodells.
- Webseite: Abschnitt „Climate“, die Zeile „Water“ mit dem gewählten Land (Wasser und Dürren) und der
  Regler „How strongly runoff follows rain“ ([web.md](web.md)).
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
| sauberere Luft, `so2_change = −0.05` | 2,32 °C | 92 | 14 → 14 | −14,2 % | +8,7 % | −18,5 % |
| weniger CO₂, `intensity_extra = −0.03` | 1,90 °C | 92 | 14 → 14 | −8,0 % | +4,9 % | −10,5 % |

Der Mittelmeerraum trocknet aus: Tunesien, Portugal, Malta, Libanon, Spanien und Marokko verlieren bis 2050
10–13 % ihres erneuerbaren Wassers; der Wasserstress Tunesiens steigt von 99 % auf 108 %, der Spaniens von
44 % auf 45 %, der Ägyptens von 143 % auf 156 %. Südasien wird feuchter: Indien +6 %, sein Wasserstress
67 % → 63 %. Die Wüsten der Arabischen Halbinsel und des Sahel bekommen in Prozent viel mehr Wasser (Oman
+32 %), weil ein wenig mehr Regen viel ist gegenüber fast keinem; dort ist das Modell am wenigsten
verlässlich (siehe Grenzen).

Die Zahl der Länder über 100 % ändert sich bis 2050 kaum: Wenige überschreiten die Grenze (Tunesien), und
Oman fällt darunter. Der Wasserstress lag schon 2022 in 14 Ländern über
100 %; die Erwärmung macht die meisten anderen trockener, aber um ein Zehntel, nicht um die Hälfte.

## Entnahme
Die Entnahme von 2022 wird nach den Anteilen ihrer Sektoren aufgeteilt (Weltbank WDI aus FAO AQUASTAT):
Wasser für Haushalte wächst mit den Menschen des Bevölkerungsmodells der Engine, Wasser für die Industrie
(mit der Kühlung von Kraftwerken) mit dem BIP des CO₂-Modells, und beide brauchen jedes Jahr etwa 1 % weniger
Wasser für denselben Zweck (Wada u. a. 2016, Water Futures and Solutions: 0,3–1,2 % pro Jahr, im mittleren
Szenario 0,6–1,1 %). Wasser für die Landwirtschaft bleibt wie 2022, wie die Getreidefläche der Erntemodelle.

```
Entnahme des Jahres = Landwirtschaft + Industrie × BIP / BIP 2022 × Effizienz + Haushalte × Menschen / Menschen 2022 × Effizienz
```

| 2050, 152 Länder | Länder, deren Entnahme wächst | Änderung im Median | Tunesien | Ägypten | Deutschland |
|---|---|---|---|---|---|
| Werte der Datei | 87 | +1,2 % | 99 → 108 % | 143 → 156 % | 35 → 28 % |
| Entnahme wie 2022, `withdrawal_growth = 0` | 0 | 0 % | 99 → 113 % | 141 → 145 % | 35 → 36 % |
| langsames Sparen, `water_saving = −0.003` | 131 | +8,2 % | 99 → 113 % | 143 → 164 % | 35 → 33 % |
| schnelles Sparen, `water_saving = −0.012` | 77 | +0,3 % | 99 → 107 % | 143 → 154 % | 35 → 26 % |
| weniger Geburten, `birth_rate_factor = 0.8` | 76 | +0,4 % | 99 → 106 % | 143 → 152 % | 35 → 26 % |

Die letzten drei Spalten sind der Wasserstress 2025 → 2050. Die Entnahme wächst am stärksten, wo viele
Menschen hinzukommen und die Wirtschaft schnell wächst: Demokratische Republik Kongo und Zentralafrikanische
Republik +67–69 %, Angola, Côte d'Ivoire und Benin +42–44 %, Nigeria +13 %, USA +11 %, Ägypten +7 %.
Deutschland braucht 23 % weniger, weil das Sparen sein langsames Wachstum überholt. Tunesien entnimmt 4 %
weniger (vor allem Landwirtschaft, die bleibt), daher steigt sein Wasserstress weniger als mit der Entnahme
von 2022.

## Dürren
Ein Dürrejahr ist ein Jahr, in dem der Dürreindex SPEI-12 (standardisierter Niederschlags-Verdunstungs-Index
über 12 Monate, Vicente-Serrano u. a. 2010) bei oder unter −1 liegt: eine mäßige Dürre oder schlimmer
(McKee u. a. 1993). Der Index vergleicht die Wasserbilanz (Regen minus das Wasser, das eine wärmere Luft
verdunsten könnte) mit ihrer langjährigen Verteilung; 0 ist normal, jede Einheit ist eine
Standardabweichung. Dieselben CMIP6-Landesmittel der Weltbank geben den mittleren SPEI-12 jedes Landes in
1995–2014 und in 2040–2059; geteilt durch die 1,15 °C dazwischen ist das die Änderung je Grad: Spanien
−0,62, Marokko −0,96, Ägypten −1,54, Deutschland −0,29, Indien +0,14; 169 von 232 Ländern werden trockener.

Das Modell verschiebt das Mittel mit der Erwärmung über der von 1995–2014 (0,85 °C) und nimmt an, dass die
Jahreswerte darum streuen wie eine Normalverteilung mit Streuung 1; die Wahrscheinlichkeit eines Dürrejahres
ist der Anteil dieser Verteilung bei oder unter −1. Bei einem Mittel von 0 sind das 15,4 % (etwa ein Jahr
von sechs oder sieben).

```
mittlerer Index des Jahres = Mittel 1995–2014 + Änderung je Grad × (Erwärmung − 0,85 °C)
Wahrscheinlichkeit eines Dürrejahres = Anteil einer Normalverteilung (dieses Mittel, Streuung 1) bei oder unter −1
```

| 2050, 152 Länder | Erwärmung | Länder mit häufigeren Dürrejahren als 2025 | mehr als ein Dürrejahr von drei (2025 → 2050) | Spanien | Marokko | Deutschland | Indien |
|---|---|---|---|---|---|---|---|
| Werte der Dateien | 2,03 °C | 117 | 19 → 56 | 29 → 44 % | 45 → 70 % | 21 → 27 % | 12 → 11 % |
| nur schwere Dürren, `drought_threshold = −1.5` | 2,03 °C | 117 | 5 → 18 | 15 → 26 % | 26 → 50 % | 10 → 14 % | 6 → 5 % |
| nur extreme Dürren, `drought_threshold = −2` | 2,03 °C | 117 | 0 → 7 | 7 → 13 % | 13 → 30 % | 5 → 6 % | 2 → 2 % |
| `spei_spread` 0,7 / 1,3 | 2,03 °C | 117 | 14 → 41 / 35 → 70 | 22 → 42 / 33 → 46 % | 43 → 77 / 46 → 66 % | 13 → 20 / 27 → 32 % | 6 → 5 / 18 → 16 % |
| saubere Luft, `so2_change = −0.05` | 2,32 °C | 117 | 20 → 64 | 30 → 52 % | 46 → 79 % | 22 → 30 % | 12 → 10 % |
| weniger CO₂, `intensity_extra = −0.03` | 1,90 °C | 117 | 19 → 48 | 29 → 41 % | 45 → 66 % | 21 → 26 % | 12 → 11 % |

Schon 2025 liegen die meisten Wahrscheinlichkeiten über 15 %: Die Mittel von 1995–2014 liegen in 164 von
232 Ländern unter 0 (der Index der Weltbank ist gegen einen früheren Zeitraum standardisiert), und 2025 ist
etwa 0,5 °C wärmer als 1995–2014. Bis 2050 bekommen Mittelmeer, Nordafrika und Naher Osten jedes zweite
Jahr oder öfter ein Dürrejahr (Marokko 70 %, Algerien 89 %, Jordanien 91 %); Spanien von etwa einem Jahr
von drei auf fast eines von zwei. Südasien bleibt, wie es ist (Indien 11 %).

## Grenzen
- **Ganze Länder, ganze Jahre.** Das Mittel eines Landes verdeckt trockene Gegenden und trockene
  Jahreszeiten; Hochwasser ist nicht darin, Dürren nur als Wahrscheinlichkeit je Jahr für das ganze Land
  (nicht wie lange oder wo).
- **Der Dürreindex und Wüsten.** Der SPEI zählt das Wasser, das eine wärmere Luft verdunsten *könnte*. Wo
  es fast kein Wasser gibt (Sahara, Arabische Halbinsel: Ägypten 71 → 93 %, Libyen, Saudi-Arabien),
  übertreibt er das Austrocknen: Es ist nichts mehr da, das verdunsten kann. Die Dürre-Wahrscheinlichkeit
  von Wüstenländern ist mehr eine Eigenschaft des Index als ihres Wassers.
- **Streuung fest bei 1.** Die Jahreswerte eines Landes streuen wie eine Normalverteilung mit 1 um das
  Mittel; dass die Erwärmung auch die Jahre unterschiedlicher macht, fehlt (`spei_spread` 0,7–1,3 zeigt,
  wie viel das ausmacht).
- **Dürren ändern hier das Wasser nicht.** Der Wasserfaktor nutzt die mittlere Änderung von Regen und
  Verdunstung; Dürrejahre stehen daneben, sie werden weder vom Wasser noch von der Ernte abgezogen.
- **Pattern Scaling.** Die Änderung je Grad stammt aus SSP2-4.5 um 2050 und gilt für jede Erwärmung; die
  Modelle sind sich vielerorts über das Vorzeichen einig, aber nicht überall (der Median verdeckt die
  Streuung).
- **Abfluss-Empfindlichkeiten** sind die großer Flusseinzugsgebiete (Tang und Lettenmaier 2012), für jedes
  Land verwendet; in Wüsten ergeben wenige Millimeter mehr Regen einen großen Anteil, aber wenig Wasser.
- **Entnahme**: Die Landwirtschaft bleibt wie 2022 (keine neue Bewässerung); Haushalte und Industrie
  wachsen im Verhältnis zu Menschen und BIP, mit demselben Sparen für jedes Land; dass das Wasser je Person
  in armen Ländern mit dem Einkommen steigt, fehlt; keine Entsalzung. Der Wasserstress ist der der Weltbank (FAO AQUASTAT) und oft älter als 2022
  ([wasser_sektoren.md](wasser_sektoren.md)).
- **Keine Rückwirkung**: Weniger Wasser und mehr Dürren ändern hier die Ernte nicht (das ist
  [klima_wasser_ernte.md](klima_wasser_ernte.md)), und nichts ändert das CO₂.
