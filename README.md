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
| Teil | Lizenz |
|---|---|
| Engine, Module, Werkzeuge | AGPL-3.0-only; kommerzielle Lizenz auf Anfrage ([COMMERCIAL.md](COMMERCIAL.md)) |
| Doku, Lernmaterial | CC BY-SA 4.0 |
| Szenarien | CC BY 4.0 |
| Daten | je Datenpaket eigene Lizenz ([docs/daten.md](docs/daten.md)) |

Zuordnung jeder Datei: [REUSE.toml](REUSE.toml). Beiträge: [CONTRIBUTING.md](CONTRIBUTING.md).
