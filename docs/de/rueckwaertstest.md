# Rückwärtstest: Wie gut ist eine Vorhersage ab 1990?

*Englisches Original: [../backtest.md](../backtest.md)*

Ein Modell, das nur Daten nachspielt, beweist nichts: Mit allen Faktoren 1 geben die
Bevölkerungsmodelle die UN-Zahlen genau wieder, weil sie sie lesen. Der Rückwärtstest stellt eine
härtere Frage: **Wenn das Modell Ende 1990 gestartet wäre und nichts Späteres wüsste, wie nah käme es
an das, was wirklich geschah?** Das ist Meilenstein 5 in `PLAN.md` (Kalibrier- und Testzeitraum
getrennt, Abweichung ausgewiesen).

## So funktioniert er
- **Lernzeitraum:** nur Daten bis Ende 1990. Das Altersgruppen-Modell lernt Raten je Person aus den 10
  Jahren 1981–1990 (`calibration_years`) und für die Formeln unten Kurven aus allen Ländern 1950–1990.
  Formeln: [formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md).
- **Start:** die UN-Bevölkerung nach Altersgruppen Ende 1990.
- **Testzeitraum:** 1991–2023 (die letzte UN-Schätzung). Das Modell **liest keine Daten nach 1990**.
  Ein Test rechnet den Rückwärtstest zweimal – mit allen Daten und mit Paketen, aus denen jeder Wert
  nach 1990 entfernt ist – und verlangt bitgleiche Ergebnisse
  (`modules/population/tests/backtest_un_data.rs`).
- **Vergleich:** Erst nach dem Lauf liest die Engine die beobachteten Werte (Abschnitt `[backtest]` des
  Szenarios) und rechnet für jedes Land und Jahr
  `Fehler = 100 × (simuliert − beobachtet) / beobachtet` in Prozent (`crates/core/src/backtest.rs`).
- **Maßstab:** eine naive Vorhersage, in der die Bevölkerung bleibt, wie sie Ende 1990 war. Ein Modell
  nützt nur, wo es diese schlägt.

Ausgegeben werden: der Fehler jedes Landes 2023, der mittlere absolute Fehler über den Testzeitraum,
der Median über die Länder, wie viele Länder innerhalb von 5 % und 10 % liegen, in wie vielen das
Modell die naive Vorhersage schlägt, und die Summe aller Länder Jahr für Jahr.

```
systemimundi backtest                                     # scenarios/population_backtest.toml, Tabelle
systemimundi backtest --set 'modules.population_ages.fertility="fixed"'
systemimundi backtest --set start_year=2001 --set years=23
systemimundi backtest --format csv                        # eine Zeile je Land
systemimundi backtest --format json                       # alles, so wie die Webseite es bekommt
```
Die Webseite hat denselben Rückwärtstest (Abschnitt „Backtest“) mit einem Schalter je Formel,
gerechnet vom selben Engine-Code; Terminal und Browser geben byte-gleiches JSON
(`crates/wasm/check.mjs`).

## Die drei Formeln
Alle drei werden aus Daten bis 1990 gelernt und lassen sich einzeln einschalten
(`[modules.population_ages]`):

| Einstellung | Aus (einfach) | An (Standard des Szenarios) |
|---|---|---|
| `mortality` | `"fixed"`: Sterberaten von 1981–1990 | `"transition"`: Sterberaten sinken, wie sie in allen Ländern auf gleichem Niveau sanken, 1950–1990 |
| `migration` | `"rate"`: Nettowanderung je Person von 1981–1990 | `"people"`: mittlere Zahl der Wandernden je Jahr von 1981–1990 |
| `fertility` | `"fixed"`: Geburten je Person von 15–49 von 1981–1990 | `"transition"`: Kinder je Frau folgen dem demografischen Übergang aller Länder, 1950–1990 |

Eine dritte Wahl für die Sterblichkeit, `"trend"`, setzt den eigenen Trend jedes Landes von 1981–1990
fort (siehe unten).

## Ergebnis (UN WPP 2024, 10 Kalibrierjahre, 5. Dez. 2026)
UN-Schätzung für 2023: 8,13 Mrd. Naive Vorhersage: 5,37 Mrd. (−33,9 %), Median-Fehler der Länder 35,1 %.

| Formeln | Welt 2023 | Fehler Welt | Median der Länder | Innerhalb 5 % / 10 % | Schlägt naiv |
|---|---|---|---|---|---|
| keine (alle Raten von 1981–1990) | 10,45 Mrd. | +28,6 % | 29,1 % | 30 / 54 | 129 von 237 |
| nur Wanderung | 10,37 Mrd. | +27,6 % | 28,9 % | 23 / 53 | 136 |
| nur Sterblichkeit | 11,50 Mrd. | +41,5 % | 35,9 % | 20 / 41 | 106 |
| nur Geburten | 7,78 Mrd. | −4,2 % | 18,5 % | 36 / 73 | 174 |
| Wanderung + Geburten | 7,72 Mrd. | −5,1 % | 16,3 % | 39 / 74 | 178 |
| Sterblichkeit + Geburten | 8,52 Mrd. | +4,9 % | 15,9 % | 45 / 87 | 167 |
| **alle drei** | **8,45 Mrd.** | **+4,0 %** | **13,8 %** | **50 / 98** | **176** |
| alle drei, Sterblichkeit `"trend"` | 8,37 Mrd. | +3,0 % | 14,2 % | 51 / 88 | 172 |

Mit allen dreien liegen die Sterbefälle der Welt bei 91–100 % und die Geburten bei 102–111 % der
UN-Zahlen über 1991–2023. Kalibrierjahre: 5 → +4,6 % (Median 13,5 %), 20 → +1,9 % (Median 14,7 %).

**Andere Startjahre** (gleiche Methode, alles gelernt bis zum Jahr vor dem Start):

| Start | Testzeitraum | Alle drei Formeln | Keine Formel | Naiv |
|---|---|---|---|---|
| 1981 | 1981–2023 | Welt −6,0 %, Median 22,2 %, 62 innerhalb 10 % | +36,8 %, Median 34,8 % | Median 47,2 % |
| 1991 | 1991–2023 | Welt +4,0 %, Median 13,8 %, 98 innerhalb 10 % | +28,6 %, Median 29,1 % | Median 35,1 % |
| 2001 | 2001–2023 | Welt +0,8 %, Median 9,8 %, 121 innerhalb 10 % | +10,2 %, Median 12,5 % | Median 24,6 % |

Länder 2023 (Start 1991, alle drei): USA +0,4 %, Deutschland +0,1 %, Japan −1,3 %, Indien +2,4 %,
Niger +3,8 %, Pakistan +6,4 %, Äthiopien −7,6 %, Brasilien +9,3 %, Russland +13,1 %, Nigeria −16,2 %,
Korea +23,2 %, China +23,4 %, Iran +33,3 %, Eswatini +68,7 %.

## Was das bedeutet
- **Der Rückgang der Geburten ist das Entscheidende.** Er allein bringt den Fehler der Welt von +29 %
  auf −4 %. Die Theorie des demografischen Übergangs – auch die Annahme der UN um 1990 – sagte schon,
  wohin die Geburten gehen; die Kurve aller Länder bis 1990 sagt, wie schnell.
- **Bessere Sterblichkeit allein macht es schlechter** (+41 %), denn bei festen Geburten heißen mehr
  Überlebende nur mehr Menschen. Zusammen mit der Geburtenkurve stimmt sie: Die Sterbefälle liegen dann
  nahe an den UN-Zahlen, statt zu viele zu sein und zu viele Geburten zu verdecken.
- **Was keine Formel dieser Art sehen kann:** Politik und Schocks. In China und Korea fielen die
  Geburten weit unter jede Kurve; im Iran etwa so schnell wie nirgends zuvor; HIV erhöhte die
  Sterblichkeit im südlichen Afrika (Eswatini); Kriege und Krisen in den Kalibrierjahren werden
  fortgeschrieben (Kuwait 1990 −100 %, Liberia −93 %). Kleine Gebiete mit großer Wanderung bleiben weit
  daneben.
- Nach der Regel in `PLAN.md` besteht das Modell den Rückwärtstest jetzt für die Welt und die meisten
  großen Länder; für einzelne Länder mit Schocks bleibt es eine Erzählung.

## Wie wir hierher kamen – und warum das wichtig ist
Die erste Geburtenkurve nahm jedes Land-Jahr bis 1990. Länder, deren Rückgang noch nicht begonnen
hatte (Äthiopien, Nigeria, Pakistan), zogen die Kurve bei hohen Werten dann auf „keine Veränderung“,
und die Geburten blieben zu hoch; mit dieser Kurve machte bessere Sterblichkeit die Welt +14 %. Erst
der getrennte Blick auf Geburten und Sterbefälle zeigte das. Die Kurve lernt jetzt nur von Ländern,
die schon im Rückgang waren (0,5 Kinder unter ihrem bisher höchsten Wert, die übliche Definition des
Beginns). Diese Regel kommt aus der Theorie und ist kein eingestellter Zahlenwert, wurde aber **nach**
dem Blick auf das Testergebnis gewählt. Das ist eine schwache Form, aus dem Testzeitraum zu lernen.
Deshalb steht das Ergebnis auch für die Startjahre 1981 und 2001, die erst nach Festlegung der Methode
gerechnet wurden: Dort helfen die Formeln genauso. Nach diesen Läufen wurde nichts mehr angepasst.

Die erste Sterbe-Formel (`"trend"`: der eigene Trend jedes Landes von 1981–1990, nur fallend, nach Lee
und Carter 1992) bleibt zum Vergleich erhalten. Für die Welt wirkt sie etwa gleich gut, für einzelne
Länder schlechter: Zehn Jahre eines Landes sind eine kurze Grundlage für 33 Jahre.

## Grenzen des Rückwärtstests selbst
- **Die Daten von 1950–1990 sind die heutige Schätzung.** WPP 2024 entstand mit Wissen aus späteren
  Volkszählungen; 1990 kannte man andere Zahlen für die 1980er. Der Rückwärtstest prüft also das
  Modell, nicht, was jemand 1990 hätte vorhersagen können.
- **Die beobachteten Werte sind UN-Schätzungen, keine Zählungen.** Für Länder mit schwacher Statistik
  haben sie eigene Unsicherheit.
- **Durchgehend heutige Länder.** Sowjetunion, Jugoslawien und andere werden als ihre heutigen Teile
  verglichen.
- **Feste Einstellungen, nicht angepasst:** Bandbreiten, Mindestzahl der Fälle und die Regel für den
  Beginn stehen in [annahmen/bevoelkerung.md](annahmen/bevoelkerung.md); keine wurde an den
  Testzeitraum angepasst.
- **Bisher diese Größen:** die Bevölkerung, die Getreideernte mit einer Modelldatei
  ([nahrung.md](nahrung.md)), CO₂ ([klima_co2.md](klima_co2.md)) das BIP ([wirtschaft.md](wirtschaft.md)) der Stadtanteil ([verstaedterung.md](verstaedterung.md)), die
  Staatsschuld ([staatsfinanzen.md](staatsfinanzen.md)), die Waldfläche ([wald.md](wald.md)), der Fisch ([fischerei.md](fischerei.md)) und die Vertreibungen durch
  Katastrophen ([naturkatastrophen.md](naturkatastrophen.md)). Die Regierungsführung behält den letzten Wert,
  dasselbe wie der Maßstab, und hat daher keinen eigenen Rückwärtstest; ihre Anpassung wird stattdessen außerhalb
  der Stichprobe geprüft ([regierungsfuehrung.md](regierungsfuehrung.md)). Andere Module bekommen einen eigenen Abschnitt `[backtest]`, sobald sie
  echte Daten haben.
