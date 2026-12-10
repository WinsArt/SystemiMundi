# Meeresspiegel und Naturkatastrophen

*English original: [../disaster_sea.md](../disaster_sea.md)*

Ein gekoppeltes Modell. Das Katastrophenmodell ([naturkatastrophen.md](naturkatastrophen.md)) lässt die Vertreibungen
mit den Menschen und mit stärkerem Regen und Stürmen der Erwärmung wachsen. Das Meeresspiegelmodell
([meeresspiegel.md](meeresspiegel.md)) gibt den Anstieg des Meeres und die Menschen, die nahe daran leben. In diesem
Szenario **macht ein höheres Meer Küstenfluten häufiger**, und die Vertreibungen von Ländern mit vielen Menschen an
der Küste wachsen.

- Szenario: `scenarios/disaster_sea.toml` (177 Länder, 2025–2050): `disaster_climate.toml` plus die Modelldateien
  `sea_level` und `disaster_sea`. „Was wäre wenn“ mit `flood_doubling` (wie viel Anstieg Küstenfluten verdoppelt),
  `sea_effect`, `ice_extra` des Meeresspiegelmodells (schnelleres Schmelzen der Eisschilde) und den Konstanten des
  Katastrophen- und des CO₂-Modells.
- Daten: `wdi_disaster_2026`, `wdi_coast_2026` und die des CO₂-Modells (Daten der Weltbank: nur Profil `open`).
- Formeln: [formeln/naturkatastrophen_meer.md](formeln/naturkatastrophen_meer.md). Annahmen:
  [annahmen/naturkatastrophen_meer.md](annahmen/naturkatastrophen_meer.md).

```
systemimundi --data data run --scenario scenarios/disaster_sea.toml
systemimundi --data data run --scenario scenarios/disaster_sea.toml --set modules.stock_flow.sea.constants.ice_extra.value=0.005
```

## Wie gekoppelt wird
Der Anteil der Vertreibungen eines Landes, der an der Küste geschieht, wird gleich dem Anteil seiner Menschen
gesetzt, die 5 Meter oder weniger über dem Meeresspiegel leben (2015). Dieser Teil wächst mit dem Anstieg des
Meeresspiegels seit 2025:

```
sea_factor     = 2 ^ (sea_rise / flood_doubling)                  (flood_doubling = 0,15 m)
sea_multiplier = 1 + Küstenanteil · (sea_factor − 1)
displaced      = Vertreibungen mit dem Wetter der Erwärmung · sea_multiplier
```

Mit `sea_effect = 0` ist der Faktor genau 1 und jeder Wert der von `disaster_climate.toml` (getestet).
`climate_extra` enthält jetzt Wetter und Meeresspiegel; `sea_extra` den Meeresspiegel allein.

## Ergebnisse (10. Dez. 2026)
| 2050, 177 Länder | Anstieg des Meeresspiegels seit 2025 | Vertreibungen im Jahr | durch den Meeresspiegel | durch die Erwärmung insgesamt |
|---|---|---|---|---|
| ohne Meeresspiegel (`disaster_climate`) | — | 28,7 Mio. | — | 1,6 Mio. |
| **Fluten verdoppeln sich je 15 cm** (Dateiwert) | **0,16 m** | **30,2 Mio.** | **1,6 Mio.** | **3,2 Mio.** |
| Fluten verdoppeln sich je 30 cm | 0,16 m | 29,3 Mio. | 0,7 Mio. | 2,2 Mio. |
| Fluten verdoppeln sich je 5 cm | 0,16 m | 40,3 Mio. | 11,6 Mio. | 13,2 Mio. |
| schnellere Eisschmelze (`ice_extra = 0.005`), 15 cm | 0,29 m | 32,7 Mio. | 4,1 Mio. | 5,7 Mio. |

Die meisten zusätzlichen Vertreibungen 2050 (Dateiwerte): Philippinen 0,63 Mio. (10 % ihrer Vertreibungen), China
0,23 Mio. (5 %), Bangladesch 0,18 Mio. (8 %), Vietnam 0,13 Mio. (24 %), Indien 0,08 Mio. (2 %).

- **Der Meeresspiegel verdoppelt den Anteil des Klimas an den Vertreibungen** bis 2050: 1,6 Millionen im Jahr durch
  das Wetter und noch einmal so viele durch das höhere Meer.
- **Die Antwort hängt von den Küsten ab:** Wo Gezeiten und Stürme klein sind (Tropen), bedeutet wenig Anstieg viel
  mehr Fluten; der Bereich von `flood_doubling` ändert das Ergebnis fast um den Faktor 20.
- **Tiefliegende Deltas trifft es am stärksten:** Vietnam, die Philippinen und Bangladesch haben viele Menschen nahe
  am Meer und schon jetzt viele Vertreibungen.

## Grenzen
- **Küstenanteil aus dem Wohnort.** Nicht jede Vertreibung von Menschen an der Küste ist eine Küstenflut, und Stürme
  vertreiben Menschen auch weiter im Landesinneren.
- **Eine Verdopplung für alle Küsten.** Der Anstieg, der Fluten verdoppelt, hängt von Gezeiten und Stürmen jedes
  Ortes ab.
- **Deiche bleiben, wie sie sind;** Schutz ist der Regler `protection` des Katastrophenmodells für alle Gefahren.
- **Keine Schäden und kein Wegziehen:** Das Modell zählt Vertreibungen, nicht die Kosten und nicht Menschen, die die
  Küste für immer verlassen.
