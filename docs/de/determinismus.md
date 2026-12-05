# Determinismus

*Übersetzung. Maßgeblich ist die englische Fassung: [determinism.md](../determinism.md)*

**Versprechen:** Gleicher Startwert + gleiches Szenario = bitgleiche Ergebnisse – unter Windows, Linux,
macOS und im Browser (WebAssembly).

## Warum das nicht selbstverständlich ist
Gleitkommazahlen (f64) sind nach IEEE 754 genormt; `+ - * /` und `sqrt` liefern überall dasselbe.
Unterschiede entstehen durch:

| Ursache | Regel |
|---|---|
| Fused multiply-add (`a*b+c` in einem Schritt) rundet anders | kein `mul_add`; Rust fasst nie selbst zusammen |
| `exp`, `ln`, `powf`, `sin` ... nutzen die Mathe-Bibliothek des Systems | nur über das Crate `libm` |
| Reihenfolge beim Summieren ändert Rundung | `num::sum` (links nach rechts); keine parallelen Summen |
| `HashMap` iteriert zufällig | `BTreeMap` oder `Vec` |
| `f64::min/max` ignorieren NaN, JavaScript nicht | `num::js_min/js_max` |
| Zeit, Threads, Umgebungsvariablen | nie im Rechenpfad |
| Formeln in Modelldateien | dieselben Regeln: von links nach rechts wie geschrieben, `js_min/js_max`, `libm` ([modelldateien.md](modelldateien.md)) |
| JSON-Zahlen werden ungenau eingelesen | `serde_json` mit `float_roundtrip` |

## Zufall
- Generator: Mulberry32 (`core::rng`), nur 32-Bit-Ganzzahlarithmetik.
- Neue Module holen ihren Zufall über `ctx.rng_stream("name")`. Jeder Strom hängt nur vom
  Szenario-Startwert und dem Namen ab – ein neues Modul verändert die Zufallszahlen der anderen nicht.
- Das Wassermodul nutzt das Seeding des Prototyps (Wetter: `seed`, Los: `seed*7919+13`), damit es
  mit `reference/referenz.json` übereinstimmt.
- `stream_seed` ist eingefroren (Test `stream_seed_is_frozen`). Eine Änderung bricht alle Ergebnisse.

## Prüfung
- Golden-Tests vergleichen jedes f64 per Bitmuster mit den Sollwerten aus `reference/`. Sie belegen
  Gleichheit mit dem Prototyp, nicht Richtigkeit; unabhängige Prüfungen: [verifikation.md](verifikation.md).
- Tests laufen in Debug und Release (Optimierungen dürfen nichts ändern).
- WebAssembly: `crates/wasm/check.mjs` vergleicht die Browserfassung Zeichen für Zeichen mit dem
  Terminalprogramm und Bit für Bit mit `reference/referenz.json` (Details: [web.md](web.md)).
