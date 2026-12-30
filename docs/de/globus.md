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
| Geflüchtete im Land | `conflict_population` | `conflict.hosted_share` |
| Geflüchtete aus dem Land | `conflict_population` | `conflict.displaced_share` |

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
Auf jedem Land mit Daten stehen kleine Modelle. **Ihre Anzahl zeigt den Wert,** nicht ihre Größe:

| Ansicht | Modelle |
|---|---|
| Wald | Bäume auf so viel Fläche des Landes, wie der Wald bedeckt |
| Geflüchtete im Land, Geflüchtete aus dem Land | Zelte zwischen Figuren: der Anteil an den Menschen, maßstabsgetreu |
| Extreme Armut | orange Figuren zwischen grauen: der Anteil an den Menschen |
| Staatsschulden | 1 Münzstapel = 20 % des BIP: Schulden, Einnahmen und Ausgaben |
| Wasserstress | 1 Tropfen = 10 % des erneuerbaren Wassers: genutzt und übrig |
| Menschen | 1 Figur = 10 Millionen |
| CO₂, Einkommen, Nahrung, Kindersterblichkeit | 1 Schornstein = 1 t, 1 Münzstapel = 10.000 $, 1 Garbe = 20 % des Bedarfs, 1 Kerze = 5 Todesfälle je 1000 Geburten |

- **Anteile:** Ein Land hat 14 bis 150 gleichmäßig verteilte Plätze, auf mehr Fläche mehr. Die ersten davon, von der Mitte
  nach außen, gehören zum Anteil. Ein Teil eines Platzes ist ein Modell mit diesem Teil der Bildgröße: 0,5 % Geflüchtete
  auf 40 Plätzen sind ein Zelt von einem Fünftel. Nichts wird vergrößert, damit man es besser sieht.
- **Anzahlen:** Das letzte Modell ist auf dieselbe Weise kleiner gezeichnet; höchstens 150 von jeder Art.
- Der Platz eines Modells bedeutet nichts: Bäume stehen nicht dort, wo der Wald ist. Die Modelle neigen sich nach Norden,
  damit man sie nicht nur von oben sieht, und sind in kleinen Ländern kleiner.
- **Vergleichen:** Hat eine Ansicht mehrere Arten, zeigen Knöpfe alle oder nur eine davon.
- Einnahmen und Ausgaben sind die Zahlen des IWF für 2024. Das Modell berechnet nur die Schulden, sie bleiben also in
  jedem Jahr gleich.
- „Refugees living there“ sind Geflüchtete und Asylsuchende nach UNHCR. Nicht gezählt sind Palästinaflüchtlinge unter
  UNRWA, Venezolaner und andere mit anderem Status sowie Vertriebene im eigenen Land. 2025 sind es 0,5 % der Menschen der
  Welt und unter 1 % in 186 von 237 Ländern und Gebieten; am meisten hat der Libanon (13,7 %).

`tools/make_globe_models.py` baut die acht Modelle in Blender aus wenigen einfachen Formen mit einfarbigen Flächen und
eingerechneter Schattierung (eigene Arbeit, keine Bilder) und schreibt `web/globe/models.glb` (90 KB). Die Datei liegt im
Repository: Nur wer ein Modell ändert, braucht Blender 5.3:

```
blender --background --factory-startup --python tools/make_globe_models.py -- target/models.png
```

## Licht und Oberflächen
Die Sonne wandert mit der Kamera und wirft Schatten; dazu kommt weiches Licht von allen Seiten. Land und Meer bekommen
ihr feines Relief durch Normal-Maps, die `web/globe/surfaces.mjs` beim Start des Globus berechnet: keine Bilddateien,
nichts herunterzuladen. Das ist Schmuck: Das Relief ist ein Muster, keine Gebirge, und das Meer ist vor jeder größeren
Küste heller, das ist keine Tiefenkarte. Das Licht ist so eingestellt, dass die Länder die Farben der Legende behalten.
Der Grafiktreiber bereitet die Materialien im Hintergrund vor.

## Bedienung

Ziehen dreht, Scrollen oder zwei Finger zoomen, ein Klick wählt ein Land (das Land der ganzen Seite). Der
Abspielknopf läuft durch die Jahre. *Tour of all views* zeigt jede Ansicht und jeden ihrer Vergleiche 6 Sekunden lang,
während sich der Globus dreht, bis jemand etwas auswählt oder den Globus anfasst. Mit der Tastatur: Pfeiltasten drehen, Plus und Minus zoomen. Die fünf
höchsten und niedrigsten Länder sind Knöpfe, die Ländersuche erreicht jedes Land, und ein Diagramm zeigt seine
Jahre; nichts hängt also am Globus. Ohne WebGL steht dort ein Hinweis. Mit „Bewegung reduzieren“ im System
bewegt sich nichts von selbst. Der Globus zeichnet nur, wenn sich etwas ändert und das Thema offen ist.

## Technik

- `web/globe/globe.mjs` mit **three.js** (MIT). `web/build.mjs` bündelt beides mit esbuild zu einem Skript von
  etwa 780 KB (ungepackt; mit den kleinen Modellen) samt dem Lizenztext von three.js. Die Website lädt es als eigene Datei, wenn das
  Thema geöffnet wird; in der Offline-Datei ist es eingebaut. Keine andere Seite wird angesprochen.
- Umrisse: Paket `natural_earth_map` wie auf der Karte. Jedes Land wird in Dreiecke zerlegt; Kanten über 5 Grad
  werden in der Mitte geteilt, damit das Land der Krümmung folgt. Ein Land steigt, indem es vom Erdmittelpunkt
  aus vergrößert wird. Umrisse mit weniger als drei Punkten (winzige Inseln) stehen nur in den Listen.
