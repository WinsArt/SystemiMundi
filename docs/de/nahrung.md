# Nahrung: Getreide als Modelldatei

*Englisches Original: [../food.md](../food.md)*

Das erste Modell von Meilenstein 6, als Modelldatei ohne Rust geschrieben
([modelldateien.md](modelldateien.md)). Getreide – Weizen, Reis, Mais, Gerste, Sorghum, Hirse und
andere, als trockenes Korn geerntet – liefert etwa die Hälfte der Nahrungsenergie der Welt. Das
Modell fragt: **Wie viel Getreide erntet jedes Land, wenn Fläche und Ertrag so weitergehen wie in den
Jahren davor?**

- Daten: Paket `fao_cereals_2025` (FAOSTAT, abgeerntete Fläche, Ertrag und Erntemenge 1961–2024,
  141 Länder mit lückenlosen Reihen; [daten.md](daten.md)). Lizenz CC BY 4.0 mit eigenen
  Nutzungsbedingungen der FAO; **nur Profil `open`** (Entscheidung vom 5. Dez. 2026, siehe `LICENSE`
  des Pakets).
- Szenarien: `scenarios/food_cereals_backtest.toml` (Rückwärtstest ab 1990) und
  `scenarios/food_cereals.toml` (Trends von 2014–2023 bis 2050 fortgeschrieben, mit Getreide je Person
  aus der UN-Bevölkerungsprojektion) und `scenarios/food_population.toml` (dasselbe mit dem eigenen
  Bevölkerungsmodell der Engine, dessen Faktoren sich ändern lassen: [nahrung_bevoelkerung.md](nahrung_bevoelkerung.md))
  und `scenarios/food_balance.toml` (dasselbe in der Ernährungsbilanz: Handel, Verwendung und
  Nahrungsenergie je Person: [ernaehrungsbilanz.md](ernaehrungsbilanz.md)).
- Das Erntemodell selbst ist `models/cereal_harvest.toml`; die Szenarien der Fortschreibung binden es
  ein, statt es zu kopieren ([modelldateien.md](modelldateien.md), „Modelldateien, die Szenarien einbinden“).
- Auf der Webseite (nur Bau `open`): Abschnitt „Food“ mit Land, Startjahr und Zahl der Lernjahre
  zur Wahl ([web.md](web.md)).
- Formeln: [formeln/getreide.md](formeln/getreide.md). Annahmen: [annahmen/getreide.md](annahmen/getreide.md).

## Das Modell
Für jedes Land, gelernt nur aus den 10 Jahren vor dem ersten simulierten Jahr:
```
Fläche              = mittlere abgeerntete Fläche der 10 Jahre
Ertrag(Start − 1)   = Wert der Trendgeraden des Ertrags im letzten der 10 Jahre
Ertragszuwachs      = Steigung dieser Geraden pro Jahr, nicht unter 0
Ertrag(Y)           = Ertrag(Y − 1) + Ertragszuwachs
Ernte(Y)            = Fläche × Ertrag(Y)
```

## Rückwärtstest (Start 1991, gelernt aus 1981–1990, 5. Dez. 2026)
```
systemimundi --data data backtest --scenario scenarios/food_cereals_backtest.toml
```
Die FAO verzeichnet für die 141 Länder 2,81 Mrd. Tonnen im Jahr 2023 (1990: 1,71).

| Start | Modell: Welt 2023 | Naiv (wie im Jahr vor dem Start) | Median-Fehler der Länder (naiv) | Modell näher als naiv |
|---|---|---|---|---|
| 1981 | −10,6 % | −52,2 % | 61,1 % (56,7 %) | 72 von 141 |
| **1991** | **−4,5 %** | **−39,3 %** | **59,8 % (52,1 %)** | **72 von 141** |
| 2001 | −3,1 % | −32,2 % | 45,1 % (42,6 %) | 79 von 141 |

Länder 2023 (Start 1991): China +5,9 %, Indien +5,0 %, Türkei −4,8 %, Ägypten −7,5 %, USA −13,6 %,
Indonesien +14,8 %, Kanada −19,8 %, Australien +19,7 %, Vietnam −23,1 %, Bangladesch −29,9 %,
Mexiko −37,4 %, Pakistan −52,0 %, Brasilien −58,0 %, Nigeria −59,8 %, Argentinien −61,1 %,
Deutschland +60,6 %, Frankreich +63,3 %.

Varianten (Start 1991): 20 Kalibrierjahre −1,4 % (Median 53,1 %); ohne die Regel „der Ertrag fällt
nicht“ −5,7 % (Median 62,2 %; Nigeria endet dann bei einem Ertrag von 0); auch die Fläche auf ihrer
Trendgeraden −17,0 %; Fläche des letzten Jahres statt des Mittels −5,8 %.

## Was das bedeutet
- **Für die Welt tragen Trends aus zehn Jahren weit.** Die Welternte 2023 liegt innerhalb von 5 %
  (Start 1991) und 11 % (Start 1981), gegenüber −39 % und −52 % für „bleibt, wie es war“. Die Erträge
  wuchsen nahezu auf einer Geraden, wie viele Studien zeigen (z. B. Grassini, Eskridge und Cassman 2013).
- **Für einzelne Länder nicht.** Im Median liegt das Modell weiter daneben als „bleibt, wie es war“,
  obwohl es in etwa der Hälfte der Länder näher liegt. Drei Dinge kann der Trend eines Jahrzehnts nicht
  sehen:
  - **Fläche, die wuchs oder schrumpfte:** Gegenüber den 1980ern ist die Getreidefläche 2023 in
    Nigeria um 78 % größer, in Argentinien um 50 %, in Brasilien um 40 %; in Portugal um vier Fünftel
    kleiner.
  - **Erträge, die schneller stiegen:** Brasiliens Ertrag verdreifachte sich von 1,8 t/ha (1990) auf
    5,3 t/ha (2023), weit über der Geraden der 1980er.
  - **Erträge, die nicht mehr steigen:** Deutschland 6,5 t/ha im Jahr 2000, 7,0 im Jahr 2023;
    Frankreich 7,2 und 7,3. Die Gerade der 1980er schießt um 60 % darüber hinaus.
  - **Jahrzehnte der Krise:** Nigerias Ertrag fiel in den 1980ern von 1,7 auf 1,1 t/ha; das sagt wenig
    über die Jahrzehnte danach.
- Ein einzelnes Jahr ist auch Wetter: Eine Dürre ändert die Ernte eines Landes um 20 % und mehr. Die
  Fehler von 2023 enthalten das.
- Die Vorhersage bis 2050 ist deshalb eine **Fortschreibung von Trends für die Welt**, keine
  Vorhersage für ein Land. Getreide je Person ergibt sich daraus mit der UN-Bevölkerungsprojektion.

## Ehrlichkeit
Die Regel „der Ertrag fällt nicht“ (`max(0, yield_gain)`) kam **nach** dem Blick auf Nigerias Ergebnis
von 0 dazu. Sie folgt dem Gedanken, dass Wissen und Technik nicht verloren gehen, wurde aber nach dem
Blick auf den Testzeitraum gewählt – eine schwache Form, aus ihm zu lernen. Beide Ergebnisse stehen
oben; die Regel ändert die Welt um einen Prozentpunkt. Die Startjahre 1981 und 2001 wurden danach mit
demselben Modell gerechnet, danach wurde nichts mehr geändert. Andere Ideen (Fläche auf ihrer
Trendgeraden, Fläche des letzten Jahres) wurden ausprobiert und stehen oben; sie waren nicht besser.

## Grenzen
- **Länder, die sich teilten, fehlen:** Sowjetunion, Jugoslawien, Tschechoslowakei, Äthiopien, Sudan
  und Belgien-Luxemburg haben in FAOSTAT keine lückenlosen Reihen als heutige Länder. Die 141 Länder
  ernteten 1990 87 % und 2023 90 % des Getreides der Welt.
- **Nur die Ernte.** Kein Handel, keine Lager, kein Futter, kein Saatgut, keine Verluste: Die Ernte
  ist nicht, was Menschen essen. Das Modell der Ernährungsbilanz ergänzt das aus den
  Ernährungsbilanzen der FAO ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)).
- **Noch keine Verbindung zu Klima, Wasser oder Preisen.** Diese kommen mit den nächsten Modulen, jede
  als eigene dokumentierte und geprüfte Verbindung ([PLAN.md](../../PLAN.md), Realismus-Modus).
- FAO-Daten sind teils geschätzt oder ergänzt (Kennzeichen in der Quelle); sie werden wie
  veröffentlicht genutzt.
