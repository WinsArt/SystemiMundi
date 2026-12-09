# Bildung und Bevölkerung: Die Schulbildung junger Frauen ändert die Geburten

*Englisches Original: [../education.md](../education.md)*

Das sechste gekoppelte Modell. Es fragt: **Was wäre, wenn sich die Schulbildung in jedem Land schneller
ausbreitete oder stehen bliebe?** Frauen mit mehr Schulbildung bekommen weniger Kinder: In fast jedem Land
haben Frauen mit höherer Sekundarbildung weit weniger Kinder als Frauen ohne Schule. Die UN-Vorausschau,
die das Bevölkerungsmodell der Engine antreibt, erwartet schon, dass sich die Schulbildung weiter
ausbreitet wie bisher. Ein Bildungsmodell liest die Bildung der Frauen von 20–39 Jahren auf einem gewählten
Pfad und schreibt, wie sehr sich die Geburten ändern; das Bevölkerungsmodell desselben Jahres multipliziert
seine Geburten damit.

- Szenario: `scenarios/education_population.toml` (200 Länder, 2025–2100), Modelldatei
  `models/education_births.toml`. „Was wäre, wenn“ mit
  `--set modules.stock_flow.education.constants.education_path.value=1` (schneller) oder `=-1`
  (stehen geblieben), `--set modules.stock_flow.education.constants.causal_share.value=1` und allen
  Faktoren des Bevölkerungsmodells.
- Webseite: Abschnitt „Population“, der Teil „What if? Schooling of young women“ mit dem gewählten Land
  ([web.md](web.md)).
- Daten: `wic_education_2023` (Wittgenstein Centre 2023, V15), `un_wpp_2024_population`,
  `un_wpp_2024_ages` ([daten.md](daten.md)). Alle drei dürfen kommerziell genutzt werden.
- Formeln: [formeln/bildung.md](formeln/bildung.md). Annahmen: [annahmen/bildung.md](annahmen/bildung.md).

```
systemimundi --data data run --scenario scenarios/education_population.toml --set modules.stock_flow.education.constants.education_path.value=1
```

## Drei Bildungspfade
Das Wittgenstein Centre for Demography and Global Human Capital (KC u. a. 2024) schreibt die Bevölkerung
von 200 Ländern nach Alter, Geschlecht und Bildungsstufe bis 2100 fort, in fünf Szenarien. Drei davon
werden hier genutzt:

- **SSP2, Mittelweg** (`education_path = 0`): Die Schulbildung breitet sich weiter aus wie bisher. Das ist
  etwa, was die UN-Vorausschau erwartet; das Modell lässt die UN-Vorausschau dann bitgenau, wie sie ist.
- **SSP1, schnelle Entwicklung** (`education_path = 1`): Die Schulbildung breitet sich schneller aus. 2050
  haben im mittleren Land 93 % der Frauen von 20–39 Jahren höhere Sekundarbildung statt 89 %; Niger 49 %
  statt 19 %, Äthiopien 67 % statt 39 %.
- **SSP3, stockende Entwicklung** (`education_path = −1`): Der Anteil der Kinder, die zur Schule gehen,
  bleibt, wie er ist. Im mittleren Land 73 % statt 89 % im Jahr 2050; Niger 11 %, Äthiopien 23 %.

Werte dazwischen mischen die Pfade (0,5 = halb zu SSP1). Die Szenarien des Wittgenstein Centre trennen sich
2020; eine Simulation ab 2025 beginnt mit der UN-Vorausschau, daher beginnt hier der schnellere oder
stockende Pfad 2025: Der Abstand zu SSP2 in einem Jahr ist der des Wittgenstein Centre fünf Jahre früher.

## Von der Schule zu den Geburten
Das Wittgenstein Centre gibt die Geburten je Frau für jedes Alter und jede Bildungsstufe. Für jedes Land
und Jahr enthält das Paket die **Kinder je Frau, wenn jede Bildungsstufe ihre Geburten je Frau von
2020–2025 behielte** (den Fruchtbarkeitsindex): Nur die Bildung der Frauen ändert ihn. In Niger bekommen
Frauen ohne Schule weit mehr Kinder als Frauen mit höherer Sekundarbildung; gehen mehr Frauen zur Schule,
sinkt der Index.

```
Index des Jahres    = Index von SSP2 + Pfad × Abstand von SSP1 (oder SSP3)
Änderung der Geburten = ursächlicher Anteil × (Index des Jahres / Index von SSP2 − 1)
Geburten            = Geburten des Bevölkerungsmodells × (1 + Änderung der Geburten)
```

Wie viel vom Unterschied zwischen den Bildungsstufen verursacht die Schule? Studien zu Schulreformen finden
eine Wirkung, aber kleiner als der ganze Unterschied (Frauen, die länger zur Schule gehen, unterscheiden
sich auch sonst): In Nigeria bedeutete ein Schuljahr mehr etwa 0,26 Geburten weniger vor dem 25. Lebensjahr
(Osili und Long 2008); in Norwegen verschob längere Schulzeit die Geburten, am Ende hatten die Frauen aber
etwa gleich viele Kinder (Monstad u. a. 2008). Das Wittgenstein Centre zählt den ganzen Unterschied
(ursächlicher Anteil 1); das Modell nimmt die Hälfte.

## Ergebnisse (6. Dez. 2026)
| 200 Länder | Welt 2050 | Welt 2100 | Geburten 2050 Niger | Niger 2100 | Äthiopien 2100 | Nigeria 2100 | Indien 2100 |
|---|---|---|---|---|---|---|---|
| Mittelweg, `education_path = 0` | 9,68 Mrd. | 10,17 Mrd. | ±0 % | 91,0 Mio. | 368 Mio. | 477 Mio. | 1,50 Mrd. |
| schneller, `education_path = 1` | 9,60 Mrd. (−0,9 %) | 9,83 Mrd. (−3,3 %) | −10,3 % | 79,4 Mio. | 341 Mio. | 451 Mio. | 1,48 Mrd. |
| stehen geblieben, `education_path = −1` | 9,73 Mrd. (+0,5 %) | 10,80 Mrd. (+6,2 %) | +4,9 % | 104,5 Mio. | 456 Mio. | 502 Mio. | 1,56 Mrd. |
| schneller, ganzer Unterschied (`causal_share = 1`) | 9,51 Mrd. (−1,8 %) | 9,51 Mrd. (−6,5 %) | −20,6 % | 69,0 Mio. | 315 Mio. | 426 Mio. | 1,46 Mrd. |
| stehen geblieben, ganzer Unterschied | 9,79 Mrd. (+1,1 %) | 11,49 Mrd. (+12,9 %) | +9,9 % | 119,4 Mio. | 559 Mio. | 529 Mio. | 1,63 Mrd. |

Die Wirkung ist anfangs klein und wächst: Die Frauen, die in den 2030er-Jahren länger zur Schule gehen,
bekommen ihre Kinder in den 2040er- und 2050er-Jahren, und deren Kinder später wieder Kinder. Am größten ist
sie, wo heute wenige Frauen zur Schule gehen: Mosambik, Niger, Elfenbeinküste, Zentralafrikanische
Republik, Tschad und Äthiopien haben auf dem schnelleren Pfad 2050 9–11 % weniger Geburten. Wo fast alle
jungen Frauen schon höhere Sekundarbildung haben (Deutschland 95 %), ändert der Pfad fast nichts. Auf dem
stockenden Pfad leben 2100 0,63 Mrd. Menschen mehr auf der Welt, mehr als der schnellere Pfad einspart
(0,34 Mrd.): Stillstand kostet mehr, wo noch viel zu gewinnen ist, und ein schnellerer Pfad kann nicht über
„fast alle“ hinaus.

## Grenzen
- **Bildung ändert hier nur die Geburten.** Mit dem Wachstumsmodell hebt sie auch die Fähigkeiten der
  Arbeitskräfte ([bildung_wirtschaft.md](bildung_wirtschaft.md)). Schule senkt auch die Kindersterblichkeit und
  ändert die Wanderung; das Wittgenstein Centre nimmt einiges davon in seine Szenarien (SSP1 hat zum
  Beispiel eine niedrigere Sterblichkeit), das Modell nicht.
- **Die Geburten je Bildungsstufe bleiben die von 2020–2025.** Im Index behält jede Bildungsstufe ihre
  Geburten je Frau; dass sie in allen Stufen sinken, steckt in der UN-Vorausschau, nicht in der Änderung.
- **Die UN-Vorausschau gilt als Mittelweg.** Sie liegt nahe bei SSP2, ist aber nicht dasselbe; die
  Änderung ist ein Verhältnis zu SSP2, angewandt auf die UN-Geburten.
- **Nur Start 2025.** Die Abstände im Paket beginnen 2025 bei 0; ein Szenario mit späterem Start begänne
  mit einem Abstand.
- **Frauen von 20–39 Jahren und höhere Sekundarbildung** zeigt der Text; der Index nutzt alle sechs
  Bildungsstufen und alle Alter von 15–49.
- **Keine Rückwirkung:** Mehr Menschen ändern hier die Schulen nicht.
