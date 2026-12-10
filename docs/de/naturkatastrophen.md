# Naturkatastrophen: wie viele Menschen Fluten, Stürme und Erdbeben aus ihrem Zuhause vertreiben

*Englisches Original: [../disasters.md](../disasters.md)*

Das achtzehnte gekoppelte Modell. Es fragt: **Wie viele Menschen werden Katastrophen jedes Jahr aus ihrem Zuhause
vertreiben, und wie stark ändern Bevölkerungswachstum, Schutz und Erwärmung das?** 2014–2023 verursachten
Überschwemmungen, Stürme, Erdbeben, Dürren und Waldbrände weltweit etwa 24 Millionen neue Binnenvertreibungen im
Jahr (IDMC), 22 Millionen davon in den 177 Ländern des Klimamodells. Die meisten sind Evakuierungen vor einem
Sturm oder einer Flut; viele Menschen kehren nach Tagen zurück, andere nie.

- Szenario: `scenarios/disaster_climate.toml` (177 Länder, 2025–2050) mit den Modelldateien
  `models/disaster_displacement.toml` und `models/disaster_climate.toml`, den Menschen des Bevölkerungsmodells
  und der Erwärmung des Klimamodells ([klima_co2.md](klima_co2.md)). „Was wäre wenn“ mit
  `--set modules.stock_flow.disaster.constants.protection.value=0.3` (Schutz erspart 30 % der Vertreibungen)
  oder `--set modules.stock_flow.disaster.constants.weather_per_kelvin.value=0` (die Erwärmung ändert nichts).
- Rückwärtstest: `scenarios/disaster_backtest.toml` lernt 2008–2017 und gibt 2018–2023
  ([rueckwaertstest.md](rueckwaertstest.md)).
- Webseite: Abschnitt „Population“, Teil „What if? Natural disasters“ ([web.md](web.md)).
- Daten: `wdi_disaster_2026` (IDMC über die Weltbank WDI) ([daten.md](daten.md)). Vorerst nur Profil `open`, wie
  die anderen Weltbank-Pakete.
- Formeln: [formeln/naturkatastrophen.md](formeln/naturkatastrophen.md). Annahmen:
  [annahmen/naturkatastrophen.md](annahmen/naturkatastrophen.md).

```
systemimundi --data data run --scenario scenarios/disaster_climate.toml --set modules.stock_flow.disaster.constants.protection.value=0.3
```

## Das Modell
```
erwartete Vertreibungen = mittlerer Anteil Vertriebener im Jahr 2014–2023 × Menschen × (1 − Schutz)
                          × (1 + 0,07 je K × (Erwärmung − 1,2 K))
```

- **Erwartet, nicht tatsächlich.** Katastrophen kommen zufällig: Die Philippinen hatten 2014–2023 2,2 bis
  5,9 Millionen Vertreibungen im Jahr, die Türkei 4 Millionen im Erdbebenjahr 2023 und höchstens 84.000 in jedem
  der neun Jahre davor. Das Modell gibt die erwartete Zahl im Jahr: Jedes Land behält den mittleren Anteil seiner
  Menschen, die 2014–2023 vertrieben wurden (Jahre ohne erfasste Vertreibung zählen als 0), angewandt auf die
  Menschen des Bevölkerungsmodells.
- **Schutz** (Warnungen, Deiche, sicherere Häuser) erspart einen Teil der Vertreibungen; in der Datei 0. Frühe
  Warnungen führen auch zu Evakuierungen, sodass bessere Warnung die Zahl erhöhen kann, während sie Leben rettet;
  das Modell trennt das nicht.
- **Erwärmung als Annahme.** Starkregen wird mit jedem Grad Erwärmung etwa 7 % heftiger (IPCC AR6). Das Modell
  lässt die Vertreibungen um denselben Anteil je Grad über der Erwärmung von 2014–2023 wachsen (1,2 K über
  1850–1900, WMO). Das gilt für alle Katastrophen, auch für Erdbeben, die nicht vom Klima abhängen.

## Ergebnisse (7. Dez. 2026)
| 177 Länder | 2025 | 2050 | davon durch Erwärmung 2050 | Erwärmung 2050 |
|---|---|---|---|---|
| Werte der Datei | 23,6 Mio. | 28,7 Mio. | 1,6 Mio. | 2,03 K |
| Schutz 30 %, `protection = 0.3` | 16,5 Mio. | 20,1 Mio. | 1,1 Mio. | 2,03 K |
| Erwärmung ändert nichts, `weather_per_kelvin = 0` | 23,3 Mio. | 27,1 Mio. | 0 | 2,03 K |
| 20 % je Grad, `weather_per_kelvin = 0.2` | 24,2 Mio. | 31,6 Mio. | 4,5 Mio. | 2,03 K |
| weniger CO₂ je Dollar, `co2…intensity_extra = -0.03` | 23,6 Mio. | 28,4 Mio. | 1,3 Mio. | 1,90 K |

Mio. = Millionen erwartete neue Vertreibungen im Jahr.

- **Die Menschen zählen am meisten.** Von den 5 Millionen Vertreibungen im Jahr mehr bis 2050 kommen 3,8 Millionen
  von mehr Menschen in den oft getroffenen Ländern (Philippinen 4,6 → 5,5 Millionen, Bangladesch 1,6 → 2,0,
  Pakistan 1,3 → 1,9, Nigeria 0,4 → 0,7); 1,6 Millionen kommen von der Erwärmung.
- **Kleine Inseln trifft es am stärksten.** Je 1000 Menschen im Jahr 2050: Vanuatu 87, Dominica 56, Tuvalu 54,
  Philippinen 41, Bangladesch 9, Deutschland 0,0.
- **Schutz wirkt hier mehr als Klimapolitik.** 30 % der Vertreibungen zu ersparen senkt 2050 um 8,6 Millionen;
  CO₂ je Dollar um 3 % im Jahr stärker zu senken um 0,3 Millionen, weil die Erwärmung von 2050 zum größten Teil
  durch frühere Emissionen feststeht.

## Rückwärtstest (2018–2023)
Das Modell lernt den mittleren Anteil von 2008–2017 und gibt die erwarteten Vertreibungen von 2018–2023. Die 198
Länder erwarten zusammen 26,8 Millionen im Jahr; IDMC erfasste im Mittel 26,0 Millionen (+2,7 %). Den Wert von
2017 beizubehalten gibt 18,7 Millionen (−28,4 %). Einzelne Jahre und einzelne Länder lassen sich nicht
vorhersehen: Gegenüber dem Mittel von 2018–2023 liegt der mittlere Fehler (Median) je Land bei 85 % (Beibehalten
von 2017: 99 %), und 85 von 188 Ländern liegen näher als das Beibehalten. Der jährliche Rückwärtstest der
Kommandozeile (`systemimundi backtest --scenario scenarios/disaster_backtest.toml`) lässt die 117 Länder weg, die
2017–2023 ein Jahr ohne erfasste Vertreibung hatten; für die anderen 81 liegt der mittlere Fehler 2023 bei 87,5 %
(Beibehalten: 89,2 %).

## Grenzen
- **Keine Schäden.** Schäden, Tote, Ernte- und BIP-Verluste sind noch nicht im Modell. EM-DAT, die übliche Quelle
  dafür, ist nur für nichtkommerzielle Nutzung und braucht eine Anmeldung.
- **Fälle, nicht Menschen.** Wer zweimal vertrieben wird, zählt zweimal; die meisten Zahlen sind Schätzungen.
- **Keine zufälligen Jahre.** Der Erwartungswert verdeckt die großen Jahre; ein späterer Schritt könnte
  Katastrophenjahre zufällig ziehen (`Context::rng_stream`).
- **Ein Faktor für alle Katastrophen.** Fluten, Stürme, Dürren und Erdbeben sind nicht getrennt; die WDI-Reihe
  hat nur die Summe.
- **Meeresspiegel und Küsten** sind nur in [naturkatastrophen_meer.md](naturkatastrophen_meer.md) verbunden.
