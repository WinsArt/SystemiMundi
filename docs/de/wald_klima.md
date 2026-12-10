# Wald und Klima: Die Waldfläche ändert das CO₂ aus Landnutzung

*English original: [../forest_climate.md](../forest_climate.md)*

Ein gekoppeltes Modell. Bisher liefen das Waldmodell ([wald.md](wald.md)) und das CO₂-Modell
([klima_co2.md](klima_co2.md)) nebeneinander: Weniger Rodung oder neuer Wald änderte die Erwärmung nicht. In
diesem Szenario **ändert Wald, der über seinen Trend hinaus gerodet wird oder wächst, das CO₂ aus Landnutzung**
desselben Jahres und damit die Erwärmung. Nur in eine Richtung: Die Erwärmung ändert den Wald nicht.

- Szenario: `scenarios/forest_climate.toml` (171 Länder, 2025–2050) mit den Modelldateien `forest_species` und
  `forest_carbon` und den CO₂-Dateien von `climate_co2.toml`. „Was wäre wenn“ mit den Konstanten des Waldmodells
  (`change_factor`, `planting`), von `forest_carbon` (`carbon_per_hectare`, `regrowth_years`) und des CO₂-Modells.
- Daten: `wdi_forest_2026`, `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`, `ceds_so2_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (nur Profil `open`).
- Formeln: [formeln/wald_klima.md](formeln/wald_klima.md). Annahmen:
  [annahmen/wald_klima.md](annahmen/wald_klima.md).

```
systemimundi --data data run --scenario scenarios/forest_climate.toml --set modules.stock_flow.forest.constants.change_factor.value=0
systemimundi --data data run --scenario scenarios/forest_climate.toml --set modules.stock_flow.forest.constants.planting.value=0.002
```

## Wie gekoppelt wird
Das CO₂ aus Landnutzungsänderung des Global Carbon Budget enthält schon die Rodung und das Nachwachsen der
Vergangenheit; das CO₂-Modell führt es je Land mit seinem Trend fort. Damit kein Wald doppelt zählt, führt die
Modelldatei `forest_carbon` neben dem Wald des Szenarios einen **Referenzwald** mit dem Trend von 2014–2023
(Änderungsfaktor 1, keine Aufforstung) und gibt nur das CO₂ des **Unterschieds**:

- Wald, der über den Referenzwald hinaus gerodet wird, gibt seinen Kohlenstoff im Jahr der Rodung ab; vermiedene
  Rodung spart ihn;
- Wald, der über den Referenzwald hinaus wächst, nimmt denselben Kohlenstoff langsam auf: jedes Jahr 1/20 dessen,
  was noch fehlt.

Auf dem Trend sind beide Wälder gleich und das CO₂ des Waldes ist genau 0: Die Landnutzung jedes Landes ist dann
bitgenau die von `climate_co2.toml`. Das Szenario ersetzt eine Zeile von `co2_land_use`: Landnutzung = Trend der
Landnutzung + CO₂ des Waldes. Das Waldmodell rechnet im selben Jahr vor dem CO₂-Modell.

Ein Hektar Wald hält 263 t CO₂ in seiner lebenden Biomasse (Weltmittel nach FAO FRA 2020); Boden und Totholz
zählen nicht.

## Länder
Beide Modelle müssen für dieselben Länder rechnen: die 171 der CO₂-Länder (177), die auch im Waldpaket sind.
Weggelassen sind Belgien, Hongkong, Luxemburg, Macau, Nauru und Sudan (keine Waldfläche für alle Jahre). Ihr
Ausstoß steht fest in den Resten des Szenarios, zusammen mit dem außerhalb der 177 Länder (der Test
`forest_climate.rs` rechnet sie aus den Paketen nach).

## Ergebnisse (10. Dez. 2026)
| 2050, 171 Länder | Wald (Mio. km²) | CO₂ des Waldes 2025 / 2050 (Gt) | Summe 2025–2050 (Gt) | Erwärmung |
|---|---|---|---|---|
| **Trend von 2014–2023** (= `climate_co2.toml`) | **39,4** | **0 / 0** | **0** | **2,032 °C** |
| keine Änderung, `change_factor = 0` | 40,3 | −2,09 / −1,25 | −41 | 2,014 °C |
| doppelt so schnell, `change_factor = 2` | 38,6 | +2,09 / +0,91 | +37 | 2,049 °C |
| Aufforstung 0,2 % der Fläche im Jahr, `planting = 0.002` | 45,7 | −1,38 / −5,04 | −93 | 1,991 °C |
| keine Änderung und Aufforstung | 46,6 | −2,09 / −5,91 | −114 | 1,981 °C |
| Aufforstung, Nachwachsen 60 Jahre | 45,7 | −1,38 / −3,12 | −60 | 2,006 °C |

Die Landnutzung dieser Länder beträgt auf dem Trend 4,4 Gt CO₂ im Jahr.

- **Ein Stopp der Rodung spart sofort etwa 2 Gt CO₂ im Jahr**, fast die Hälfte der Landnutzung. Das meiste
  davon in Brasilien (19 Gt bis 2050), Angola, Tansania und der DR Kongo. Wo der Wald wuchs (China, Russland,
  Europa), hört auch das Wachsen auf, und der junge Wald, der dazugekommen wäre, nimmt nichts auf: China stößt
  bis 2050 5 Gt mehr aus.
- **Neuer Wald wirkt langsam.** Im ersten Jahr gleicht Aufforstung vor allem Rodung aus (das Modell zählt die
  Nettofläche); die Aufnahme des neuen Waldes wächst Jahr für Jahr auf 5 Gt im Jahr 2050.
- **Die Erwärmung ändert sich bis 2050 um Hundertstel Grad** (−0,04 °C mit Aufforstung), weil 93 Gt wenig sind
  gegen die etwa 1060 Gt CO₂, die von 2024 bis 2050 insgesamt ausgestoßen werden.

## Grenzen
- **Nettofläche je Land.** Die FAO-Waldfläche ist der Saldo aus Rodung und neuem Wald. Aufforstung in einem Land,
  das Wald verliert, zählt zuerst als vermiedene Rodung mit dem vollen Kohlenstoff alten Waldes; das überschätzt
  ihre Wirkung in den ersten Jahren.
- **Ein Kohlenstoffwert für alle Wälder.** 263 t CO₂/ha ist das Weltmittel der lebenden Biomasse; tropische
  Wälder halten mehr, boreale weniger; Bodenkohlenstoff und Holzprodukte zählen nicht.
- **Wachstum als Anteil.** Neuer Wald nimmt jedes Jahr 1/20 des fehlenden Kohlenstoffs auf (IPCC-Standardwert von
  20 Jahren); echte Wachstumskurven sind anfangs langsamer.
- **Nur eine Richtung:** Erwärmung, Feuer und Dürre ändern den Wald nicht; Ackerland und Holz sind noch nicht
  verbunden.
