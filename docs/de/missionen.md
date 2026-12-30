# Drei Missionen

*Englisches Original: [../missions.md](../missions.md)*

Im Thema *World* setzen drei Missionen Ziele für 2050. Man verteilt 15 Punkte auf fünf Maßnahmen und sieht sofort, was
das Weltmodell ([weltmodell.md](weltmodell.md)) daraus macht. Kein Spiel mit Runden, Gegnern oder Spielständen:
Gemerkt wird nur im eigenen Browser, welche Missionen gelöst sind.

## Regeln
Punkte und Ziele sind **Spielregeln**, von Hand gewählt. Sie sind keine Modellwerte und sagen nichts über echte Kosten
oder darüber, was politisch möglich ist. Nur die Wirkungen kommen aus der Engine.

| Maßnahme | Eine Stufe | Stufe 5 | Einstellung |
|---|---|---|---|
| Bildung | +0,2 | der schnelle Pfad SSP1 | `education_path` |
| Toiletten und Abwasser | +0,8 × die Ausbreitung von 2014–2023 | 5 × | `sanitation_factor` |
| Produktive Wirtschaft | +0,2 % im Jahr | +1 % im Jahr | `tfp_extra` |
| Gleichere Einkommen | −5 % Streuung | −25 % | `spread_factor` |
| Saubere Energie | −1,5 % CO₂ je Dollar im Jahr | −7,5 % im Jahr | `intensity_extra` |

Stufe n kostet n Punkte zusätzlich zur Stufe davor (zusammen 1, 3, 6, 10, 15), eine Mischung ist also günstiger als
ein Extrem. Alle anderen Einstellungen gehen beim Start auf ihre Dateiwerte zurück; wer eine ändert, beendet die
Mission.

| Mission | Ziele für 2050 (ohne Maßnahmen) | Pläne, die sie erreichen | Günstigster |
|---|---|---|---|
| A cooler planet | Erwärmung ≤ 1,90 °C (2,05), Arme ≤ 880 Mio. (1.063 Mio.) | 34 von 958 | 11 Punkte |
| Every child counts | Kindersterblichkeit ≤ 17 ‰ (22,7), Erwärmung ≤ 2,00 °C (2,05) | 39 von 958 | 10 Punkte |
| Prosperity within limits | Einkommen ≥ 37.000 $ (30.178), Erwärmung ≤ 1,90 °C, Kindersterblichkeit ≤ 18,5 ‰ | 5 von 958 | 13 Punkte |

Alle 958 Pläne mit höchstens 15 Punkten wurden mit der Engine gerechnet (30. Dez. 2026). `crates/wasm/check.mjs` prüft
in der CI, dass keine Mission ohne Maßnahmen gelöst ist und dass das Beispiel jeder Mission sie löst. Nach einer
Änderung am Weltmodell oder an seinen Daten müssen die Anzahlen und die günstigsten Pläne neu berechnet werden.

## Was man lernt und was nicht
- Eine gelöste Mission zeigt, was sich sonst noch geändert hat, besser und schlechter. *Productive economy* hilft bei
  Armut, Kindersterblichkeit und Schulden, erwärmt aber die Erde.
- Es gelten die Grenzen des Weltmodells: Nichts wird darüber gesagt, wie eine Maßnahme zustande kommt, wer sie bezahlt
  oder wer verliert.
- Weniger Geburten fehlen mit Absicht als Maßnahme: Sie sind kein Hebel, an dem man zieht, sondern folgen aus Bildung
  und Gesundheit.
