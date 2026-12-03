# Browserfassung (Meilenstein 2)

Die Engine läuft im Browser als WebAssembly. Dafür gibt es das Crate `crates/wasm`: eine dünne Hülle,
die genau dieselben Funktionen aufruft wie das Terminalprogramm. Text rein (Szenario als TOML),
Text raus (Ergebnis als JSON).

## Schnittstelle für JavaScript

| Funktion | Ergebnis | Entspricht im Terminal |
|---|---|---|
| `version()` | Versionsnummer | `systemimundi --version` |
| `modules()` | Liste der Module (JSON) | `systemimundi modules` |
| `run(szenario, änderungen)` | ganzer Lauf: Zusammenfassung und Zeitreihen (JSON) | `run --format json` |
| `assumptions(szenario, änderungen)` | alle Annahmen mit Wert, Einheit, Bereich, Quelle | `assumptions --format json` |
| `compare_water(szenario, änderungen, läufe)` | Vergleich aller Wasser-Regeln | `compare --format json` |

`änderungen` ist ein TOML-Text in der Form der Szenariodatei und ändert nur die genannten Werte,
z. B. `seed = 7` oder

```toml
[modules.water_allocation.params]
mean = 90
```

Im Terminal geht dasselbe mit `--set modules.water_allocation.params.mean=90` (beliebig oft).
Beide Wege nutzen `Scenario::from_toml_with_overrides` in `crates/core`. Fehler kommen in
JavaScript als `Error` mit Meldung an.

## Bauen

Einmalig das Werkzeug installieren, **genau** in der Version aus `Cargo.lock` (sonst passen
Engine und erzeugtes JavaScript nicht zusammen):

```
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

Dann:

```
cargo build -p systemimundi-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/systemimundi_wasm.wasm
```

`web/pkg/` wird erzeugt und nicht eingecheckt.

## Prüfung: Terminal und Browser rechnen gleich

`crates/wasm/check.mjs` führt die WebAssembly-Fassung in Node.js aus (gleiche WebAssembly-Maschine
wie Chrome) und vergleicht sie mit dem Terminalprogramm – Zeichen für Zeichen:

- 100 ganze Läufe (Startwerte 1–25, alle vier Regeln)
- geänderte Annahmen bis an die Bereichsgrenzen, je mit Lauf, Regelvergleich und Annahmenliste
- die Sollwerte des JavaScript-Prototyps (`reference/referenz.json`), Bit für Bit
- fehlerhafte Eingaben müssen als Fehlermeldung ankommen

```
cargo build -p systemimundi-cli --release
cargo build -p systemimundi-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target nodejs --out-dir target/wasm-check target/wasm32-unknown-unknown/release/systemimundi_wasm.wasm
node crates/wasm/check.mjs target/release/systemimundi target/wasm-check
```

Die CI führt diese Prüfung bei jedem Push unter Linux und Windows aus.

## Noch offen in Meilenstein 2
- Weboberfläche unter `web/` (Vorlage: Prototyp-Artifact „Wasser Simulation“), offline, ohne
  Tracking, ohne externe Schriften oder CDNs
- Einsteigeransicht (Regel wählen, Ergebnis verstehen) und Expertenansicht (alle Annahmen ändern)
- Prüfung im echten Browser (Firefox, Chrome) zusätzlich zu Node.js
