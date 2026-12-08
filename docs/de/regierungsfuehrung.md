# Regierungsführung: Rechtsstaatlichkeit und, als Sichtweise, die Wahrscheinlichkeit eines Krieges

*Englisches Original: [../governance.md](../governance.md)*

Das neunzehnte gekoppelte Modell. Es fragt: **Wie gut funktionieren Gesetze, Gerichte und Polizei in jedem Land,
und haben Länder mit schwacher Rechtsstaatlichkeit mehr Kriege?** Die Weltbank bewertet die Rechtsstaatlichkeit
von 203 Ländern von 0 bis 100 (Worldwide Governance Indicators). 2024 liegt das mittlere Land bei 56;
Deutschland bei 85, die USA bei 75, Indien bei 58, China bei 50, Nigeria bei 42, Russland bei 39, und 9 Länder
liegen unter 30.

- Szenario: `scenarios/governance_war.toml` (203 Länder, 2025–2050) mit der Modelldatei
  `models/governance_war.toml`. „Was wäre wenn“ mit
  `--set modules.stock_flow.governance.constants.reform.value=0.5` (jedes Jahr einen halben Punkt mehr) oder
  `--set modules.stock_flow.governance.constants.link.value=0` (der Wert zählt für Krieg nicht).
- Webseite: Abschnitt „Population“, Teil „What if? Rule of law and war“ ([web.md](web.md)).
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
Wahrscheinlichkeit eines Kriegsjahres = 1 / (1 + exp(−(−3,754 − 0,1365 × Verbindung × (Rechtsstaatlichkeit − 50))))
```

- **Der Wert bleibt.** Regierungsführung ändert sich langsam und nicht auf Geraden: Aus dem Trend von 2004–2013
  lag der Wert von 2023 weiter daneben (Median 6,8 %) als das Beibehalten des Werts von 2013 (4,5 %). Daher behält
  jedes Land seinen Wert von 2024; `reform` fügt jedes Jahr Punkte hinzu oder nimmt sie weg. 2014–2024 gewann
  eines von zehn Ländern einen halben Punkt im Jahr oder mehr, eines von zehn verlor ebenso viel.
- **Krieg als Sichtweise.** Ein Kriegsjahr ist ein Jahr mit mindestens 1000 Kampftoten im Land (UCDP). In 203
  Ländern und 2005–2024 gab es 153 Kriegsjahre in 4060 Länderjahren (3,8 %). Eine daran angepasste logistische
  Kurve gibt die Wahrscheinlichkeit eines Kriegsjahres aus dem Wert des Vorjahres: 58 % bei 20, 26 % bei 30, 8 %
  bei 40, 2,3 % bei 50, 0,6 % bei 60, 0,15 % bei 70. Kriege zerstören auch die Rechtsstaatlichkeit; die Kurve
  zeigt also, wie beides zusammengeht, nicht wie viel eine Reform verhindern würde; `link` stellt ein, wie stark
  sie zählt.
- **Warum Rechtsstaatlichkeit und nicht politische Stabilität.** Der WGI-Wert für politische Stabilität passt
  noch besser zu den Kriegsjahren, misst aber teils die Gewalt selbst; er würde Krieg mit Krieg erklären.

## Ergebnisse (8. Dez. 2026)
| 203 Länder | erwartete Kriegsjahre im Jahr 2050 | Länder über 10 % |
|---|---|---|
| Werte der Datei (Wert wie 2024) | 9,0 | 24 |
| Reform +0,5 Punkte im Jahr, `reform = 0.5` | 1,9 | 2 |
| Reform −0,5 Punkte im Jahr, `reform = -0.5` | 30,4 | 79 |
| halbe Verbindung, `link = 0.5` | 4,7 | 4 |
| keine Verbindung, `link = 0` | 4,6 | 0 |

2015–2024 hatten die 203 Länder 8,8 Kriegsjahre im Jahr.

- **Höchste Wahrscheinlichkeiten 2025:** Somalia 52 % (Wert 22), Venezuela 52 % (22), Jemen 37 %, Afghanistan
  36 %, Syrien 30 %, Myanmar und Sudan 29 %. Deutschland 0,02 %, USA 0,08 %, Indien 0,7 %, China 2,3 %, Nigeria
  6 %, Mexiko 8 %, Russland 9 %.
- **Kleine Änderungen, große Wirkung.** Ein halber Punkt im Jahr über 26 Jahre sind 13 Punkte; im steilen Teil
  der Kurve ändert das die Wahrscheinlichkeit um ein Mehrfaches, in beide Richtungen. Punkte zu verlieren wirkt
  so stark, wie sie zu gewinnen.

## Prüfung der Anpassung
Nur an 2005–2014 angepasst, sagt die Kurve die Kriegsjahre von 2015–2024 besser voraus als die Grundrate von
2005–2014 (Log-Loss 0,127 gegen 0,180), erwartet aber 67 Kriegsjahre, wo es 88 gab: Nach 2014 gab es mehr Kriege,
als die Werte des Vorjahres nahelegen. Einen Rückwärtstest der Kommandozeile gibt es nicht: Der Wert bleibt, wie
er ist, und das ist dasselbe wie der Maßstab „letzten Wert beibehalten“.

## Grenzen
- **Wahrnehmungen.** Die WGI-Werte verbinden Umfragen und Expertenurteile; es sind Schätzungen mit großen
  Spannen.
- **Keine Ursache.** Die Kurve beschreibt, wie schwache Rechtsstaatlichkeit und Krieg zusammengehen. Venezuela hat
  eine hohe Wahrscheinlichkeit ohne Krieg; die Ukraine (Wert 46, Wahrscheinlichkeit 4 %) wurde von außen
  angegriffen, was der Wert des Landes selbst nicht zeigen kann.
- **Noch nicht verbunden.** Das Konfliktmodell ([konflikt.md](konflikt.md)) nutzt die Wahrscheinlichkeit noch
  nicht, und der Wert wirkt noch nicht auf Politik in anderen Modellen (Wasserregeln, Klimapolitik, Wachstum).
- **Ein Wert.** Die anderen fünf Werte sind im Paket, aber nicht im Modell.
