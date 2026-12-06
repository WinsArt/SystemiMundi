# CO₂ mit der Kaya-Identität: Annahmen

*Englisches Original: [../../assumptions/climate_co2.md](../../assumptions/climate_co2.md)*

Modell: [../klima_co2.md](../klima_co2.md), Formeln: [../formeln/klima_co2.md](../formeln/klima_co2.md).

| Wahl | Wert | Warum |
|---|---|---|
| Lernjahre | die 10 Jahre vor dem ersten simulierten Jahr (2015–2024 für die Fortschreibung) | wie das Getreidemodell; lang genug für eine Gerade, kurz genug für die jüngste Richtung |
| BIP je Person | geht auf der Geraden der Lernjahre weiter; eine fallende Gerade wird nicht fortgeschrieben | ein fester Betrag pro Jahr ist ein vorsichtiges Wachstum (sein Anteil sinkt, je reicher das Land wird); eine Krise wird nicht bis 2050 fortgeschrieben |
| CO₂ je Dollar | ändert sich jedes Jahr um denselben Anteil wie am Ende der Lernjahre; ein steigender Anteil wird nicht fortgeschrieben | die Kohlenstoffintensität sinkt in den meisten Ländern seit Jahrzehnten; ein fester Anteil erreicht nie 0; eine steigende Intensität (z. B. ein neues Kohlekraftwerk) ist ein Einzelfall |
| `growth_factor` | 1, Bereich 0–2 | Szenariowahl: Wachstum des BIP je Person als Vielfaches der Lernjahre; 0 = kein Wachstum |
| `intensity_extra` | 0 pro Jahr, Bereich −0,1 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung des CO₂ je Dollar, z. B. −0,03 für eine schnellere Energiewende |
| Menschen | UN World Population Prospects 2024, mittlere Variante | dieselbe Bevölkerung wie die anderen Modelle |
| BIP | Kaufkraftparität, konstante internationale Dollar von 2021 (Weltbank) | vergleichbar über Länder und Jahre |
| CO₂ | territorial, fossile Brennstoffe und Zement, ohne Bunkertreibstoffe (Global Carbon Budget 2026, Version 0.1) | die übliche nationale Reihe; Version 0.1 ist eine erste Fassung |
| Länder | 177 mit CO₂ und BIP über 0 in jedem Jahr 1990–2024 | der Rückwärtstest ab 2000 braucht 1990–1999 |
| TCRE (`tcre`) | 0,00045 K je Gt CO₂ (0,45 °C je 1000 Gt), Bereich 0,00027–0,00063 | IPCC AR6 WG1, Zusammenfassung für politische Entscheidungsträger D.1.1: beste Schätzung und wahrscheinlicher Bereich; Forster u. a. 2025 nutzen denselben Wert |
| Erwärmung Ende 2024 (`warming_start`) | 1,36 K gegenüber 1850–1900, Bereich 1,1–1,7 | Forster u. a. 2025, Indicators of Global Climate Change 2024 (ESSD 17): menschengemachte Erwärmung 2024; gemessen war 2024 durch natürliche Schwankungen wärmer (1,52 °C) |
| fossiles CO₂ außerhalb der 177 Länder (`other_fossil`) | 1,73 Gt pro Jahr, fest, Bereich 1,5–2,0 | Global Carbon Budget 2026 v0.1: Welt minus die 177 Länder, Mittel 2015–2024 (1,725 Gt; etwa zwei Drittel Bunkertreibstoffe von Schiffen und Flugzeugen) |
| CO₂ aus Landnutzung je Land (`co2_land_use`) | Nettoemissionen (Rodung minus Nachwachsen), Mittel der drei Buchhaltungsmodelle BLUE, OSCAR, LUCE | Global Carbon Budget 2026 v0.1, Landnutzungsdatei je Land; die eigene Schätzung des Budgets ist das Mittel dieser Modelle |
| Start der Landnutzung | Mittel der 5 Jahre vor dem ersten gerechneten Jahr (2020–2024) | die Landnutzung sank von 6,5 Gt (2015, ein trockenes El-Niño-Jahr mit vielen Bränden) auf 4,3 Gt (2024); ein Zehnjahresmittel begänne 15 % über dem letzten Stand |
| `land_use_change` | 0 pro Jahr, Bereich −0,2 bis +0,05 | Szenariowahl: jährliche Änderung der Landnutzung jedes Landes, z. B. −0,05 für 5 % weniger pro Jahr; wo der Wert negativ ist (mehr Nachwachsen), schrumpft er ebenso |
| Landnutzung außerhalb der 177 Länder (`land_use_rest`) | 0,033 Gt pro Jahr, fest, Bereich 0–0,1 | Global Carbon Budget 2026 v0.1: Global minus die 177 Länder, Mittel der drei Modelle 2020–2024 |
| Aruba, Bermuda, Hongkong, Macao | Landnutzung 0 | nicht in der Quelle (keine eigenen Landnutzungsdaten, kaum Land); im Paket als 0 geschrieben, damit jedes Land der Menge einen Wert hat |
| `land_use_models` | 3 | die Zahl der Buchhaltungsmodelle im Mittel |
| Methan und Lachgas je Land (`co2_gases`) | Landessummen ohne Landnutzung, PRIMAP-hist v2.6, Szenario HISTCR | CC BY 4.0; Länderberichte zuerst, Daten Dritter (EDGAR, FAOSTAT), wo ein Land nichts meldet; v2.7 hat eine andere Lizenz |
| ihr Verlauf | die Gerade durch 2014–2023 je Land (gelernt bis 2023, ein Jahr bis 2024 weitergeführt), nie unter 0 | wie BIP je Person; die Quelle endet 2023 |
| `ch4_change`, `n2o_change` | 0 pro Jahr, Bereich −0,2 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung als Anteil, z. B. −0,03 für 3 % weniger pro Jahr |
| GWP100 von Methan (`gwp_ch4`) | 27,0, Bereich 27,0–29,8 | IPCC AR6 WG1 Tabelle 7.15: 27,0 nicht fossiles, 29,8 fossiles Methan; etwa zwei Drittel des menschengemachten Methans stammen aus Landwirtschaft und Abfall, ein Drittel aus Kohle, Öl und Gas |
| GWP100 von Lachgas (`gwp_n2o`) | 273, Bereich 155–391 | IPCC AR6 WG1 Tabelle 7.15: 273 ± 118 |
| Methan als erwärmungsgleicher Ausstoß (GWP*) | 0,28 × Menge + 85 Jahre × jährliche Änderung, mal GWP100 | Smith, Cain und Allen 2021, npj Climate and Atmospheric Science 4, 19: E* = GWP100 (4,53 E(t) − 4,25 E(t−20)); die 20-Jahres-Differenz als 20 × jährliche Änderung gilt für glatte Verläufe, wie sie das Modell hat |
| Lachgas als erwärmungsgleicher Ausstoß | GWP100 × Menge | bleibt etwa 110 Jahre, zählt also wie CO₂ |
| Gase außerhalb der 177 Länder (`ch4_rest`, `n2o_rest`) | 7,55 Mt CH₄ und 0,269 Mt N₂O pro Jahr, fest | PRIMAP-hist v2.6: EARTH minus die 177 Länder, Mittel 2019–2023 |
| Bermuda | Methan und Lachgas 0 | nicht in der Quelle; im Paket als 0 geschrieben, damit jedes Land der Menge einen Wert hat |
| F-Gase je Land (`co2_gases`) | HFKW, FKW, SF₆, NF₃ als CO₂-Äquivalent mit dem GWP100 des IPCC AR6, PRIMAP-hist v2.6; die Gerade durch 2014–2023 wie bei Methan | wie CO₂ gezählt; die meistgenutzten HFKW bleiben 15 Jahre oder weniger, daher wärmt eine gleichbleibende Menge weniger als gezählt; die Gerade kennt das Kigali-Abkommen nicht |
| `fgases_change` | 0 pro Jahr, Bereich −0,2 bis +0,05 | Szenariowahl, wie `ch4_change` |
| F-Gase außerhalb der 177 Länder (`fgases_rest`) | 0,0326 Gt CO₂-Äquivalent pro Jahr, fest | PRIMAP-hist v2.6: EARTH minus die 177 Länder, Mittel 2019–2023 |
| kleine Länder ohne F-Gas-Daten (44, z. B. Nauru) | F-Gase 0 | nicht in der Quelle; EARTH zählt sie auch nicht; im Paket als 0 geschrieben |
| SO₂ je Land (`co2_aerosols`) | alle menschlichen Quellen, CEDS v_2025_03_18 | CC BY 4.0; Kosovo (`srb (kosovo)`) als XKX; Andorra, Nauru, Tuvalu nicht in der Quelle, als 0 geschrieben |
| sein Verlauf | 2014–2023 fallend: um Steigung / Mittel von 2014–2023 pro Jahr (ein Anteil, nie unter 0); steigend: um die Steigung pro Jahr (eine Gerade) | ein Anteil für einen Anstieg wächst ohne Grenze (Bangladesch mit 13 % pro Jahr hätte 2050 das 25-Fache); eine Gerade für einen Rückgang erreicht in China nach wenigen Jahren 0 |
| `so2_change` | 0 pro Jahr, Bereich −0,2 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung als Anteil, z. B. −0,05 für 5 % weniger pro Jahr |
| SO₂ außerhalb der 177 Länder (`so2_rest`) | 5,55 Mt pro Jahr, fest | CEDS: Welt (mit Schiffen und Flugzeugen, 2,59 Mt) minus die 177 Länder 2023; das letzte Jahr, kein Mittel, weil Schiffe ihr SO₂ 2020 um drei Viertel senkten |
| SO₂ der Welt 1750 / 2019 (`so2_1750`, `so2_2019`) | 0,383 / 78,2 Mt | CEDS v_2025_03_18 |
| Aerosolwirkung 1750–2019 (`aerosol_erf`) | −1,3 W/m², Bereich −2,0 bis −0,6 | IPCC AR6 WG1 7.3.3, effektiver Strahlungsantrieb aller Aerosole, sehr wahrscheinlicher Bereich |
| Aerosolwirkung folgt dem SO₂ der Welt | im Verhältnis zum SO₂ der Welt minus dem von 1750 | Annahme: Sulfat ist der größte Teil der Aerosolwirkung; Ruß, Nitrat, organische Teilchen, der Ort des Ausstoßes und die Antwort der Wolken (keine Gerade) fehlen |
| vorübergehende Klimaantwort (`tcr`) | 1,8 K, Bereich 1,4–2,2 | IPCC AR6 WG1 7.5.5, wahrscheinlicher Bereich; rechnet die Änderung der Wirkung sofort in Grad um (die wirkliche Antwort braucht Jahre bis Jahrzehnte) |
| Wirkung von verdoppeltem CO₂ (`f2x`) | 3,93 W/m², Bereich 3,46–4,40 | IPCC AR6 WG1 7.3.2 |
| Ozon nach 2024 | in seiner Wirkung unverändert | noch nicht modelliert |
| CO₂ in der Luft 2024 (`ppm_start`) | 422,79 ppm | NOAA Global Monitoring Laboratory, globales Jahresmittel (co2_annmean_gl.txt, Fassung 2026-11; Unsicherheit 0,09 ppm) |
| CO₂ vor der Industrialisierung (`ppm_preindustrial`) | 278 ppm, Bereich 275–281 | Global Carbon Budget 2024 nach Gulev u. a. 2021: etwa 278 ppm im Jahr 1750 |
| Senkenrate (`sink_rate`) | 0,022 pro Jahr, Bereich 0,018–0,026 | kalibriert: Ozean 2,9 und Land 3,2 GtC pro Jahr 2014–2023 (Global Carbon Budget 2024, ± 0,4 und ± 0,9) geteilt durch das CO₂ über 278 ppm, Mittel der NOAA 2014–2023 408,65 ppm = 130,65 ppm = 277,5 GtC; der Bereich folgt der Unsicherheit der Senken |
| Senken wachsen mit dem CO₂ über 278 ppm | eine Gerade, eine Geschwindigkeit | das einfachste Bestandsmodell, bei dem die Konzentration fallen kann, wenn die Emissionen fallen; kein langsamer tiefer Ozean |
| Senken werden mit Erwärmung schwächer (`sink_weakening`) | 0,14 je K über `warming_sinks`, Bereich 0–0,25 | kalibriert: Der Klimawandel verkleinerte 2014–2023 die Landsenke um 0,87 ± 0,56 und die Ozeansenke um 0,17 ± 0,05 GtC pro Jahr (Global Carbon Budget 2024, Friedlingstein u. a. 2025, ESSD 17), 1,04 von 6,1 GtC bei 1,19 °C: 1,04 / 6,1 / 1,19 = 0,143; eine Gerade in der Erwärmung; 0 ergibt Senken, die nicht schwächer werden |
| Erwärmung der Kalibrierjahre (`warming_sinks`) | 1,19 K, Bereich 1,0–1,4 | Forster u. a. 2024, Indicators of Global Climate Change 2023, ESSD 16: menschengemachte Erwärmung 2014–2023 gegenüber 1850–1900 |
| Erwärmung, die die Senken spüren | die zu Jahresbeginn (aus `co2_warming`) | die Senken eines Jahres wirken während des Jahres; die Erwärmung an seinem Ende ist bei der Berechnung des Flusses noch nicht bekannt |
| Kohlenstoff je ppm (`gtc_per_ppm`) | 2,124 GtC | Global Carbon Budget 2024 nach Ballantyne u. a. 2012 |
| CO₂ je Kohlenstoff (`tco2_per_gtc`) | 3,664 · 10⁹ t CO₂ je Gt C | Molmassen 44,01 / 12,011 |
| Energie (Modell mit Energie) | gesamter Energieverbrauch (Primärenergie) der EIA, alle Quellen | gemeinfrei, je Land zurück bis 1980; die übliche Alternative (Energy Institute) hat noch ungelesene Bedingungen |
| Energie je Dollar, CO₂ je Energie | ändern sich jedes Jahr um denselben Anteil wie am Ende der Lernjahre; ein steigender Anteil wird nicht fortgeschrieben | wie CO₂ je Dollar; beide sind in den meisten Ländern gesunken |
| `efficiency_extra` | 0 pro Jahr, Bereich −0,1 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung der Energie je Dollar, z. B. −0,02 für mehr Effizienz |
| `carbon_extra` | 0 pro Jahr, Bereich −0,2 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung des CO₂ je Energie, z. B. −0,03 für sauberere Energie |
| Länder (Modell mit Energie) | 175: die 177 mit Energie über 0 in jedem Jahr 2000–2024 | Andorra und Tuvalu haben keine Energiereihe; ihr CO₂ (0,0005 Gt) bleibt in `other_fossil` |
