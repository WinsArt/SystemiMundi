# SystemiMundi – Regeln für die Arbeit am Code

Projektplan: `PLAN.md`. Architektur: `docs/architektur.md`. Determinismus: `docs/determinismus.md`.

## Sprache
- Code, Bezeichner, Kommentare, Commit-Nachrichten: **Englisch**.
- Doku in `docs/`, Lernmaterial, Oberflächentexte: **Deutsch**.

## Stil
- Der Projektinhaber liest kein Rust. Schlichter, gut kommentierter Code: wenig Generics, keine eigenen Makros,
  kein `unsafe`. Jede Formel zusätzlich in `docs/formeln/`, jede Annahme in `docs/annahmen/`.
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
- Kompilate liegen außerhalb von `Dokumente` (Ordnerschutz): `CARGO_TARGET_DIR=%USERPROFILE%\.cargo-target`.
- `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo fmt --all --check`
- `cargo build -p systemimundi-core -p systemimundi-water-allocation --target wasm32-unknown-unknown`
- Referenzdaten prüfen: `node reference/generate.js --check` (schreibt nichts)
- `rustfmt` ist evtl. nicht für den Ordnerschutz freigegeben; dann über stdin/stdout formatieren.

## Veröffentlichung
Nichts pushen, veröffentlichen oder teilen ohne ausdrückliche Freigabe des Inhabers.
Lizenzen: Code Apache-2.0, Doku/Szenarien CC BY 4.0 laut `REUSE.toml`; neue Dateien dort abdecken.
Keine eigenen Lizenz- oder Vertragstexte schreiben (keine juristische Prüfung verfügbar). Daten nur als Paket mit `pack.toml`
(`docs/daten.md`); NC-Daten nie im Profil `commercial`. Abhängigkeiten nur mit Lizenzen aus `deny.toml`.
