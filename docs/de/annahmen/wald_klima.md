# Wald und Klima: Annahmen

*English original: [../../assumptions/forest_climate.md](../../assumptions/forest_climate.md)*

Jede Zahl von `models/forest_carbon.toml` und `scenarios/forest_climate.toml`, die nicht schon in
[wald.md](wald.md) (Waldmodell) oder [klima_co2.md](klima_co2.md) (CO₂, Gase, Erwärmung) steht, mit Quelle.
Formeln: [../formeln/wald_klima.md](../formeln/wald_klima.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| CO₂ in der lebenden Biomasse eines Hektars Wald (`carbon_per_hectare`) | 263 t CO₂/ha (Bereich 150–600) | FAO Global Forest Resources Assessment 2020: 662 Gt Kohlenstoff in den Wäldern der Welt, 44 % davon in lebender Biomasse, auf 4,06 Mrd. ha = 72 t C/ha = 263 t CO₂/ha. Boreale Wälder halten weniger, tropische bis etwa 600. Boden, Streu und Totholz zählen nicht |
| Zeit, bis neuer Wald seinen Kohlenstoff aufgebaut hat (`regrowth_years`) | 20 Jahre (Bereich 10–60) | IPCC 2006 Guidelines, Band 4: Standard-Übergangszeit von 20 Jahren für umgewandelte Flächen; schnelle Plantagen etwa 10, boreale Wälder länger. Jedes Jahr nimmt der junge Wald 1/20 des noch fehlenden Kohlenstoffs auf |
| Referenzwald | Trend von 2014–2023 (Änderungsfaktor 1, keine Aufforstung) | das CO₂ aus Landnutzung des Global Carbon Budget enthält schon Rodung und Nachwachsen des Trends; nur der Unterschied dazu kommt hinzu, damit nichts doppelt zählt |
| gerodeter Wald | gibt seinen ganzen Kohlenstoff im Jahr der Rodung ab | Verbrennen und Verrotten sind schneller als das Nachwachsen; Holzprodukte, die Kohlenstoff speichern, zählen nicht |
| Nettofläche | die FAO-Waldfläche ist je Land der Saldo aus Rodung und neuem Wald | die FAO gibt keine Bruttorodung je Land und Jahr; Aufforstung in einem Land, das Wald verliert, gleicht zuerst Rodung aus |
| Lernjahre des Waldmodells | 2014–2023 (`until = 2023`), Wald von 2023 zum Start | die Walddaten enden 2023, das CO₂-Modell beginnt 2025 (CO₂-Daten bis 2024) |
| Länder | 171: die von `gcb_co2_2026`, die auch in `wdi_forest_2026` sind | Belgien, Hongkong, Luxemburg, Macau, Nauru und Sudan haben keine Waldfläche für alle Jahre |
| Ausstoß außerhalb der 171 | `other_fossil` 1,885 Gt, `land_use_rest` 0,0513 Gt, `ch4_rest` 10,5 Mt, `n2o_rest` 0,394 Mt, `fgases_rest` 0,0389 Gt CO₂-Äq., `so2_rest` 5,66 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 6 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (0,160 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (0,018 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (2,99 Mt, 0,125 Mt, 6,3 Mt), SO₂ 2023 (0,11 Mt); auf drei Stellen gerundet und von `forest_climate.rs` geprüft |

FAO (2020): Global Forest Resources Assessment 2020, Main report. Rom. IPCC (2006): 2006 IPCC Guidelines for
National Greenhouse Gas Inventories, Volume 4: Agriculture, Forestry and Other Land Use.
