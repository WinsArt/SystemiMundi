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

baut alles (Engine, Glue-Code) und schreibt **eine einzige Datei**:
`target/web/systemimundi-water.html` (ca. 1 MB). Darin steckt alles: Engine, Szenario, Gestaltung,
Programm. Sie öffnet sich per Doppelklick, braucht keinen Server und kein Internet und lässt sich auf
einen USB-Stick kopieren.

| Datei | Inhalt |
|---|---|
| `web/index.html` | Seitengerüst |
| `web/i18n.js` | alle Texte (derzeit nur Englisch) |
| `web/style.css` | Gestaltung, heller und dunkler Modus, Handy-Ansicht |
| `web/app.js` | Bedienung und Grafiken; rechnet selbst nichts |
| `web/build.mjs` | baut die Engine und fügt alles zu einer Datei zusammen |

**Sprachen:** Die Seite ist derzeit **nur auf Englisch** (Entscheidung des Inhabers, 4. Dez. 2026). Alle
Texte stehen in `web/i18n.js`; weitere Sprachen lassen sich später ergänzen (Tabelle neben `en` mit
denselben Schlüsseln plus Sprachmenü). Eine deutsche Fassung gab es bereits (Commit e53fa03), sie lässt
sich aus der Git-Historie zurückholen.

**Schule und Datenschutz:** Die Seite lädt nichts nach (keine Schriften, kein CDN, keine Statistik) und
setzt keine Cookies. Eine Content-Security-Policy im Kopf der Seite verbietet dem Browser jede Verbindung
nach außen. Die Ansicht (Einsteiger/Experte) wird **nur gespeichert, wenn jemand sie umstellt**, nie beim
Laden; selbst gewählte Oberflächen-Einstellungen brauchen keine Einwilligung, daher gibt es keinen
Cookie-Banner. Die Seite hat derzeit keinen Datenschutzhinweis (Entscheidung des Inhabers, 4. Dez. 2026);
ein Entwurf liegt in der Git-Historie (Commit 299ca25).

**Einsteigeransicht:** Regel wählen, zwei Annahmen (Wasser im Mittel, Dürrejahre), ein Verlauf im
Detail, Vergleich aller Regeln, Fragen zum Nachdenken.

**Expertenansicht:** alle Annahmen mit Standardwert, Bereich und Quelle (direkt aus der Engine),
Startwert, Dauer, Anzahl der Verläufe, Gruppen (Anteil, Bedarf). Dazu:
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
angezeigten Terminal-Befehls; Handybreite 375 px ohne seitliches Scrollen; heller und dunkler Modus.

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

## Noch offen in Meilenstein 2
- Selbsttest in Firefox und Safari (iPad) ausführen und hier eintragen
- Barrierefreiheit mit Screenreader prüfen (NVDA unter Windows)
- Material für Lehrkräfte (Ablauf einer Stunde, Arbeitsblatt Sek I und Sek II)
