# Städte und Haushaltswasser: Annahmen

*English original: [../../assumptions/urban_water.md](../../assumptions/urban_water.md)*

Jede Zahl von `models/urban_water.toml` und `scenarios/urban_water.toml`, die nicht schon in
[klima_wasser.md](klima_wasser.md) oder [verstaedterung.md](verstaedterung.md) steht, mit Quelle. Formeln:
[../formeln/stadt_wasser.md](../formeln/stadt_wasser.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| `urban_water_ratio` | 2 (Bereich 1–4) | Annahme aus den Versorgungsstufen von Howard und Bartram 2003 (WHO, *Domestic water quantity, service level and health*): etwa 50 l am Tag mit einem Wasserhahn auf dem Grundstück oder in der Nähe, 100 l und mehr mit mehreren Hähnen im Haus; Haushalte in Städten haben viel öfter Hähne im Haus (WHO/UNICEF JMP). Keine Daten trennen das Haushaltswasser nach Stadt und Land |
| Stadtanteil 2022 | `wdi_urban_2026`, Reihe `urban_share` | das Jahr der Entnahmedaten von `wdi_water_sectors_2026` |
| Länder | 149: die von `water_climate.toml`, die auch in `wdi_urban_2026` sind | Bahrain, Kuwait und Singapur sind ganz städtisch und haben im Paket keinen Unterschied zwischen Stadt und Land |
| Ausstoß außerhalb der 149 | `other_fossil` 2,27 Gt, `land_use_rest` 0,0321 Gt, `ch4_rest` 11,8 Mt, `n2o_rest` 0,446 Mt, `fgases_rest` 0,0693 Gt CO₂-Äq., `so2_rest` 6,73 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 28 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (0,544 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (−0,001 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (4,24 Mt, 0,177 Mt, 36,7 Mt), SO₂ 2023 (1,18 Mt); auf drei Stellen gerundet und von `urban_water.rs` geprüft |
