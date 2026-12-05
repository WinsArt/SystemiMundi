# Wasser mit echten Daten (`water-sectors`): Formeln

*Englisches Original: [../../formulas/water_sectors.md](../../formulas/water_sectors.md)*

Code: `modules/water_allocation/src/sectors.rs` (`sector_setup`). Daten: Paket `wdi_water_sectors_2026`,
Werte in Prozent wie veröffentlicht. Ergebnisse und Grenzen: [../wasser_sektoren.md](../wasser_sektoren.md).

Für ein Land `c` und ein Jahr `y` (Vorgabe 2022), mit den Entnahmeanteilen `w_agri`, `w_ind`, `w_dom`,
den Beschäftigtenanteilen `e_agri`, `e_ind`, `e_srv` und der Wasserbelastung `s` (alle in %):
```
W              = w_agri + w_ind + w_dom                 Summe von links nach rechts (num::sum)
need(Agriculture) = 100 · w_agri / W                    Wassereinheiten pro Jahr
need(Industry)    = 100 · w_ind  / W
need(Households)  = 100 · w_dom  / W
pop(Agriculture)  = e_agri                              % der Erwerbstätigen
pop(Industry)     = e_ind
pop(Households)   = e_srv                               Dienstleistungen stehen für die Haushalte
mean           = 100 · 100 / s                          Wassereinheiten pro Jahr (Entnahme = 100 Einheiten)
spread         = 0,3 · mean                             Wassereinheiten (erfundener Anteil)
```
Die drei Bedarfe ergeben zusammen 100 wie die Bedarfe des erfundenen Beispiels, deshalb steht `mean`
auf derselben Skala: Die Entnahme des Landes sind 100 Einheiten, sein erneuerbares Wasser nach
Umweltabflüssen `mean` Einheiten. Alles andere ist das unveränderte Wassermodell ([wasser.md](wasser.md)).

Die Engine lehnt ein Land oder Jahr ohne alle sieben Werte ab, ebenso eine Summe `W`, die nicht über 0
liegt, und eine Wasserbelastung, die nicht über 0 liegt. Die Tabelle `[modules.water_allocation.sectors]`
(Region, Jahr, `mean` aus den Daten, Quelle) nennt die Quelle in der Annahmenliste und setzt die Bereiche
der Sensitivitätsanalyse: `mean` vom 0,5- bis 1,5-Fachen des Datenwerts, `spread` von 0 bis zum
0,6-Fachen ([../annahmen/wasser_sektoren.md](../annahmen/wasser_sektoren.md)).

## Wann ein Wert zuletzt gemeldet wurde
Die Weltbank wiederholt den letzten AQUASTAT-Wert, bis ein Land einen neuen meldet. Für das gefragte
Jahr `y`:
```text
withdrawal_since   = kleinstes Jahr a ≤ y, sodass die drei Entnahmeanteile jedes Jahres
                     a, a+1, …, y genau die von y sind
water_stress_since = dasselbe nur für die Wasserbelastung
*_or_earlier       = wahr, wenn das Paket für das Jahr a − 1 keinen Wert hat (die Folge reicht bis zum Anfang)
```
„Genau“ heißt bitgenau: Das Paket hält die veröffentlichten Zahlen als Text, ein wiederholter Wert
liest sich also als dieselbe Zahl zurück. Nur angezeigt; das Modell nutzt diese Jahre nicht.
