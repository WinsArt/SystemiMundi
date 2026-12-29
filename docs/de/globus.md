# Der 3D-Globus

*Englisches Original: [../globe.md](../globe.md)*

Das Thema *World* (`#/world`) zeigt Ergebnisse der Engine auf einem Globus: Farbe und Höhe eines Landes sind
der Wert des gewählten Jahres. Der Globus zeichnet nur; jede Zahl kommt aus der Engine.

## Was er zeigt

Ein Knopf je Ansicht, jede ist eine Variable eines Szenarios (`WORLD_LAYERS` in
`web/world.js`):

| Ansicht | Szenario | Variable |
|---|---|---|
| CO₂ je Person | `climate_economy` | `co2.co2_per_person` |
| Einkommen je Person | `climate_economy` | `co2.gdp_per_person` |
| Menschen (1950–2100) | `population_ages` | `population_ages.total` |
| Nahrung | `food_market` | `cereals.need_covered` |
| Wasserstress | `water_climate` | `freshwater.water_stress` |
| Kindersterblichkeit | `health_economy` | `health.child_mortality` |
| Extreme Armut | `poverty_economy` | `poverty.poverty_share` |
| Staatsschulden | `finance_debt` | `finance.debt_percent` |
| Wald | `forest_species` | `forest.forest_share` |
| Geflüchtete | `conflict_population` | `conflict.displaced_share` |

- Sechs Klassen von dunkel bis hell; die Grenzen sind von Hand gewählt und in jedem Jahr gleich, Jahre sind
  also vergleichbar. Die Höhe folgt der Lage zwischen den Grenzen und ist **nicht** proportional zum Wert.
- Grau und flach: Das Szenario hat keine Daten für das Land.
- Der Bau mit Profil `commercial` zeigt nur die Ansichten, deren Pakete er hat (Menschen).

## Das Weltmodell und seine Regler
Das Thema öffnet mit dem **Weltmodell** ([weltmodell.md](weltmodell.md)): neun Modelle in einem Lauf für 87 Länder.
Unter dem Globus stehen acht Regler (Bildung, Sanitärversorgung, Geburten, Produktivität, Ungleichheit, CO₂ je Dollar, Hitzeverluste,
Sicht auf den Schaden). Es sind die gemeinsamen Einstellungen der anderen Themen (`web/levers.js`), gerechnet wird im
Hintergrund. Die Karten über dem Globus zeigen die Weltzahlen des Jahres und die Änderung gegenüber den Dateiwerten.
*Single models* zeigt stattdessen die Szenarien der Tabelle, mit mehr Ländern und ohne Regler; Wald und Geflüchtete
kommen immer von dort.

## Bedienung

Ziehen dreht, Scrollen oder zwei Finger zoomen, ein Klick wählt ein Land (das Land der ganzen Seite). Der
Abspielknopf läuft durch die Jahre. Mit der Tastatur: Pfeiltasten drehen, Plus und Minus zoomen. Die fünf
höchsten und niedrigsten Länder sind Knöpfe, die Ländersuche erreicht jedes Land, und ein Diagramm zeigt seine
Jahre; nichts hängt also am Globus. Ohne WebGL steht dort ein Hinweis. Mit „Bewegung reduzieren“ im System
bewegt sich nichts von selbst. Der Globus zeichnet nur, wenn sich etwas ändert und das Thema offen ist.

## Technik

- `web/globe/globe.mjs` mit **three.js** (MIT). `web/build.mjs` bündelt beides mit esbuild zu einem Skript von
  etwa 580 KB (150 KB gepackt) mit dem Lizenztext von three.js. Die Website lädt es als eigene Datei, wenn das
  Thema geöffnet wird; in der Offline-Datei ist es eingebaut. Keine andere Seite wird angesprochen.
- Umrisse: Paket `natural_earth_map` wie auf der Karte. Jedes Land wird in Dreiecke zerlegt; Kanten über 5 Grad
  werden in der Mitte geteilt, damit das Land der Krümmung folgt. Ein Land steigt, indem es vom Erdmittelpunkt
  aus vergrößert wird. Umrisse mit weniger als drei Punkten (winzige Inseln) stehen nur in den Listen.
