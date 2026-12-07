# Klima und Wasser: Annahmen

*Englisches Original: [../../assumptions/climate_water.md](../../assumptions/climate_water.md)*

Jede Zahl von `models/water_climate.toml` und `scenarios/water_climate.toml`, mit ihrer Quelle.
Formeln: [../formeln/klima_wasser.md](../formeln/klima_wasser.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Niederschlagsänderung je Grad (`rain_per_k`) | je Land, aus CMIP6 (SSP2-4.5, 2040–2059 gegen 1995–2014, Median der Modelle), geteilt durch 1,15 K | Climate Change Knowledge Portal der Weltbank (Paket `cckp_cmip6_2026`); Pattern Scaling: Die Änderung je Grad globaler Erwärmung gilt für jede Erwärmung; 2080–2099 unter SSP2-4.5 und SSP5-8.5 ergeben Werte innerhalb von 1–2 Punkten je Grad (Median über die Länder) |
| globale Erwärmung zwischen den Zeiträumen | 1,15 K | IPCC AR6 WG1: 2,0 °C in 2041–2060 unter SSP2-4.5 (Tabelle SPM.1) minus 0,85 °C in 1995–2014 (Cross-Chapter Box 2.3), beide gegenüber 1850–1900 |
| Erwärmung des Landes je Grad (`local_per_k`) | je Land, dieselben Daten | Land erwärmt sich schneller als die Meere (z. B. Spanien 1,3, Indien 1,0) |
| Abfluss-Elastizität (`runoff_elasticity`) | 2, Bereich 1–3 | Tang und Lettenmaier 2012, Geophys. Res. Lett. 39, L06403: Das Verhältnis von Abfluss- zu Niederschlagsänderung großer Flusseinzugsgebiete liegt etwa zwischen eins und drei; die Mitte |
| Abfluss je Grad Erwärmung des Landes (`runoff_heat`) | −0,04 je K, Bereich −0,06 bis −0,02 | Tang und Lettenmaier 2012: Der Abfluss fällt um etwa 2–6 % je Grad örtlicher Erwärmung in den meisten Einzugsgebieten Nordamerikas und der mittleren und hohen Breiten Eurasiens; die Mitte, für jedes Land verwendet |
| erneuerbares Wasser folgt dem Abfluss | die Änderung des Abflusses ist die Änderung des erneuerbaren Wassers nach Umweltabflüssen | der Nenner des Wasserstresses (SDG 6.4.2) |
| Erwärmung in den Wasserdaten (`water_warming_start`) | 1,36 K | der Wasserstress von 2022 steht für die Erwärmung 2024 (Forster u. a. 2025); die 0,05 °C dazwischen fehlen |
| Entnahme 2022 und ihre Sektoren | Wasserstress und Anteile von Landwirtschaft, Industrie, Haushalten 2022 | Weltbank WDI (FAO AQUASTAT), oft älter ([wasser_sektoren.md](../wasser_sektoren.md)) |
| Wachstum der Entnahme (`withdrawal_growth`) | 1 (0 = wie 2022) | Wahl des Szenarios |
| Industrie | wächst im Verhältnis zum BIP des CO₂-Modells | Wada u. a. 2016, Geosci. Model Dev. 9, 175–222 (WFaS): Entnahme der Industrie = Wasser je Wertschöpfung × Wertschöpfung × technischer Wandel; das BIP steht für die Wertschöpfung, und Industrie enthält hier die Kühlung von Kraftwerken (AQUASTAT) |
| Haushalte | wachsen im Verhältnis zu den Menschen (Bevölkerungsmodell der Engine), gleiches Wasser je Person | Wada u. a. 2016: Entnahme der Haushalte = Menschen × Wasser je Person; dass das Wasser je Person in armen Ländern mit dem Einkommen steigt (Strukturwandel), fehlt |
| Landwirtschaft | wie 2022 | bewässerte Fläche wie heute, wie die Getreidefläche der Erntemodelle |
| Wasser sparen (`water_saving`) | −1 % pro Jahr, Bereich −1,2 bis −0,3 % | Wada u. a. 2016, Tabellen A3–A4: jährliche Effizienzänderung von Industrie- und Haushaltswasser 0,3–1,2 %, in SSP2 0,6 % (arme Länder mit reichlich Wasser) bis 1,1 % (reiche Länder mit Wassermangel), aus historischen Raten (Flörke u. a. 2013); die Mitte, für jedes Land gleich; gezählt ab 2024 (das Sparen 2022–2024 fehlt) |
| mittlerer Dürreindex (`spei_start`, `spei_per_k`) | je Land, SPEI-12 aus CMIP6 (dieselben Zeiträume und Modelle), Änderung geteilt durch 1,15 K | Climate Change Knowledge Portal der Weltbank (Paket `cckp_cmip6_2026`); die Änderung je Grad gilt als gleich für jede Erwärmung (spätere Zeiträume innerhalb 0,05–0,12 je K, Median über die Länder) |
| Erwärmung der Dürre-Startwerte (`spei_warming_ref`) | 0,85 K, Bereich 0,75–0,95 | IPCC AR6 WG1, Cross-Chapter Box 2.3: 1995–2014 gegenüber 1850–1900 |
| Dürrejahr (`drought_threshold`) | SPEI-12 bei oder unter −1, Bereich −2 bis −0,5 | McKee u. a. 1993 und Vicente-Serrano u. a. 2010: −1 mäßige, −1,5 schwere, −2 extreme Dürre |
| Streuung des jährlichen Index (`spei_spread`) | 1, Bereich 0,7–1,3 | Annahme: der SPEI ist auf eine Streuung von 1 standardisiert; die Jahreswerte eines Landes streuen mit 1 um das Mittel des Jahres, wie eine Normalverteilung; dass sich die Streuung selbst mit der Erwärmung ändert, fehlt |
| Normalverteilung als logistische Kurve (`probit_slope`) | 1,702 | Haley 1952 (angegeben bei Bowling u. a. 2009, J. Ind. Eng. Manag. 2, 114–127): weniger als 0,01 daneben |
| Länder | 152: die 177 von `gcb_co2_2026` mit Wasserdaten von 2022 | 25 fehlen (keine Wasserdaten) |
| Ausstoß außerhalb der 152 | `other_fossil` 2,09 Gt, `land_use_rest` 0,032 Gt, `ch4_rest` 11,6 Mt, `n2o_rest` 0,439 Mt, `fgases_rest` 0,047 Gt CO₂-Äq., `so2_rest` 6,25 Mt pro Jahr | die Reste der Modelldateien plus die 25 Länder: CO₂ Mittel 2015–2024 (0,363 Gt) und Landnutzung Mittel 2020–2024 (−0,001 Gt) aus den Paketen; Gase mit `tools/make_primap_gases_pack.py`, SO₂ mit `tools/make_ceds_so2_pack.py`, dieses Szenario als Regionsmenge |
