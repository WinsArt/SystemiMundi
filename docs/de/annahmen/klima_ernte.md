# Klima und Ernte: Annahmen

*Englisches Original: [../../assumptions/climate_harvest.md](../../assumptions/climate_harvest.md)*

Modell: [../klima_ernte.md](../klima_ernte.md), Formeln: [../formeln/klima_ernte.md](../formeln/klima_ernte.md).
Das CO₂- und das Erntemodell behalten ihre Annahmen ([klima_co2.md](klima_co2.md), [getreide.md](getreide.md)).

| Wahl | Wert | Warum |
|---|---|---|
| Verlust je Grad von Weizen, Reis, Mais (`wheat_loss`, `rice_loss`, `maize_loss`) | 0,060, 0,032, 0,074 je K, Bereich 0–0,1 | Zhao u. a. 2017, PNAS 114: Jedes Grad globaler Erwärmung senkt die Welterträge von Weizen um 6,0 %, Reis um 3,2 % und Mais um 7,4 %, ohne CO₂-Düngung, wirksame Anpassung und Züchtung (Mittel aus vier Arten von Studien) |
| Verlust je Grad von übrigem Getreide (`other_loss`) | 0,06 je K, Bereich 0,031–0,074 | Annahme: Die Studie nennt keinen Wert für Gerste, Sorghum, Hirse, Hafer; 6 % wie Weizen, die Mitte der Fruchtarten, die sie nennt (Soja 3,1 bis Mais 7,4 %) |
| Anteile der Fruchtarten | Mittel der jährlichen Anteile von Weizen, Reis (Rohreis) und Mais an der Getreideernte 2015–2024, je Land | FAOSTAT (`fao_cereal_crops_2025`, `fao_cereals_2025`); eine Fruchtart ohne Zeile in einem Jahr mit Getreide wird dort nicht angebaut (0) |
| `heat_scale` | 1, Bereich 0–1,5 | Szenariowahl: Anteil der Verluste, der nicht durch Anpassung, CO₂-Düngung und Züchtung ausgeglichen wird; 0 = alles ausgeglichen |
| Bezug (`warming_reference`) | 1,36 K, Bereich 1,1–1,7 | Forster u. a. 2025: menschengemachte Erwärmung 2024, dem letzten Lernjahr; der Ertragstrend enthält die Erwärmung bis dahin schon |
| Verluste je Fruchtart für jedes Land | jedes Land verliert nach seinen Fruchtarten; die Temperatur des Landes zählt nicht | die Werte der Studie sind Weltmittel je Grad globaler Erwärmung; ihre Länderwerte sind nicht frei zugänglich |
| Länder | 158: die CO₂-Menge mit Getreidefläche und -ertrag in jedem Jahr 2015–2024 | beide Modelle brauchen dieselben Regionen |
| Landnutzung außerhalb der 158 (`land_use_rest`) | 0,048 Gt pro Jahr, fest | Global Carbon Budget 2026 v0.1, Landnutzungsdatei je Land: Global minus die 158 Länder, Mittel der drei Modelle 2020–2024 (0,033 Gt außerhalb der 177 plus 0,015 Gt der 19 hier fehlenden) |
| Methan und Lachgas außerhalb der 158 (`ch4_rest`, `n2o_rest`) | 8,52 Mt CH₄ und 0,287 Mt N₂O pro Jahr, fest | PRIMAP-hist v2.6: EARTH minus die 158 Länder, Mittel 2019–2023 (tools/make_primap_gases_pack.py mit scenarios/food_climate.toml als Regionsmenge) |
| F-Gase außerhalb der 158 (`fgases_rest`) | 0,0403 Gt CO₂-Äquivalent pro Jahr, fest | PRIMAP-hist v2.6: EARTH minus die 158 Länder, Mittel 2019–2023 (dasselbe Werkzeug) |
| SO₂ außerhalb der 158 (`so2_rest`) | 5,78 Mt pro Jahr, fest | CEDS v_2025_03_18: Welt minus die 158 Länder 2023 (tools/make_ceds_so2_pack.py mit scenarios/food_climate.toml als Regionsmenge) |
| fossiles CO₂ außerhalb der 158 (`other_fossil`) | 1,87 Gt pro Jahr, fest, Bereich 1,6–2,1 | Global Carbon Budget 2026 v0.1: Welt minus die 177 Länder (1,725 Gt) plus die 19 hier fehlenden (0,145 Gt), Mittel 2015–2024 |
| Erwärmung desselben Jahres | das Getreidemodell liest `co2.warming` des Jahres | Erträge reagieren auf die Temperatur der Saison, nicht des Vorjahres |
