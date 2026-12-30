# Browserfassung (Meilenstein 2)

*Übersetzung. Maßgeblich ist die englische Fassung: [web.md](../web.md)*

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
| `sweep_water(szenario, änderungen, parameter, schritte, läufe, kennzahl, gleichstand)` | Rangfolge der Regeln über den Bereich einer Annahme ([sensitivitaet.md](sensitivitaet.md)) | `sweep --format json` |
| `run_with_data(szenario, änderungen, pakete)` | ganzer Lauf mit Datenpaketen (JSON) | `--data data run --format json` |
| `backtest(szenario, änderungen, pakete)` | Lauf und Vergleich mit beobachteten Werten ([rueckwaertstest.md](rueckwaertstest.md)) | `--data data backtest --format json` |
| `data_table(pakete, paket, datei)` | eine CSV-Datei eines Pakets als `{header, rows}` | – |
| `historical_states(pakete)` | die geprüfte Tabelle der historischen Staaten | – |
| `load_packs(pakete)` | behält die Pakete in der Engine (ersetzt vorher behaltene); gibt ihre Anzahl zurück | – |
| `add_packs(pakete)` | fügt Pakete zu den behaltenen hinzu (ein schon behaltenes ist ein Fehler); gibt die Gesamtzahl zurück | – |
| `load_models(modelle)` | behält die Modelldateien aus `models/` (JSON `{Name: Text}`), die Szenarien einbinden ([modelldateien.md](modelldateien.md)); alle Funktionen nutzen sie; gibt ihre Anzahl zurück | `--models models` |
| `run_loaded`, `assumptions_loaded`, `backtest_loaded`, `data_table_loaded`, `historical_states_loaded`, `historical_sums_loaded`, `borders_sums_loaded` | dasselbe wie die Funktionen oben, mit den Paketen aus `load_packs` (ohne das Argument `pakete`) | wie oben |

`pakete` ist ein JSON-Text `{ "<paket-id>": { "<dateiname>": "<text>" } }` mit den Dateien aus `data/`.
`web/packs.mjs` liest sie genau wie die Kommandozeile; der Bau legt sie in die Seite (auf der Website
daneben), und beide Seiten bauen den Katalog mit derselben Funktion (`Catalog::from_texts`).

Die Seite gibt der Engine die Pakete eines Themas mit `add_packs`, wenn das Thema geöffnet wird, und ruft
danach nur die Funktionen `*_loaded`. So werden die Pakettexte nicht für jede Rechnung neu kopiert und
gelesen. Einzeln hinzugefügte Pakete ergeben dieselben Ergebnisse wie alle auf einmal (Test
`added_packs_give_the_same_text` in `crates/wasm`): Ein Lauf liest nur die Pakete, die sein Szenario nennt. Ein Paket behält jede CSV-Datei
und Zeitreihe, die es einmal gelesen hat; behalten wird genau, was das Lesen ergibt. `check.mjs`
vergleicht beide Arten mit der Kommandozeile (z. B. „Was wäre wenn“ der Altersgruppen ab 2024: vorher
499 ms, mit geladenen Paketen 119 ms; der Rückwärtstest: vorher 432 ms, jetzt 34 ms).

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

Der 3D-Globus braucht three.js und esbuild aus `web/package-lock.json`: einmal `npm ci` in `web/`, bevor
`node web/build.mjs` läuft ([globus.md](globus.md)).

## Prüfung: Terminal und Browser rechnen gleich

`crates/wasm/check.mjs` führt die WebAssembly-Fassung in Node.js aus (gleiche WebAssembly-Maschine
wie Chrome) und vergleicht sie mit dem Terminalprogramm – Zeichen für Zeichen:

- 100 ganze Läufe (Startwerte 1–25, alle vier Regeln)
- geänderte Annahmen bis an die Bereichsgrenzen, je mit Lauf, Regelvergleich und Annahmenliste
- Sensitivitäts-Durchläufe: alle drei Kennzahlen, ein ganzzahliger Parameter, verschiedene
  Gleichstandsgrenzen, mit Änderungen
- die Sollwerte des JavaScript-Prototyps (`reference/referenz.json`), Bit für Bit
- fehlerhafte Eingaben müssen als Fehlermeldung ankommen

```
cargo build -p systemimundi-cli --release
cargo build -p systemimundi-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target nodejs --out-dir target/wasm-check target/wasm32-unknown-unknown/release/systemimundi_wasm.wasm
node crates/wasm/check.mjs target/release/systemimundi target/wasm-check
```

Die CI führt diese Prüfung bei jedem Push unter Linux und Windows aus.

## Die Webseite

```
node web/build.mjs
```

baut alles (Engine, Glue-Code) und schreibt die Seite zweimal aus denselben Quellen:

- **Die Offline-Datei** `target/web/systemimundi.html` (ca. 20 MB): alles in einer Datei – Engine,
  Szenarien, Datenpakete, Gestaltung, Programm. Sie öffnet sich per Doppelklick, braucht keinen Server und
  kein Internet und lässt sich für Schulrechner auf einen USB-Stick kopieren.
- **Die Website** `target/web/site/`: `index.html` (ca. 0,6 MB: Skripte, Texte, Szenarien, Modelldateien),
  die Engine `engine.<hash>.wasm` (ca. 1,9 MB) und jedes Datenpaket als `packs/<id>.<hash>.json`, dazu die
  Offline-Datei zum Herunterladen. Der Hash im Dateinamen ist ein Teil des SHA-256 des Inhalts; so mischt
  ein Browser nie ein altes zwischengespeichertes Paket mit einer neuen Seite. GitHub Pages veröffentlicht
  diesen Ordner (`.github/workflows/pages.yml`).

### Themen und Laden

Die Seite beginnt mit einer Startseite und hat je Thema einen Teil: *Sharing water* (das Lehrmodell),
*Population*, *Food*, *Climate and environment*, *Economy and society*, *Conflicts and governance*. Die
Adresse nennt das offene Thema (`#/food`), so funktionieren Links und der Zurück-Knopf. `web/topics.js`
lädt: Ein Thema holt seine Datenpakete und rechnet seine Modelle **erst, wenn es zum ersten Mal geöffnet
wird**; die Startseite braucht beides nicht. Auf der Website wird die Engine sofort im Hintergrund geholt,
die Pakete eines Themas beim Öffnen (ca. 1 s für die größeren Themen); in der Offline-Datei stecken die
Pakete schon drin, nur die Rechnungen warten auf das Thema. Beide Fassungen laufen mit denselben Skripten
und geben der Engine dieselben Texte; die Ergebnisse hängen also nicht von der Fassung ab.

Welche Pakete ein Thema braucht, ermittelt `web/build.mjs`: die Pakete, die seine Szenarien nennen (auch in
den eingebundenen Modelldateien), die Pakete, die seine Skripte direkt lesen (`TOPIC_SCRIPT_PACKS`), und für
jedes Thema mit Ländern die Länderliste und die UN-Bevölkerung. Ein neues Szenario braucht dort einen Platz
in `TOPIC_SCENARIOS`; der Bau meldet Pakete, die kein Thema nutzt.

Eine Länderwahl gilt für die ganze Seite: Die Teile mit eigener Liste (Getreide, Ernährungsbilanz, Klima)
und die Liste oben in *Population*, *Economy and society* und *Conflicts and governance* folgen einander,
wo es das Land in beiden gibt.

### Aussehen und Bedienung (Stil B, 9. Dez. 2026)

Der Inhaber hat aus zwei Entwürfen Stil B („Dashboard“) gewählt. Dunkel, wo das System dunkel ist, sonst hell;
das Einstellungsmenü (Zahnrad oben rechts) kann hell oder dunkel festlegen und enthält die Ansicht
Einsteiger/Experte, die Version der Engine und den Link zum Quellcode. Beides wird nur beim Ändern im Speicher
des Browsers abgelegt.

- **Kopfzeile:** die Themen mit je einem Icon und einer Farbe; schmalere Bildschirme zeigen nur die Icons (der
  Name bleibt für Screenreader und als Tooltip); auf dem Handy sind die Themen eine Tab-Leiste unten.
- **Startseite:** eine kurze Einleitung, vier Weltzahlen, Kacheln für die Themen und Fragen zum Ausprobieren.
  Die Weltzahlen (Menschen, CO₂ und Erwärmung, Meeresspiegel, Geflüchtete im Ausland) rechnet die Engine mit
  den Paketen der Fassung, während `web/build.mjs` läuft (eine Node-Fassung derselben Engine, `target/web-node`);
  eine Zahl, deren Pakete eine Fassung weglässt, erscheint nicht.
- **Kopf eines Themas:** Icon, Name, eine Zeile, die Ländersuche (ein Textfeld mit den Namen der Liste; die
  Liste selbst bleibt für die Skripte) und „Copy a link to these settings“.
- **Teile:** unter dem Kopf eine Reihe Pillen, eine je Überschrift des Themas; der sichtbare Teil ist markiert.
  Die Reihe bleibt direkt unter dem Seitenkopf, dessen Höhe gemessen wird (`--head-h`); so verdeckt große
  Schrift auf Handys sie nicht. Pillen, die nicht passen, lassen sich seitlich schieben, der rechte Rand blendet aus.
- **Links mit Einstellungen:** Die Adresse kann das Land und die Regler enthalten, die vom Standard abweichen,
  z. B. `#/population?country=NGA&births=0.8` (bei *Population* die Kurznamen `births`, `deaths`, `migration`)
  oder `#/food?country=NGA&food_birth_rate_factor=0.8` (andere Regler: ihr Elementname ohne `r_`). Ein Regler,
  den die Adresse nicht nennt, geht auf seinen Standard zurück. Die Regler von *Sharing water* gehören nicht
  dazu (sie hängen vom Ort und der Regel ab). Die Fragen der Startseite sind solche Links; „Copy a link“ macht
  einen aus dem, was gerade zu sehen ist. Nichts davon wird irgendwohin gesendet.
- **Gemeinsame Einstellungen** (29. Dez. 2026, `web/levers.js`): Dieselbe Annahme hatte in mehreren Teilen
  einen Regler, ohne dass diese voneinander wussten (Geburten viermal, Produktivität viermal). Jetzt sind 15
  Einstellungen gemeinsam: Ein Regler bewegt die anderen mit, in anderen Themen beim Öffnen. Ein Zeichen am
  Regler sagt das, und eine Zeile über den Themen nennt die geänderten Einstellungen mit einem Knopf zum
  Zurücksetzen. Ein Regler mit kleinerem Bereich bleibt an seinem Ende stehen und ändert die Einstellung nicht.
  Jeder Teil rechnet weiter sein eigenes Szenario; Ergebnisse fließen nicht von einem Teil in den anderen. Eine
  Adresse mit Einstellungen setzt zurück, was sie nicht nennt; ein Themen-Link ohne Einstellungen behält alles.
- **Rechnen im Hintergrund** (29. Dez. 2026, `web/background.js`): Die Läufe der Regler rechnen in einem Web
  Worker mit derselben Engine, denselben Modelldateien und Paketen; die Seite bleibt bedienbar. Während ein Lauf
  rechnet, wird je Teil nur die neueste weitere Anfrage behalten. Ohne Worker rechnet die Engine der Seite. Der
  erste Lauf eines Themas, der Rückwärtstest der Ernte und das Wasser-Thema nutzen weiter die Engine der Seite.
- **Bevölkerung als Vorlage:** Kennzahlen (1950, 2023, UN 2100, das Modell mit deinen Faktoren), die Regler
  „Was wäre wenn“ neben dem Diagramm, die Differenz zur UN-Projektion als farbige Fläche und der Wert eines
  Jahres am Zeiger; die Rechnung erklärt unter „How is this calculated?“.
- **Alle Themen folgen ihr:** Jeder „Was wäre wenn“-Teil zeigt Kennzahlen (erstes Jahr, letztes Jahr mit den
  Standardwerten, letztes Jahr mit deinen Einstellungen, grün oder rot, wo mehr oder weniger klar besser ist)
  und ein Diagramm einer Größe des gewählten Landes, Standardwerte gegen deine Einstellungen, die Differenz als
  Fläche; die Regler stehen daneben. Klima und Ernährung haben Kennzahlen für die Welt und das gewählte Land,
  *Sharing water* für den gezeigten Lauf. Die Seite zeichnet nur, was die Engine gerechnet hat.

**Rückmeldung:** Jedes Thema endet mit einem Link, um auf GitHub eine Diskussion zu beginnen
(Discussions, Kategorie *General*, Titel mit dem Thema vorbelegt); die Startseite verlinkt alle
Diskussionen. Es sind einfache Links: Die Seite lädt nichts von GitHub, erst ein Klick verlässt sie.

| Datei | Inhalt |
|---|---|
| `web/index.html` | Seitengerüst |
| `web/i18n.js` | alle Texte (derzeit nur Englisch) |
| `web/style.css` | Gestaltung, heller und dunkler Modus, Handy-Ansicht |
| `web/core.js` | gemeinsame Helfer: Engine-Aufrufe, Texte, Zahlenformate, Speicher des Browsers |
| `web/background.js` | Läufe der Regler in einer zweiten Kopie der Engine in einem Web Worker |
| `web/levers.js` | Einstellungen, die mehrere Teile und Themen teilen |
| `web/water.js` | Wassermodell: Regeln, Regler, ein Lauf, Vergleich, Empfindlichkeit, Terminalbefehl |
| `web/place.js` | „Whose water?“: Wassersektoren eines echten Landes |
| `web/harvest.js` | Wasser und Ernte: das Getreidemodell zusammen mit dem Wassermodell |
| `web/population.js` | Bevölkerung: Länder, Altersgruppen, Backtest, Geschichte |
| `web/map.js` | Weltkarte |
| `web/food.js` | Nahrung: Getreide und der Modell-Editor |
| `web/balance.js` | Ernährungsbilanz: Ist genug zu essen da? |
| `web/climate.js` | Klima: CO₂ je Land mit der Kaya-Identität |
| `web/world.js` | Thema *World*: was der Globus zeigt, Jahre, Zahlen eines Landes ([globus.md](globus.md)) |
| `web/missions.js` | drei Missionen mit dem Weltmodell ([missionen.md](missionen.md)) |
| `web/globe/globe.mjs` | der 3D-Globus (three.js), als eigenes Skript gebündelt |
| `web/topics.js` | Themen: Startseite, Navigation, Engine und Pakete je Thema laden, Rückmelde-Links |
| `web/main.js` | `start()`: zeigt das Thema der Adresse, startet die Engine und verbindet die Knöpfe (läuft zuletzt) |
| `web/types.d.ts` | Typen des Engine-JSON und der Werte aus dem Build (nur für die Typprüfung) |
| `web/build.mjs` | baut die Engine, die Offline-Datei und die Website; ermittelt die Pakete jedes Themas |

Die Skripte der Seite rechnen selbst nichts. Es sind schlichte Skripte mit einem gemeinsamen globalen
Bereich, keine ES-Module mit `import`: Eine Seite, die über `file://` geöffnet wird, kann keine Module
aus anderen Dateien laden. Der Build setzt jedes als eigenes `<script>` in die Seite, in der
Reihenfolge von `index.html` (core, background, levers, water, place, harvest, population, map, food, balance, climate, coupled, world, missions, webmcp, topics, main); ein neues Skript braucht an
beiden Stellen eine Zeile und eine in `web/tsconfig.json`.

**Typprüfung:** Die Skripte tragen JSDoc-Kommentare (`@param`, `@type`, ...), die TypeScript prüft,
ohne dass etwas zu TypeScript wird und ohne die Seite zu ändern. Es findet zum Beispiel einen falsch
geschriebenen Feldnamen des Engine-JSON. Im Ordner `web/`:

```
npm ci
npm run typecheck
```

`npm run typecheck` ruft `tsc -p .` mit `web/tsconfig.json` auf (`checkJs`, `strict` außer
`strictNullChecks`, `noEmit`) und muss ohne Fehler durchlaufen; die CI prüft es ebenfalls. Die
Abhängigkeiten stehen mit fester Version in `web/package.json` und `web/package-lock.json`: `typescript`
(Apache-2.0) und `esbuild` (MIT) sind Werkzeuge, nichts davon kommt in die Seite; `three` (MIT) kommt mit seinem
Lizenztext in das Skript des Globus. `deny.toml` deckt nur
Rust-Crates ab, npm-Abhängigkeiten werden daher von Hand geprüft: nur solche mit Lizenzen aus
`deny.toml`. Ändert sich das Engine-JSON, auch `web/types.d.ts` anpassen.

**Sprachen:** Die Seite ist derzeit **nur auf Englisch** (Entscheidung des Inhabers, 4. Dez. 2026). Alle
Texte stehen in `web/i18n.js`; weitere Sprachen lassen sich später ergänzen (Tabelle neben `en` mit
denselben Schlüsseln plus Sprachmenü). Eine deutsche Fassung gab es bereits (Commit e53fa03), sie lässt
sich aus der Git-Historie zurückholen.

**Schule und Datenschutz:** Die Seite lädt nichts von anderen Seiten (keine Schriften, kein CDN, keine
Statistik) und setzt keine Cookies. Eine Content-Security-Policy im Kopf der Seite verbietet dem Browser jede
Verbindung nach außen: Die Offline-Datei erlaubt gar keine, die Website nur ihre eigenen Dateien
(`connect-src 'self'`, für Engine und Pakete). Die GitHub-Links (Quellcode, Diskussionen) sind einfache Links. Die Ansicht (Einsteiger/Experte) wird **nur gespeichert, wenn jemand sie umstellt**, nie beim
Laden; selbst gewählte Oberflächen-Einstellungen brauchen keine Einwilligung, daher gibt es keinen
Cookie-Banner. Die Seite hat derzeit keinen Datenschutzhinweis (Entscheidung des Inhabers, 4. Dez. 2026);
ein Entwurf liegt in der Git-Historie (Commit 299ca25).

**Einsteigeransicht:** Regel wählen, zwei Annahmen (Wasser im Mittel, Dürrejahre), ein Verlauf im
Detail, Vergleich aller Regeln, Fragen zum Nachdenken.

**Wetterverlauf (beide Ansichten):** Der Verlauf im Detail gehört zu einer *Wetter-Nummer* (dem
Startwert). Sie lässt sich eintippen, mit ◀ ▶ weiterschalten oder mit *Random weather* auslosen
(Nummern 1–9999; die Seite wählt nur die Nummer, der Verlauf bleibt damit nachrechenbar). Unter dem
Verlauf beschreibt ein Satz sein Wetter – kleinste, größte und mittlere Wassermenge pro Jahr, ihr
Anteil am Gesamtbedarf der Gruppen, die Zahl der Jahre mit weniger Wasser, das trockenste Jahr – und
ein Balken pro Jahr zeigt das Wasser gegenüber dem Gesamtbedarf. Alles stammt aus der Engine-Ausgabe
`water.supply`; die Seite fügt dem Modell nichts hinzu. Ob ein Jahr im Sinne des Modells ein
*Dürrejahr* war, gibt die Engine noch nicht aus, deshalb behauptet die Seite das nicht.

**Expertenansicht:** alle Annahmen mit Standardwert, Bereich und Quelle (direkt aus der Engine),
Dauer, Anzahl der Verläufe, Gruppen (Anteil, Bedarf). Dazu:
- der passende **Terminal-Befehl** – er liefert Zeichen für Zeichen dasselbe Ergebnis
- **Ergebnis als JSON speichern** – gleiche Bytes wie `systemimundi run --out datei.json`
- **Selbsttest** – prüft im jeweiligen Browser die Sollwerte aus `reference/referenz.json` Bit für Bit
- **Sensitivität** – variiert eine Annahme über ihren Bereich (21 Schritte, 500 Läufe,
  Gleichstandsgrenze 0,1) und zeigt je Wert die Rangfolge der Regeln, die Überholungen und den
  passenden `sweep`-Befehl ([sensitivitaet.md](sensitivitaet.md)); dauert etwa eine halbe Sekunde

Neue Annahmen eines Moduls erscheinen automatisch; für einen deutschen Namen einen Eintrag in
`param` in `web/i18n.js` ergänzen.

**Geprüft (4. Dez. 2026)** im Chromium-Browser des Entwicklungsrechners: Selbsttest 12/12 bitgleich;
Lauf und Regelvergleich mit geänderten Annahmen haben denselben SHA-256-Hash wie die Ausgabe des
angezeigten Terminal-Befehls; Handybreite 375 px ohne seitliches Scrollen; heller und dunkler Modus. **Erneut am 6. Dez. 2026** bei
375 px mit gewähltem echten Land: Die Länderliste war breiter als der Bildschirm (behoben); Beschriftungen
der Diagramme waren etwa 5 px hoch und sind jetzt auf Bildschirmen bis 520 px 16 Einheiten groß (etwa
9 px), ohne dass sich Beschriftungen überlappen oder ihren Abschnitt verlassen.

**Firefox (4. Dez. 2026):** Firefox 161 (Windows, ohne Fenster, gesteuert über WebDriver BiDi):
Selbsttest 12/12 bitgleich; ein Lauf (Wetter-Nummer 1971), ein Regelvergleich (mean 60, 100 Läufe) und
ein Sensitivitäts-Durchlauf (mean, peace, 21 Schritte, 500 Läufe) haben denselben SHA-256-Hash wie die
Terminal-Ausgabe.

**Barrierefreiheit, geprüft ohne Screenreader (4. Dez. 2026):** `lang="en"`; Überschriften in
Reihenfolge (h1 → h2 → h3); jedes Bedienelement hat einen Namen (Label, `aria-label` oder Text);
Diagramme sind `role="img"` mit Beschriftung und haben eine Tabelle mit denselben Werten; die
Regelwahl ist eine Radiogruppe mit einem Tab-Stopp und Pfeiltasten; Statustexte (Ergebnis, Selbsttest,
Sensitivität) sind höfliche Live-Regionen, der Wettertext bewusst nicht (er ändert sich bei jeder
Schieberegler-Bewegung); Textkontrast mindestens 7,9 : 1 im dunklen und 5,8 : 1 im hellen Modus; kein
seitliches Scrollen bei 375 px.

### Bevölkerung der Länder der Welt (echte Daten)
Das Thema *Population* zeigt die Bevölkerung jedes Landes und Gebiets von 1950 bis 2100
(UN World Population Prospects 2024, Pakete `countries` und `un_wpp_2024_population`, in die Seite
eingebaut; etwa 1 MB mehr). Man wählt ein Land: Das Diagramm zeigt UN-Schätzungen bis 2023 als
durchgezogene Linie und die mittlere Projektion gestrichelt; Zeigen auf das Diagramm nennt den Wert
eines Jahres; eine Tabelle enthält alle Werte. Unter „Borders of the time“ stehen die historischen
Staaten, zu denen die Einheit seit 1990 gehörte (Paket `historical_states`, Daten an der
Gleditsch-Ward-Liste in CShapes 2.0 geprüft), und der Hinweis der UN zum Gebiet. Darunter steht die Quellenangabe jedes
Pakets, wie die Lizenzen es verlangen. Die Werte rechnet die Engine; die Gleichheitsprüfung vergleicht
diesen Lauf byteweise mit der Kommandozeile.

**Weltkarte.** Unter dem Diagramm färbt eine Karte (Natural Earth 1:50m, Paket `natural_earth_map`,
nur Darstellung) jede Einheit nach ihrer Bevölkerung im gewählten Jahr (1950–2100). Ab 1990 zeigt sie
die Staaten der Zeit: Mitglieder eines historischen Staates erscheinen als eine Fläche ohne
Innengrenzen und werden nach der Summe des Staates gefärbt, die die Engine bildet
(`historical_sums`). Ein Klick wählt das Land. Die Grenzen sind die von Natural Earth (de facto).
Gibraltar und Tokelau haben in diesem Maßstab keinen Umriss. Vor 1990 kommen die Grenzen der Zeit aus
CShapes 2.0 (Paket `cshapes_2_0`, CC BY-NC-SA 4.0, also nicht kommerziell und nur Profil `open`;
Quellenangabe unter der Karte). Die Engine ordnet die heutigen Einheiten den Staaten und abhängigen
Gebieten des Jahres zu und summiert sie (`borders_sums`). Bevölkerungszahlen gibt es nur für heutige
Einheiten; ein Staat, der nur einen Teil davon umfasste (DDR, Nord- und Südvietnam, Nordjemen ...),
erscheint schraffiert als „keine eigenen Daten“, und der Staat, zu dem die Einheit gehört, zeigt sie
ganz (z. B. die BRD ganz Deutschland, als abweichend markiert). Heutige Einheiten außerhalb aller
Einträge des Jahres (viele kleine Inseln, Grönland) behalten ihren heutigen Umriss. Die Zuordnung ist
über Überlappung erzeugt und nicht von Hand geprüft (data/cshapes_2_0/README.md).

`node web/build.mjs --profile commercial` schreibt `target/web/systemimundi-commercial.html` und
`target/web/site-commercial/` ohne nicht kommerzielle Pakete; dort beginnt die Karte 1990, und ein Thema
ohne verbliebene Daten (Ernährung, Klima, Wirtschaft, Konflikte) sagt das, statt leer zu bleiben.

**Altersgruppen.** Ein Diagramm stapelt die Menschen von 0–14, 15–49, 50–64 und 65+ des gewählten
Landes, 1950–2100 (Paket `un_wpp_2024_ages`, gerechnet vom Altersgruppen-Modell mit allen Faktoren 1).
Zeigt man darauf, erscheinen die Anteile eines Jahres und die Zahl der Menschen ab 65 je 100 Menschen
von 15–64.

**History: the year in numbers (historischer Modus).** Ein Jahresregler (1950–2100) zeigt die Raten des
gewählten Landes in diesem Jahr, wie die UN-Daten sie geben: Geburten, Sterbefälle und Wanderung je 1000
Menschen sowie Geburten je 1000 Menschen von 15–49. Die Regler zeigen nur Werte und lassen sich nicht
bewegen; es sind die Werte, die die Faktoren von „What if?“ vervielfachen. Ein Diagramm zeigt die drei
Raten von 1950 bis 2100; ein Klick wählt das Jahr. Die Engine rechnet die Raten (Altersgruppen-Modell
mit allen Faktoren 1, Formeln in [formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md#raten-des-jahres));
die Seite zeigt sie nur an. Jahresregler und Karte teilen sich das Jahr.

**Backtest.** Unter „What if?“ startet ein Knopf den Rückwärtstest ab 1990
([rueckwaertstest.md](rueckwaertstest.md)) mit 5, 10 oder 20 Kalibrierjahren (etwa eine Sekunde) und je
einem Schalter für seine drei Formeln (Sterblichkeit, Wanderung, Geburten). Die
Seite zeigt die Weltbevölkerung 1991–2023 von Modell, UN-Schätzung und naiver Vorhersage, die
Kennzahlen über alle Länder und das Ergebnis für das gewählte Land. Alles rechnet die Engine
(`backtest`); die Expertenansicht zeigt den Befehl.

**What if? (Altersgruppen-Modell).** Drei Schieberegler (Geburten, Sterbefälle, Wanderung, jeweils als
Faktor der UN-Daten) rechnen das Altersgruppen-Modell
([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)) von 2024 bis 2100 für alle Länder. Das
Bevölkerungsdiagramm zeigt zusätzlich die Modelllinie des gewählten Landes, das Altersdiagramm folgt ab
2024 den Faktoren, und eine Zeile nennt die Weltbevölkerung 2100 im Vergleich zur UN-Projektion. Alle
Faktoren 1 ergeben genau die UN-Projektion jeder Altersgruppe. Die Expertenansicht zeigt den passenden
Terminal-Befehl.

**What if? Schooling of young women.** Zwei Schieberegler rechnen `scenarios/education_population.toml`
([bildung.md](bildung.md)) von 2025 bis 2100 für die 200 Länder des Wittgenstein Centre: den Bildungspfad
(−1 stehen geblieben, 0 Mittelweg wie die UN-Vorausschau, +1 schneller) und den Anteil des Unterschieds der
Geburten zwischen den Bildungsstufen, den die Schule verursacht (0–1). Eine Zeile nennt für das gewählte
Land den Anteil der Frauen von 20–39 Jahren mit höherer Sekundarbildung 2050 (und auf dem Mittelweg), die
Änderung der Geburten 2050 und die Menschen 2100 gegenüber dem Mittelweg, dazu die Welt 2100. Die
Expertenansicht zeigt den Terminal-Befehl; die Quellenzeile nennt das Wittgenstein Centre.

**What if? Economy: capital, workers, skills, productivity.** Nur im Bau mit Profil `open` (Paket
`wdi_gdp_2026`, `wdi_research_2026`). Vier Schieberegler rechnen `scenarios/economy_research.toml`
([wirtschaft.md](wirtschaft.md), [forschung.md](forschung.md)) von 2024 bis 2050 für die 140 Länder der Penn
World Table: die Investitionen (0,5–1,5 × die von 2014–2023), ein zusätzliches Wachstum der Produktivität (−2
bis +2 % im Jahr), das Wachstum der Fähigkeiten (0–2 × das von 2014–2023) und die Ausgaben für Forschung und
Entwicklung (0–2 × die von 2014–2023; bei 1 die Zahlen von `economy_growth.toml`). Eine Zeile nennt für das gewählte Land das BIP je Person 2024 und 2050 mit seinem Wachstum je
Jahr, zum Vergleich die Gerade von 2014–2023, wie sich Kapital, Arbeitskräfte, Fähigkeiten und
Produktivität gegenüber 2023 geändert haben, und den FuE-Anteil; eine zweite Zeile das BIP der 140 Länder. Die Expertenansicht
zeigt den Terminal-Befehl; die Quellenzeile nennt die Penn World Table und die Weltbank.

**What if? Health: child mortality and life expectancy.** Nur im Bau mit Profil `open` (Pakete `wdi_gdp_2026`,
`wdi_health_2026`). Zwei Schieberegler rechnen `scenarios/health_economy.toml` ([gesundheit.md](gesundheit.md))
von 2024 bis 2050 für 133 Länder: die Ausbreitung der einfachen Sanitärversorgung (0–5 × die von 2014–2023) und
ein zusätzliches Wachstum der Produktivität (−2 bis +2 % im Jahr). Eine Zeile nennt für das gewählte Land
Kindersterblichkeit, Lebenserwartung und Sanitärversorgung 2024 und 2050; eine zweite die Kinder, die 2024–2050
vor ihrem fünften Geburtstag sterben, und den Unterschied zu den Werten der Datei. Die Expertenansicht zeigt den
Terminal-Befehl.

**What if? Poverty and a healthy diet.** Nur im Bau mit Profil `open` (Pakete `wdi_gdp_2026`, `wb_pip_2026`).
Drei Schieberegler rechnen `scenarios/poverty_economy.toml` ([armut.md](armut.md)) von 2024 bis 2050 für 122
Länder: die Streuung der Einkommen (0,7–1,3 × die von 2023, gleicher Mittelwert), den Preis einer gesunden
Ernährung (0,5–2 × der von 2021) und ein zusätzliches Wachstum der Produktivität (−2 bis +2 % im Jahr). Eine
Zeile nennt für das gewählte Land den Anteil unter 3,00 Dollar am Tag, den Anteil ohne bezahlbare gesunde
Ernährung, das mittlere Einkommen und den Gini-Index 2024 und 2050; eine zweite die Menschen aller 122 Länder
unter 3,00 Dollar am Tag und ohne bezahlbare gesunde Ernährung 2050 und den Unterschied zu den Werten der
Datei. Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Public debt.** Nur im Bau mit Profil `open` (Paket `imf_weo_fiscal_2026`). Vier Schieberegler
rechnen `scenarios/finance_debt.toml` ([staatsfinanzen.md](staatsfinanzen.md)) von 2024 bis 2050 für 129 Länder:
der Primärsaldo (−5 bis +5 % des BIP gegenüber 2023), der Zinssatz (−3 bis +5 Prozentpunkte), wie stark
Regierungen sparen, wenn die Schuld steigt (0–10 % des BIP je 100 % Schuld), und das zusätzliche
Produktivitätswachstum des Wachstumsmodells. Eine Zeile nennt für das gewählte Land die Schuld 2024 und 2050,
den Primärsaldo 2024 und den Saldo, der die Schuld gleich halten würde; eine zweite die Schuld aller 129 Länder
zusammen in % ihres BIP und wie viele über 100 % liegen. Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Sea level.** Nur im Bau mit Profil `open` (Pakete `wdi_coast_2026`, `wdi_gdp_2026`). Zwei
Schieberegler rechnen `scenarios/climate_sea_level.toml` ([meeresspiegel.md](meeresspiegel.md)) von 2025 bis 2050
für 177 Länder: das zusätzliche Schmelzen der Eisschilde (0–20 mm im Jahr) und die zusätzliche Änderung von CO₂ je
Dollar des Klimamodells. Eine Zeile nennt für das gewählte Land die Menschen, die 2050 höchstens 5 Meter über dem
Meeresspiegel leben; eine zweite den Anstieg des Meeres seit 2024 und seit 1993, seinen jährlichen Anstieg und die
Erwärmung 2050 sowie die Menschen nahe am Meeresspiegel aller 177 Länder. Die Expertenansicht zeigt den
Terminal-Befehl.

**What if? Forests and species.** Nur im Bau mit Profil `open` (Paket `wdi_forest_2026`). Zwei Schieberegler
rechnen `scenarios/forest_species.toml` ([wald.md](wald.md)) von 2024 bis 2050 für 201 Länder: die Änderung der
Waldfläche (−1 bis 2 × die jährliche Änderung von 2014–2023) und neu gepflanzter Wald (0–1 % des Landes im
Jahr). Eine Zeile nennt für das gewählte Land den Wald in % des Landes und den Anteil seiner Waldarten, der
langfristig in Gefahr ist; eine zweite den Wald aller 201 Länder und wie viele mehr als 5 % ihrer Waldarten in
Gefahr haben. Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Fish.** Nur im Bau mit Profil `open` (Paket `wdi_fish_2026`). Zwei Schieberegler rechnen
`scenarios/fish_production.toml` ([fischerei.md](fischerei.md)) von 2025 bis 2050 für 204 Länder: den Wildfang
(0–1,5 × der Fang von 2024) und das Wachstum der Aquakultur (−1 bis 3 × die jährliche Änderung von 2015–2024).
Eine Zeile nennt für das gewählte Land den erzeugten Fisch je Person, Wildfang und Aquakultur und den
gezüchteten Anteil; eine zweite den Fisch aller 204 Länder, den gezüchteten Anteil und den Fisch je Person. Die
Expertenansicht zeigt den Terminal-Befehl.

**What if? Natural disasters.** Nur im Bau mit Profil `open` (Pakete `wdi_disaster_2026`, `wdi_gdp_2026`,
`wdi_coast_2026`). Drei Schieberegler rechnen `scenarios/disaster_sea.toml` ([naturkatastrophen.md](naturkatastrophen.md),
[naturkatastrophen_meer.md](naturkatastrophen_meer.md)) von 2025 bis 2050 für 177 Länder: den Anteil der
Vertreibungen, den Schutz erspart (0–90 %), die Zunahme der Vertreibungen je Grad Erwärmung (0–30 %) und den Anstieg
des Meeresspiegels, der Küstenfluten verdoppelt (5–50 cm). Eine Zeile nennt für das gewählte Land die erwarteten
Vertreibungen durch Katastrophen im Jahr, je 1000 Menschen, durch die Erwärmung und durch das höhere Meer; eine
zweite die aller 177 Länder, den Anstieg des Meeresspiegels und die Erwärmung. Die Expertenansicht zeigt den Terminal-Befehl.

**Gekoppelte Modelle.** Nur im Bau mit Profil `open`. Am Ende der Themen „Population“, „Climate and environment“
und „Economy and society“ ein Teil „What if?“ je gekoppeltem Szenario, gebaut von `web/coupled.js` aus einer Liste:
Schulbildung der Mütter und Kindergesundheit (`education_health`, [bildung_gesundheit.md](bildung_gesundheit.md)),
Städte und Haushaltswasser (`urban_water`, [stadt_wasser.md](stadt_wasser.md)); Wälder und Klima (`forest_climate`,
[wald_klima.md](wald_klima.md)), Fleisch und Methan (`livestock_climate`, [tierhaltung_klima.md](tierhaltung_klima.md)),
Forschung und CO₂ (`climate_research`, [forschung_effizienz.md](forschung_effizienz.md)); Klimaschäden und Wirtschaft
(`climate_damage`, [klimaschaeden.md](klimaschaeden.md)), Klimaschäden und Staatsschulden (`finance_climate`,
[staatsfinanzen_klima.md](staatsfinanzen_klima.md)), Ungleichheit und Gesundheit (`poverty_health`,
[armut_gesundheit.md](armut_gesundheit.md)). Jeder Teil hat einen oder zwei Schieberegler, Kennzahlen und eine Grafik
für das gewählte Land und eine Zeile über alle seine Länder; der Schaden der Erwärmung ist eine Wahl aus drei
Sichtweisen (keiner, DICE-2023, Howard und Sterner). Ein Teil rechnet erst, wenn er zum ersten Mal ins Bild kommt.
Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Rule of law and war.** Nur im Bau mit Profil `open` (Paket `wb_wgi_2026`). Zwei Schieberegler rechnen
`scenarios/governance_conflict.toml` ([regierungsfuehrung.md](regierungsfuehrung.md)) von 2025 bis 2050 für 205 Länder:
die jährliche Änderung der Rechtsstaatlichkeit (−1 bis 1 Punkte) und die Stärke der Verbindung zwischen
Rechtsstaatlichkeit und Krieg (0–1,5). Eine Zeile nennt für das gewählte Land den Wert und die Wahrscheinlichkeit
eines Kriegsjahres; eine zweite die erwarteten Kriegsjahre aller 205 Länder und wie viele über 10 % liegen. Beide
Zeilen nennen dazu die Menschen im Ausland und die Kampftoten des Konfliktmodells, die sich mit der
Wahrscheinlichkeit ändern. Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Towns and cities.** Nur im Bau mit Profil `open` (Paket `wdi_urban_2026`). Ein Schieberegler rechnet
`scenarios/urban_population.toml` ([verstaedterung.md](verstaedterung.md)) von 2025 bis 2050 für 204 Länder: das
Tempo der Verstädterung (0–3 × der Wachstumsunterschied Stadt–Land von 2015–2024). Eine Zeile nennt für das
gewählte Land den Stadtanteil 2025 und 2050 sowie Stadt- und Landbevölkerung 2050; eine zweite Stadt- und
Landbevölkerung aller 204 Länder. Die Expertenansicht zeigt den Terminal-Befehl.

**What if? Wars and refugees.** Nur im Bau mit Profil `open` (Paket `unhcr_displacement_2026`). Drei
Schieberegler rechnen `scenarios/conflict_population.toml` ([konflikt.md](konflikt.md),
[konflikt_bevoelkerung.md](konflikt_bevoelkerung.md)) von 2025 bis 2050 für
237 Länder: die Kriege von 2015–2024 (0–3 × so heftig), die Flucht aus den übrigen Ländern (0–3 ×) und die
Rückkehr (0–5 × die von 2015–2024). Eine Zeile nennt für das gewählte Land die Geflüchteten und Asylsuchenden
aus ihm und in ihm 2025 und 2050 mit ihrem Anteil an der Bevölkerung, bei einem Land mit Krieg die Kampftoten
und seine Menschen 2050 gegenüber Flucht und Rückkehr wie 2015–2024 (der UN-Projektion);
eine zweite die Menschen im Ausland aller Länder 2050, den Unterschied zu den Werten der Datei und die
Kampftoten. Die Expertenansicht zeigt den Terminal-Befehl.

### Whose water? Echte Länder im Wassermodell
Nur im Bau mit Profil `open` (Paket `wdi_water_sectors_2026`; [wasser_sektoren.md](wasser_sektoren.md)).
Über den Regeln wählt eine Liste zwischen dem erfundenen Beispiel und 166 Ländern. Für ein Land liest die
Engine seine Gruppen (Landwirtschaft, Industrie, Haushalte) und sein Wasser (`water_sectors_loaded`,
dasselbe JSON wie `systemimundi water-sectors`); die Seite legt sie wie jede andere Änderung über das
Szenario, sodass Lauf, Vergleich, Sensitivitätsanalyse und Terminal-Befehl sie unverändert nutzen. Die
Regler beginnen bei den Werten des Landes mit Bereichen darum, die Annahmenliste nennt die Daten, und ein
kurzer Text nennt Anteile, Wasserbelastung, das Jahr ihrer letzten Meldung (rot, wenn 10 oder mehr Jahre alt), einen Hinweis, dass das Modell sinkendes Grundwasser nicht kennt, und die Quelle. Änderungen für ein Land fallen weg, wenn ein
anderes gewählt wird. `check.mjs` vergleicht Terminal und Browser für vier Länder (Werte, Lauf,
Vergleich, Annahmen, Sensitivität).

### Harvest: was die Regel mit dem Getreide macht
Nur im Bau mit Profil `open` und nur für ein unter „Whose water?“ gewähltes Land mit Getreide- und
Bewässerungsdaten (Pakete `fao_cereals_2025`, `fao_land_use_2026`; [wasser_ernte.md](wasser_ernte.md)).
Unter dem Vergleich der Regeln rechnet die Seite `scenarios/water_harvest_egypt.toml` mit den
Wassereinstellungen der Seite (Gruppen, Wasser, Annahmen), ausgeschriebenem Wetterlauf und
ausgeschriebener Regel und dem Land als einziger Region (`[regions] ids`). Ein Diagramm zeigt die Ernte
dieses Laufs gegen den Trend; eine Tabelle nennt die Ernte jeder Regel über die Wetterläufe 1–100
(gerechnet 0,3 s nach der letzten Änderung, etwa 0,7 s), die aktuelle Regel markiert. Die
Expertenansicht zeigt denselben Lauf als Terminal-Befehl. `check.mjs` vergleicht Terminal und Browser
für Ägypten und Indien mit den Einstellungen der Seite sowie die Szenariodatei unter zwei Regeln.

### Nahrung: Getreide (echte Daten)
Nur im Bau mit Profil `open`: Das FAO-Paket `fao_cereals_2025` gilt nur dort, ohne es bleibt der
Abschnitt verborgen ([nahrung.md](nahrung.md)). Man wählt ein Land, das erste simulierte Jahr (1981,
1991 oder 2001) und die Zahl der Jahre, aus denen das Modell lernt (5, 10 oder 20). Das Diagramm zeigt
die FAO-Ernte 1961–2024, die schattierten Lernjahre, das Modell des Rückwärtstests bis 2023, die naive
Vorhersage und die Trends von 2014–2023 bis 2050 fortgeschrieben. Darunter: die Kennzahlen des
Rückwärtstests über alle 141 Länder, das Ergebnis für das gewählte Land, seine Ernte und das Getreide je
Person 2024 und 2050 sowie die Grenzen. „The model as a file“ zeigt das Modell genau so, wie es in
`scenarios/food_cereals_backtest.toml` steht, und dort lässt es sich ändern: „Run this model“ rechnet den
Rückwärtstest mit dem getippten Modell, die Engine prüft Namen und Einheiten wie bei jeder
Szenariodatei, und ein Fehler erscheint unter dem Text mit Element und Grund (die Ergebnisse des
zuletzt gerechneten Modells bleiben stehen). Bei einem geänderten Modell stehen die Lernjahre in seinem
Text (die Auswahl ist abgeschaltet), und die Trends bis 2050 bleiben die des ursprünglichen Modells.
„Download as scenario file“ speichert das ganze Szenario, wie es gerechnet wurde, für
`systemimundi backtest` im Terminal; „Back to the original“ stellt das Modell der Datei wieder her. Alles rechnet die Engine (`backtest` für die Kennzahlen,
`run` desselben Szenarios für die Modelllinie, `run` von `scenarios/food_population.toml` für 2050 – mit
allen Faktoren 1 dieselben Zahlen wie `scenarios/food_cereals.toml`); nur die Summe der 141 Länder 2024
und 2050 bildet die Seite, von links nach rechts wie `num::sum`. „What if fewer or more people share the
harvest?“ hat die drei Faktoren des Bevölkerungsmodells (Geburten, Sterbefälle, Wanderung); die Engine
rechnet das gekoppelte Szenario damit erneut (etwa 40 ms), und die Seite vergleicht Menschen und Getreide
je Person 2050 mit der UN-Projektion ([nahrung_bevoelkerung.md](nahrung_bevoelkerung.md)). Die
Expertenansicht zeigt die Befehle; `check.mjs` vergleicht Terminal und Browser für diese Einstellungen.

### Is there enough to eat? (echte Daten)
Nur im Bau mit Profil `open` (Pakete `fao_cereals_2025` und `fao_food_balances_2026`; ohne sie bleibt
der Abschnitt verborgen). Die Seite rechnet `scenarios/food_balance.toml` (etwa 40 ms) und zeigt für das
gewählte Land die Nahrungsenergie je Person und Tag aller Lebensmittel 2024 und 2050, den Teil aus
Getreide, den Anteil am Bedarf und das Getreide, das es im Ausland kauft oder verkauft. Das Diagramm hat
die Nahrungsenergie der FAO 2010–2024 aus dem Paket, das Modell 2024–2050 und den Bedarf als gepunktete
Linie. Drei Regler ändern das Szenario: Getreidehandel (`trade_factor`, 0–2), Geburten
(`birth_rate_factor` des Bevölkerungsmodells, 0,5–1,5) und Bedarf (1800–2500 kcal); bei einer Änderung
rechnet die Engine das Szenario erneut, das Diagramm bekommt eine Linie „with your changes“, und der Text
nennt zum Vergleich die Zahlen der Datei. Darunter: wie viele Länder und Menschen 2024 und 2050 unter dem
Bedarf liegen (die Menschen dieser Länder addiert die Seite, von links nach rechts) und ihre Namen, dann
die Grenzen ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)). Die Expertenansicht zeigt den Befehl;
`check.mjs` vergleicht Terminal und Browser für die Werte der Datei, für keinen Handel mit Geburten × 1,2
und für einen Bedarf von 2500 kcal. „Trade:“ schaltet auf den Weltmarkt um (`scenarios/food_market.toml`,
[weltmarkt.md](weltmarkt.md)): Seine Regler sind die Ernte überall (0,5–1,5 × Trend), die Lieferung der
Länder außerhalb des Sets (0–2 ×), Geburten und Bedarf, und der Text nennt zusätzlich den Anteil aller
Einfuhrwünsche, den der Markt erfüllt; `check.mjs` vergleicht drei Einstellungen davon. „World market with
grain stocks“ rechnet `scenarios/food_stocks.toml` ([getreidelager.md](getreidelager.md)) mit zwei weiteren
Reglern: die Lager, die jedes Land halten will (0–3 × 2023/24), und die Arbeitsbestände (0–1). Beide
Marktarten haben einen Regler für die Ernte in einem schlechten Jahr 2026 (0,5–1 × Trend); der Text nennt
dann die Länder unter dem Bedarf in diesem Jahr, mit Lagern eine Zeile zu den Lagern des gewählten Landes und
aller Länder. `check.mjs` vergleicht drei Einstellungen mit Lagern. „World market with a price“ rechnet
`scenarios/food_prices.toml` ([weltmarkt_preise.md](weltmarkt_preise.md)) mit den Reglern des Weltmarkts und
einem weiteren: wie stark Länder weniger kaufen, wenn der Preis steigt (0–2 × die Schätzungen); eine Zeile nennt
den Weltmarktpreis im ersten und letzten Jahr und an seiner höchsten Stelle, die Elastizität des gewählten Landes
und den Anteil seines Getreides, den es dann abgibt. `check.mjs` vergleicht drei Einstellungen mit Preis.
„World market, climate and price“ rechnet `scenarios/food_climate_market.toml` ([klima_weltmarkt.md](klima_weltmarkt.md))
mit Reglern für die Erwärmung 2050 (1,36–3,5 °C), die nicht ausgeglichenen Hitzeverluste (0–1,5) und eine
Missernte in einem wählbaren Jahr (2024–2050, 0,5–1 × Trend); die Zeile nennt zusätzlich die Erwärmung und was die
Hitze das gewählte Land und die Welt kostet. `check.mjs` vergleicht drei Einstellungen.

**Meat and feed** (Paket `fao_meat_2026`, [tierhaltung.md](tierhaltung.md)): Unter den Grenzen rechnen zwei
Regler `scenarios/food_livestock.toml` (127 Länder, fester Handel): die Änderung der Ernährung (−5 bis +2 %
pro Jahr) und das Einkommenswachstum (0–2 ×). Eine Zeile nennt für das gewählte Land Fleisch je Person 2024
und 2050, das Futter gegenüber 2014–2023 und den Anteil am Bedarf, und für alle 127 Länder Fleisch,
Getreidefutter und wie viele unter dem Bedarf liegen, gegenüber denselben Ländern mit Futter als festem
Anteil. Die Expertenansicht zeigt den Befehl; `check.mjs` vergleicht drei Einstellungen.

Spätere Ergänzung (entschieden 4. Dez. 2026): eigene Datenpaket-Ordner auf der Seite laden, z. B. für
Daten, die wir nicht mitliefern dürfen.

### Climate: wie viel CO₂ stößt ein Land aus? (echte Daten)
Nur im Bau mit Profil `open` (Paket `wdi_gdp_2026`; ohne es bleibt der Abschnitt verborgen). Die Seite
rechnet `scenarios/climate_co2.toml` mit der Modelldatei `models/co2_kaya.toml` und zeigt für das gewählte
Land CO₂ 2025 und 2050, CO₂ je Person, BIP je Person und CO₂ je Dollar (in Gramm). Das Diagramm zeigt das
CO₂ des Global Carbon Budget 1990–2025 aus dem Paket und das Modell 2025–2050, als CO₂ des Landes
(Mio. t) oder je Person (t; die Werte des Budgets geteilt durch die UN-Bevölkerung). Regler ändern
das Szenario: Wachstum des BIP je Person (`growth_factor`, 0–2) und eine zusätzliche Änderung des CO₂ je
Dollar (`intensity_extra`, −10 bis +5 % pro Jahr; die Datei enthält den Anteil, z. B. −0,03); ein dritter
stellt die Geburten des eigenen Bevölkerungsmodells ein (`modules.population_ages.birth_rate_factor`,
0,5–1,5). Bei einer
Änderung rechnet die Engine neu, das Diagramm bekommt eine Linie „with your changes“, und der Text nennt
zum Vergleich die Weltsumme der Datei. Die Weltsumme ist die Summe der 177 Länder
([klima_co2.md](klima_co2.md)). Darunter die Erwärmung der Welt (`models/co2_warming.toml`): das CO₂ der
ganzen Welt 2025 und 2050, die Summe, die Erwärmung gegenüber 1850–1900 und das CO₂ in der Luft (ppm,
`models/co2_air.toml`) im Jahr 2050 und der Anteil des CO₂ des Jahres, der in der Luft bleibt (oder, wenn es
fällt, sein höchstes Jahr), den Teil der Erwärmung aus Methan, Lachgas und F-Gasen mit dem Methan der Welt 2025
und 2050 (`models/co2_gases.toml`), das SO₂ der Welt 2025 und 2050 und die Erwärmung aus seiner Änderung
(`models/co2_aerosols.toml`) und wie viel schwächer die Senken durch die Erwärmung sind. Der Text zum Land nennt zusätzlich seine Landnutzung (Rodung minus Nachwachsen,
`models/co2_land_use.toml`) 2025 und 2050, der Text zur Welt die aller Länder; ein Regler stellt ihre
zusätzliche Änderung ein (`land_use_change`, −20 bis +5 % pro Jahr), einer die zusätzliche Änderung des
Methans (`ch4_change`, −10 bis +5 % pro Jahr), einer die zusätzliche Änderung des SO₂ (`so2_change`, −20
bis +5 % pro Jahr; weniger SO₂ wärmt), ein weiterer
Regler stellt die Erwärmung je 1000 Gt CO₂ ein (`tcre`, 0,27–0,63 °C, die Datei enthält Grad je Gt), ein weiterer, wie stark die Senken je Grad schwächer
werden (`sink_weakening`, 0–25 %, die Datei enthält den Anteil). Danach die Ernte (`scenarios/food_climate.toml`,
[klima_ernte.md](klima_ernte.md)): Getreide von 158 Ländern 2050 mit der Erwärmung und auf dem Trend; ein
der Text nennt den Verlust des gewählten Landes; ein weiterer Regler stellt den Anteil der Verluste je Grad ein,
der nicht ausgeglichen wird (`heat_scale`, 0–150 %, die Datei enthält den Anteil)
und ändert nur diesen Lauf, die anderen Regler ändern beide Läufe. Danach das Wasser
(`scenarios/water_climate.toml`, [klima_wasser.md](klima_wasser.md)): wie viele von 152 Ländern 2050 weniger
erneuerbares Wasser haben und wie viele 2025 und 2050 mehr entnehmen als ihr erneuerbares Wasser, in wie
vielen die Entnahme wächst (mit Menschen und BIP), dazu wie
viele häufiger Dürrejahre haben und wie viele mehr als eines von drei Jahren; für das gewählte Land seine
Änderung von Wasser und Entnahme, sein Wasserstress und seine Wahrscheinlichkeit eines Dürrejahres; zwei weitere
Regler stellen die jährliche Änderung des Wassers je Dollar und je Person ein (`water_saving`, −3 bis 0 % pro
Jahr) und wie stark der Abfluss dem Regen folgt (`runoff_elasticity`, 1–3); sie ändern nur die Wasserläufe. Danach die Ernte mit Wasser und Dürren
(`scenarios/food_water_climate.toml`, [klima_wasser_ernte.md](klima_wasser_ernte.md)): Getreide von 140
Ländern 2050 unter dem Trend, und wie viel davon Hitze, Dürrejahre und fehlendes Bewässerungswasser je für
sich kosten (wie viele Länder zu wenig Bewässerungswasser haben); für das gewählte Land seine drei Verluste;
die Regler der Zeilen „Harvest“ und „Water“ ändern sie mit. Die Expertenansicht zeigt die Befehle.
`check.mjs` vergleicht Terminal und Browser für die Werte der Datei, −3 % pro Jahr, halbes Wachstum ab
2020, Geburten × 0,8 mit −1 % pro Jahr, die höchste TCRE mit einer Landnutzung, die um 20 % pro Jahr sinkt, eine Senkenrate von 0,018 mit −8 % pro Jahr die stärkste Schwächung der Senken ab 1,0 °C sowie Methan, das um 10 % pro Jahr fällt, mit Lachgas, das
um 5 % steigt, und dem GWP von fossilem Methan sowie SO₂, das um 8 % pro Jahr fällt, mit der stärksten
Aerosolwirkung und F-Gasen, die um 5 % pro Jahr fallen; für die Ernte die
Werte der Datei und 150 % der Verluste mit 10 % Verlust bei Mais und der höchsten TCRE; für das Wasser die
Werte der Datei, die stärksten Abfluss-Empfindlichkeiten mit SO₂, das um 10 % pro Jahr fällt, schwere Dürren (Schwelle −1,5) mit einer Streuung von 1,2, langsames Wassersparen mit mehr Geburten und
schnellerem Wachstum sowie die Entnahme von 2022; für die Ernte mit Wasser und Dürren die
Werte der Datei und ky 1,25 mit 15 % Dürreverlust, Abfluss-Elastizität 3 und SO₂, das um 10 % pro Jahr fällt.

Eine Auswahl über den Reglern wechselt zum Modell mit Energie (`scenarios/climate_energy.toml`,
`models/co2_kaya_energy.toml`, „Mit Energie“ in [klima_co2.md](klima_co2.md)): 175 Länder, der Text zum Land
nennt zusätzlich Energie je Person, Energie je Dollar (MJ) und CO₂ je Energieeinheit (t je TJ), der Text zur
Welt die Energie 2025 und 2050 (EJ). Der Regler für CO₂ je Dollar wird durch zwei ersetzt: eine zusätzliche
Änderung der Energie je Dollar (Effizienz, `efficiency_extra`, −10 bis +5 % pro Jahr) und des CO₂ je
Energieeinheit (saubere Energie, `carbon_extra`, −20 bis +5 % pro Jahr). Die Ernte und ihr Regler sind bei
diesem Modell ausgeblendet (die Ernte rechnet mit dem Modell mit drei Faktoren). Andorra und Tuvalu haben
keine Energiedaten; der Text sagt das. Der Lauf dieses Modells entsteht, wenn es zum ersten Mal gewählt wird.

## Veröffentlichung (GitHub Pages)

Adresse: **https://systemimundi.wins.software/** (`https://winsart.github.io/SystemiMundi/` leitet dorthin
weiter).

Einrichtung der eigenen Domain (erledigt am 4. Dez. 2026):
- DNS bei Cloudflare: `CNAME systemimundi → winsart.github.io`, Proxy-Status **DNS only** (graue Wolke),
  damit GitHub die Domain prüfen und das HTTPS-Zertifikat ausstellen kann. Wird der Proxy später
  eingeschaltet, muss der SSL/TLS-Modus bei Cloudflare *Full* oder *Full (strict)* sein, nie *Flexible*
  (Endlosschleife bei Weiterleitungen).
- Repository Settings → Pages → Custom domain `systemimundi.wins.software`, *Enforce HTTPS* an.
- `wins.software` ist im GitHub-Konto verifiziert; niemand sonst kann ihre Subdomains für eine eigene
  Page übernehmen.
- Bei Veröffentlichung über GitHub Actions braucht das Repository keine `CNAME`-Datei.

`.github/workflows/pages.yml` veröffentlicht automatisch:
- nur nachdem die CI auf `main` grün war, und genau den Stand, den die CI geprüft hat – eine Fassung,
  in der Browser und Terminal abweichen, wird nie veröffentlicht
- Start von Hand: Reiter Actions → Pages → Run workflow

Einmalig einzurichten (Inhaber): Repository Settings → Pages → Source: **GitHub Actions**.

Beim Hosting über GitHub sieht GitHub die IP-Adressen der Besucher. Für
Schulen bleibt die heruntergeladene Einzeldatei der Weg ganz ohne Datenübertragung.

### Von Suchmaschinen gefunden (10. Dez. 2026)

Die Themen der Seite sind Adressen wie `#/food`. Suchmaschinen behandeln alles hinter `#` als eine Seite.
Deshalb fügt `web/build.mjs` der Website Folgendes hinzu. Die Offline-Datei bekommt nur Titel und
Beschreibung.
- **Eine Seite je Thema:** `water/`, `population/`, `food/`, `climate/`, `economy/` und `conflict/`, jeweils
  mit `index.html`. Es ist dieselbe Seite mit eigenem Titel, eigener Beschreibung (`meta_<Thema>` in
  `web/i18n.js`) und eigener kanonischer Adresse, und das Thema ist von Anfang an zu sehen. Ein kleines
  Skript ganz oben macht aus ihrer Adresse die der Startseite (`food/` wird `/#/food`), bevor etwas
  geladen wird. So kommen Engine und Pakete vom selben Ort, und Links und der Zurück-Knopf funktionieren
  wie auf der Startseite.
- **Texte im HTML:** Die Texte der Elemente mit `data-i18n` und `data-i18n-html` werden beim Bauen ins HTML
  geschrieben. Die Seite setzt sie beim Start noch einmal. So können Suchmaschinen und Werkzeuge ohne
  Skripte sie lesen. Texte mit `{Platzhaltern}` bleiben weiter den Skripten überlassen.
- **Kopf:** `<meta name="description">`, `<link rel="canonical">`, Open-Graph-Angaben für geteilte Links und
  auf der Startseite ein schema.org-Block `WebApplication` (nur Daten, Browser führen ihn nicht aus).
- **`sitemap.xml`** nennt die Startseite und die Themenseiten, und **`robots.txt`** verweist darauf.

Aufgeführt wird die Seite erst, wenn eine Suchmaschine sie gefunden hat. Am schnellsten geht das, wenn der
Inhaber die Domain in der Google Search Console und den Bing Webmaster Tools anmeldet und dort
`https://systemimundi.wins.software/sitemap.xml` einreicht.

### Werkzeuge für KI-Agenten (WebMCP)

In Browsern mit WebMCP bietet die Seite dem KI-Assistenten des Browsers Werkzeuge an: Szenarien auflisten,
ihre Annahmen lesen, sie mit geänderten Annahmen rechnen und ein Thema zeigen ([webmcp.md](webmcp.md)).

## Noch offen in Meilenstein 2
- Selbsttest in Safari (iPad) – braucht ein Apple-Gerät
- Seite mit Screenreader anhören (NVDA unter Windows); die Strukturprüfung oben ersetzt das nicht
- Unterrichtsmaterial: Entwurf in [unterricht/](unterricht/README.md) – in einer Klasse erproben
