# Das Weltmodell: Annahmen

*Englisches Original: [../../assumptions/world_model.md](../../assumptions/world_model.md)*

Jede Zahl von `scenarios/world_model.toml`, die nicht schon in den Annahmen seiner Teile steht, mit Quelle.
Formeln: [../formeln/weltmodell.md](../formeln/weltmodell.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Start | 2025 | das CO₂-Modell braucht ihn; die anderen Pakete reichen bis 2024 |
| Penn World Table | Mittel 2014–2023 (`until = 2023`) | die Tabelle endet 2023, wie in [klima_wirtschaft.md](klima_wirtschaft.md) |
| Armut | ab 2023: mittleres Einkommen, Streuung, Armutslinie, Nahrungslinie und BIP je Person | die Linien des Pakets sind die von 2023; das Einkommen von 2025 folgt dem Wachstum des BIP je Person seit 2023 |
| Länder | 159 | mindestens 1 Million Menschen 2024, ohne Kosovo und Puerto Rico; Lücken in den Daten: [weltschaetzungen.md](weltschaetzungen.md) |
| Emissionen außerhalb der 159 | `other_fossil` 1,18 Gt, `land_use_rest` 3,58 Mt, `ch4_rest` 0,565 Mt, `n2o_rest` 0,0117 Mt, `fgases_rest` 2,76 Mt CO₂-Äq., `so2_rest` 2,98 Mt pro Jahr | die Reste der Modelldateien (außerhalb der 177 Länder von `gcb_co2_2026`) plus die 33 der 177, die hier fehlen, minus die 15 Länder hier, die nicht zu den 177 gehören, aus den Paketen: CO₂ Mittel 2015–2024, Landnutzung Mittel dreier Modelle 2020–2024, Methan, Lachgas und F-Gase Mittel 2019–2023, SO₂ 2023; auf drei Stellen gerundet, geprüft von `world_model.rs`. Vor allem Schiffe, Flugzeuge und kleine Inseln |
| Bereiche dieser Reste | ±10 % fossil, ±50 % Landnutzung, ±25 % Methan, Lachgas, F-Gase, ±30 % SO₂ | eigene Wahl: 25 Jahre gleich gehalten, obwohl sich die Länder ändern werden |
| Bildung und Median-Einkommen auf die Kindersterblichkeit | die Faktoren werden multipliziert | Annahme: Beide Studien halten den anderen Einfluss nur teilweise fest, ein Teil der Wirkung kann also doppelt zählen |
