# Staatsschulden mit Klimaschäden: Annahmen

*English original: [../../assumptions/finance_climate.md](../../assumptions/finance_climate.md)*

Jede Zahl von `scenarios/finance_climate.toml`, die nicht schon in [staatsfinanzen.md](staatsfinanzen.md) (Schuld)
oder [klimaschaeden.md](klimaschaeden.md) (BIP mit Schaden, CO₂, Erwärmung) steht, mit Quelle. Formeln:
[../formeln/staatsfinanzen_klima.md](../formeln/staatsfinanzen_klima.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Start | 2025: Schuld und Primärsaldo von 2024, wirksamer Zinssatz als Median von 2015–2024 | das CO₂-Modell braucht den Start 2025; das Schuldenpaket hat 2024 |
| Weg des Schadens | nur über das BIP-Wachstum | der Klimaschaden des Modells ist ein Verlust an BIP; direkte Kosten für die Haushalte sind nicht darin |
| Länder | 127: die von `gcb_co2_2026`, die auch in `pwt_11_0` und `imf_weo_fiscal_2026` sind | 50 der 177 CO₂-Länder haben keine Wachstums- oder Schuldendaten |
| Ausstoß außerhalb der 127 | `other_fossil` 3,23 Gt, `land_use_rest` 0,168 Gt, `ch4_rest` 26,9 Mt, `n2o_rest` 0,711 Mt, `fgases_rest` 0,0813 Gt CO₂-Äq., `so2_rest` 8,70 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 50 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (1,50 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (0,135 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (19,3 Mt, 0,442 Mt, 48,7 Mt), SO₂ 2023 (3,15 Mt); auf drei Stellen gerundet und von `finance_climate.rs` geprüft |
