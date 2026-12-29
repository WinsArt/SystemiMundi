# SystemiMundi – Regeln für die Arbeit am Code

Projektplan: `PLAN.md`. Architektur: `docs/architecture.md`. Determinismus: `docs/determinism.md`.

## Sprache
- Code, Bezeichner, Kommentare, Commit-Nachrichten: **Englisch**.
- Hauptsprache **Englisch**: Doku in `docs/`, README, Lernmaterial, Oberfläche (Standardsprache).
- Deutsch als Übersetzung: `docs/de/` (gleiche Inhalte, deutsche Dateinamen), `README.de.md`,
  `CONTRIBUTING.de.md`. Bei Änderungen beide Fassungen anpassen.
- Weboberfläche derzeit nur Englisch (`web/i18n.js`); Deutsch dort erst wieder auf Wunsch des Inhabers.
- Mit dem Inhaber wird Deutsch gesprochen; `PLAN.md` und diese Datei bleiben Deutsch.

## Stil
- Der Projektinhaber liest kein Rust. Schlichter, gut kommentierter Code: wenig Generics, keine eigenen Makros,
  kein `unsafe`. Jede Formel zusätzlich in `docs/formulas/`, jede Annahme in `docs/assumptions/`.
- Module (Plugins) implementieren `systemimundi_core::Module`, reden nie direkt miteinander, nur über Variablen
  im `World`. Neues Modul: Crate unter `modules/`, in `crates/cli/src/main.rs` (`registry()`) registrieren.
- Jede Modellzahl ist eine `Assumption` mit Einheit, Bereich und Quelle.

## Determinismus (nicht verhandelbar)
- Kein `mul_add`, keine Transzendenten aus `std` (`exp`, `ln`, `powf`, `sin` ...) im Rechenpfad – `libm` nutzen.
- Keine `HashMap`-Iteration in Ergebnissen; `BTreeMap`/`Vec`.
- Summen mit `systemimundi_core::num::sum`, min/max mit `js_min`/`js_max` wo NaN möglich ist.
- Zufall nur über `Context::rng_stream` (neue Module) bzw. dokumentiertes Legacy-Seeding.
- Golden-Tests vergleichen bitgenau. Toleranzen nie stillschweigend einführen.

## Befehle (Windows)
- Projekt liegt in `C:\dev\SystemiMundi`, außerhalb der vom Defender-Ordnerschutz überwachten Ordner.
  Nie nach `Dokumente`, `Bilder`, `Videos` oder `Desktop` verschieben.
- `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all --check`
- `cargo build -p systemimundi-core -p systemimundi-water-allocation -p systemimundi-wasm --target wasm32-unknown-unknown`
- Typprüfung der Webseite (JSDoc + `tsc`, 0 Fehler): in `web/` `npm ci`, dann `npm run typecheck`
- Webseite bauen (einmal vorher `npm ci` in `web/`, für den Globus): `node web/build.mjs` → `target/web/systemimundi.html` (eine Datei, offline) und
  `target/web/site/` (Website: Daten je Thema nachgeladen)
- Browser = Terminal prüfen: `node crates/wasm/check.mjs target/release/systemimundi target/wasm-check` (Bauschritte: `docs/web.md`)
- Referenzdaten prüfen: `node reference/generate.js --check` (schreibt nichts)

## Veröffentlichung
Nichts pushen, veröffentlichen oder teilen ohne ausdrückliche Freigabe des Inhabers.
Lizenzen: Code Apache-2.0, Doku/Szenarien CC BY 4.0 laut `REUSE.toml`; neue Dateien dort abdecken.
Keine eigenen Lizenz- oder Vertragstexte schreiben (keine juristische Prüfung verfügbar). Daten nur als Paket mit `pack.toml`
(`docs/data.md`); NC-Daten nie im Profil `commercial`. Abhängigkeiten nur mit Lizenzen aus `deny.toml`.
