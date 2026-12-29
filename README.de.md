# SystemiMundi

*Übersetzung. Maßgeblich ist die englische Fassung: [README.md](README.md)*

Offene, nachvollziehbare Simulations-Engine für Teile der Welt – Grundlage für eine Lernsimulation
(Schule, Forschung) und später ein rundenbasiertes Spiel.

**Stand:** Version 0.2.0 (30. Dez. 2026). Enthalten sind die Engine, ein Wasser-Lernmodell und rund 25
gekoppelte Modelle mit echten Daten (34 Datenpakete) und ein Weltmodell auf einem 3D-Globus: Bevölkerung, Nahrung und ein Weltmarkt für Getreide,
Klima und Umwelt, Wirtschaft und Gesellschaft, Konflikte. Die Webseite rechnet bitgenau wie das Terminal
und läuft auch offline als eine Datei. Jedes Thema ist ein erster Schritt: Was-wäre-wenn-Rechnungen, keine
Vorhersagen. Noch offen: Akteure, die reagieren, und ein Spiel ([PLAN.md](PLAN.md)).

## Schnellstart
```
cargo test --workspace
cargo run -p systemimundi-cli -- compare
cargo run -p systemimundi-cli -- run --rule veto --format csv
cargo run -p systemimundi-cli -- assumptions
cargo run -p systemimundi-cli -- sweep --param all   # welche Annahmen die Rangfolge ändern, siehe docs/de/sensitivitaet.md
cargo run -p systemimundi-cli -- backtest            # Bevölkerungsmodell ab 1990 gegen die Wirklichkeit, siehe docs/de/rueckwaertstest.md
```

**Online:** https://systemimundi.wins.software/

**Unterrichtsmaterial:** Stundenverlauf und Arbeitsblätter in [docs/de/unterricht/](docs/de/unterricht/README.md).

## Aufbau
| Ordner | Inhalt |
|---|---|
| `crates/core` | Engine ohne Fachwissen: Zufall, Weltzustand, Modul-Schnittstelle, Ablauf, Szenarien |
| `crates/cli` | Kommandozeile `systemimundi` |
| `modules/water_allocation` | Wasser-Verteilungsmodell (Plugin) |
| `modules/population` | Bevölkerung und Altersgruppen mit UN-Daten (Plugin) |
| `modules/stock_flow` | Bestands-/Flussmodelle in der Szenariodatei, ohne Rust ([docs/de/modelldateien.md](docs/de/modelldateien.md)) |
| `scenarios/` | Szenariodateien (TOML) |
| `reference/` | JavaScript-Prototyp und Sollwerte für die Tests |
| `crates/wasm` | WebAssembly-Anbindung für den Browser |
| `web/` | Webseite (Englisch) |
| `docs/` | Architektur, Determinismus, Formeln, Annahmen, [Verifikation](docs/de/verifikation.md) (Englisch); deutsche Fassung in `docs/de/` |

Plan und Meilensteine: [PLAN.md](PLAN.md).

## Lizenz
| Teil | Lizenz |
|---|---|
| Engine, Module, Werkzeuge | Apache-2.0 |
| Doku, Lernmaterial, Szenarien | CC BY 4.0 |
| Daten | je Datenpaket eigene Lizenz ([docs/de/daten.md](docs/de/daten.md)) |

Datenpakete haben eigene Lizenzen und Bedingungen; `commercial = true` ist keine juristische Prüfung.
Wer externe Daten nutzt, prüft ihre Bedingungen für die eigene Nutzung selbst und ist für diese Nutzung
verantwortlich ([docs/de/daten.md](docs/de/daten.md#lizenzprofile)).

Zuordnung jeder Datei: [REUSE.toml](REUSE.toml). Beiträge: [CONTRIBUTING.md](CONTRIBUTING.md).
