# Bildung und Bevölkerung: Annahmen

*Englisches Original: [../../assumptions/education.md](../../assumptions/education.md)*

Jede Zahl von `models/education_births.toml` und `scenarios/education_population.toml` mit ihrer Quelle.
Formeln: [../formeln/bildung.md](../formeln/bildung.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Bildung der Frauen nach Alter und Stufe, drei Pfade | je Land und Jahr 2020–2100, SSP1, SSP2, SSP3 | Wittgenstein Centre Population and Human Capital Projections 2023, V15 (KC u. a. 2024, IIASA Working Paper WP-24-003; Paket `wic_education_2023`); SSP2 = Schulbildung breitet sich weiter aus wie bisher, SSP1 = schneller, SSP3 = der Anteil der Kinder in der Schule bleibt |
| Geburten je Frau nach Alter und Bildungsstufe | die von SSP2 in 2020–2025, für jedes Jahr behalten | dieselbe Quelle; im Index ändert sich nur die Bildung; dass die Geburten in jeder Stufe sinken, steckt in der UN-Vorausschau |
| die UN-Vorausschau folgt dem Mittelweg | `education_path = 0` lässt die UN-Geburten | die UN World Population Prospects 2024 erwarten, dass sich die Schulbildung weiter ausbreitet, wie SSP2; beide Vorausschauen liegen nahe beieinander, sind aber nicht gleich |
| Bildungspfad (`education_path`) | 0, Bereich −1 (SSP3) bis 1 (SSP1) | Wahl des Szenarios; Werte dazwischen mischen die Abstände |
| Beginn der Pfade | 2025: der Abstand eines Jahres ist der des Wittgenstein Centre fünf Jahre früher | die Wittgenstein-Szenarien trennen sich 2020 (Basisjahr); eine Simulation ab 2025 beginnt mit der UN-Vorausschau, daher kann der schnellere oder stockende Pfad erst dann beginnen |
| von der Schule verursachter Anteil (`causal_share`) | 0,5, Bereich 0–1 | Studien zu Schulreformen finden eine Wirkung der Schule auf die Geburten, aber kleiner als der Unterschied zwischen den Bildungsstufen: Osili und Long 2008 (J. Dev. Econ. 87, 57–75; Nigeria, kostenlose Grundschule: ein Schuljahr etwa 0,26 Geburten weniger vor dem 25. Lebensjahr), Breierova und Duflo 2004 (NBER WP 10513; Indonesien, Schulbau: frühe Ehen und Geburten sinken), Monstad, Propper und Salvanes 2008 (Scand. J. Econ. 110, 827–852; Norwegen, längere Schulpflicht: Geburten später, am Ende etwa gleich viele); das Wittgenstein Centre zählt den ganzen Unterschied (1); die Mitte |
| Geburten folgen dem Index | Geburten × (Index des Pfads / Index von SSP2), skaliert mit dem ursächlichen Anteil | der Index ist Kinder je Frau; die Geburten eines Jahres ändern sich annahmegemäß um denselben Anteil |
| Frauen von 20–39 Jahren, höhere Sekundarbildung oder mehr | auf der Seite und in den Ergebnissen gezeigt | die Alter mit den meisten Geburten; höhere Sekundarbildung (WIC-Stufen e5 und e6) ist die Stufe, die Studien zu Fruchtbarkeit und Bildung am meisten nutzen |
| Länder | 200 des Wittgenstein Centre | die UN-Daten umfassen einige kleine Gebiete mehr; sie sind nicht in diesem Szenario |
