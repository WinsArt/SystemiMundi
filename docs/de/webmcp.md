# Werkzeuge für KI-Agenten im Browser (WebMCP)

*Übersetzung. Maßgeblich ist die englische Fassung: [../webmcp.md](../webmcp.md)*

[WebMCP](https://github.com/webmachinelearning/webmcp) ist ein Entwurf der W3C Web Machine Learning Community
Group. Eine Webseite sagt dem KI-Assistenten des Browsers, welche Werkzeuge sie anbietet: Name, Beschreibung und
ein JSON-Schema der Eingabe. Der Assistent ruft dann die Werkzeuge auf, statt die Seite über Bildschirmfotos zu
lesen und Regler zu verschieben.

SystemiMundi bietet vier Werkzeuge an (`web/webmcp.js`). Es gibt sie nur in Browsern, die die API kennen
(`document.modelContext`, in frühen Chrome-Fassungen `navigator.modelContext`). Für alle anderen bleibt die Seite,
wie sie ist.

| Werkzeug | Tut | Ändert die Seite |
|---|---|---|
| `list_scenarios` | die Themen und die rechenbaren Szenarien mit Titel und Beschreibung; wahlweise nur ein Thema | nein |
| `get_assumptions` | die Annahmen eines Szenarios: Wert, Einheit, belegter Bereich, Quelle; wahlweise nach einem Suchtext gefiltert | nein |
| `run_scenario` | rechnet ein Szenario, wahlweise mit geänderten Annahmen. Ohne `variables` nennt es die Größen und Jahre der Rechnung. Mit `variables` gibt es deren Werte für die gewählten Regionen (ISO3-Codes) und Jahre (Vorgabe: das erste und das letzte) | nein |
| `open_topic` | zeigt dem Nutzer ein Thema, wahlweise für ein Land | ja (die Adresse) |

## Dieselben Zahlen wie Seite und Terminal

Die Werkzeuge rufen nur auf, was auch die Regler nutzen: die Engine-Funktionen `run_loaded` und
`assumptions_loaded` mit den Szenariotexten, die in die Seite eingebaut sind. Vorher laden sie die Datenpakete
des Themas, zu dem das Szenario gehört. Geänderte Annahmen werden zu Änderungen wie `--set` im Terminal. Jedes
Ergebnis von `run_scenario` nennt den Terminal-Befehl für dieselbe Rechnung, zum Beispiel:

```
systemimundi --data data run --scenario scenarios/food_climate_market.toml --set modules.stock_flow.cereals.constants.warming_2050.value=3
```

`crates/wasm/check.mjs` prüft, dass `assumptions_loaded` dasselbe JSON liefert wie
`systemimundi assumptions --format json`.

Namen in `set` sind die Annahmen-Namen aus `get_assumptions` (zum Beispiel `cereals.warming_2050`,
`population_ages.birth_rate_factor`, `water_allocation.mean`). Das Werkzeug macht daraus den `--set`-Schlüssel:

- `water_allocation.<Name>` wird `modules.water_allocation.params.<Name>`.
- Ein Modul mit eigener Tabelle im Szenario (`population`, `population_ages`) wird `modules.<Modul>.<Name>`.
- Alles andere ist eine Konstante eines Bestands-/Flussmodells: `modules.stock_flow.<Modell>.constants.<Name>.value`.

Das Werkzeug lehnt einen Namen ab, der keine Annahme des Szenarios ist, und ebenso einen Wert, den die Engine
nicht übernommen hat. Ein Wert außerhalb des belegten Bereichs wird trotzdem gerechnet, wie im Terminal, und das
Ergebnis sagt das unter `notes`.

Kann ein Werkzeug nicht tun, worum es gebeten wurde (etwa bei einem fehlenden oder falschen Namen), gibt es
den Grund als Ergebnis zurück (`{"error": "..."}`, markiert als `isError`) und schreibt ihn in die Konsole. Ein
geworfener Fehler käme beim Assistenten nur als „OperationError“ an. Eingaben als JSON-Text werden ebenfalls
gelesen.

Ein Wert, der für alle Regionen gleich ist, etwa der Weltpreis für Getreide, kommt nur einmal (`all`), wenn
keine Regionen erfragt wurden.

## Datenschutz und Sicherheit

Die Werkzeuge laufen in der Seite wie die Regler: Sie senden nichts und lesen keine andere Seite. Nur
`open_topic` ändert, was der Nutzer sieht (die Adresse der Seite). Die anderen drei sind als `readOnlyHint`
markiert.

## Ausprobieren

Stand Dezember 2026 hat Chrome WebMCP als Versuch: für Entwickler hinter einem Schalter (`chrome://flags/#enable-webmcp-testing`,
danach Chrome neu starten) und als Origin Trial ab Chrome 149. Edge hat einen Origin Trial ab Edge 150. Firefox und Safari
haben nichts zugesagt. Die öffentliche Seite hat kein Origin-Trial-Token; die Werkzeuge erscheinen dort also nur
bei Nutzern, die den Schalter selbst eingeschaltet haben. Die DevTools von Chrome haben ein WebMCP-Panel
(Application > WebMCP), das die Werkzeuge des offenen Tabs auflistet und aufrufen kann.

Die Konsole der Seite sagt beim Start, was passiert ist:
- `WebMCP: not offered by this browser …`: Der Browser hat kein `document.modelContext` (Schalter aus oder ein
  anderer Browser). Keine Werkzeuge.
- `WebMCP (document.modelContext): 4 tools registered: …`: Alle Werkzeuge sind da.
- `WebMCP (…): n of 4 tools registered; refused: …`: Der Browser hat Werkzeuge abgelehnt; die Meldung nennt je
  Werkzeug seinen Grund.

Ohne die API lassen sich die Werkzeuge in der Konsole des Browsers aufrufen:

```js
const tool = WEBMCP_TOOLS.find((t) => t.name === "run_scenario");
await tool.execute({ scenario: "food_climate_market", set: { "cereals.warming_2050": 3 }, variables: ["cereals.world_price"] });
```

## Grenzen

- Der Entwurf kann sich noch ändern. Die Seite nutzt nur `registerTool` und das Ergebnis
  `{ content: [{ type: "text", text }] }` aus den Beispielen (der Text ist JSON).
- Es gibt nur die Szenarien, die in die Seite eingebaut sind. Eine Modelldatei ändert man weiter in der
  Expertenansicht oder im Terminal.
- Rechnungen mit vielen Ländern und Jahren geben große Ergebnisse; besser wenige Größen, Regionen und Jahre erfragen.
