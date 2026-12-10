# Geflüchtete und Bevölkerung: Flucht über den Trend hinaus bewegt Menschen

*English original: [../conflict_population.md](../conflict_population.md)*

Ein gekoppeltes Modell. Das Konfliktmodell ([konflikt.md](konflikt.md)) zählt Geflüchtete und Asylsuchende, bewegte
sie aber nicht: Frieden in der Ukraine gab der Ukraine nicht mehr Menschen. In diesem Szenario **ändern Menschen, die
über Flucht und Rückkehr von 2015–2024 hinaus fliehen oder zurückkehren, die Nettowanderung des
Bevölkerungsmodells**: Das Herkunftsland hat weniger oder mehr Menschen, die Aufnahmeländer das Gegenteil.

- Szenario: `scenarios/conflict_population.toml` (237 Länder, 2025–2050): `conflict_displacement.toml` plus die
  Modelldatei `conflict_migration` und die neue Option `migration_change` des Altersgruppenmodells
  ([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)). „Was wäre wenn“ mit `war_factor`,
  `other_factor` und `return_factor` des Konfliktmodells und den Faktoren des Bevölkerungsmodells.
- Daten: `unhcr_displacement_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages` (Daten von UNHCR und UCDP: nur
  Profil `open`).
- Formeln: [formeln/konflikt_bevoelkerung.md](formeln/konflikt_bevoelkerung.md). Annahmen:
  [annahmen/konflikt_bevoelkerung.md](annahmen/konflikt_bevoelkerung.md).

```
systemimundi --data data run --scenario scenarios/conflict_population.toml --set modules.stock_flow.conflict.constants.war_factor.value=0
systemimundi --data data run --scenario scenarios/conflict_population.toml --set modules.stock_flow.conflict.constants.war_factor.value=0 --set modules.stock_flow.conflict.constants.return_factor.value=2
```

## Wie gekoppelt wird
Die Nettowanderung der UN-Projektion enthält Flucht und Rückkehr schon. Damit niemand doppelt zählt, führt die
Modelldatei `conflict_migration` neben den Geflüchteten des Szenarios eine **Referenz** mit Flucht und Rückkehr von
2015–2024 und gibt nur die Nettowanderung des **Unterschieds** weiter:

```
zusätzlich gehend    = (Flucht − Rückkehr) − (Flucht − Rückkehr der Referenz)         je Herkunftsland
zusätzlich kommend   = Anteil des Landes an allen 2024 Aufgenommenen × Summe der zusätzlich Gehenden
Wanderungsänderung   = zusätzlich kommend − zusätzlich gehend                         Menschen im Jahr
```

Das Bevölkerungsmodell addiert die Änderung des Vorjahres zu seiner Nettowanderung (das Konfliktmodell liest die
Menschen desselben Jahres), auf die Altersgruppen verteilt wie die Menschen des Landes. Mit allen Faktoren 1 ist die
Änderung genau 0 und jeder Wert bitgenau der von `conflict_displacement.toml`.

## Ergebnisse (10. Dez. 2026)
| 2050 | Menschen im Ausland | Ukraine | Syrien | Sudan | Deutschland | Türkei | Welt |
|---|---|---|---|---|---|---|---|
| **Flucht und Rückkehr wie 2015–2024** (= UN-Projektion) | **77,6 Mio.** | **31,8 Mio.** | **38,0 Mio.** | **85,9 Mio.** | **78,2 Mio.** | **91,2 Mio.** | **9,685 Mrd.** |
| Frieden in den Ländern mit Krieg (`war_factor = 0`) | 39,3 Mio. | 40,5 Mio. | 46,1 Mio. | 90,5 Mio. | 75,4 Mio. | 88,6 Mio. | 9,687 Mrd. |
| Frieden und doppelt so viele Rückkehrer (`return_factor = 2`) | 24,6 Mio. | 41,6 Mio. | 48,0 Mio. | 91,0 Mio. | 74,3 Mio. | 87,6 Mio. | 9,688 Mrd. |
| doppelt so gewaltsame Kriege (`war_factor = 2`) | 115,9 Mio. | 23,2 Mio. | 29,8 Mio. | 81,3 Mio. | 80,9 Mio. | 93,8 Mio. | 9,683 Mrd. |

- **Frieden hält Millionen zu Hause.** Ohne neue Flucht aus den Ländern mit Krieg hat die Ukraine 2050 8,7 Millionen
  Menschen mehr, Syrien 8,1 Millionen und der Sudan 4,6 Millionen; ihre Kinder eingeschlossen.
- **Aufnahmeländer haben weniger Menschen:** Die USA, Iran und Deutschland nehmen bis 2050 je etwa 3 bis 3,5
  Millionen Geflüchtete weniger auf.
- **Die Welt ändert sich wenig.** Menschen ziehen um; die Weltbevölkerung ändert sich nur durch andere Geburten und
  Sterbefälle am Wohnort und weil manche Aufnahme- und Herkunftsländer außerhalb der UNHCR-Zahlen liegen.

## Grenzen
- **Die UN-Projektion ist die Referenz.** Das Modell nimmt an, dass die Nettowanderung der UN Flucht und Rückkehr von
  2015–2024 fortschreibt. Wo die UN eine andere Zukunft erwarten (etwa Rückkehr in die Ukraine nach dem Krieg), wird
  die Änderung gegen eine Referenz gemessen, die die UN nicht verwenden.
- **Aufnahmeländer behalten ihren Anteil** von 2024; Geflüchtete aus einem neuen Krieg gehen nicht zu den Nachbarn.
- **Geflüchtete werden nach Alter verteilt wie das ganze Land;** in Wirklichkeit sind viele junge Erwachsene und Kinder.
- **Binnenvertriebene** werden nicht gezählt ([konflikt.md](konflikt.md)).
