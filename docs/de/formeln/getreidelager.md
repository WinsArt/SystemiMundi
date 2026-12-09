# Getreidelager als Puffer (`scenarios/food_stocks.toml`): Formeln

*Englisches Original: [../../formulas/grain_stocks.md](../../formulas/grain_stocks.md)*

Wie der Weltmarkt ([weltmarkt.md](weltmarkt.md)), mit der Modelldatei `models/cereal_stocks.toml` statt
`models/cereal_no_stocks.toml`. Die Formeln unten sind genau die der Modelldateien. Ergebnisse und Grenzen:
[../getreidelager.md](../getreidelager.md).

## Gelernt (Jahr vor dem ersten, Paket `usda_grain_stocks_2026`)
```
stocks_start = Getreidelager am Ende des Wirtschaftsjahres 2023/24          (t)
```

## Jedes Jahr
`wanted`, `import_wish` und `imports` sind die des Weltmarkts; `S` ist das Lager am Jahresanfang
(`grain_stock`).
```
stock_target  = target_factor × stocks_start                                    t
refill_wish   = refill_rate × max(0, stock_target − S)                          t/Jahr
short         = max(0, import_wish − imports)                                   was der Markt nicht lieferte
stock_intake  = max(0, refill_wish − short)                                     t/Jahr
stock_release = min(max(0, S − floor_share × stock_target) / dt, max(0, short − refill_wish))
S             → S + stock_intake − stock_release                                (Bestand, nie unter 0)
stocks        = max(0, S + stock_intake × dt − stock_release × dt)              Jahresende
stock_share   = stocks / (wanted × dt)        (0, wenn wanted 0 ist)            Anteil am Wunsch eines Jahres
```
Im Weltmarkt (`models/cereal_world_market.toml`) gehört das Auffüllen zum Wunsch, und was ein- oder
ausgelagert wird, ändert die Versorgung:
```
import_wish = max(0, wanted + refill_wish − own)
surplus     = max(0, own − wanted − refill_wish)
supply      = max(0, own + net_imports − stock_intake + stock_release)
```
Mit `models/cereal_no_stocks.toml` sind die drei Lagergrößen `0 × wanted` = 0, der Weltmarkt rechnet also
bitgleich wie vorher.

`target_factor` = 1, `floor_share` = 0,5, `refill_rate` = 0,25 je Jahr
([../annahmen/getreidelager.md](../annahmen/getreidelager.md)).

- `short` ist 0, wenn der Markt den Wunsch ganz erfüllt: Dann ist `imports` genau `import_wish`. Ein Land,
  das bekommt, was es will, nimmt also nie Getreide aus seinen Lagern, nicht einmal einen Rundungsunterschied.
- Was der Markt nicht liefert, trifft zuerst das Auffüllen (`refill_wish − short`); nur der Rest kommt aus
  den Lagern.
- Zu Beginn ist `S = stock_target`, also `refill_wish` = 0, und ohne schlechtes Jahr ändert sich nichts.

## Das schlechte Jahr (`models/cereal_world_market.toml`, auch ohne Lager)
```
years_run → years_run + 1                    (Bestand: 0 im ersten Jahr, 1 im zweiten, …)
shock     = shock_factor   wenn years_run = shock_after,   sonst 1
own       = P · harvest_factor · shock · b
```
`shock_factor` = 1 (kein schlechtes Jahr), `shock_after` = 2 (2026, wenn das erste Jahr 2024 ist).

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `refill_wish`, `stock_intake`, `stock_release` | t/year |
| `stocks` | t |
| `stock_share` | 1 |

Alle stehen unter dem Abschnittsnamen des Szenarios (`cereals.`).
