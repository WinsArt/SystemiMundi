# Das Weltmodell: Annahmen

*Englisches Original: [../../assumptions/world_model.md](../../assumptions/world_model.md)*

Jede Zahl von `scenarios/world_model.toml`, die nicht schon in den Annahmen seiner Teile steht, mit Quelle.
Formeln: [../formeln/weltmodell.md](../formeln/weltmodell.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Start | 2025 | das CO₂-Modell braucht ihn; die anderen Pakete reichen bis 2024 |
| Penn World Table | Mittel 2014–2023 (`until = 2023`) | die Tabelle endet 2023, wie in [klima_wirtschaft.md](klima_wirtschaft.md) |
| Armut | ab 2023: mittleres Einkommen, Streuung, Armutslinie, Nahrungslinie und BIP je Person | die Linien des Pakets sind die von 2023; das Einkommen von 2025 folgt dem Wachstum des BIP je Person seit 2023 |
| Länder | 87 | die von `gcb_co2_2026` mit Daten in jedem anderen Paket und in `food_water_climate.toml` |
| Emissionen außerhalb der 87 | `other_fossil` 7,52 Gt, `land_use_rest` 0,841 Gt, `ch4_rest` 74,2 Mt, `n2o_rest` 2,01 Mt, `fgases_rest` 0,281 Gt CO₂-Äq., `so2_rest` 21,6 Mt pro Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 90 fehlenden Länder aus den Paketen: CO₂ Mittel 2015–2024 (5,80 Gt), Landnutzung Mittel dreier Modelle 2020–2024 (0,808 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (66,7 Mt, 1,74 Mt, 249 Mt), SO₂ 2023 (16,1 Mt); auf drei Stellen gerundet, geprüft von `world_model.rs` |
| Bereiche dieser Reste | ±10 % fossil, ±50 % Landnutzung, ±25 % Methan, Lachgas, F-Gase, ±30 % SO₂ | eigene Wahl: 25 Jahre gleich gehalten, obwohl sich die Länder ändern werden |
| Bildung und Median-Einkommen auf die Kindersterblichkeit | die Faktoren werden multipliziert | Annahme: Beide Studien halten den anderen Einfluss nur teilweise fest, ein Teil der Wirkung kann also doppelt zählen |
