# SystemiMundi

Offene, nachvollziehbare Simulations-Engine für Teile der Welt – Grundlage für eine Lernsimulation
(Schule, Forschung) und später ein rundenbasiertes Spiel.

**Stand:** Meilenstein 1 – Engine-Kern und erstes Modul (Wasser-Verteilung, ein Lernmodell mit erfundenen
Zahlen). Die Rust-Fassung reproduziert den JavaScript-Prototyp bitgenau.

## Schnellstart
```
cargo test --workspace
cargo run -p systemimundi-cli -- compare
cargo run -p systemimundi-cli -- run --rule veto --format csv
cargo run -p systemimundi-cli -- assumptions
```

## Aufbau
| Ordner | Inhalt |
|---|---|
| `crates/core` | Engine ohne Fachwissen: Zufall, Weltzustand, Modul-Schnittstelle, Ablauf, Szenarien |
| `crates/cli` | Kommandozeile `systemimundi` |
| `modules/water_allocation` | Wasser-Verteilungsmodell (Plugin) |
| `scenarios/` | Szenariodateien (TOML) |
| `reference/` | JavaScript-Prototyp und Sollwerte für die Tests |
| `docs/` | Architektur, Determinismus, Formeln, Annahmen |

Plan und Meilensteine: [PLAN.md](PLAN.md).

## Lizenz
Noch nicht festgelegt (siehe PLAN.md). Bis dahin: alle Rechte vorbehalten.
