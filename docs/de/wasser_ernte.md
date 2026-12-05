# Wasser und Ernte: das erste gekoppelte Modell

*Englisches Original: [../water_harvest.md](../water_harvest.md)*

Zwei Modelle, die bisher getrennt liefen, laufen jetzt zusammen und reden über eine Variable des
`World` ([kopplung.md](kopplung.md)): Das Wassermodell teilt das erneuerbare Wasser eines Landes nach
einer Regel ([wasser_sektoren.md](wasser_sektoren.md)), und das Getreidemodell ([nahrung.md](nahrung.md))
liest jedes Jahr, welchen Anteil ihres Bedarfs die Gruppe „Agriculture“ bekommen hat. Bekommen
bewässerte Felder weniger Wasser, sinkt der Ertrag dieses Jahres. Es fragt: **Welche Regel für das
Wasser hält die Ernte, und was kostet das an Frieden?**

- Webseite: Abschnitt „Harvest“ unter dem Vergleich der Regeln, für ein unter „Whose water?“
  gewähltes Land ([web.md](web.md)).
- Szenario: `scenarios/water_harvest_egypt.toml`; für eine andere Regel `--rule veto`, für anderes
  Wetter `--seed 2`.
- Formeln: [formeln/wasser_ernte.md](formeln/wasser_ernte.md). Annahmen:
  [annahmen/wasser_ernte.md](annahmen/wasser_ernte.md).
- Daten (alle drei Pakete nur Profil `open`): `wdi_water_sectors_2026` (Gruppen und Wasser),
  `fao_cereals_2025` (Ertragstrend und Fläche), `fao_land_use_2026` (Ackerland und Fläche mit
  Bewässerungsanlagen, neu; [daten.md](daten.md)) sowie `un_wpp_2024_population` für Getreide je Person.

## Wie die beiden verbunden sind
```
Wassermodell  ──  water.supply_ratio, Gruppe „Agriculture“ (erhalten / Bedarf, dieses Jahr)  ──▶  Getreidemodell
```
- Ertrag des Jahres = Trendertrag × (1 − ky × Bewässerungsanteil × Wasserdefizit), nie unter 0.
  Wasserdefizit = 1 − erhalten / Bedarf (0, wenn die Landwirtschaft alles bekommt, was sie braucht).
- **ky** = 1,0 (Bereich 0,9–1,25), der Ertragsfaktor der FAO für Getreide: 10 % Wasserdefizit über die
  Saison kosten etwa 10 % des Ertrags.
- **Bewässerungsanteil** = Fläche mit Bewässerungsanlagen / Ackerland 2023 (höchstens 1): Ägypten 97 %,
  Pakistan 64 %, Indien 45 %. Felder mit Regenfeldbau hängen nicht am geteilten Wasser.
- Ein Bedarf von 100 % ist die heutige Entnahme, und der Trendertrag ist das, was die Felder damit
  brachten. Das gekoppelte Modell zeigt also, was mit der Ernte geschähe, wenn ein Land von seinem
  erneuerbaren Wasser leben und es nach der Regel teilen müsste.
- Nur das Jahr selbst: Ein trockenes Jahr senkt den Trend späterer Jahre nicht.

Die Modelldatei liest ein Element einer Variable mit Gruppen: `water = { variable =
"water.supply_ratio", unit = "1", element = "Agriculture" }` ([modelldateien.md](modelldateien.md)).

## Ergebnisse (5. Dez. 2026, 100 Läufe 2024–2050)
Getreideernte als Anteil des Trends (alle 27 Jahre zusammen), in Klammern das schlechteste einzelne
Jahr aller Läufe. Die Szenarien für Pakistan und Indien sind die Ägypten-Datei mit den Wasserwerten
des Landes (`systemimundi water-sectors --region PAK`) und `ids = ["PAK"]`.

| Land | Wasser | Bewässert | Mehrheit | Veto | Los | Rat |
|---|---|---|---|---|---|---|
| Ägypten | 71 | 97 % | 62 % (21 %) | 60 % (26 %) | 70 % (14 %) | 57 % (22 %) |
| Pakistan | 91 | 64 % | 89 % (60 %) | 86 % (55 %) | 90 % (58 %) | 87 % (57 %) |
| Indien | 150 | 45 % | 99 % (84 %) | 99 % (78 %) | 99 % (82 %) | 99 % (81 %) |

## Was das bedeutet
- **Frieden und Ernte ziehen in verschiedene Richtungen.** In Ägypten bringt das Los die größte Ernte –
  in manchen Jahren gewinnt die Landwirtschaft das ganze Wasser –, aber kein Lauf bleibt friedlich
  ([wasser_sektoren.md](wasser_sektoren.md)); Rat und Veto halten den Frieden öfter und bringen die
  kleinsten Ernten, weil sie den anderen Gruppen zuerst ihren Anteil geben.
- **Nur mit seinem erneuerbaren Wasser verlöre Ägypten je nach Regel 30–43 % seines Getreides.**
  Ägypten entnimmt heute 141 % seines erneuerbaren Wassers (wiederverwendetes Drainagewasser,
  Grundwasser); das Modell zeigt die Größe der Lücke, keine Vorhersage.
- **Regen mildert den Schlag.** Indiens Wasser reicht im Mittel, und weniger als die Hälfte seines
  Ackerlands ist bewässert: Selbst im schlechtesten Jahr bleibt die Ernte über drei Vierteln des Trends.

## Grenzen
- **Ein Land je Lauf.** Das Wassermodell hat Gruppen, keine Regionen; ein Szenario koppelt es mit einem
  Land (`[regions] ids = ["EGY"]`).
- **Bewässertes Land ist nicht bewässertes Getreide.** Der Anteil des Ackerlands mit
  Bewässerungsanlagen steht für den Anteil des Getreides, der Bewässerungswasser braucht; bewässerte
  Felder bringen zudem mehr als Regenfeldbau, der wahre Anteil an der Ernte ist also wohl größer.
- **Das Defizit wird gleich verteilt.** Das Modell senkt den Ertrag allen bewässerten Getreides um
  denselben Anteil; Bauern würden eher einige Felder trocken lassen und die übrigen voll bewässern.
- **Erfundenes Verhalten.** Schwankung, Dürren und Regeln sind die des Lehrmodells; die Ertragsreaktion
  ist ein Mittel über die Saison (FAO), kein Pflanzenmodell.
- **Wiederverwendetes Wasser zählt doppelt.** Ägypten nutzt Drainagewasser seiner Felder erneut zur
  Bewässerung; die Statistik zählt es als zweite Entnahme. Ein Teil der Lücke zwischen Entnahme und
  erneuerbarem Wasser ist also Zählung, nicht Übernutzung, und der Verlust im Modell eher eine
  Obergrenze: Er ist die Ernte ohne Wiederverwendung, fossiles Grundwasser und das Wasser, das der Fluss
  braucht.
- **Alte Werte.** Wasserentnahmen und Bewässerungsflächen sind oft aus älteren AQUASTAT-Meldungen
  wiederholt ([wasser_sektoren.md](wasser_sektoren.md)).
