# Regionen, Einheiten und Kopplung (Entwurf)

*Übersetzung. Maßgeblich ist die englische Fassung: [coupling.md](../coupling.md)*

**Stand: Vorschlag (4. Dez. 2026).** Laut `PLAN.md` vor dem zweiten Modul nötig. Nichts davon ist
umgesetzt; die Entscheidungen am Ende braucht es vom Inhaber. Bis dahin bleibt der Code, wie er ist.

## Ausgangslage

Was der Kern der Engine (`crates/core`) heute kann ([architektur.md](architektur.md)):

- Ein Schritt = ein Jahr. Ein Szenario hat `start_year` und `years`.
- Die Welt ist eine Menge benannter Variablen (`World`). Eine Variable hat eine Einheit (freier Text),
  eine Beschreibung und einen Wert pro Element; Elemente tragen freie Beschriftungen
  (`water.satisfaction`: eine pro Gruppe).
- Ein Modul erklärt, was es schreibt und liest; gelesen wird das laufende Jahr (`reads`, legt eine
  Reihenfolge fest) oder das Vorjahr (`reads_previous`, löst Rückkopplungen). Jede Variable hat genau
  einen Schreiber.
- Es gibt keine Regionen, keine geprüften Einheiten, und das einzige Modul (Wasser) ist ein
  eigenständiges Lehrmodell.

Was die nächsten Module brauchen (Meilensteine 4–6): Bevölkerung je Region aus echten Daten, Nahrung
und Energie abhängig von der Bevölkerung, ein globales Klima, eine Wirtschaft mit Geldwerten – alles
vergleichbar mit echten Statistiken ab 1990 (Rückwärtstest, Meilenstein 5).

## 1. Zeit

- **Ein Schritt bleibt ein Jahr.** Fast alle Datenkandidaten (UN WPP, Weltbank, FAOSTAT, Penn World
  Table, Global Carbon Project) sind jährlich. Braucht ein Modul feinere Schritte (z. B. ein Stausee
  pro Monat), rechnet es intern in seinem `step` und schreibt Jahresergebnisse.
- Werte sind **Bestände am Jahresende** (Bevölkerung am 31. Dez.) oder **Flüsse während des Jahres**
  (Geburten im Jahr). Die Einheit sagt, was gemeint ist: `people` gegenüber `people/year`.
- Der Rückwärtstest nutzt `start_year = 1990`. Das Jahr 1990 kommt aus Daten (Anfangszustand),
  gerechnet wird ab 1991.

## 2. Regionen

### Ein Regionensatz pro Szenario

```toml
[regions]
set = "world_regions_8"          # Kennung eines Regionensatzes aus einem Datenpaket
# oder ausdrücklich:
# ids = ["AFR", "ASI", "EUR", "LAC", "NAM", "OCE", "WEU", "MEA"]
```

- Ein Szenario hat **einen** Regionensatz (oder keinen – das Wassermodell braucht keinen). Alle Module
  nutzen dieselben Regionen; die Reihenfolge im Szenario ist überall die Reihenfolge der Werte
  (Determinismus).
- Module bekommen die Liste über `ctx.regions()`.
- Regionensätze und die Zuordnung von Ländern zu Regionen kommen aus einem **Datenpaket** (mit Quelle
  und Lizenz, [daten.md](daten.md)), nicht aus dem Code.

### Drei Arten von Variablen

| Art | Beispiel | Elemente |
|---|---|---|
| Skalar | `climate.co2_concentration` | 1 |
| je Region | `population.total` | eines pro Szenario-Region, Beschriftungen = Regionskennungen |
| je Kategorie | `water.satisfaction` | eigene Beschriftungen (Gruppen, Altersklassen …) |

`VarMeta` bekommt ein Feld, das die Art angibt. Die Beschriftungen von Variablen je Region setzt die
Engine selbst, damit kein Modul die Reihenfolge verwechseln kann.

**Nur eine Dimension.** Etwas wie „Bevölkerung je Region und Altersklasse“ wird als mehrere Variablen
je Region geschrieben (`population.age_0_14`, `population.age_15_64`, …) statt als Tabelle mit zwei
Dimensionen. Einfacher zu lesen in Code und Ausgabe; eine zweite Dimension lässt sich später ergänzen,
falls ein Modul sie wirklich braucht.

### Unterschiedliche Auflösungen

- Globale Größen (CO₂-Konzentration, Temperatur) sind **Skalare**. Braucht ein Modul eine Weltsumme
  aus Werten je Region, summiert es selbst mit `num::sum` in Regionsreihenfolge (feste Rundung).
- Länder innerhalb von Regionen: Datenpakete liefern Länderdaten, das Ladeprogramm fasst sie mit der
  Zuordnungstabelle zu den Szenario-Regionen zusammen. Module sehen nie Länder, außer der
  Regionensatz *besteht* aus Ländern.

### Grenzen

Für alle Jahre gelten die **heutigen Grenzen** (wie bei UN WPP: Die Sowjetunion erscheint 1990 als
ihre heutigen Nachfolgestaaten). Das ist eine Annahme und wird als solche dokumentiert.

## 3. Einheiten

Verwechselte Einheiten sind eine klassische Quelle stiller Fehler. Vorschlag: **geprüft, nie
umgerechnet.**

- Eine kleine feste Liste von Einheiten im Kern (`units.rs`), jede mit einfacher Erklärung, z. B.

  | Einheit | Bedeutung |
  |---|---|
  | `1` | dimensionsloser Anteil (0,25 = 25 %) |
  | `people`, `people/year` | Personen; Personen pro Jahr |
  | `t/year` | Tonnen pro Jahr |
  | `km3/year` | Kubikkilometer pro Jahr (Wasser) |
  | `EJ/year` | Exajoule pro Jahr (Energie) |
  | `GtCO2/year`, `ppm`, `K` | Emissionen, Konzentration, Temperaturdifferenz |
  | `USD2017PPP/year` | Geld in konstanten internationalen Dollar von 2017 (Kaufkraftparität) |
  | `points` | Punktwert 0–100 (Lehrmodelle) |
  | `units/year` | erfundene Menge pro Jahr (nur Lehrmodelle) |
  | `flag` | 0 oder 1 (ja/nein) |

- Eine Variable muss eine Einheit aus der Liste nutzen; unbekannte Einheiten sind beim Aufbau der
  Engine ein Fehler.
- Ein Modul gibt für jede gelesene Variable die Einheit an, die es **erwartet**. Weicht sie von der des
  Schreibers ab, scheitert der Aufbau mit einer Meldung, die beide Module nennt. **Keine automatische
  Umrechnung**: Braucht ein Modul eine andere Einheit, rechnet es selbst mit einer dokumentierten
  Formel um.
- **Anteile in der Welt sind Brüche** (0..1). Prozent gibt es nur bei Parametern und in der
  Oberfläche. (Das Wassermodell hält sich schon daran: `water.supply_ratio` hat die Einheit `1`.)
- **Geld** immer in konstanten Preisen, mit dem Basisjahr im Namen der Einheit.

## 4. Kopplung

Was bleibt: Module reden nur über Variablen, ein Schreiber pro Variable, `reads` gegenüber
`reads_previous`, Reihenfolge nach Abhängigkeiten, bei Gleichstand die alphabetische Kennung.

Neu:

### Eingaben statt fehlender Module

Ein Modul kann eine Variable brauchen, die kein Modul des Szenarios schreibt – z. B. ein Nahrungsmodul
ohne Bevölkerungsmodul. Heute ist das ein Fehler. Vorschlag: ein allgemeines **Modul `inputs`**, das
solche Variablen aus einem Datenpaket (historische Reihe, eine UN-Projektion) oder aus Konstanten im
Szenario schreibt:

```toml
[modules.inputs]
"population.total" = { pack = "un_wpp_2024_population", variant = "medium" }
"climate.temperature_anomaly" = { constant = 1.2 }
```

So kann jedes Modul allein laufen und getestet werden, und „was wäre, wenn die Bevölkerung der hohen
UN-Variante folgt“ wird eine Szenario-Änderung statt einer Code-Änderung.

### Rückkopplungen

Schleifen zwischen Modulen (Bevölkerung ↔ Nahrung) laufen immer über `reads_previous` – ein Jahr
Verzögerung, wie Verzögerungen in System Dynamics. Eine Schleife ohne Verzögerung wird abgelehnt (wie
heute).

### Bilanzen

Module mit Beständen und Flüssen (Wasser im Stausee, Bevölkerung) bekommen einen **Bilanztest**:
`Bestand(Ende) = Bestand(Anfang) + Zuflüsse − Abflüsse`, jedes Jahr in den Tests des Moduls geprüft.
So fallen Fehler auf, bei denen die Summen plausibel bleiben, aber Mengen verloren gehen oder entstehen.

### Das Wassermodell

Bleibt ein eigenständiges Lehrmodell mit eigenen Gruppen (Variablen je Kategorie). Es wird nicht an
Regionen gekoppelt; kommt ein echtes Wassermodul, wird es ein neues Modul mit `km3/year` je Region.

## 5. Was sich im Code ändert (wenn das zweite Modul beginnt)

1. `Scenario`: optionaler Abschnitt `[regions]`; Ladeprogramm für Regionensätze aus Datenpaketen (mit
   Meilenstein 4).
2. `VarMeta`: Feld für die Art (Skalar / je Region / je Kategorie); Einheit aus der festen Liste.
3. `Declaration.reads` und `reads_previous`: Variablenkennung **und erwartete Einheit**.
4. `Context::regions()`.
5. Modul `inputs` (zuerst Konstanten, Datenpakete mit dem Ladeprogramm).
6. Wassermodul: Seine Einheiten sind heute freier Text (`water units/year`, `1`, `points (0-100)`,
   `0/1`). Sie werden Listeneinträge (`units/year` für erfundene Lehrmengen, `1`, `points`, `flag`).
   Nur die Einheitenbeschriftung in der Ausgabe ändert sich; die Zahlen bleiben bitgleich
   (Golden-Tests).

Jeder Schritt bekommt eigene Tests; ein Szenario, das heute läuft, läuft danach unverändert.

## Entscheidungen für den Inhaber

1. **Regionen für das erste echte Modul (Bevölkerung):** zuerst etwa 8 Weltregionen (schnell,
   übersichtlich, auch im Browser), Länder später – oder von Anfang an Länder (etwa 240, mehr
   Datenarbeit und größere Ausgabe)? *Vorschlag: zuerst Weltregionen.*
2. **Einheiten geprüft, nicht umgerechnet** – einverstanden?
3. **Nur eine Dimension** (mehrere Variablen statt Tabellen Region × Alter) – einverstanden?
4. **Heutige Grenzen** für alle Jahre – einverstanden?
5. **Modul `inputs`** für Variablen ohne schreibendes Modul – einverstanden?
