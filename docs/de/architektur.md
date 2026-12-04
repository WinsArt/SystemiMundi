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
- **writes** – Variablen, die nur dieses Modul schreibt (mit Einheit, Beschreibung, Beschriftung je Element)
- **reads** – Werte des laufenden Jahres; das schreibende Modul läuft vorher
- **reads_previous** – Werte des Vorjahres; erzeugt keine Reihenfolge und löst so Rückkopplungen
  (Bevölkerung braucht Nahrung, Nahrung braucht Bevölkerung)

Die Engine erzwingt das: Wer etwas Nicht-Erklärtes liest oder schreibt, bekommt einen Fehler.
Jede Variable hat genau einen Schreiber. Zyklen ohne `reads_previous` werden abgelehnt.
Bei gleichberechtigten Modulen entscheidet die alphabetische Id – nie der Zufall.

Weitere Teile eines Moduls: `init` (Startwerte, Zufallsströme), `step` (ein Jahr), `assumptions`
(alle Parameter mit Einheit, Bereich, Quelle), `summary` (Kennzahlen am Ende).

## Neues Modul hinzufügen
1. Crate unter `modules/<name>/` anlegen, `Module` implementieren, eine `factory`-Funktion anbieten.
2. In `Cargo.toml` (Workspace) eintragen und unter `registry()` in der CLI und in `crates/wasm` registrieren.
3. Variablen mit Präfix benennen (`population.total`), Einheiten angeben.
4. Annahmen in `docs/assumptions/<name>.md`, Formeln in `docs/formulas/<name>.md` (deutsche Kopien unter
   `docs/de/`), Datentest schreiben.

## Warum keine Laufzeit-Plugins (DLL)?
Rust hat kein stabiles Binärformat zwischen Bibliotheken, und im Browser gibt es keine DLLs.
Plugins werden deshalb beim Bauen eingebunden (wie bei der Bevy-Engine). Für Beiträge ohne
Rust-Kenntnisse ist ab Meilenstein 4 ein generisches Modul geplant, das Bestands-/Flussmodelle aus
Dateien lädt (`sd_models`).

## Geplante Module
Bevölkerung → Nahrung/Landwirtschaft → Energie und Klima → Wirtschaft; Politik/Konflikt nur als
Szenarien. Vor dem zweiten Modul wird ein eigenes Dokument zu Regionen, Einheiten und Kopplung
geschrieben.
