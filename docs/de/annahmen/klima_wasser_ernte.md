# Klima, Wasser und Ernte: Annahmen

*Englisches Original: [../../assumptions/climate_water_harvest.md](../../assumptions/climate_water_harvest.md)*

Jede Zahl von `scenarios/food_water_climate.toml`, die nicht schon in [klima_ernte.md](klima_ernte.md)
(Hitzeverluste) oder [klima_wasser.md](klima_wasser.md) (Wasser und Dürren) steht, mit ihrer Quelle.
Formeln: [../formeln/klima_wasser_ernte.md](../formeln/klima_wasser_ernte.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| ein Dürrejahr kostet (`drought_loss`) | 10 % der Getreideernte, Bereich 5–15 % | Lesk u. a. 2016, Nature 529, 84–87: Dürren 1964–2007 senkten die nationale Getreideproduktion der betroffenen Länder im Mittel um 10,1 % (Ertrag 5,1 %, Erntefläche 4,1 %); das Modell behält die Fläche und zieht alles vom Ertrag ab; 5 % = nur der Ertragsanteil |
| nur die Änderung der Dürre-Wahrscheinlichkeit zählt | gegenüber der Wahrscheinlichkeit bei der Erwärmung von 2024 (1,36 K) | der Ertragstrend 2015–2024 enthält die Dürrejahre dieses Klimas schon |
| Ertragsreaktion auf fehlendes Bewässerungswasser (`ky`) | 1,0, Bereich 0,9–1,25 | Doorenbos und Kassam 1979, FAO Irrigation and Drainage Paper 33 (wie [wasser_ernte.md](wasser_ernte.md)) |
| bewässerter Anteil | für Bewässerung ausgestattete Fläche / Ackerland 2024, höchstens 1 | FAOSTAT Land Use (Paket `fao_land_use_2026`); steht für den Anteil des Getreides, der Bewässerungswasser braucht |
| wann Bewässerungswasser fehlt (`full_use`) | Wasserstress über 100 % | SDG 6.4.2: über 100 % ist die Entnahme größer als das erneuerbare Wasser nach Umweltabflüssen; darunter gelten alle Entnahmen als gedeckt |
| Bewässerungswasser des Trends | das von 2022 | der Wasserstress 2022 (Weltbank WDI aus FAO AQUASTAT) ist der, mit dem der Ertragstrend erreicht wurde; ein Land über 100 % behält seinen Trend, solange sein Wasser nicht sinkt (Wiederverwendung, Grundwasser) |
| Länder | 140: die von `food_climate.toml` und `water_climate.toml` mit Ackerland und bewässerter Fläche in jedem Jahr 2014–2024 | 37 der 177 CO₂-Länder fehlen (kleine Länder und Gebiete sowie z. B. Irland, Island, Israel, Ukraine, Papua-Neuguinea) |
| Ausstoß außerhalb der 140 | `other_fossil` 2,25 Gt, `land_use_rest` 0,080 Gt, `ch4_rest` 13,2 Mt, `n2o_rest` 0,480 Mt, `fgases_rest` 0,0546 Gt CO₂-Äq., `so2_rest` 6,44 Mt pro Jahr | die Reste der Modelldateien plus die 37 Länder: CO₂ Mittel 2015–2024 (0,524 Gt); Landnutzung Global minus die 140, Mittel 2020–2024; Gase mit `tools/make_primap_gases_pack.py`, SO₂ mit `tools/make_ceds_so2_pack.py`, Landnutzung mit `tools/make_gcb_land_use_pack.py`, dieses Szenario als Regionsmenge |
