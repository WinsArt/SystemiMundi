# Wirtschaft, Klima und Wasser: Annahmen

*English original: [../../assumptions/water_economy.md](../../assumptions/water_economy.md)*

Jede Zahl von `scenarios/water_economy.toml`, die nicht schon in [klima_wirtschaft.md](klima_wirtschaft.md)
(BIP ins CO₂, Start 2025) oder [klima_wasser.md](klima_wasser.md) (Wasser) steht, mit Quelle. Formeln:
[../formeln/wasser_wirtschaft.md](../formeln/wasser_wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| BIP der Wasserentnahme | das BIP des Wachstumsmodells, weitergegeben vom CO₂-Modell | die Kopplung dieses Szenarios |
| Länder | 131: die von `water_climate.toml`, die auch in `pwt_11_0` stehen | 21 Wasserländer haben keine Wachstumsdaten |
| Emissionen außerhalb der 131 | `other_fossil` 2,57 Gt, `land_use_rest` 0,181 Gt, `ch4_rest` 22,0 Mt, `n2o_rest` 0,671 Mt, `fgases_rest` 0,0626 Gt CO₂-Äq., `so2_rest` 7,26 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 46 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (0,842 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (0,148 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (14,5 Mt, 0,402 Mt, 30,0 Mt), SO₂ 2023 (1,71 Mt); auf drei Stellen gerundet und von `water_economy.rs` geprüft |
