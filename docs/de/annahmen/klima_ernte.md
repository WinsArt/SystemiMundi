# Klima und Ernte: Annahmen

*Englisches Original: [../../assumptions/climate_harvest.md](../../assumptions/climate_harvest.md)*

Modell: [../klima_ernte.md](../klima_ernte.md), Formeln: [../formeln/klima_ernte.md](../formeln/klima_ernte.md).
Das CO₂- und das Erntemodell behalten ihre Annahmen ([klima_co2.md](klima_co2.md), [getreide.md](getreide.md)).

| Wahl | Wert | Warum |
|---|---|---|
| Verlust je Grad (`heat_loss`) | 0,06 je K, Bereich 0–0,08 | Zhao u. a. 2017, PNAS 114: Jedes Grad globaler Erwärmung senkt die Welterträge von Weizen um 6,0 %, Reis um 3,2 % und Mais um 7,4 %, ohne CO₂-Düngung, wirksame Anpassung und Züchtung; 0,06 ist eine gerundete Mitte für Getreide (ohne Gewichtung nach Fruchtart); 0 = alles ausgeglichen |
| Bezug (`warming_reference`) | 1,36 K, Bereich 1,1–1,7 | Forster u. a. 2025: menschengemachte Erwärmung 2024, dem letzten Lernjahr; der Ertragstrend enthält die Erwärmung bis dahin schon |
| ein Anteil für alle | jedes Land verliert denselben Anteil | die Quelle nennt Weltmittel; Länderwerte bräuchten Fruchtanteile und örtliche Temperaturen |
| Länder | 158: die CO₂-Menge mit Getreidefläche und -ertrag in jedem Jahr 2015–2024 | beide Modelle brauchen dieselben Regionen |
| Landnutzung außerhalb der 158 (`land_use_rest`) | 0,048 Gt pro Jahr, fest | Global Carbon Budget 2026 v0.1, Landnutzungsdatei je Land: Global minus die 158 Länder, Mittel der drei Modelle 2020–2024 (0,033 Gt außerhalb der 177 plus 0,015 Gt der 19 hier fehlenden) |
| Methan und Lachgas außerhalb der 158 (`ch4_rest`, `n2o_rest`) | 8,52 Mt CH₄ und 0,287 Mt N₂O pro Jahr, fest | PRIMAP-hist v2.6: EARTH minus die 158 Länder, Mittel 2019–2023 (tools/make_primap_gases_pack.py mit scenarios/food_climate.toml als Regionsmenge) |
| fossiles CO₂ außerhalb der 158 (`other_fossil`) | 1,87 Gt pro Jahr, fest, Bereich 1,6–2,1 | Global Carbon Budget 2026 v0.1: Welt minus die 177 Länder (1,725 Gt) plus die 19 hier fehlenden (0,145 Gt), Mittel 2015–2024 |
| Erwärmung desselben Jahres | das Getreidemodell liest `co2.warming` des Jahres | Erträge reagieren auf die Temperatur der Saison, nicht des Vorjahres |
