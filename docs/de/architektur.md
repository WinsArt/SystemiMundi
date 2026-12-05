# Architektur

*Übersetzung. Maßgeblich ist die englische Fassung: [architecture.md](../architecture.md)*

## Grundidee
Die Engine (`crates/core`) kennt kein Fachthema. Jedes Thema ist ein **Modul** (Plugin), das die
Schnittstelle `Module` erfüllt. Module rufen sich nie gegenseitig auf, sondern lesen und schreiben
**Variablen** in einem gemeinsamen Weltzustand (`World`) – wie Bestände und Flüsse in System-Dynamics-
Modellen (World3).

```
Szenariodatei (TOML) ──► ModuleRegistry ──► Module ──► EngineBuilder ──► Engine
                                                         │ prüft Abhängigkeiten
                                                         │ legt Reihenfolge fest
                                                         ▼
                                   Jahr für Jahr: Modul A ► Modul B ► ...  ──► Record (JSON/CSV)
```

## Modul-Schnittstelle
Ein Modul erklärt (`declare`):
- **writes** – Variablen, die nur dieses Modul schreibt, jede mit einer Einheit aus der festen Liste
  (`crates/core/src/units.rs`), einer Beschreibung und ihrer Art: Skalar, je Region (ein Wert pro
  Szenario-Region, Beschriftungen setzt die Engine) oder je Kategorie (eigene Beschriftungen, z. B.
  Gruppen)
- **reads** – Werte des laufenden Jahres, jeweils mit der Einheit, die das Modul erwartet; das
  schreibende Modul läuft vorher
- **reads_previous** – Werte des Vorjahres, ebenfalls mit Einheit; erzeugt keine Reihenfolge und löst
  so Rückkopplungen (Bevölkerung braucht Nahrung, Nahrung braucht Bevölkerung)

Die Engine erzwingt das: Wer etwas Nicht-Erklärtes liest oder schreibt, bekommt einen Fehler.
Jede Variable hat genau einen Schreiber. Zyklen ohne `reads_previous` werden abgelehnt.
Eine Einheit außerhalb der Liste oder ein Leser, der eine andere Einheit erwartet als der Schreiber
nutzt, stoppt die Engine vor dem ersten Jahr – Einheiten werden nie automatisch umgerechnet.
Bei gleichberechtigten Modulen entscheidet die alphabetische Id – nie der Zufall.

Regionen: Ein optionaler Abschnitt `[regions]` im Szenario listet Regionskennungen; Module bekommen
sie mit `ctx.regions()`. Das Modul `inputs` schreibt Variablen direkt aus dem Szenario (vorerst
Konstanten), sodass ein Modul ohne das Modul laufen kann, das sie sonst berechnen würde. Entwurf und
Entscheidungen: [kopplung.md](kopplung.md); Beispiel: `scenarios/inputs_example.toml`.

Weitere Teile eines Moduls: `init` (Startwerte, Zufallsströme), `step` (ein Jahr), `assumptions`
(alle Parameter mit Einheit, Bereich, Quelle), `summary` (Kennzahlen am Ende).

## Neues Modul hinzufügen
Ein Bestands-/Flussmodell braucht kein Rust: Es steht in der Szenariodatei
([modelldateien.md](modelldateien.md)). Für ein Modul in Rust:
1. Crate unter `modules/<name>/` anlegen, `Module` implementieren, eine `factory`-Funktion anbieten.
2. In `Cargo.toml` (Workspace) eintragen und unter `registry()` in der CLI und in `crates/wasm` registrieren.
3. Variablen mit Präfix benennen (`population.total`), Einheiten angeben.
4. Annahmen in `docs/assumptions/<name>.md`, Formeln in `docs/formulas/<name>.md` (deutsche Kopien unter
   `docs/de/`), Datentest schreiben.

## Warum keine Laufzeit-Plugins (DLL)?
Rust hat kein stabiles Binärformat zwischen Bibliotheken, und im Browser gibt es keine DLLs.
Plugins werden deshalb beim Bauen eingebunden (wie bei der Bevy-Engine). Für Beiträge ohne
Rust-Kenntnisse rechnet das Modul `stock_flow` Bestands-/Flussmodelle, die in der Szenariodatei
stehen, mit denselben Prüfungen von Namen und Einheiten: [modelldateien.md](modelldateien.md).

## Geplante Module
Bevölkerung → Nahrung/Landwirtschaft → Energie und Klima → Wirtschaft; Politik/Konflikt nur als
Szenarien. Vor dem zweiten Modul: Regionen, Einheiten und Kopplung – Entwurf in
[kopplung.md](kopplung.md).
