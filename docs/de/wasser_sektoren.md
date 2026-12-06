# Wasser mit echten Daten: die Sektoren eines Landes

*Englisches Original: [../water_sectors.md](../water_sectors.md)*

Das Wassermodell ([formeln/wasser.md](formeln/wasser.md)) ist ein Lehrmodell: Erfundene Gruppen teilen
einen erfundenen Fluss. Hier kommen seine Gruppen und sein Wasser aus Daten eines echten Landes; alles
andere (Schwankung von Jahr zu Jahr, Dürren, die Regeln und wie Gruppen reagieren) bleibt erfunden. Es
fragt: **Mit dem Wasser, das ein Land hat, und so, wie es dieses nutzt – welche Regeln halten den
Frieden?**

- Daten: Paket `wdi_water_sectors_2026` (World Development Indicators der Weltbank: Wasserentnahme nach
  Sektor und Wasserbelastung aus FAO AQUASTAT, Beschäftigte nach Sektor von der ILO; 166 Länder, Werte
  von 2022, oft aus einer älteren Meldung wiederholt (siehe Grenzen); [daten.md](daten.md)). Lizenz CC BY 4.0; **nur Profil `open`**, vorerst
  (Entscheidung des Inhabers vom 6. Dez. 2026; Bedingungen von FAO und Weltbank gelesen am 6. Dez. 2026: [daten.md](daten.md)).
- Formeln: [formeln/wasser_sektoren.md](formeln/wasser_sektoren.md). Annahmen:
  [annahmen/wasser_sektoren.md](annahmen/wasser_sektoren.md).
- Beispielszenario: `scenarios/water_sectors_egypt.toml`. Webseite: „Whose water?“ ([web.md](web.md)).

## Von den Daten zum Modell
```
systemimundi water-sectors --region EGY              Werte als JSON
systemimundi water-sectors --region EGY --overrides  dasselbe als TOML für ein Szenario
```

| Wassermodell | Aus den Daten (Land, 2022) |
|---|---|
| Gruppen | Landwirtschaft, Industrie, Haushalte |
| Bedarf (`need`) einer Gruppe | ihr Anteil an der Süßwasserentnahme, so skaliert, dass die drei zusammen 100 ergeben |
| Kopfzahl (`pop`) einer Gruppe | Anteil der Erwerbstätigen in Landwirtschaft, Industrie oder Dienstleistungen (Dienstleistungen stehen für die Haushalte) |
| mittleres Wasser (`mean`) | 100 × 100 / Wasserbelastung: das erneuerbare Süßwasser nach Umweltabflüssen, in Einheiten der Entnahme des Landes (= 100) |
| Schwankung (`spread`) | 0,3 × Mittel (erfunden) |

Die Wasserbelastung ist der SDG-Indikator 6.4.2: die Entnahme in Prozent des erneuerbaren Süßwassers
abzüglich dessen, was Flüsse und Feuchtgebiete brauchen. Über 100 % entnimmt ein Land mehr; der Rest
stammt aus Grundwasser, das sich nicht erneuert, aus Entsalzung oder aus dem Wasser, das die Flüsse
brauchen. Das Modell kennt nur das erneuerbare Wasser; es zeigt also, was geschähe, wenn ein Land davon
leben müsste.

## Ergebnisse (5. Dez. 2026, 500 Läufe über 30 Jahre, übrige Werte wie im Beispiel)
Anteil der Läufe ohne jeden Abspaltungswunsch, in Klammern die Versorgung der am schlechtesten
versorgten Gruppe (`systemimundi compare`, [formeln/wasser.md](formeln/wasser.md)).

| Land | Wasserbelastung | Zuletzt gemeldet (Anteile / Belastung) | Wasser | Bedarf Landw. / Ind. / Haushalte | Erwerbstätige Landw. / Ind. / Dienstl. | Mehrheit | Veto | Los | Rat |
|---|---|---|---|---|---|---|---|---|---|
| Ägypten | 141 % | 2017 / 2017 | 71 | 79 / 7 / 14 | 19 / 29 / 52 | 50 (62) | 64 (59) | 0 (20) | 49 (56) |
| Pakistan | 110 % | 2008 / 2022 | 91 | 94 / 1 / 5 | 37 / 25 / 38 | 0 (30) | 100 (79) | 12 (49) | 100 (80) |
| Indien | 66 % | 2010 / 2010 | 150 | 90 / 2 / 7 | 43 / 26 / 31 | 96 (90) | 100 (98) | 99 (93) | 100 (98) |
| Spanien | 43 % | 2020 / 2020 | 231 | 65 / 19 / 16 | 4 / 20 / 76 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| China | 42 % | 2020 / 2020 | 241 | 62 / 18 / 20 | 24 / 31 / 45 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| Deutschland | 35 % | 2019 / 2019 | 283 | 4 / 54 / 42 | 1 / 27 / 72 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| USA | 28 % | 2015 / 2015 | 355 | 40 / 47 / 13 | 2 / 19 / 79 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| Saudi-Arabien | 974 % | 2018 / 2018 | 10 | 82 / 5 / 13 | 3 / 17 / 80 | 0 (0) | 0 (8) | 0 (0) | 0 (5) |

## Was das bedeutet
- **Wo Wasser knapp ist, zählt die Regel.** In Pakistan nutzt die Landwirtschaft 94 % des Wassers,
  stellt aber nur 37 % der Erwerbstätigen: Bei „Mehrheit“ bedienen sich die anderen zuerst, und die
  Landwirtschaft will in jedem Lauf abspalten; Veto und Rat halten den Frieden. In Ägypten hält keine
  Regel in mehr als zwei von drei Läufen den Frieden.
- **Für die meisten Länder reicht das Wasser des ganzen Landes reichlich.** 110 der 166 Länder entnehmen
  weniger als ein Viertel ihres erneuerbaren Wassers. Der Landesdurchschnitt verdeckt trockene Regionen
  und Jahreszeiten: Spanien und China haben sehr trockene Flussgebiete, als Ganzes aber doppelt so viel
  Wasser, wie sie entnehmen.
- **Saudi-Arabien lebt von Wasser, das sich nicht erneuert** (fossiles Grundwasser, Entsalzung); nur mit
  erneuerbarem Wasser funktioniert nichts. Dass dieses Wasser aufgebraucht wird, kann das Modell nicht
  zeigen.

## Grenzen
- **Ganze Länder, ganze Jahre.** Keine Flussgebiete, keine Jahreszeiten, kein Ober- und Unterlauf.
- **Erwerbstätige sind keine Kopfzahl.** Die „Kopfzahl“ des Modells entscheidet über Mehrheiten und den
  Anteil im Rat; Erwerbstätige stehen dafür, wie viele Menschen von einem Sektor leben, und die Haushalte
  stehen für alle in Dienstleistungen. Kinder, Rentner und Arbeitslose werden nicht gezählt.
- **Alte Werte.** AQUASTAT meldet Entnahmen nur alle paar Jahre; die Weltbank wiederholt dazwischen den
  letzten Wert ([daten.md](daten.md)). Von den 166 Ländern haben 51 ihre Entnahmeanteile 2022 gemeldet,
  60 zwischen 2010 und 2021 und 55 vor 2010 (bei 17 reichen dieselben Werte bis zum ersten Jahr,
  das das Paket für das Land hat; sie können also noch älter sein).
  `water-sectors` und die Webseite zeigen das Jahr: `withdrawal_since` und `water_stress_since` sind
  das erste Jahr der Folge unveränderter Werte, die im gefragten Jahr endet (`*_or_earlier`: die Folge
  reicht bis zum Anfang der Daten). Pakistan verbindet Entnahmeanteile von 2008 mit der
  Wasserbelastung von 2022. Ein Land, das zweimal genau denselben Wert meldet, wirkt älter, als es ist.
  Werte, die 10 oder mehr Jahre vor dem gezeigten Jahr gemeldet wurden, sind als alt gekennzeichnet
  (`withdrawal_old`, `water_stress_old`; auf der Seite rot): 66 Länder bei den Entnahmeanteilen, 69 bei
  der Wasserbelastung, 71 bei mindestens einem davon.
- **Kein sinkendes Grundwasser.** Das Modell kennt nur erneuerbares Wasser. Wo Grundwasser schneller
  abgepumpt wird, als es sich erneuert, schrumpft der Vorrat Jahr für Jahr; Satellitenmessungen der
  Schwerkraft (GRACE) zeigen große Verluste, etwa in Nordindien, Pakistan und Iran (Rodell u. a. 2018,
  *Nature* 557, 651–659). Die Seite sagt das bei jedem Land.
- **Erfundenes Verhalten.** Schwankung, Dürren, Vetoschwelle, Kosten des Rats und wie die Zufriedenheit
  reagiert, sind die erfundenen Werte des Lehrmodells. Die Ergebnisse zeigen, wie Regeln unter der
  Wasserlage eines Landes wirken, nicht, was dort geschehen wird.
