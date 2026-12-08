# Regierungsführung: Rechtsstaatlichkeit und, als Sichtweise, die Wahrscheinlichkeit eines Krieges

*Englisches Original: [../governance.md](../governance.md)*

Das neunzehnte gekoppelte Modell. Es fragt: **Wie gut funktionieren Gesetze, Gerichte und Polizei in jedem Land,
und haben Länder mit schwacher Rechtsstaatlichkeit mehr Kriege?** Die Weltbank bewertet die Rechtsstaatlichkeit
von 205 Ländern von 0 bis 100 (Worldwide Governance Indicators). 2024 liegt das mittlere Land bei 56;
Deutschland bei 85, die USA bei 75, Indien bei 58, China bei 50, Nigeria bei 42, Russland bei 39, und 10 Länder
liegen unter 30.

- Szenario: `scenarios/governance_war.toml` (205 Länder, 2025–2050) mit der Modelldatei
  `models/governance_war.toml`. „Was wäre wenn“ mit
  `--set modules.stock_flow.governance.constants.reform.value=0.5` (jedes Jahr einen halben Punkt mehr) oder
  `--set modules.stock_flow.governance.constants.link.value=0` (der Wert zählt für Krieg nicht).
- Gekoppelt mit dem Konfliktmodell: `scenarios/governance_conflict.toml` (205 Länder, 2025–2050, mit dem
  Bevölkerungsmodell): Flucht und Kampftote ändern sich mit der Wahrscheinlichkeit eines Kriegsjahres (siehe
  unten).
- Webseite: Abschnitt „Population“, Teil „What if? Rule of law and war“ ([web.md](web.md)); er rechnet das
  gekoppelte Szenario.
- Daten: `wb_wgi_2026` (Weltbank Worldwide Governance Indicators, sechs Werte) ([daten.md](daten.md)). Vorerst nur
  Profil `open`, wie die anderen Weltbank-Pakete. Die Kampftoten für die Anpassung kommen aus
  `unhcr_displacement_2026` (UCDP über Weltbank WDI, [konflikt.md](konflikt.md)).
- Anpassung: `python -I tools/fit_governance_war.py data` liest nur diese beiden Pakete und gibt die Konstanten
  und die Prüfungen unten aus.
- Formeln: [formeln/regierungsfuehrung.md](formeln/regierungsfuehrung.md). Annahmen:
  [annahmen/regierungsfuehrung.md](annahmen/regierungsfuehrung.md).

```
systemimundi --data data run --scenario scenarios/governance_war.toml --set modules.stock_flow.governance.constants.reform.value=0.5
```

## Das Modell
```
Rechtsstaatlichkeit (nächstes Jahr) = Rechtsstaatlichkeit + Reform          (zwischen 0 und 100)
Wahrscheinlichkeit eines Kriegsjahres = 1 / (1 + exp(−(−3,741 − 0,1335 × Verbindung × (Rechtsstaatlichkeit − 50))))
```

- **Der Wert bleibt.** Regierungsführung ändert sich langsam und nicht auf Geraden: Aus dem Trend von 2004–2013
  lag der Wert von 2023 weiter daneben (Median 6,8 %) als das Beibehalten des Werts von 2013 (4,5 %). Daher behält
  jedes Land seinen Wert von 2024; `reform` fügt jedes Jahr Punkte hinzu oder nimmt sie weg. 2014–2024 gewann
  eines von zehn Ländern einen halben Punkt im Jahr oder mehr, eines von zehn verlor ebenso viel.
- **Krieg als Sichtweise.** Ein Kriegsjahr ist ein Jahr mit mindestens 1000 Kampftoten im Land (UCDP). In 205
  Ländern und 2005–2024 gab es 154 Kriegsjahre in 4088 Länderjahren (3,8 %). Eine daran angepasste logistische
  Kurve gibt die Wahrscheinlichkeit eines Kriegsjahres aus dem Wert des Vorjahres: 57 % bei 20, 26 % bei 30, 8 %
  bei 40, 2,3 % bei 50, 0,6 % bei 60, 0,16 % bei 70. Kriege zerstören auch die Rechtsstaatlichkeit; die Kurve
  zeigt also, wie beides zusammengeht, nicht wie viel eine Reform verhindern würde; `link` stellt ein, wie stark
  sie zählt.
- **Warum Rechtsstaatlichkeit und nicht politische Stabilität.** Der WGI-Wert für politische Stabilität passt
  noch besser zu den Kriegsjahren, misst aber teils die Gewalt selbst; er würde Krieg mit Krieg erklären.

## Ergebnisse (8. Dez. 2026)
| 205 Länder | erwartete Kriegsjahre im Jahr 2050 | Länder über 10 % |
|---|---|---|
| Werte der Datei (Wert wie 2024) | 9,2 | 24 |
| Reform +0,5 Punkte im Jahr, `reform = 0.5` | 2,0 | 2 |
| Reform −0,5 Punkte im Jahr, `reform = -0.5` | 30,3 | 80 |
| halbe Verbindung, `link = 0.5` | 4,9 | 5 |
| keine Verbindung, `link = 0` | 4,8 | 0 |

2015–2024 hatten die 205 Länder 8,8 Kriegsjahre im Jahr.

- **Höchste Wahrscheinlichkeiten 2025:** Somalia 50 % (Wert 22), Venezuela 50 % (22), Südsudan 38 % (26), Jemen
  35 %, Afghanistan 34 %, Syrien 29 %, Myanmar und Sudan 28 %. Deutschland 0,02 %, USA 0,08 %, Indien 0,8 %, China 2,3 %, Nigeria
  6 %, Mexiko 8 %, Russland 9 %.
- **Kleine Änderungen, große Wirkung.** Ein halber Punkt im Jahr über 26 Jahre sind 13 Punkte; im steilen Teil
  der Kurve ändert das die Wahrscheinlichkeit um ein Mehrfaches, in beide Richtungen. Punkte zu verlieren wirkt
  so stark, wie sie zu gewinnen.

## Mit dem Konfliktmodell
`scenarios/governance_conflict.toml` lässt die Wahrscheinlichkeit eines Kriegsjahres auf das Konfliktmodell wirken
([konflikt.md](konflikt.md)):
```
risk_ratio = Wahrscheinlichkeit eines Kriegsjahres / Wahrscheinlichkeit mit dem Wert von 2024
Flucht, Kampftote des Konfliktmodells × risk_ratio
```
Ohne Reform ist das Verhältnis genau 1, und das Konfliktmodell rechnet bitgleich wie allein, für die 205 Länder des
Governance-Pakets. Eine Reform von +0,5 Punkten im Jahr halbiert eine kleine Wahrscheinlichkeit etwa alle 10
Jahre (5,2 Punkte); −0,5 verdoppelt sie ebenso schnell. Die Rückkehr bleibt, wie sie ist.

| 205 Länder 2050 | Menschen im Ausland | neue Flucht im Jahr | Kampftote im Jahr |
|---|---|---|---|
| Dateiwerte (Wert wie 2024) | 77,3 Millionen | 3,0 Millionen | 118.000 |
| Reform +0,5, `reform = 0.5` | 46,8 Millionen | 0,7 Millionen | 24.000 |
| Reform −0,5, `reform = -0.5` | 142,1 Millionen | 9,7 Millionen | 438.000 |
| Reform +0,5, halbe Verbindung, `link = 0.5` | 56,6 Millionen | | |
| Reform +0,5 und doppelte Rückkehr (`return_factor = 2`) | 28,6 Millionen | | |

2025 sind 40,9 Millionen Menschen im Ausland. Bessere Rechtsstaatlichkeit bremst den Anstieg, macht ihn aber nicht
rückgängig: Wer geflohen ist, bleibt im Ausland, bis er zurückkehrt, mit 2,59 % im Jahr. Syrien steigt mit Reform
+0,5 noch von 6,32 auf 6,58 Millionen, obwohl seine Wahrscheinlichkeit 2050 nur das 0,23-Fache von 2024 ist.

```
systemimundi --data data run --scenario scenarios/governance_conflict.toml --set modules.stock_flow.governance.constants.reform.value=0.5
```

Das Konfliktmodell allein nutzt `models/conflict_steady.toml`, das den Faktor auf 1 setzt.

## Prüfung der Anpassung
Nur an 2005–2014 angepasst, sagt die Kurve die Kriegsjahre von 2015–2024 besser voraus als die Grundrate von
2005–2014 (Log-Loss 0,127 gegen 0,179), erwartet aber 71 Kriegsjahre, wo es 88 gab: Nach 2014 gab es mehr Kriege,
als die Werte des Vorjahres nahelegen. Einen Rückwärtstest der Kommandozeile gibt es nicht: Der Wert bleibt, wie
er ist, und das ist dasselbe wie der Maßstab „letzten Wert beibehalten“.

## Grenzen
- **Wahrnehmungen.** Die WGI-Werte verbinden Umfragen und Expertenurteile; es sind Schätzungen mit großen
  Spannen.
- **Keine Ursache.** Die Kurve beschreibt, wie schwache Rechtsstaatlichkeit und Krieg zusammengehen. Venezuela hat
  eine hohe Wahrscheinlichkeit ohne Krieg; die Ukraine (Wert 46, Wahrscheinlichkeit 4 %) wurde von außen
  angegriffen, was der Wert des Landes selbst nicht zeigen kann.
- **Die Kopplung ist eine Sichtweise.** Die Kurve ist keine Ursache, also auch die Wirkung auf Flucht und
  Kampftote nicht. Sie zeigt, was folgte, wenn die Kurve gälte.
- **Kriege bleiben, wo sie waren.** Das Verhältnis skaliert Flucht und Kampftote von 2015–2024; ein Land ohne
  Krieg damals bekommt durch einen fallenden Wert keinen neuen (Ukraine, Venezuela).
- **Noch nicht verbunden** mit Politik in anderen Modellen (Wasserregeln, Klimapolitik, Wachstum).
- **Ein Wert.** Die anderen fünf Werte sind im Paket, aber nicht im Modell.
