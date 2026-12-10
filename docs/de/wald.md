# Wälder und Artenvielfalt: wie viel Wald, wie viele Arten in Gefahr

*Englisches Original: [../forest.md](../forest.md)*

Das sechzehnte gekoppelte Modell. Es fragt: **Wie viel Wald wird jedes Land haben, und was bedeutet ein kleinerer
Wald für die Arten, die darin leben?** 2024 haben die 201 Länder etwa 41 Millionen km² Wald, ein Drittel ihres
Landes: 59 % des Landes in Brasilien, 62 % in der Demokratischen Republik Kongo, 51 % in Russland, 33 % in
Deutschland, 24 % in China.

- Szenario: `scenarios/forest_species.toml` (201 Länder, 2024–2050) mit der Modelldatei
  `models/forest_species.toml`. „Was wäre wenn“ mit
  `--set modules.stock_flow.forest.constants.change_factor.value=0` (die Waldfläche bleibt wie 2023) oder
  `--set modules.stock_flow.forest.constants.planting.value=0.002` (neuer Wald auf 0,2 % des Landes jedes Jahr).
- Rückwärtstest: `scenarios/forest_backtest.toml` lernt 2004–2013 und simuliert 2014–2023
  ([rueckwaertstest.md](rueckwaertstest.md)).
- Webseite: Abschnitt „Population“, Teil „What if? Forests and species“ ([web.md](web.md)).
- Daten: `wdi_forest_2026` (Wald- und Landfläche der FAO über die Weltbank WDI) ([daten.md](daten.md)). Nur Profil
  `open`, wie die anderen FAO-Daten.
- Formeln: [formeln/wald.md](formeln/wald.md). Annahmen: [annahmen/wald.md](annahmen/wald.md).

```
systemimundi --data data run --scenario scenarios/forest_species.toml --set modules.stock_flow.forest.constants.change_factor.value=0
```

## Das Modell
```
Wald (nächstes Jahr) = Wald + jährliche Änderung 2014–2023 × Änderungsfaktor + Aufforstung × Landfläche
Arten in Gefahr      = 1 − (Wald / Wald von 1993)^0,25        (0, wenn es mehr Wald gibt als 1993)
```

- **Die Waldfläche** jedes Landes ändert sich jedes Jahr um die Steigung einer Geraden durch seine Waldfläche der
  zehn Jahre davor (FAO). Sie bleibt zwischen 0 und der Landfläche.
- **Arten als Sichtweise.** Die Arten-Flächen-Beziehung (Arrhenius 1921) sagt: Eine Fläche von einem Viertel der
  Größe beherbergt etwa 70 % der Arten (0,25^0,25). Ein Land mit weniger Wald als 1993 kann langfristig diesen Anteil
  seiner Waldarten verlieren. Das geschieht über Jahrzehnte (eine „Aussterbeschuld“); das Modell nennt den Anteil in
  Gefahr, nicht Arten, die in einem bestimmten Jahr aussterben. 1993 ist das erste Jahr mit Werten für alle Länder.

## Ergebnisse (7. Dez. 2026)
| 201 Länder | Wald 2050 | Länder mit > 5 % in Gefahr | Brasilien | DR Kongo | Bolivien | Indonesien | China |
|---|---|---|---|---|---|---|---|
| 2024 | 41,0 Mio. km² | 26 | 59 % (5,0 %) | 62 % (3,2 %) | 50 % (2,7 %) | 51 % (3,2 %) | 24 % (0 %) |
| Werte der Datei | 40,1 Mio. km² | 38 | 50 % (8,7 %) | 58 % (4,6 %) | 45 % (5,4 %) | 52 % (2,6 %) | 29 % (0 %) |
| keine Änderung, `change_factor = 0` | 41,1 Mio. km² | 25 | 59 % (4,9 %) | 62 % (3,1 %) | 50 % (2,6 %) | 51 % (3,2 %) | 24 % (0 %) |
| doppelt so schnell, `change_factor = 2` | 39,2 Mio. km² | 48 | 41 % (13,1 %) | 54 % (6,3 %) | 39 % (8,5 %) | 53 % (2,1 %) | 34 % (0 %) |
| Aufforstung 0,2 % im Jahr, `planting = 0.002` | 46,9 Mio. km² | 25 | 55 % (6,3 %) | 63 % (2,5 %) | 50 % (2,7 %) | 57 % (0,2 %) | 34 % (0 %) |

Wald in % der Landfläche; in Klammern der Anteil der Waldarten von 1993 in Gefahr.

- **Die Tropen verlieren, der Norden und China gewinnen.** Der Wald schrumpft bis 2050 um etwa 1 Million km², die
  Fläche Ägyptens: Die Verluste in Brasilien, Zentralafrika und Bolivien sind größer als die Gewinne in China,
  Indien, Russland und Europa.
- **Die Arten folgen dem Wald langsam.** In Brasilien steigt der Anteil der Waldarten in Gefahr von 5 % auf 9 %; in
  Indonesien, wo die Waldfläche seit 2017 wieder leicht gewachsen ist (FAO), sinkt er.
- **Geraden können ans Ende kommen.** Nicaragua verlor 2014–2023 schnell Wald (FAO); auf einer Geraden hat es 2050
  keinen Wald mehr.

## Rückwärtstest (2014–2023)
Das Modell lernt den Trend von 2004–2013 und simuliert 2014–2023. 2023 liegt der mittlere Fehler (Median) bei 0,9 %
der Waldfläche; den Wald von 2013 beizubehalten gibt 2,0 %. 168 der 201 Länder liegen innerhalb von 5 %, und 121
liegen näher als das Beibehalten. Die größten Fehler kommen von kleinen Wäldern und von Ländern, deren Trend sich
änderte: Bahrain (−60 %), Nicaragua (+37 %, es verlor schneller als vorher), Benin, Malta (−26 %) und Kambodscha
(+21 %). Die FAO füllt die Jahre zwischen ihren fünfjährlichen Erhebungen mit Geraden; der Test ist also teils einer
von Geraden gegen Geraden.

## Grenzen
- **Keine Ursachen.** Ackerland, Rinder, Holz und Feuer sind noch nicht mit dem Wald verbunden; der Trend enthält sie
  alle. Eine Verbindung zum Ackerland der Nahrungsmodelle ist der nächste Schritt.
- **Kohlenstoff nur im gekoppelten Szenario.** In `forest_species.toml` ändert eine Änderung des Waldes die
  Erwärmung nicht; `forest_climate.toml` koppelt den Wald an das CO₂ aus Landnutzung ([wald_klima.md](wald_klima.md)).
- **Arten sind eine grobe Sichtweise.** Ein Exponent für alle Länder und Waldarten; die Qualität des Waldes (alter
  Wald oder Plantage) und andere Lebensräume zählen nicht. Die Arten-Flächen-Beziehung überschätzt Verluste eher,
  wenn Wald stückweise verloren geht.
- **Fehlende Länder:** Sudan und Südsudan (Werte erst ab 2012).
