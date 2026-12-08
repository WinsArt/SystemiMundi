# Konflikte und Flucht: Formeln

*Englisches Original: [../../formulas/conflict.md](../../formulas/conflict.md)*

`models/conflict_displacement.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../konflikt.md](../konflikt.md).
Annahmen: [../annahmen/konflikt.md](../annahmen/konflikt.md).

## Startwerte (Jahr vor dem ersten, 2024; Paket `unhcr_displacement_2026`)
- `abroad_start`: Geflüchtete + Asylsuchende aus dem Land (0, wenn nicht aufgeführt).
- `hosted_start`: Geflüchtete + Asylsuchende im Land (0, wenn nicht aufgeführt).
- `war`: 1, wenn UCDP in einem der Jahre 2015–2024 mindestens 1000 Kampftote im Land zählt, sonst 0.
- `deaths_mean`: mittlere Kampftote 2015–2024 (0, wo UCDP keine aufführt).
- `new_flight`, berechnet von `tools/make_unhcr_pack.py`:
  ```
  r          = Σ Rückkehrer 2015–2024 / Σ Menschen im Ausland ein Jahr zuvor (alle Länder) = 0,025933
  new_flight = max(0, Mittel über 2015–2024 von (abroad_t − abroad_t−1 + r × abroad_t−1))
  ```

## Jedes Jahr
```
flight            = new_flight × (war × war_factor + (1 − war) × other_factor) × risk_factor
returns           = return_rate × return_factor × abroad_level
abroad_level      → abroad_level + flight − returns          (Bestand, nie unter 0)
displaced_abroad  = max(0, abroad_level + flight × dt − returns × dt)
hosted            = hosted_start × total(displaced_abroad) / total(abroad_start)
displaced_share   = displaced_abroad / people
hosted_share      = hosted / people
battle_deaths     = deaths_mean × (war × war_factor + (1 − war)) × risk_factor
```

- `risk_factor` ist 1 (`models/conflict_steady.toml`) oder, in `scenarios/governance_conflict.toml`, die
  Änderung der Wahrscheinlichkeit eines Kriegsjahres `governance.risk_ratio` ([regierungsfuehrung.md](regierungsfuehrung.md)).
- `abroad_level` ist der Bestand am Jahresanfang, `displaced_abroad` sein Wert am Jahresende. Die Engine
  bewegt einen Bestand um einen Fluss nach dem anderen. Die Formel tut dasselbe, daher ist
  `displaced_abroad` bitgleich mit `abroad_level` des nächsten Jahres.
- `total(...)` summiert über alle 237 Länder. Menschen im Ausland und aufgenommene Menschen sind daher bis
  auf den Unterschied von 2024 gleich: 39,02 Millionen aus den Ländern, 39,31 Millionen in ihnen.
- Mit den Faktoren 1 nähern sich die Menschen im Ausland eines Landes new_flight / return_rate.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `flight`, `returns`, `battle_deaths` | people/year |
| `displaced_abroad`, `hosted` | people |
| `displaced_share`, `hosted_share` | 1 |

Alle stehen unter dem Abschnittsnamen des Szenarios (`conflict.`).
