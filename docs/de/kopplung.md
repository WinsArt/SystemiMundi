# Regionen, Einheiten und Kopplung (Entwurf)

*Übersetzung. Maßgeblich ist die englische Fassung: [coupling.md](../coupling.md)*

**Stand: entschieden (4. Dez. 2026).** Laut `PLAN.md` vor dem zweiten Modul nötig. Alle fünf
Entscheidungen am Ende sind getroffen; Abschnitt 5 nennt die Umsetzungsschritte.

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
- Der Rückwärtstest startet mit Daten vom Ende 1990 (Anfangszustand) und rechnet ab 1991
  (`start_year = 1991`; das Startjahr ist das erste gerechnete Jahr, [rueckwaertstest.md](rueckwaertstest.md)).

## 2. Regionen

### Ein Regionensatz pro Szenario

```toml
[regions]
set = "countries"                # heutige Länder, etwa 240 (Entscheidung 4. Dez. 2026)
# oder eine Auswahl für ein kleineres Szenario:
# ids = ["DEU", "FRA", "POL"]
```

**Entschieden (4. Dez. 2026): von Anfang an Länder.** Gerechnet wird in den heutigen Ländern und
Gebieten, wie UN WPP sie führt (etwa 240), mit ISO-3166-1-alpha-3-Kennungen (`DEU`, `IND`, `SSD`).
Weltregionen gibt es nur, um Ergebnisse *anzuzeigen* und *zusammenzufassen*, nicht als Recheneinheiten.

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
- Weltregionen (Kontinente, UN-Regionen) sind Zusammenfassungen für die Anzeige: Ein Zuordnungspaket
  ordnet jedes Land einer Region zu, und die Ausgabe summiert in Länderreihenfolge. Module rechnen
  immer je Land.
- Daten, die es nur für größere Gebiete gibt (manche FAOSTAT- oder Energiereihen), werden nach einem
  dokumentierten Schlüssel (z. B. nach Bevölkerung) auf Länder verteilt; solche Werte tragen einen
  Hinweis im Annahmenregister.

### Grenzen: heutige Einheiten, historische Staaten darüber

**Entschieden (4. Dez. 2026): wo möglich die Grenzen der jeweiligen Zeit zeigen; wo nicht, darauf
hinweisen, dass Ergebnisse wegen der Datenlage abweichen können.**

Der Haken: Fast alle Statistiken (UN WPP, Weltbank) erscheinen für die **heutigen** Länder, auch für
vergangene Jahre – die Sowjetunion steht 1990 als ihre 15 Nachfolgestaaten da. In historischen
Staaten zu rechnen hieße also, für sie keine Daten zu haben. Vorschlag, in zwei Ebenen:

1. **Rechnen:** immer in heutigen Ländern (feste Kennungen, Daten für jedes Jahr vorhanden).
2. **Anzeigen und Zusammenfassen:** Ein Datenpaket `historical_states` sagt für jedes Jahr, welche
   Staaten es gab und aus welchen heutigen Einheiten sie bestanden. Die Ergebnisse werden zu den
   Staaten des gewählten Jahres zusammengefasst, und die Liste der Änderungen wird gezeigt:

   ```toml
   [[state]]
   id = "SUN"                       # Sowjetunion
   name = "Soviet Union"
   from = 1922
   to = 1990                        # letztes Jahr, an dessen Ende sie bestand (aufgelöst 26. Dez. 1991)
   members = ["RUS", "UKR", "BLR", "KAZ", "UZB", "TKM", "KGZ", "TJK", "GEO", "ARM", "AZE",
              "MDA", "LTU", "LVA", "EST"]
   exact = true                     # der Staat ist genau die Summe der heutigen Einheiten

   [[state]]
   id = "DDR"                       # DDR
   name = "German Democratic Republic"
   from = 1949
   to = 1989                        # Wiedervereinigung 3. Okt. 1990, Ende 1990 also nicht mehr vorhanden
   members = ["DEU"]                # Teil von DEU – die Daten trennen das nicht
   exact = false
   note = "Data for present-day Germany; East and West Germany are not separated before 1991."
   ```

   - `exact = true`: Der historische Staat ist genau eine Summe heutiger Einheiten – die angezeigten
     Werte sind so gut wie die Daten (Sowjetunion, Jugoslawien, Tschechoslowakei, Sudan vor 2011,
     Serbien und Montenegro …).
   - `exact = false`: Der historische Staat ist nur *Teil* einer heutigen Einheit (DDR/BRD,
     Nord-/Südjemen vor Mai 1990 – nach der Jahresende-Regel enden beide 1989, vor dem Beginn der
     Tabelle 1990) oder Grenzen
     haben sich innerhalb von Ländern verschoben. Seite und Ausgabe zeigen dann den Hinweis:
     *„Die Ergebnisse für diesen Staat können abweichen, weil die Daten nur für heutige Grenzen
     vorliegen.“*
   - Wechsel während eines Jahres (Wiedervereinigung im Oktober): Das Jahr zählt für den Staat, der
     am Jahresende bestand, wie bei Beständen am Jahresende (Abschnitt 1).

Seit 1990 ist die Liste der Änderungen kurz und gut belegt (z. B. Deutschland 1990, Jemen 1990,
Sowjetunion 1991, Jugoslawien ab 1991, Tschechoslowakei 1993, Eritrea 1993, Osttimor 2002, Montenegro
2006, Kosovo 2008, Südsudan 2011). Die Zugehörigkeitstabelle (welcher Staat bestand von wann bis wann
aus welchen heutigen Ländern) hält gut belegte historische Tatsachen fest; das Projekt schreibt sie
selbst, mit Quelle je Eintrag, unter CC BY 4.0 wie die übrige Doku – damit ist sie in beiden
Lizenzprofilen nutzbar. Umstrittene Gebiete (z. B. Kosovo, Westsahara, Taiwan) folgen der
Datenquelle und werden so gekennzeichnet; das Projekt bezieht keine Stellung.
(Die UN-Daten führen Kosovo, Taiwan, Westsahara und Palästina als eigene Einheiten, siehe
`data/countries/README.md`.)

**Gezeichnete Karten** (Umrisse auf einer Karte) sind ein eigenes, späteres Thema der Oberfläche. Sie
brauchen Geometriedaten mit eigener Lizenz:

| Daten | Inhalt | Lizenz | Profil |
|---|---|---|---|
| CShapes 2.0 (ETH Zürich) | Grenzen und Hauptstädte von Staaten und abhängigen Gebieten 1886–2019, jährliche Änderungen | **CC BY-NC-SA 4.0** (am 4. Dez. 2026 auf der offiziellen Seite geprüft) | nur `open` |
| Natural Earth | heutige Umrisse | gemeinfrei | `open` und `commercial` |

CShapes passt sehr gut zum Wunsch „Grenzen der damaligen Zeit“, ist aber **NonCommercial** und
**ShareAlike** ([daten.md](daten.md)):
- Nutzbar im Profil `open` (Schule, Forschung, die freie Webseite), mit Namensnennung: Schvitz,
  Rüegger, Girardin, Cederman, Weidmann, Gleditsch (2022), *Mapping The International System,
  1886–2017: The CShapes 2.0 Dataset*, Journal of Conflict Resolution 66(1): 144–61.
- Nie im Profil `commercial` (z. B. ein verkauftes Spiel). Dort sind Natural Earth mit heutigen
  Umrissen und der Hinweis auf Abweichungen die Alternative.
- ShareAlike: Alles, was aus CShapes abgeleitet wird (vereinfachte Umrisse für den Browser,
  Ausschnitte), muss unter derselben Lizenz veröffentlicht werden und liegt in einem eigenen
  Datenpaket, getrennt von unseren CC-BY-Dateien.
- Die Rechnung hängt nie von NC-Daten ab: Die Engine rechnet in heutigen Einheiten. Für die Karte vor
  1990 ergänzt das Paket `cshapes_2_0` die Umrisse und eine erzeugte Zuordnung (heutige Einheiten über
  Überlappung, nicht von Hand geprüft); sie dient nur der Darstellung und steht ebenfalls unter NC-SA.
  Umgesetzt am 5. Dez. 2026 (`systemimundi_core::borders`, de/web.md).

Das ist eine Lesart der Lizenzbedingungen, keine rechtliche Prüfung.

## 3. Einheiten

Verwechselte Einheiten sind eine klassische Quelle stiller Fehler. Vorschlag: **geprüft, nie
umgerechnet.**

- Eine kleine feste Liste von Einheiten im Kern (`units.rs`), jede mit einfacher Erklärung, z. B.

  | Einheit | Bedeutung |
  |---|---|
  | `1` | dimensionsloser Anteil (0,25 = 25 %) |
  | `%` | Prozent eines Ganzen (25 = ein Viertel), für Anteile wie veröffentlicht (z. B. Weltbank) |
  | `people`, `people/year` | Personen; Personen pro Jahr |
  | `children/woman` | Kinder je Frau (zusammengefasste Geburtenziffer) |
  | `per1000/year` | Personen pro 1000 Personen und Jahr (Raten wie Geburten pro 1000) |
  | `t` | Tonnen (ein Bestand, z. B. Getreide im Lager) |
  | `ha` | Hektar (Landfläche, z. B. mit Getreide abgeerntet) |
  | `t/ha` | Tonnen pro Hektar (Ernteertrag) |
  | `t/year` | Tonnen pro Jahr |
  | `kg/people/year` | Kilogramm pro Person und Jahr (z. B. Getreide je Person) |
  | `kcal/people/day` | Kilokalorien pro Person und Tag (Nahrungsenergie) |
  | `km3` | Kubikkilometer (ein Wasserbestand, z. B. ein Stausee) |
  | `km3/year` | Kubikkilometer pro Jahr (Wasser) |
  | `EJ/year` | Exajoule pro Jahr (Energie) |
  | `GtCO2/year`, `ppm`, `K` | Emissionen, Konzentration, Temperaturdifferenz |
  | `USD2017PPP/year` | Geld in konstanten internationalen Dollar von 2017 (Kaufkraftparität) |
  | `tCO2/year`, `tCO2/people/year` | CO₂-Ausstoß eines Landes, je Person |
  | `tCH4/year`, `tN2O/year` | Methan- und Lachgas-Ausstoß eines Landes |
  | `tCH4/year/year` | Änderung des Methan-Ausstoßes von einem Jahr zum nächsten (für GWP*) |
  | `%/year`, `t/ha/year`, `tCO2/year/year` und andere Einheiten pro Jahr | Trends: Änderung pro Jahr (Ersatzwerte von `world_estimates`) |
  | `USD2021PPP/year`, `USD2021PPP/people/year` | BIP in konstanten internationalen Dollar von 2021 (Kaufkraftparität), je Person |
  | `tCO2/USD2021PPP` | CO₂ je Dollar BIP (Kohlenstoffintensität) |
  | `MJ/USD2021PPP` | Energie je Dollar BIP (Energieintensität) |
  | `tCO2/TJ` | CO₂ je Energieeinheit (Kohlenstoffintensität der Energie) |
  | `GJ/people/year` | Energie je Person |
  | `m`, `m/year` | Meter, Meter pro Jahr (Anstieg des Meeresspiegels) |
  | `1/year` | Anteil je Jahr (Wachstums- oder Abschreibungsrate) |
  | `year` | Jahre (z. B. Kapital je BIP, Lebenserwartung) |
  | `per1000births` | Sterbefälle je 1000 Lebendgeburten (Kindersterblichkeit unter 5 Jahren) |
  | `USD2021PPP/people/day` | internationale Dollar von 2021 je Person und Tag (Einkommen oder Konsum der Haushalte, Weltbank PIP) |
  | `USD2021` | konstante US-Dollar von 2021 zu nationalen Preisen (z. B. Kapitalstock) |
  | `USD2021/year` | konstante US-Dollar von 2021 zu nationalen Preisen je Jahr (z. B. BIP für Wachstumsraten) |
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
Seit 5. Dez. 2026 kann eine Modelldatei eine Gruppe davon mit Namen lesen (`element = "Agriculture"`),
und das Getreidemodell eines Landes liest das Wasser, das die Landwirtschaft bekommt
([wasser_ernte.md](wasser_ernte.md)).

## 5. Was sich im Code ändert (wenn das zweite Modul beginnt)

1. `Scenario`: optionaler Abschnitt `[regions]`; Ladeprogramm für die Länderliste und das Paket
   `historical_states` (mit Meilenstein 4).
2. `VarMeta`: Feld für die Art (Skalar / je Region / je Kategorie); Einheit aus der festen Liste.
3. `Declaration.reads` und `reads_previous`: Variablenkennung **und erwartete Einheit**.
4. `Context::regions()`.
5. Modul `inputs` (zuerst Konstanten, Datenpakete mit dem Ladeprogramm).
6. Wassermodul: Seine Einheiten sind heute freier Text (`water units/year`, `1`, `points (0-100)`,
   `0/1`). Sie werden Listeneinträge (`units/year` für erfundene Lehrmengen, `1`, `points`, `flag`).
   Nur die Einheitenbeschriftung in der Ausgabe ändert sich; die Zahlen bleiben bitgleich
   (Golden-Tests).

Jeder Schritt bekommt eigene Tests; ein Szenario, das heute läuft, läuft danach unverändert.

**Erledigt (4. Dez. 2026):** Schritte 2, 3, 4 und 6; Schritt 1 für ausdrückliche `ids`
(Regionensätze aus Datenpaketen folgen mit dem Ladeprogramm); Schritt 5 für Konstanten (`value`,
`per_region`; `pack` folgt mit dem Ladeprogramm). Beispiel: `scenarios/inputs_example.toml`.
Wasser-Ergebnisse unverändert und bitgleich.

**Erledigt (4. Dez. 2026, Datenlader):** Schritt 1 für Regionen-Sets aus Datenpaketen
(`[regions] set = "..."`, gelesen aus `regions.csv` dieses Pakets); Lizenzprofile
(`profile = "commercial"` verweigert NC-Pakete); das Paket `data/historical_states` mit seinen Prüfungen
(`crates/core/src/history.rs`, Jahresende-Regel; Einträge am 5. Dez. 2026 an den Gleditsch-Ward-Daten in CShapes 2.0 geprüft).
die Pakete `countries` (237 Einheiten der UN WPP 2024) und `un_wpp_2024_population`; `pack =`/`series =`
im Modul `inputs`, das Daten über `Context::data` liest. Damit sind alle Schritte dieses Abschnitts erledigt.

## Entscheidungen für den Inhaber

1. ✅ **Von Anfang an Länder** (etwa 240), entschieden am 4. Dez. 2026.
2. ✅ **Einheiten geprüft, nicht umgerechnet** – zugestimmt am 4. Dez. 2026.
3. ✅ **Nur eine Dimension** (mehrere Variablen statt Tabellen Region × Alter) – entschieden am
   4. Dez. 2026 (Variante A).
4. ✅ **Grenzen der jeweiligen Zeit, wo möglich**, mit Hinweisen, wo die Daten das nicht erlauben –
   entschieden am 4. Dez. 2026 (zwei Ebenen wie oben beschrieben).
5. ✅ **Modul `inputs`** für Variablen ohne schreibendes Modul – zugestimmt am 4. Dez. 2026.
