# Unterrichtsmaterial: Wasser teilen

*Übersetzung. Maßgeblich ist die englische Fassung: [README.md](../../teaching/README.md)*

Ein Lehrmodell über **Regeln**, nicht über Hydrologie. Vier Gruppen teilen sich einen Fluss, dessen
Wasser von Jahr zu Jahr schwankt. Eine Regel entscheidet, wer wie viel bekommt. Die Schülerinnen und
Schüler vergleichen Regeln, ändern erfundene Annahmen und finden heraus, wie stark ein Ergebnis davon
abhängt.

- Webseite: https://systemimundi.wins.software/ – oder die einzelne Offline-Datei
  `systemimundi-water.html` (siehe [web.md](../web.md)); sie läuft ohne Internet und speichert nichts
  außer der gewählten Ansicht.
- **Die Seite ist derzeit nur auf Englisch.** Die Arbeitsblätter nennen die Beschriftungen deshalb so,
  wie sie auf der Seite stehen, mit deutscher Übersetzung in Klammern.
- Arbeitsblätter: [Sek I](arbeitsblatt-sek1.md) · [Sek II](arbeitsblatt-sek2.md)

## Lernziele

Die Lernenden können
1. vier Verteilregeln und ihre Zielkonflikte beschreiben (Gerechtigkeit, Effizienz, Stabilität),
2. *einen Verlauf* (eine Wettergeschichte) und *viele Verläufe* (einen Vergleich) unterscheiden,
3. erklären, warum ein Modellergebnis von Annahmen abhängt, und prüfen, wie stark (Sek II),
4. begründen, warum „alle Zahlen sind erfunden“ begrenzt, was das Modell über die Wirklichkeit sagt.

Mögliche Fächer: Politik/Sozialkunde, Geografie, Ethik, Mathematik (Wahrscheinlichkeit, Sek II),
Informatik (Simulation, Reproduzierbarkeit).

## Stundenverlauf (2 × 45 Minuten)

| Zeit | Phase | Ablauf |
|---|---|---|
| 10 min | Einstieg | Ausgangslage: vier Gruppen, ein Fluss, in den meisten Jahren zu wenig Wasser. Frage an die Klasse: *Wie soll das Wasser verteilt werden?* Ideen an der Tafel sammeln. |
| 10 min | Erkunden | Einsteigeransicht (*Beginner*). Abschnitt 1: die vier Regeln lesen. Die Ideen der Klasse zuordnen. |
| 25 min | Arbeitsblatt Teil A | Ein Verlauf im Detail (Abschnitt 3): Regeln, Wetter-Nummern, die Wasserbalken. |
| 15 min | Arbeitsblatt Teil B | Alle Regeln im Vergleich (Abschnitt 4): Welche Regel ist in welchem Sinn die beste? |
| 20 min | Arbeitsblatt Teil C | Annahmen ändern (Abschnitt 2): mehr Wasser, mehr Dürren. Sek II: Sensitivität (Expertenansicht, Abschnitt 5). |
| 10 min | Auswertung | Was wissen wir jetzt über echte Wasserkonflikte – und was nicht? |

## Hintergrund für Lehrkräfte

**Die Gruppen** (Bevölkerungsanteil / Bedarf in Wassereinheiten pro Jahr): Bauern (*Farmers*) 30 % / 45,
Stadt (*City*) 45 % / 30, Oberlauf (*Upstream*) 15 % / 15, Fischer (*Fishers*) 10 % / 10. Zusammen
brauchen sie 100 Einheiten. Im Mittel kommen nur 85 an (± 25), und in 15 % der Jahre herrscht Dürre
(nur 60 % des Wassers).

**Die Regeln**
- *Mehrheit (Majority):* Die größten Gruppen (Stadt und Bauern, 75 % der Bevölkerung) werden zuerst
  bedient.
- *Veto:* Alle bekommen denselben Anteil ihres Bedarfs; erhält eine Gruppe weniger als 75 % ihres
  Bedarfs, blockiert sie, und in diesem Jahr gehen 20 % des Wassers verloren.
- *Los (Lottery):* jedes Jahr eine zufällige Reihenfolge; wer zuerst kommt, nimmt, was er braucht.
- *Rat (Council):* 3 % des Wassers „kosten“ die Sitzungen; die Hälfte wird nach Köpfen verteilt, der
  Rest nach offenem Bedarf; Gruppen mit Mitsprache sind etwas zufriedener.

**Zufriedenheit** folgt der Versorgung mit Verzögerung. Eine Gruppe, die 3 Jahre in Folge unter
55 Punkten liegt, will sich abspalten.

**Vergleichswerte** (Standardannahmen, 500 Wetterverläufe, Abschnitt 4 der Seite):

| Regel | Verläufe ohne Abspaltungswunsch | Versorgung der schlechtestgestellten Gruppe | Nutzbares Wasser verloren |
|---|---|---|---|
| Mehrheit | 0,6 % | 39,2 % | 0,0 % |
| Veto | 99,4 % | 74,6 % | 6,2 % |
| Los | 34,2 % | 39,0 % | 0,0 % |
| Rat | 100,0 % | 73,8 % | 2,4 % |

Mit *Probability of a drought year* (Dürre-Wahrscheinlichkeit) 40 %: Mehrheit 0,0 / Veto 74,0 /
Los 3,6 / Rat 89,6 % friedlich. Mit *Mean water* (Wasser im Mittel) 110: Mehrheit 81,4 / Veto 100 /
Los 97,0 / Rat 100 % friedlich.

**Wetterverlauf Nr. 1** (Standard): Bei *Mehrheit* wollen sich Oberlauf und Fischer ab Jahr 7
abspalten, bei *Los* die Fischer ab Jahr 23; bei *Veto* und *Rat* bleiben alle Gruppen.

**Punkte für die Auswertung**
- Keine Regel ist in jeder Hinsicht die beste: *Mehrheit* und *Los* verschwenden nichts, lassen aber
  kleine Gruppen zurück; *Veto* und *Rat* halten den Frieden, verlieren aber Wasser.
- Ein Verlauf kann Glück oder Pech haben. Deshalb nutzt Abschnitt 4 viele Wetterverläufe (Nr. 1 bis
  500), für jede Regel dieselben.
- Dieselbe Wetter-Nummer liefert immer dasselbe Ergebnis – auf jedem Rechner. Andere können
  Ergebnisse nachprüfen.
- Ob *Rat* oder *Veto* vorn liegt, hängt an erfundenen Zahlen wie *Cost of the council* (Kosten des
  Rats, `council_loss`; ab etwa 9–10 % überholt *Veto*) – siehe [sensitivitaet.md](../sensitivitaet.md).
  Ein Modell zeigt, *wie* Regeln wirken können; es beweist nicht, welche Regel richtig ist.
- Was im Modell fehlt: Gruppen verhandeln nicht, bilden keine Bündnisse und ändern die Regel nicht;
  *Mehrheit* hat keinen Minderheitenschutz.

## Lizenz

Text und Arbeitsblätter: CC BY 4.0 (siehe `REUSE.toml` im Repository). Sie dürfen mit der Angabe
„SystemiMundi“ kopiert, verändert und weitergegeben werden.
