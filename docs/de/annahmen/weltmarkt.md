# Ernährungsbilanz mit Weltmarkt: Annahmen

*Englisches Original: [../../assumptions/food_market.md](../../assumptions/food_market.md)*

Modell: [../weltmarkt.md](../weltmarkt.md), Formeln: [../formeln/weltmarkt.md](../formeln/weltmarkt.md).
Die Annahmen der Ernährungsbilanz ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) gelten, nur dass die
Nettoeinfuhr vom Markt kommt.

| Wahl | Wert | Warum |
|---|---|---|
| Wunsch | Getreideversorgung je Person von 2014–2023 × Menschen des Jahres | hält Ernährung und Verwendung der Lernjahre; ein wachsendes Land möchte mehr |
| zuerst die eigene Ernte | ein Land verkauft nur, was über seinem Wunsch liegt | Ausfuhrländer schützen in knappen Jahren ihre eigene Versorgung (Ausfuhrstopps 2008, 2022) |
| Anteile | alle Einfuhrländer denselben Anteil ihres Wunsches, alle Ausfuhrländer denselben Anteil ihres Überschusses | die einfachste Regel ohne Preise; kein Land wird bevorzugt |
| keine Preise, kein Geld | jeder Wunsch zählt gleich | Preise und Kaufkraft sind nicht modelliert; das Ergebnis ist, was Handel höchstens leisten könnte |
| übrige Welt | Nettolieferung wie 2014–2023 (108 Mio. t im Jahr), mal `rest_of_world_factor` (1, Bereich 0–2) | die Länder außerhalb des Sets haben hier kein Erntemodell; 0 fragt „was wäre, wenn sie nichts liefern“ |
| `harvest_factor` | 1, Bereich 0,5–1,5 | Wahl im Szenario: die Ernte jedes Landes als Vielfaches ihres Trends in jedem Jahr, z. B. 0,9 für ein schlechtes Jahr überall |
| unverkauftes Getreide | bleibt beim Ausfuhrland als Versorgung | Lager unverändert (`cereal_no_stocks`); mit Lagern: [getreidelager.md](getreidelager.md) |
