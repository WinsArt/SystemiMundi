# Wasser und Ernte: Annahmen

*Englisches Original: [../../assumptions/water_harvest.md](../../assumptions/water_harvest.md)*

Modell: [../wasser_ernte.md](../wasser_ernte.md), Formeln:
[../formeln/wasser_ernte.md](../formeln/wasser_ernte.md). Die Annahmen des Wassermodells mit echten
Daten ([wasser_sektoren.md](wasser_sektoren.md)) und des Getreidemodells ([getreide.md](getreide.md))
gelten unverändert.

| Wahl | Wert | Warum |
|---|---|---|
| `ky`, Ertragsfaktor | 1,0, Bereich 0,9–1,25 | FAO Irrigation and Drainage Paper 33 (Doorenbos und Kassam 1979), ganze Wachstumszeit: Weizen 1,0 (Sommerweizen 1,15), Mais 1,25, Sorghum 0,9. 1,0 für „Getreide“ als Ganzes |
| Bewässerungsanteil | Fläche mit Bewässerungsanlagen / Ackerland, höchstens 1, im letzten Kalibrierjahr | für die meisten Länder die einzige Bewässerungsfläche (FAOSTAT Landnutzung, Position 6690); ausgestattete Fläche wird nicht immer bewässert, und bewässerte Felder bringen mehr als Regenfeldbau |
| Wasserdefizit | 1 − erhalten / Bedarf der Gruppe „Agriculture“ | der Bedarf ist die heutige Entnahme, mit der die Felder den Trendertrag brachten |
| Wirkung | nur das Jahr selbst | ein trockenes Jahr ändert den Trend späterer Jahre nicht (keine Bodenschäden, keine geringeren Investitionen) |
| gleiches Defizit | jedes bewässerte Feld bekommt denselben Anteil weniger | einfachste Wahl; Bauern würden eher Felder trocken lassen, was weniger Ertrag kostet |
