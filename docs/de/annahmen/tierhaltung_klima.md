# Fleisch und Klima: Annahmen

*English original: [../../assumptions/livestock_climate.md](../../assumptions/livestock_climate.md)*

Jede Zahl von `models/livestock_methane.toml` und `scenarios/livestock_climate.toml`, die nicht schon in
[tierhaltung.md](tierhaltung.md) (Fleisch) oder [klima_co2.md](klima_co2.md) (CO₂, Gase, Erwärmung) steht, mit
Quelle. Formeln: [../formeln/tierhaltung_klima.md](../formeln/tierhaltung_klima.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Methan der Tierhaltung | je Land, Mittel 2014–2023 | PRIMAP-hist v2.6, Kategorie 3.A (Verdauung und Dungwirtschaft), Paket `primap_gases_2024`, Reihe `ch4_livestock`; 98 Mt CH₄ im Jahr in den 124 Ländern, 118 Mt weltweit 2023 |
| Anteil des Tiermethans aus Fleisch (`methane_share`) | 0,6 (Bereich 0,4–0,8) | Gerber u. a. 2013 (FAO, GLEAM): vom Ausstoß der Tierhaltung Rindfleisch 41 %, Schweinefleisch 9 %, Büffel-, Schaf-, Ziegen- und Hähnchenfleisch zusammen etwa 10 %, Milch und Eier der Rest. Das sind Anteile aller Treibhausgase; übernommen als Anteil des Methans, das vor allem von Rindern kommt |
| Methan je kg Fleisch | ein Wert für alle Länder: 0,20 kg CH₄ je kg | `methane_share` × Tiermethan der 124 Länder ÷ das Fleisch, das sie gegessen haben (FAOSTAT, Mittel 2014–2023). Je Land wäre der Wert falsch, wo Tiere für Milch oder Arbeit gehalten werden (Indien) |
| Referenzfleisch | Einkommen auf der Geraden der Lernjahre (Wachstumsfaktor 1), keine Änderung der Ernährung | die Methan-Gerade von 2014–2023 enthält schon das Fleisch eines wachsenden Einkommens; nur der Unterschied dazu kommt hinzu, damit nichts doppelt zählt |
| Änderung des Methans für GWP* | die der Geraden plus die des zusätzlichen Methans, gegenüber dem Vorjahr | GWP* braucht die Änderung des echten Ausstoßes; das zusätzliche Methan des Vorjahres wird als Bestand geführt (0 vor dem ersten Jahr) |
| gegessen, nicht erzeugt | das Methan ändert sich in dem Land, das das Fleisch isst | das Tiermodell schreibt gegessenes Fleisch fort; Handel mit Fleisch ist nicht im Modell |
| Lernjahre | 2014–2023 für Methan und Fleisch (`until = 2023`); die Fleischkurve von `livestock_meat` mit 2015–2024 | PRIMAP-hist endet 2023; das CO₂-Modell beginnt 2025 |
| Länder | 124: die von `gcb_co2_2026`, die auch in `fao_meat_2026` und `primap_gases_2024` sind | 53 haben keine Fleisch- oder BIP-Daten für alle Jahre 2014–2023 (Russland, Ukraine, Kasachstan, Äthiopien, Belgien, Tschechien, viele kleine Inseln) |
| Ausstoß außerhalb der 124 | `other_fossil` 5,15 Gt, `land_use_rest` 0,440 Gt, `ch4_rest` 44,9 Mt, `n2o_rest` 1,27 Mt, `fgases_rest` 0,155 Gt CO₂-Äq., `so2_rest` 15,4 Mt im Jahr | die Reste der Modelldateien (außerhalb der 177 Länder) plus die 53 weggelassenen Länder aus den Paketen: CO₂ Mittel 2015–2024 (3,42 Gt), Landnutzung Mittel der drei Modelle 2020–2024 (0,407 Gt), Methan, Lachgas und F-Gase Mittel 2019–2023 (37,3 Mt, 1,00 Mt, 122,6 Mt), SO₂ 2023 (9,89 Mt); auf drei Stellen gerundet und von `livestock_climate.rs` geprüft |

Gerber, P. J. u. a. (2013): Tackling climate change through livestock – A global assessment of emissions and
mitigation opportunities. FAO, Rom.
