# Wirtschaft und Klima: Annahmen

*English original: [../../assumptions/climate_economy.md](../../assumptions/climate_economy.md)*

Jede Zahl von `scenarios/climate_economy.toml`, die nicht schon in [wirtschaft.md](wirtschaft.md)
(Wachstumsmodell) oder [klima_co2.md](klima_co2.md) (CO₂, Gase, Erwärmung) steht, mit Quelle. Formeln:
[../formeln/klima_wirtschaft.md](../formeln/klima_wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| BIP des CO₂-Modells | das BIP des Wachstumsmodells desselben Jahres | die Kopplung dieses Szenarios; ersetzt die Gerade des BIP je Person von 2015–2024 |
| Lernjahre des Wachstumsmodells | 2014–2023 (`until = 2023`), Start 2025 | die Penn World Table 11.0 endet 2023; das CO₂-Modell braucht den Start 2025 (CO₂-Daten bis 2024) |
| Kapital je BIP am Start | das von 2023, steht für 2024 | kein Wert für 2024 in der Penn World Table; im Median der 140 Länder änderte es sich 2013–2023 um etwa 1 % im Jahr (+0,7 % mit Vorzeichen, 1,2 % ohne), ein Jahr macht also wenig aus |
| Länder | 138: die von `pwt_11_0`, die auch in `gcb_co2_2026` stehen | Namibia und Serbien haben im Paket keine CO₂-Reihe; 39 der 177 CO₂-Länder haben keine Wachstumsdaten |
| Emissionen außerhalb der 138 | `other_fossil` 2,24 Gt, `land_use_rest` 0,173 Gt, `ch4_rest` 18,2 Mt, `n2o_rest` 0,510 Mt, `fgases_rest` 0,0494 Gt CO₂-Äq., `so2_rest` 6,90 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 39 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (0,513 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (0,140 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (10,6 Mt, 0,241 Mt, 16,8 Mt), SO₂ 2023 (1,35 Mt); auf drei Stellen gerundet und von `climate_economy.rs` geprüft. Bereich von `land_use_rest` 0,10–0,30 Gt |
