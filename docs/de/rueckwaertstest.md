# Rückwärtstest: Wie gut ist eine Vorhersage ab 1990?

*Englisches Original: [../backtest.md](../backtest.md)*

Ein Modell, das nur Daten nachspielt, beweist nichts: Mit allen Faktoren 1 geben die
Bevölkerungsmodelle die UN-Zahlen genau wieder, weil sie sie lesen. Der Rückwärtstest stellt eine
härtere Frage: **Wenn das Modell Ende 1990 gestartet wäre und nichts Späteres wüsste, wie nah käme es
an das, was wirklich geschah?** Das ist Meilenstein 5 in `PLAN.md` (Kalibrier- und Testzeitraum
getrennt, Abweichung ausgewiesen).

## So funktioniert er
- **Kalibrierzeitraum:** die `k` Jahre vor dem Start (Standard 10: 1981–1990). Das
  Altersgruppen-Modell lernt daraus feste Raten je Person (`calibration_years = k`, Formeln in
  [formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)): Geburten je Person von 15–49 und je
  Gruppe Sterbefälle, Übergang in die nächste Gruppe und Wanderung je Person.
- **Start:** die UN-Bevölkerung nach Altersgruppen Ende 1990.
- **Testzeitraum:** 1991–2023 (die letzte UN-Schätzung). Das Modell rechnet ihn mit seinen festen Raten
  und **liest keine Daten nach 1990**. Ein Test rechnet den Rückwärtstest zweimal – mit allen Daten und
  mit Paketen, aus denen jeder Wert nach 1990 entfernt ist – und verlangt bitgleiche Ergebnisse
  (`modules/population/tests/backtest_un_data.rs`).
- **Vergleich:** Erst nach dem Lauf liest die Engine die beobachteten Werte (Abschnitt `[backtest]` des
  Szenarios) und rechnet für jedes Land und Jahr
  `Fehler = 100 × (simuliert − beobachtet) / beobachtet` in Prozent (`crates/core/src/backtest.rs`).
- **Maßstab:** eine naive Vorhersage, in der die Bevölkerung bleibt, wie sie Ende 1990 war. Ein Modell
  nützt nur, wo es diese schlägt.

Ausgegeben werden: der Fehler jedes Landes 2023, der mittlere absolute Fehler über 1991–2023, der
Median über die Länder, wie viele Länder innerhalb von 5 % und 10 % liegen, in wie vielen das Modell
die naive Vorhersage schlägt, und die Summe aller Länder Jahr für Jahr.

```
systemimundi backtest                                     # scenarios/population_backtest.toml, Tabelle
systemimundi backtest --set modules.population_ages.calibration_years=5
systemimundi backtest --format csv                        # eine Zeile je Land
systemimundi backtest --format json                       # alles, so wie die Webseite es bekommt
```
Die Webseite hat denselben Rückwärtstest (Abschnitt „Backtest“), gerechnet vom selben Engine-Code;
Terminal und Browser geben byte-gleiches JSON (`crates/wasm/check.mjs`).

## Ergebnis (UN WPP 2024, alle Faktoren 1, 5. Dez. 2026)
| Kalibrierjahre | Welt 2023 (Modell) | Fehler Welt | Median-Fehler der Länder | Innerhalb 5 % / 10 % | Schlägt naiv |
|---|---|---|---|---|---|
| 5 (1986–1990) | 10,31 Mrd. | +26,9 % | 25,4 % | 26 / 49 | 130 von 237 |
| 10 (1981–1990) | 10,45 Mrd. | +28,6 % | 29,1 % | 30 / 54 | 129 von 237 |
| 20 (1971–1990) | 10,57 Mrd. | +30,1 % | 28,7 % | 32 / 56 | 129 von 237 |

UN-Schätzung für 2023: 8,13 Mrd. Naive Vorhersage (5,37 Mrd., Ende 1990): −33,9 %, Median 35,1 %.

Länder (10 Kalibrierjahre), Fehler 2023: Japan 0,0 %, USA +3,3 %, Deutschland −4,7 %, Nigeria +5,2 %,
Äthiopien +17,1 %, Russland +20,7 %, Indien +31,9 %, Brasilien +39,3 %, China +42,0 %, Syrien
+71,4 %. Die größten Fehler haben kleine Gebiete, deren Wanderung in den 1980ern groß im Verhältnis zu
ihrer Größe war (Saint-Martin, Nördliche Marianen, Sint Maarten): Eine feste Wanderungsrate je Person
wächst über 33 Jahre wie Zinseszins.

## Was das bedeutet
- **Feste Raten verpassen den Rückgang der Geburten.** Seit 1990 ist die Kinderzahl je Frau in den
  meisten Ländern gefallen (China, Indien, Brasilien, Iran …). Ein Modell, dessen Raten sich nie
  ändern, kann das nicht sehen und liegt fast ein Drittel zu hoch. Länder, deren Raten sich wenig
  änderten (Japan, USA, Deutschland, Nigeria), treffen gut.
- **Das Modell schlägt „keine Veränderung“ in etwa der Hälfte der Länder** – zu wenig, um es eine
  Vorhersage zu nennen.
- **Kürzere Kalibrierung hilft etwas** (die letzten Raten liegen näher an den späteren), löst das
  Problem aber nicht.
- Nach der Regel in `PLAN.md` ist dieses Modell für die Zeit nach 1990 deshalb **noch nicht** mehr als
  eine Erzählung. Der nächste Schritt sind Raten, die sich aus belegten Gründen über die Zeit ändern
  (z. B. weniger Geburten mit Einkommen, Bildung oder Verstädterung – Meilenstein 6), jeweils mit
  Quelle, und danach derselbe Rückwärtstest.

## Grenzen des Rückwärtstests selbst
- **Die Daten von 1981–1990 sind die heutige Schätzung.** WPP 2024 entstand mit Wissen aus späteren
  Volkszählungen; 1990 kannte man andere Zahlen für die 1980er. Der Rückwärtstest prüft also das
  Modell, nicht, was jemand 1990 hätte vorhersagen können.
- **Die beobachteten Werte 1991–2023 sind UN-Schätzungen, keine Zählungen.** Für Länder mit
  schwacher Statistik haben sie eigene Unsicherheit.
- **Durchgehend heutige Länder.** Sowjetunion, Jugoslawien und andere werden als ihre heutigen Teile
  verglichen.
- **Bisher eine Größe:** die Bevölkerung. Andere Module bekommen einen eigenen Abschnitt `[backtest]`,
  sobald sie echte Daten haben.
