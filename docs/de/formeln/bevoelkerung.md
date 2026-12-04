# Bevölkerung: Formeln

*Englische Hauptfassung: [../../formulas/population.md](../../formulas/population.md)*

Code: `modules/population/src/lib.rs`. Daten: Paket `un_wpp_2024_population` (UN World Population
Prospects 2024, siehe `data/un_wpp_2024_population/README.md`). Szenario: `scenarios/population_model.toml`.

## Bestand und Flüsse
Für jede Region `r` und jedes Jahr `Y` (Bestände am Jahresende, Flüsse während des Jahres):
```
P(Y) = max(0, P(Y-1) + B(Y) − D(Y) + M(Y) + A(Y))        immer in dieser Reihenfolge
```
| Symbol | Variable | Einheit |
|---|---|---|
| `P` | `population.total` | people |
| `B` | `population.births` | people/year |
| `D` | `population.deaths` | people/year |
| `M` | `population.net_migration` | people/year |
| `A` | `population.adjustment` | people/year |

## Flüsse aus den UN-Daten
`P_UN`, `B_UN`, `D_UN`, `M_UN`, `A_UN` sind die Reihen des Pakets; `f_B`, `f_D`, `f_M` die Faktoren
des Szenarios (Annahmen `population.*_factor`).
```
scale(Y) = P(Y-1) / P_UN(Y-1)            (1, wenn P_UN(Y-1) = 0)
B(Y)     = f_B · B_UN(Y) · scale(Y)      Geburten pro Person wie in den UN-Daten, mal f_B
D(Y)     = f_D · D_UN(Y) · scale(Y)      Sterbefälle pro Person wie in den UN-Daten, mal f_D
M(Y)     = f_M · M_UN(Y)                 Wanderung in Personen, nicht pro Person
A(Y)     = A_UN(Y)                       die Rundungslücke der UN, unverändert
P(Y0-1)  = P_UN(Y0-1)                    Start: UN-Bevölkerung am Ende des Vorjahres
```
`A_UN = (P_UN(Y) − P_UN(Y-1)) − B_UN + D_UN − M_UN`: Die veröffentlichten Flüsse ergeben nicht genau
die Veränderung der Bevölkerung (Rundung). Mit `A` geht die Bilanz für jedes Land und Jahr auf.

## Eigenschaften (geprüft in `modules/population/tests/population.rs`)
- **Alle Faktoren 1:** `scale` ist genau 1, alle Zahlen sind ganz und kleiner als 2^53, daher liefert
  das Modell die UN-Bevölkerung **bitgenau** (Test ohne Toleranz).
- **Bilanz:** `P(Y) = P(Y-1) + B − D + M + A` gilt jedes Jahr genau, für beliebige Faktoren.
- **Handrechnung** mit einem erfundenen Paket mit einer Region.
- **Nie negativ:** Eine Bevölkerung, die unter 0 fiele, wird auf 0 gesetzt; die Zusammenfassung
  zählt diese Regionsjahre (`clamped_region_years`).

## Grenzen
- **Keine Altersgruppen.** Geburten und Sterbefälle sind „pro Person“, nicht pro Frau im
  gebärfähigen Alter oder pro Altersgruppe. Weniger Geburten heute führen nicht zu weniger Müttern in
  25 Jahren, und eine alternde Bevölkerung erhöht die Sterberate nicht. Das Modell beantwortet „was
  wäre, wenn die Geburten pro Person 20 % unter der UN-Projektion lägen“, nicht „was wäre, wenn Frauen
  weniger Kinder bekämen“.
- **Die Faktoren gelten für alle Länder und alle simulierten Jahre gleich.**
- **Wanderung ist zwischen Ländern nicht ausgeglichen:** Ein anderes `f_M` ändert die Nettowanderung
  jedes Landes, die Weltsumme der Wanderung muss dann nicht 0 bleiben.
- Mit allen Faktoren 1 gibt das Modell die UN-Daten wieder; eigenes Wissen fügt es nicht hinzu. Es
  dient dem „was folgt, wenn“ – einem Vergleich, keiner Vorhersage.
