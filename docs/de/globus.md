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
Das Thema öffnet mit dem **Weltmodell** ([weltmodell.md](weltmodell.md)): neun Modelle in einem Lauf für 159 Länder.
Schraffierte Länder und „≈“ zeigen Werte, die auf Schätzungen beruhen; das Feld daneben nennt die ersetzten Startwerte
([annahmen/weltschaetzungen.md](annahmen/weltschaetzungen.md)).
Unter dem Globus stehen zehn Regler (Ernte, Hunger, Bildung, Sanitärversorgung, Geburten, Produktivität, Ungleichheit, CO₂ je Dollar, Hitzeverluste,
Sicht auf den Schaden). Es sind die gemeinsamen Einstellungen der anderen Themen (`web/levers.js`), gerechnet wird im
Hintergrund. Die Karten über dem Globus zeigen die Weltzahlen des Jahres und die Änderung gegenüber den Dateiwerten.
*Single models* zeigt stattdessen die Szenarien der Tabelle, mit mehr Ländern und ohne Regler; Wald und Geflüchtete
kommen immer von dort.

## Kleine Modelle
Sechs Ansichten tragen kleine Modelle auf den 45 bevölkerungsreichsten Ländern (soweit sie Daten haben): Städte für
Menschen, Fabriken für CO₂, Weizen für Nahrung, Wassertürme für Wasserstress, Bäume für Wald, Zelte für Geflüchtete.
Sie wachsen mit der Höhe des Landes, zeigen also denselben Wert noch einmal; ein Kästchen blendet sie aus. Sie stehen
an der Stelle des Landes, die am weitesten von Küste und Grenze entfernt ist, und bezeichnen keinen echten Ort.

`tools/make_globe_models.py` baut sie in Blender aus einfachen Formen mit einfarbigen Flächen und eingerechneter
Schattierung (eigene Arbeit, keine Bilder) und schreibt `web/globe/models.glb` (510 KB). Die Datei liegt im Repository: Nur wer ein Modell ändert,
braucht Blender 5.3:

```
blender --background --factory-startup --python tools/make_globe_models.py -- target/models.png
```

## Licht und Oberflächen
Die Sonne wandert mit der Kamera und wirft Schatten; dazu kommt weiches Licht von allen Seiten. Land, Meer, Ziegel,
Dachpfannen, Stahl und Stoff bekommen ihr feines Relief durch Normal-Maps, die Hochhäuser beleuchtete Fenster.
`web/globe/surfaces.mjs` berechnet diese Bilder beim Start des Globus: keine Bilddateien, nichts herunterzuladen. Das
ist Schmuck: Das Relief ist ein Muster, keine Gebirge, und das Meer ist vor jeder größeren Küste heller, das ist keine
Tiefenkarte. Das Licht ist so eingestellt, dass die Länder die Farben der Legende behalten. Der Grafiktreiber bereitet
die Materialien im Hintergrund vor.

## Bedienung

Ziehen dreht, Scrollen oder zwei Finger zoomen, ein Klick wählt ein Land (das Land der ganzen Seite). Der
Abspielknopf läuft durch die Jahre. Mit der Tastatur: Pfeiltasten drehen, Plus und Minus zoomen. Die fünf
höchsten und niedrigsten Länder sind Knöpfe, die Ländersuche erreicht jedes Land, und ein Diagramm zeigt seine
Jahre; nichts hängt also am Globus. Ohne WebGL steht dort ein Hinweis. Mit „Bewegung reduzieren“ im System
bewegt sich nichts von selbst. Der Globus zeichnet nur, wenn sich etwas ändert und das Thema offen ist.

## Technik

- `web/globe/globe.mjs` mit **three.js** (MIT). `web/build.mjs` bündelt beides mit esbuild zu einem Skript von
  etwa 1350 KB (350 KB gepackt; mit den kleinen Modellen) samt dem Lizenztext von three.js. Die Website lädt es als eigene Datei, wenn das
  Thema geöffnet wird; in der Offline-Datei ist es eingebaut. Keine andere Seite wird angesprochen.
- Umrisse: Paket `natural_earth_map` wie auf der Karte. Jedes Land wird in Dreiecke zerlegt; Kanten über 5 Grad
  werden in der Mitte geteilt, damit das Land der Krümmung folgt. Ein Land steigt, indem es vom Erdmittelpunkt
  aus vergrößert wird. Umrisse mit weniger als drei Punkten (winzige Inseln) stehen nur in den Listen.
