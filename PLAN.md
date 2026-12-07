# SystemiMundi: Projektplan

Stand: 5. Dezember 2026. Umsetzung mit Claude Code (Opus) auf dem eigenen Rechner.

## Ziel
Eine offene Simulations-Engine, die Teile der Welt möglichst realistisch und nachvollziehbar abbildet.
Sie ist die Grundlage für zwei getrennte Anwendungen: eine Simulation (auch als Lernmaterial für Schulen)
und später ein rundenbasiertes Spiel mit KI-Gegenspielern (Browser, Steam Deck, Smartphone).

## Grundsätze
- Engine ohne Oberfläche, ohne Netzwerkzugriff
- Gleicher Startwert und gleiche Eingaben ergeben gleiche Ergebnisse, nativ und im Browser
- Jede Annahme ist sichtbar, änderbar und dokumentiert
- Daten, Annahmen und Szenarien sind getrennt; jede Datenquelle hat Quelle, Abrufdatum und Lizenz
- Keine Behauptung "unverzerrt": Sensitivität zeigen, mehrere Sichtweisen zulassen
- Politik und Konflikt liefern Szenarien, keine Prognosen

## Technik
- Sprache: Rust
- Browser: WebAssembly (wasm-bindgen), zuerst eine schlichte Weboberfläche ohne Konto
- Spiel: später, z. B. Godot mit godot-rust. Web-Export dort ist laut Anleitung experimentell:
  https://godot-rust.github.io/book/toolchain/export-web.html

- Hauptsprache Englisch (Code, Doku, Lernmaterial, Oberfläche); Deutsch als Übersetzung in docs/de/.
  Weboberfläche vorerst nur Englisch (Entscheidung 4. Dez. 2026)
- Module als Plugins: Rust-Trait `Module`, Einbindung beim Bauen; ab M4 zusätzlich Bestands-/Flussmodelle
  aus Dateien (ohne Rust). Details: docs/architecture.md

## Aufbau
    crates/core               Engine ohne Fachwissen: Zufall, Weltzustand, Modul-Trait, Ablauf, Szenarien
    crates/cli                Läufe und Vergleiche im Terminal, Ausgabe CSV/JSON
    crates/wasm               (M2) Anbindung für den Browser
    modules/water_allocation  erstes Modul (Lernmodell Wasser-Verteilung)
    modules/...               population, food, energy_climate, economy (später)
    scenarios/                Szenariodateien (TOML, versioniert)
    reference/                JS-Prototyp, Sollwerte, Generator, Web-Prototyp
    web/                      Oberfläche der Simulation
    data/                     Datensätze mit Quelle und Lizenzdatei je Quelle
    docs/                     Architektur, Determinismus, Annahmen, Formeln, Lernaufgaben (Englisch)
    docs/de/                  deutsche Übersetzung
    game/                     später, nutzt nur die Engine

## Meilensteine
| Nr. | Inhalt | Fertig, wenn |
|---|---|---|
| 1 ✅ | Kern und Wassermodul in Rust | Ergebnisse stimmen bitgenau mit reference/ überein, Tests grün (3. Dez. 2026) |
| 2 (in Arbeit) | Browserfassung (offline, ohne Tracking, Einsteiger- und Expertenansicht) | gleicher Startwert liefert im Browser und Terminal dasselbe – in Chromium und Node.js erfüllt; Firefox geprüft; offen: Safari, Screenreader-Durchgang, Unterrichtsmaterial erproben (docs/web.md, docs/teaching/) |
| 2b ✅ | Sensitivität (`sweep` über Annahmen-Bereiche) | Rangfolge der Regeln je Parameter sichtbar – Terminal und Webseite, bitgleich (4. Dez. 2026, docs/sensitivity.md) |
| – | Designdokument Regionen, Einheiten, Kopplung | vor dem zweiten Modul – entschieden 4. Dez. 2026, docs/coupling.md |
| 3 | Akteure reagieren (blockieren, Bündnisse, Abspaltungsdrohung) | Verhalten austauschbar, Regeln dokumentiert |
| 4 (in Arbeit) | Bevölkerung mit echten Daten; Bestands-/Flussmodelle aus Dateien | Quellen und Lizenzen geprüft – erledigt: Datenpaket-Lader, Lizenzprofile, Regionen-Sets, Länderliste (237, UN WPP 2024), Bevölkerung 1950–2100 als Datenreihe, `pack =` in `inputs`, Paket `historical_states` (Einträge am 5. Dez. 2026 an Gleditsch-Ward/CShapes 2.0 geprüft); Webseite: Pakete eingebaut, Länderansicht Bevölkerung 1950–2100 mit Grenzen der Zeit (docs/web.md); Bevölkerungsmodell als Bestand/Fluss mit „Was wäre wenn“-Reglern auf der Seite (docs/formulas/population.md); Altersgruppen 0–14, 15–49, 50–64, 65+ als eigenes Modell `population_ages` mit Altersdiagramm, Regler rechnen damit (docs/formulas/population_ages.md; Paket `un_wpp_2024_ages`, 237 Länder 1949–2100); historischer Modus „History: the year in numbers“: Raten je Land und Jahr (Geburten, Sterbefälle, Wanderung je 1000) als nur lesbare Regler; Weltkarte mit Staaten der Zeit ab 1990 (Natural Earth), davor 1950–1989 mit CShapes 2.0 (nur `open`, Zuordnung erzeugt und ungeprüft; Seitenbau `--profile commercial` ohne NC-Pakete); Bestands-/Flussmodelle aus Dateien ohne Rust: Modul `stock_flow`, Modell als Abschnitt der Szenariodatei mit Konstanten (Einheit, Bereich, Quelle), Datenreihen, gelesenen Variablen, Hilfsgrößen, Flüssen und Beständen; Formeln ohne versteckte Zahlen, Einheiten vor dem Start geprüft; das Bevölkerungsmodell als Datei rechnet bitgleich wie das Rust-Modul (5. Dez. 2026, docs/model_files.md); Modelldateien in `models/`, die Szenarien mit `include = [...]` einbinden (Getreide: Ernte, Bilanz, fester Handel, Weltmarkt; Ergebnisse bitgleich zu vorher, 6. Dez. 2026, docs/model_files.md); offen: später eigene Datenpakete auf der Seite hochladen (Ergänzung) (docs/data.md), weitere Modelle auf der Seite änderbar machen (erledigt: Getreide-Modell auf der Seite zeigen, ändern, rechnen, als Datei laden) |
| 5 (erfüllt für Bevölkerung) | Rückwärtstest ab 1990 | Kalibrier- und Testzeitraum getrennt, Abweichung ausgewiesen – erledigt: `[backtest]` im Szenario, `systemimundi backtest`, Abschnitt „Backtest“ auf der Seite mit Schaltern je Formel; Altersgruppen-Modell lernt nur aus Daten bis 1990 (Test „liest keine Daten nach 1990“) mit drei Formeln: Sterbekurve und Geburtenkurve (demografischer Übergang) aus allen Ländern, Wanderung in Menschen. Ergebnis 2023: Welt +4,0 % (ohne Formeln +28,6 %), Median der Länder 13,8 %, 98 von 237 innerhalb 10 %; Startjahre 1981 und 2001 ähnlich (docs/backtest.md). Nicht vorhersehbar bleiben Politik und Schocks (China, Iran, HIV, Kriege) |
| 6 (in Arbeit) | Nahrung, Energie und Klima, Wirtschaft (in dieser Reihenfolge) | je Modul eigener Datentest – erledigt: Getreide als Modelldatei (Paket `fao_cereals_2025`, FAOSTAT, 141 Länder, nur Profil `open` wegen der FAO-Zusatzbedingungen), gelernte Werte in Modelldateien (`learned`), Rückwärtstest ab 1990: Welt 2023 −4,5 % (naiv −39 %), Länder im Median schlechter als naiv (Fläche, Ertragsplateaus, Krisen), Fortschreibung bis 2050 mit Getreide je Person (docs/food.md); Getreide auf der Webseite (Land, Startjahr, Lernjahre; Modell als Datei änderbar; nur Bau `open`); Wassermodell mit echten Sektordaten erster Schritt erledigt (166 Länder, docs/water_sectors.md); Wasser → Ernte gekoppelt (erstes gekoppeltes Modell: Modelldatei liest die Gruppe „Agriculture“ von `water.supply_ratio`, Ertragsfaktor der FAO, Bewässerungsanteil aus Paket `fao_land_use_2026`; Ägypten verlöre nur mit erneuerbarem Wasser 30–43 % seines Getreides, docs/water_harvest.md); auf der Webseite Abschnitt „Harvest“ für das unter „Whose water?“ gewählte Land (Lauf gegen Trend, Ernte je Regel über 100 Läufe); Bevölkerung → Nahrung gekoppelt (zweites gekoppeltes Modell: Getreide je Person mit dem eigenen Altersgruppen-Modell, mit Faktoren 1 bitgleich zur UN-Reihe; auf der Seite Regler für Geburten, Sterbefälle, Wanderung; Geburten × 0,8 → 2050 9 % mehr Getreide je Person, docs/food_population.md); Ernährungsbilanz (Paket `fao_food_balances_2026`, 132 Länder: Ernte + Nettoeinfuhr wie 2014–2023, Anteile für Nahrung und Futter, Nahrungsenergie je Person gegen 2100 kcal; 2050 27 Länder mit 1,1 Mrd. Menschen unter dem Bedarf, ohne Getreidehandel 55 Länder mit 2 Mrd., docs/food_balance.md); auf der Webseite Abschnitt „Is there enough to eat?“ mit Reglern für Handel, Geburten, Bedarf; Weltmarkt ohne Preise (`total(...)` in Modelldateien: Summe über Regionen; jedes Land will die Versorgung je Person von 2014–2023, Überschüsse anteilig verteilt; es gibt genug Getreide, bis 2050 nur 4 Länder unter dem Bedarf statt 27; 2024 ließe ein Zehntel weniger Ernte überall 35 % der Einfuhrwünsche offen, docs/food_market.md); auf der Seite unter „Trade: world market“; offen: Preise und Kaufkraft im Weltmarkt (Einkommen je Person, Weltbank), Getreidelager als Puffer für schlechte Jahre (Lagerveränderung ist im Paket), Weltkarte „Nahrung je Person“ (Anteil am Bedarf, fester Handel / Weltmarkt), Rückwirkung Nahrung → Bevölkerung nur als wählbare Sichtweise, Verbindung zu Klima; Klima erster Schritt erledigt: CO₂ je Land mit der Kaya-Identität ohne Energie (Pakete `gcb_co2_2026` Global Carbon Budget 2026, CC BY 4.0, und `wdi_gdp_2026` Weltbank, vorerst nur `open`; Modelldatei `co2_kaya`, gelernte Werte mit `per` als Verhältnis zweier Reihen; 177 Länder, Welt 2050 32 Gt statt 37, Rückwärtstest ab 2010 Welt +4,5 %, naiv −19 %, docs/climate_co2.md); auf der Seite Abschnitt „Climate“ (Land, CO₂ oder je Person, Regler für Wachstum und CO₂ je Dollar); Erwärmung aus dem aufsummierten CO₂ erledigt (Modelldatei `co2_warming`, TCRE 0,45 °C je 1000 Gt nach IPCC AR6, Start 1,36 °C Ende 2024 nach Forster u. a. 2025, dazu Bunker/übrige Länder 1,73 Gt und Landnutzung 4,1 Gt pro Jahr fest; 2050 1,83 °C, mit −3 % CO₂ je Dollar pro Jahr 1,70 °C; auf der Seite mit Regler für die TCRE); CO₂ mit dem eigenen Bevölkerungsmodell gekoppelt (Szenario `climate_co2` liest `population_ages.total`, mit Faktoren 1 bitgleich zur UN-Reihe; Geburten × 0,8 → 2050 30,3 statt 32,1 Gt, Erwärmung nur 0,01 °C weniger; Regler „Births“ auf der Seite); CO₂ in der Luft erledigt (Modelldatei `co2_air`: Bestand ab 422,79 ppm NOAA 2024, Senken in Ozean und Land nehmen jedes Jahr 2,2 % des CO₂ über 278 ppm auf, kalibriert auf Global Carbon Budget 2014–2023; 2025 425,0 statt gemessen 425,6 ppm, 2050 462 ppm, bei −3 % pro Jahr Höchststand 437 ppm 2039); Klima → Ernte gekoppelt (drittes gekoppeltes Modell, Szenario `food_climate`, 158 Länder mit CO₂- und Getreidedaten: Getreideertrag sinkt um 6 % je Grad über 2024 nach Zhao u. a. 2017; 2050 3,84 statt 3,96 Mrd. t, −2,8 %; Modelle eines Moduls laufen jetzt in der Reihenfolge ihrer Lesebeziehungen, gegenseitiges Lesen im selben Jahr ist ein Fehler, docs/climate_harvest.md; auf der Seite Zeile „Harvest“ mit Regler); Energie in der Kaya-Zerlegung erledigt (Paket `eia_energy_2026`, EIA, gemeinfrei, 175 Länder; Modelldatei `co2_kaya_energy` mit Energie je Dollar und CO₂ je Energie, Szenarien `climate_energy` und `climate_energy_backtest`; 2050 31,3 Gt, mit sauberer Energie −3 %/Jahr 14,1 Gt, mit Effizienz −2 %/Jahr 18,4 Gt; Rückwärtstest ab 2010 Welt +1,3 % statt +4,5 %, aber Länder schlechter als naiv, daher bleibt `co2_kaya` die Hauptvorausschau); auf der Seite zwischen beiden Modellen wählbar (Regler für Effizienz und saubere Energie, Energie je Land und Welt im Text); Landnutzung je Land erledigt (Paket `gcb_land_use_2026`, Global Carbon Budget 2026, CC BY 4.0, drei Buchhaltungsmodelle BLUE/OSCAR/LUCE; Modelldatei `co2_land_use`: Mittel der Modelle 2020–2024 je Land, Regler für jährliche Änderung; Welt 4,41 Gt statt fester 4,1 Gt, Brasilien 1,43 Gt, China −0,16 Gt; Erwärmung 2050 1,84 °C, mit −5 %/Jahr 1,81 °C; Aruba, Bermuda, Hongkong, Macao fehlen in der Quelle und stehen als 0 im Paket); Senken, die bei Erwärmung schwächer werden, erledigt (`co2_air`: Senkenrate verliert 14 % je Grad über 1,19 °C, kalibriert auf den Einfluss des Klimawandels auf die Senken 2014–2023 laut Global Carbon Budget 2024, Land −0,87 und Ozean −0,17 GtC pro Jahr; 2050 468 statt 463 ppm, Erwärmung unverändert, weil die TCRE das schon enthält; Regler auf der Seite); offen: mehrere Ozeanschichten (CO₂-Aufnahme in mehreren Geschwindigkeiten) – geprüft und zurückgestellt: die Impulsantwort nach Joos u. a. 2013 über die Emissionen 1750–2024 (Global Carbon Budget 2026, Historical Budget) ergibt 2024 469 statt 423 ppm; mit einem angepassten Zeitfaktor stimmt 2024, aber 1959 liegt sie 6 ppm zu hoch und die Senken 2014–2023 bei 6,9 statt 5,4 GtC; bis 2050 ist das kalibrierte Einbox-Modell genauer; braucht ein Modell mit zustandsabhängigen Zeiten (wie FaIR), erst für Läufe über 2100 hinaus nötig; andere Treibhausgase erledigt (Paket `primap_gases_2024`, PRIMAP-hist v2.6, CC BY 4.0, 206 Länder, Methan und Lachgas 1990–2023; Modelldatei `co2_gases`: Gerade 2014–2023 je Land, neues Feld `until` für gelernte Werte aus Quellen, die früher enden; Erwärmung mit GWP* nach Smith u. a. 2021, Methan zählt vor allem mit seinem Anstieg; 2050 1,97 statt 1,84 °C, davon 0,13 °C aus Methan und Lachgas, mit −3 % Methan pro Jahr 1,77 °C; Regler auf der Seite; Bermuda fehlt in der Quelle und steht als 0 im Paket; PRIMAP bittet um eine Nachricht an den Autor bei Nutzung – Entscheidung des Inhabers); Aerosole und F-Gase erledigt (Paket `ceds_so2_2025`, CEDS v_2025_03_18, CC BY 4.0, 223 Länder, SO₂ 1990–2023; F-Gase als Reihe `fgases` im Paket `primap_gases_2024`, 44 kleine Länder ohne F-Gas-Daten als 0; Modelldatei `co2_aerosols`: fallende Länder fallen um Steigung/Mittel pro Jahr, steigende steigen um die Steigung; Aerosolwirkung −1,3 W/m² (AR6) im Verhältnis zum SO₂ der Welt, mit TCR 1,8 K in Grad; 2050 2,03 °C, davon 0,16 °C andere Gase und 0,03 °C Aerosole; −5 % SO₂ pro Jahr 2,33 °C; Ernte 2050 3,80 Mrd. t, −3,9 %; Regler auf der Seite); Paket `gcb_co2_2026` auf die endgültige Fassung des Global Carbon Budget 2026 heben, sobald es mehr als v0.1 gibt; Entscheidung des Inhabers, ob `wdi_gdp_2026` auch ins Profil `commercial` darf (Quellen ICP/Weltbank, Eurostat, OECD, IWF); Klima → Ernte je Fruchtart erledigt (Paket `fao_cereal_crops_2025`, FAOSTAT, nur `open`: Anteile von Weizen, Reis, Mais je Land 2015–2024; Verluste je Grad nach Zhao u. a. 2017 gewichtet: Mais 7,4 %, Weizen 6,0 %, Reis 3,2 %, übriges Getreide 6 %; Länder 3,2–7,4 % je Grad, Bangladesch 3,5 %, USA 7,1 %; Welt 2050 3,82 Mrd. t, −3,5 %; Regler „heat_scale“ für Anpassung 0–150 %); offen: Temperatur je Land in der Ernte (die Länderwerte von Zhao u. a. sind nicht frei zugänglich; braucht Empfindlichkeit je Grad örtlicher Erwärmung); Klima → Wasser erledigt (Paket `cckp_cmip6_2026`, Climate Change Knowledge Portal der Weltbank, CMIP6, CC BY 4.0, nur `open`: Niederschlags- und Temperaturänderung je Grad globaler Erwärmung je Land; Modelldatei `water_climate`, Szenario `water_climate` mit 152 Ländern: Wasser je Grad = 2 × Regenänderung − 4 % × eigene Erwärmung (Tang und Lettenmaier 2012), Wasserstress mit der Entnahme von 2022; 2050 haben 92 Länder weniger Wasser, Mittelmeer −10 bis −13 %, Tunesien 99 → 113 %, Indien +6 %; Einheit `%` in Modelldateien; Regler auf der Seite); Dürren erledigt (Dürreindex SPEI-12 aus demselben Paket `cckp_cmip6_2026`, jetzt 232 Länder: Mittel 1995–2014 und Änderung je Grad; Modelldatei `water_climate`: Wahrscheinlichkeit eines Dürrejahres (SPEI-12 ≤ −1) als Anteil einer Normalverteilung mit Streuung 1, logistisch genähert; 2050 bekommen 117 von 152 Ländern häufiger Dürrejahre, 56 statt 19 Länder haben mehr als eines von drei Jahren, Spanien 29 → 44 %, Marokko 45 → 70 %, Indien 12 → 11 %; in Wüsten übertreibt der Index; Text auf der Seite); Wassermangel und Dürren → Ernte für alle Länder erledigt (fünftes gekoppeltes Modell, Szenario `food_water_climate` mit 140 Ländern: Ertrag = Trend × Hitze × Bewässerung × Dürren; Bewässerungswasser fehlt, wenn der Wasserstress über 100 % steigt, gegenüber 2022, FAO ky = 1; ein Dürrejahr kostet 10 % der Ernte nach Lesk u. a. 2016, gezählt wird die Änderung der Dürre-Wahrscheinlichkeit seit 2024; Paket `fao_land_use_2026` jetzt 187 Länder; Welt 2050 −4,3 % gegen den Trend, davon Hitze −3,8 %, Dürren −0,5 %, Bewässerung −0,02 %; nur 5 Länder ohne genug Bewässerungswasser, Ägypten −8,6 %, Jordanien −8,7 %; Zeile auf der Seite); Entnahme mit Bevölkerung und Wirtschaft erledigt (`water_climate`: Entnahme 2022 nach Sektoren, Haushalte wachsen mit den Menschen, Industrie mit dem BIP, beide sparen 1 % pro Jahr nach Wada u. a. 2016 (WFaS, 0,3–1,2 %), Landwirtschaft bleibt; 2050 wächst die Entnahme in 87 von 152 Ländern, DR Kongo +69 %, Deutschland −23 %; Ägypten 143 → 156 % Wasserstress, seine Ernte −14,5 % statt −8,6 %; Regler auf der Seite); offen: Wasser je Person steigt mit dem Einkommen in armen Ländern, neue Bewässerung, Entsalzung |
| 7 | Politik und Konflikt | als Szenarien gekennzeichnet |
| 8 | Spiel mit KI-Gegenspielern | zuerst Regeln, optional lokales Sprachmodell; Godot-Web vs. Bevy prüfen |

Datenkandidaten (Lizenz vor Nutzung prüfen, keine NC-Lizenzen): UN World Population Prospects,
Weltbank, FAOSTAT/AQUASTAT, Our World in Data, Global Carbon Project, Penn World Table.
Vorbild für gekoppelte Weltmodelle: World3.

## Weitere Themen (Wunsch des Inhabers, 6. Dez. 2026)
Noch nicht im Modell. Jedes Thema bekommt eigene Datenpakete (Lizenz vorher prüfen, keine NC-Daten im
Profil `commercial`) und koppelt nur über Variablen im `World`. Umstrittene Verbindungen nur als wählbare
Sichtweise (stark / schwach / kein Effekt).

| Thema | Wichtigste Verbindungen | Datenkandidaten |
|---|---|---|
| Bildung (erster Schritt erledigt) | Schuljahre der Frauen → Geburten → Bevölkerung → Nahrung, Wasser, CO₂; Bildung → Produktivität, Gesundheit. Erledigt: Paket `wic_education_2023` (Wittgenstein Centre 2023, V15, CC BY 4.0, beide Profile, 200 Länder), Modelldatei `education_births`, Szenario `education_population`: Bildungspfad −1 (SSP3, Stillstand) bis +1 (SSP1, schneller), Fruchtbarkeitsindex mit festen Geburten je Bildungsstufe, ursächlicher Anteil 0,5; neue Option `birth_change` im Altersgruppen-Modell; Welt 2100 9,83 / 10,17 / 10,80 Mrd., Niger 79 / 91 / 105 Mio.; Regler auf der Seite (docs/education.md). Offen: Bildung → Sterblichkeit, Einkommen, Wanderung; Bildung mit den anderen gekoppelten Szenarien (Nahrung, Wasser, CO₂) | Wittgenstein Centre (Bildung je Alter, Vorausschau), Barro-Lee, UNESCO UIS, Weltbank WDI |
| Tierproduktion und Fleischkonsum (erster Schritt erledigt) | Einkommen → Fleisch, Milch, Eier je Person; Futter → Getreide (Konkurrenz mit Nahrung); Wasser für Futter und Tränke; Weide und Futterfläche → Rodung, CO₂; Methan (Rinder), Lachgas (Dünger, Gülle); Massentierhaltung → Antibiotikaresistenzen, Zoonosen (nur als Sichtweise). Erledigt: Paket `fao_meat_2026` (FAOSTAT, nur `open`, 127 Länder), Modelldatei `livestock_meat`, Szenario `food_livestock`: Fleisch je Person folgt dem BIP je Person auf einer über 127 Länder angepassten Kurve (Elastizität 1,0 arm bis 0,2 reich), Futter folgt dem gegessenen Fleisch und geht von der Nahrung ab; 2050 398 Mt Fleisch, 36 statt 25 Länder unter dem Bedarf (Ägypten 119 → 94 %), mit −2 % Fleisch pro Jahr 25; Regler auf der Seite (docs/livestock.md). Offen: Fleischarten mit eigenem Futter je kg, Milch und Eier, Methan der Rinder ins Klima, Weidefläche, Weltmarkt mit Futter | FAOSTAT (Tierbestände, Produktion, Ernährungsbilanzen), PRIMAP-hist (Methan nach Sektor) |
| Wirtschaft (erster Schritt erledigt) | BIP aus Arbeit, Kapital, Produktivität statt Trendlinie; Rückwirkung von Klima, Ernte, Bildung. Erledigt: Paket `pwt_11_0` (Penn World Table 11.0, CC BY 4.0, 140 Länder, mit Wachstumszerlegung), Modelldatei `economy_growth`, Szenarien `economy_growth` und `economy_backtest`: Solow-Modell je Land (Kapital aus Investitionen und Abschreibung, Arbeitskräfte = 15- bis 64-Jährige des Bevölkerungsmodells, Humankapital und Produktivität wachsen wie 2014–2023, Produktivität zwischen 10. und 90. Perzentil gehalten); Welt-BIP 2024–2050 +2,1 % pro Jahr (Gerade 1,8 %), alternde Länder wachsen langsamer (Japan, Deutschland); Rückwärtstest ab 2014 Welt −1,2 % (Gerade −3,6 %, naiv −26 %), Median der Länder 10,2 %; Regler auf der Seite (docs/economy.md). Offen: BIP aus dem Modell in CO₂, Fleisch und Wasser statt der Geraden, Aufholen armer Länder (Konvergenz), Erwerbsquote, Bildungsmodell → Humankapital, Klimaschäden | Penn World Table, Weltbank WDI |
| Forschung und Technik (erster Schritt erledigt) | Forschungsausgaben und Bildung → Effizienzraten (Wasser sparen, Energie je Dollar, Ertragsfortschritt) statt fester Raten; Ausbreitung zwischen Ländern. Erledigt: Paket `wdi_research_2026` (Weltbank WDI/UNESCO UIS, CC BY 4.0, nur `open`; FuE in % des BIP, Startwert je Land, 49 Länder ohne Meldung mit dem Median ähnlich reicher Länder), Modelldatei `research_productivity`, Szenario `economy_research`: zusätzliche FuE hebt das Produktivitätswachstum mit der privaten Rendite 25 % im Land und mit 30 % Spillover über alle Länder nach BIP (Hall, Mairesse, Mohnen 2010); mit FuE wie 2014–2023 bitgleich zum Wachstumsmodell; doppelte FuE überall 2050 Welt-BIP 402 statt 285 Bio. USD (Obergrenze, gleichbleibende Renditen), nur USA doppelt: USA +37 %, alle anderen +5 %; Regler auf der Seite (docs/research.md). Offen: Forschung → Effizienz von Wasser, Energie und Ertrag; Verzögerung bis zur Wirkung; Kosten der FuE; Spillover nach Handel und Entfernung; abnehmende Renditen | Weltbank WDI/UNESCO (Forschungsausgaben), WIPO (Patente) |
| Gesundheit (erster Schritt erledigt) | Lebenserwartung, Kindersterblichkeit ← Einkommen, Bildung, Wasser und Hygiene, Hitze; Seuchen → Sterblichkeit. Erledigt: Paket `wdi_health_2026` (Weltbank WDI: UN IGME, UN WPP, WHO/UNICEF JMP, CC BY 4.0, nur `open`, 133 Länder), Modelldatei `health_mortality`, Szenario `health_economy`: Kindersterblichkeit und Lebenserwartung bewegen sich mit dem BIP je Person des Wachstumsmodells und der einfachen Sanitärversorgung (über 133 Länder angepasst, R² 0,85 / 0,83) plus jährlicher Verschiebung 2014–2023; 2050 21 statt 36 Kinder je 1000 Geburten, 89,9 Mio. gestorbene Kinder 2024–2050, ohne Ausbau der Sanitärversorgung 103,6 Mio., dreimal so schnell 79,3 Mio.; Lebenserwartung 78,6 Jahre (UN: etwa 77 für die Welt); Regler auf der Seite (docs/health.md). Offen: Rückwirkung auf die Sterbefälle des Bevölkerungsmodells, Bildung der Mütter, Hitze, Seuchen | WHO, UN WPP, JMP (Wasser und Hygiene) |
| Armut und Ungleichheit (erster Schritt erledigt) | wer sich Nahrung leisten kann (mit Preisen im Weltmarkt). Erledigt: Paket `wb_pip_2026` (Weltbank PIP und Food Prices for Nutrition, CC BY 4.0, nur `open`, 122 Länder), Modelldatei `poverty_income`, Szenario `poverty_economy`: Einkommen je Land log-normal (Mittelwert und Median 2023), mittleres Einkommen wächst mit dem BIP je Person (Durchreichung 0,7 bei Konsum-, 1 bei Einkommenserhebungen wie PIP), Armuts- und Ernährungsgrenze je Land an die veröffentlichten Anteile 2023/2021 angepasst; neue Formel-Funktion `normal(x)`; 2024 721 Mio. unter 3,00 $ am Tag (Weltbank 693), 2,52 Mrd. ohne bezahlbare gesunde Ernährung (2,55); 2050 839 Mio. (9,7 %), zunehmend in Afrika, 2,13 Mrd.; gleichere Einkommen (Streuung × 0,9) 744 Mio., gesunde Lebensmittel 30 % teurer 2,91 Mrd.; Regler auf der Seite (docs/poverty.md). Offen: Preise aus dem Weltmarkt für Getreide, Ungleichheit mit eigener Dynamik, Rückwirkung auf Gesundheit und Geburten | Weltbank PIP |
| Konflikte und Kriege (M7, erster Schritt erledigt) | Ursachen nur als Sichtweise (Dürre, Nahrungspreise, junge Bevölkerung ohne Arbeit, schwache Institutionen); Folgen: Ernte, Flucht, BIP, Wasserversorgung. Erledigt: Paket `unhcr_displacement_2026` (UNHCR Refugee Population Statistics Database und UCDP-Kampftote über Weltbank WDI, CC BY 4.0, nur `open`, 237 Länder), Modelldatei `conflict_displacement`, Szenario `conflict_displacement`: Kriege nur als Sichtweise (21 Länder mit mindestens 1000 Kampftoten in einem Jahr 2015–2024, Regler für ihre Heftigkeit), Folge Flucht (siehe nächste Zeile); Kampftote erklären die Flucht kaum (R² 0,1), daher keine angepasste Wirkung (docs/conflict.md). Offen: Folgen für Ernte, BIP und Wasser; Ursachen als umschaltbare Sichtweisen; ACLED nicht genutzt | UCDP (Uppsala Conflict Data Program), ACLED-Bedingungen prüfen |
| Migration und Flucht (erster Schritt erledigt) | ← Konflikt, Dürre, Einkommensgefälle; → Bevölkerung anderer Länder. Erledigt: Geflüchtete und Asylsuchende je Herkunfts- und Aufnahmeland als Bestand: jährliche Flucht je Land wie 2015–2024 (zusammen 3,0 Mio., 2,0 Mio. aus Kriegsländern), Rückkehr 2,59 % im Jahr (Weltrate 2015–2024), Aufnahmeländer behalten ihren Anteil; 2024 39,0 Mio., 2050 77,6 Mio., mit Frieden in den Kriegsländern 39,3 Mio., mit Frieden und doppelter Rückkehr 24,6 Mio.; Regler auf der Seite (docs/conflict.md). WDI-Flüchtlingsreihen (SM.POP.REFG*) waren am 6. Dez. 2026 fehlerhaft (Syrien 44 Mio.), daher die UNHCR-Schnittstelle. Offen: Dürre und Einkommensgefälle als Ursachen, Ziel nach Nachbarschaft, Rückwirkung auf die Bevölkerung, Binnenvertriebene (IDMC, andere Bedingungen) | UN DESA, UNHCR |
| Verstädterung (erster Schritt erledigt) | Haushaltswasser, Energie, Ackerland. Erledigt: Paket `wdi_urban_2026` (Weltbank WDI aus UN World Urbanization Prospects, CC BY 4.0, nur `open`, 204 Länder), Modelldatei `urban_share`, Szenarien `urban_population` und `urban_backtest`: Stadtanteil mit dem Wachstumsunterschied Stadt–Land wie die UN (ln(Stadt/Land) steigt jedes Jahr gleich, Steigung der zehn Jahre davor), Stadt- und Landbevölkerung aus dem Bevölkerungsmodell; 2050 64,9 % (UN 2018: 68 % Welt), Städte +1,5 Mrd., Land bleibt 3,4 Mrd.; ohne Verstädterung sinkt der Weltanteil auf 55 %; Rückwärtstest 2014–2023 Median-Fehler 2,1 % (naiv 3,7 %); Regler auf der Seite (docs/urban.md). Offen: Haushaltswasser, Energie, Ackerland; Annäherung an ein Weltmuster wie bei den UN; einheitliche Bestimmung (Degree of Urbanisation) | UN World Urbanization Prospects |
| Meeresspiegel (erster Schritt erledigt) | Küstenbevölkerung und Ackerland (z. B. Bangladesch, Nildelta). Erledigt: Modelldatei `sea_level`, Szenario `climate_sea_level`: mittlerer Meeresspiegel halb-empirisch (Rahmstorf 2007) aus der Erwärmung des Klimamodells, Empfindlichkeit 3,36 mm/Jahr/K und t0 −0,08 K angepasst an NOAA-Satellitendaten 1993–2024 (`tools/fit_sea_level.py`, Daten nicht im Repository); Paket `wdi_coast_2026` (Weltbank WDI aus CIESIN LECZ v3, CC BY 4.0, nur `open`): Menschen höchstens 5 m über dem Meer; neue Einheiten `m`, `m/year`; 2050 +16 cm gegenüber 2024 (23 cm gegenüber 1995–2014, IPCC AR6: 15–29 cm), Rate 4,9 → 7,1 mm/Jahr, 322 → 352 Mio. Menschen nahe am Meer; Regler auf der Seite (docs/sea_level.md); kein Rückwärtstest (Satellitenreihe zu kurz). Offen: Ackerland an der Küste, regionaler Anstieg, Überschwemmungen (mit Naturkatastrophen) | IPCC AR6 |
| Wälder und Artenvielfalt (erster Schritt erledigt) | Landnutzung ↔ CO₂, Ackerflächen. Erledigt: Paket `wdi_forest_2026` (FAO-Waldfläche über Weltbank WDI, CC BY 4.0, nur `open`, 201 Länder), Modelldatei `forest_species`, Szenarien `forest_species` und `forest_backtest`: Waldfläche mit der Steigung der zehn Jahre davor, Regler für Tempo und Aufforstung; Arten als Sichtweise über die Arten-Flächen-Beziehung (z = 0,25) gegenüber 1993; 2050 40,1 Mio. km² (2024: 41,0), Länder mit über 5 % Waldarten in Gefahr 26 → 38, Brasilien 59 → 50 % Wald; Rückwärtstest 2014–2023 Median-Fehler 0,9 % (naiv 2,0 %); Regler auf der Seite (docs/forest.md). Offen: Ursachen (Ackerland, Holz, Feuer), Kopplung an CO₂ aus Landnutzung, Waldqualität | FAO Forest Resources Assessment |
| Fischerei und Aquakultur (erster Schritt erledigt) | Eiweiß neben Getreide und Fleisch. Erledigt: Paket `wdi_fish_2026` (FAO-Fang und -Aquakultur über Weltbank WDI, CC BY 4.0, nur `open`, 204 Länder), Modelldatei `fish_production`, Szenarien `fish_production` und `fish_backtest`: Wildfang wie im Vorjahr (Regler), Aquakultur mit der Steigung der zehn Jahre davor (Regler), Fisch je Person mit dem Bevölkerungsmodell; 2050 339,5 Mt (2025: 238,6), 72 % gezüchtet, 35,6 kg je Person (29,2); ohne Wachstum der Zucht 24,6 kg; Rückwärtstest 2014–2023 alle Länder zusammen −0,04 % (naiv −18,3 %), je Land Median 21,6 % (naiv 24,2 %); Regler auf der Seite (docs/fishery.md). Offen: Fischbestände und Überfischung, Futter (Fischmehl, Soja) und Ackerland, Eiweiß und Verbrauch statt Erzeugung, wärmeres Meer | FAOSTAT Fishery |
| Staatsfinanzen und Schulden (erster Schritt erledigt) | können Länder Anpassung bezahlen. Erledigt: Paket `imf_weo_fiscal_2026` (IWF World Economic Outlook Okt. 2026, Datenbedingungen des IWF, nur `open`, 129 Länder), Modelldatei `finance_debt`, Szenarien `finance_debt` und `finance_backtest`, neue Lernmethode `median`: Schuldenquote mit wirksamem Zinssatz (Median 2014–2023, ±5 %), BIP-Wachstum des Wachstumsmodells, Primärsaldo von 2023 plus fiskalische Reaktion 0,01 (eigene Schätzung); 2050 zusammen 183 % des BIP (2023: 84 %), 58 Länder über 100 %; 2030 104 % (IWF mit Sparplänen 94 %); Rückwärtstest 2014–2023 je Land schlechter als Beibehalten (Median 43,5 % gegen 32,0 %), zusammen besser (−9,7 % gegen −25,4 %); Regler auf der Seite (docs/finance.md). Offen: Kopplung an Klimaanpassung und Katastrophen, Zinsen, die mit der Schuld steigen, Rückwirkung auf das Wachstum | IWF, Weltbank |
| Regierungsführung | Konfliktrisiko, Umsetzung von Politik (nur als Sichtweise) | V-Dem (Lizenz prüfen) |
| Naturkatastrophen | Überschwemmungen, Stürme → Ernte, BIP | EM-DAT (meist nur nichtkommerziell: höchstens Profil `open`) |

Vorgeschlagene Reihenfolge: Bildung → Tierproduktion → Wirtschaft → Forschung und Technik → Gesundheit,
Armut → Konflikte und Migration (M7) (erledigt bis 7. Dez. 2026). Danach (Wunsch des Inhabers, 7. Dez. 2026):
Verstädterung → Staatsfinanzen → Meeresspiegel → Wälder und Artenvielfalt → Fischerei → Naturkatastrophen.
Aus der Nahrung offen: Getreidelager als Puffer, Klima im Weltmarkt.

Schule: DSGVO (kein Tracking, keine externen Schriften/CDNs), offline nutzbar, barrierearm,
Material für Lehrkräfte, gestuft für Sek I und Sek II.

## Vision: Modi der Simulation (Wunsch des Inhabers, 5. Dez. 2026)
Alle Modi sind Ansichten auf dieselbe Engine, kein eigener Neubau. Reihenfolge und Details bleiben anpassbar.

| Modus | Inhalt | Baut auf |
|---|---|---|
| Historisch | nur ansehen: Regler zeigen je Jahr und Land die echten Werte (z. B. Geburtenrate DEU 1975) | Bevölkerung: erfüllt (Abschnitt „History: the year in numbers“, Raten je 1000 aus dem Altersgruppen-Modell, 5. Dez. 2026); weitere Module folgen mit ihren Daten |
| Einfacher Test | wenige ausgewählte Regler ausprobieren | „Was wäre wenn“-Regler (Bevölkerung: erfüllt) |
| Experte | alle Annahmen je Land setzen, tauschen, Läufe vergleichen | Annahmenliste mit Bereich und Quelle; fehlt: Regler je Land, Vergleich auf der Seite |
| Weltorganisation | Welt ohne Nationalstaaten, andere Regeln (z. B. freie Wanderung, Umverteilung) | Szenario wie M7; Regionen-Set „eine Welt“; braucht Wanderung und Wirtschaft |
| Realismus | alles wirkt auf alles: Verschmutzung breitet sich über Nachbarn und Flüsse aus, Seuchen wirken auf Sterblichkeit, Wohlstand auf Zufriedenheit usw. | Kopplung der Module über Variablen im `World` (docs/architecture.md, docs/coupling.md) |

Zusätzlich: **ganze Simulationsreihen** – wie wirkt sich A auf B aus unter Szenario X oder Y – als Vergleich
vieler Läufe (Ausbau von `sweep`/Vergleich, auch auf der Webseite).

Regeln für den Realismus-Modus:
- Jede Verbindung (A wirkt auf B) ist eine eigene Annahme mit Quelle, Einheit und Bereich.
- Gut belegte Verbindungen zuerst (Seuchen → Sterblichkeit, Wasser/Ernte → Ernährung, Ausbreitung von
  Verschmutzung). Umstrittene Verbindungen (z. B. Wohlstand → Kriminalität) nur als wählbare Sichtweisen
  (Szenario mit starkem, schwachem oder keinem Effekt), nie als feste Wahrheit.
- Ergebnisse als Bandbreite zeigen (Sensitivität), nicht als eine Linie.
- Erst wenn der Rückwärtstest (M5) die Entwicklung seit 1990 trifft, gilt ein gekoppeltes Modell als
  mehr als eine Erzählung.

Vorgeschlagene Reihenfolge: Altersgruppen → historischer Modus Bevölkerung → Rückwärtstest (M5) →
weitere Module mit wenigen, gut belegten Verbindungen (M6; Wassermodell mit echten Sektordaten, siehe unten)
→ Weltorganisation als Szenario (M7).

Idee Wassermodell mit echten Daten: Gruppen aus Sektordaten statt erfundener Gruppen – Landwirtschaft,
Industrie, Gemeinden (FAO AQUASTAT, Wasserentnahme nach Sektor), Stadt/Land (UN World Urbanization
Prospects), Beschäftigte nach Wirtschaftszweig (ILOSTAT), Fischerei (FAO). Zuordnung Gruppe → Sektor
als dokumentierte Annahme; Lizenzen vor Nutzung prüfen (FAO teils früher NC).
Erster Schritt erledigt (5. Dez. 2026): Paket `wdi_water_sectors_2026` (Weltbank WDI aus FAO AQUASTAT und
ILO, CC BY 4.0, vorerst nur `open`), Befehl `water-sectors`, Gruppen Landwirtschaft/Industrie/Haushalte
mit Entnahmeanteilen als Bedarf und Erwerbstätigen als Kopfzahl, Wasser aus der Wasserbelastung
(SDG 6.4.2); auf der Seite „Whose water?“ mit 166 Ländern (docs/water_sectors.md). Offen: Flussgebiete
und Jahreszeiten, Schwankung aus Daten, Stadt/Land, Fischerei. AQUASTAT-Bedingungen gelesen (6. Dez. 2026, docs/data.md): dieselben wie FAOSTAT; das WDI-Paket ist bei der Weltbank als CC BY 4.0 ohne Ausnahme gekennzeichnet; bleibt bis zur Entscheidung des Inhabers nur `open`.
Alte Werte gekennzeichnet (5. Dez. 2026): Die Weltbank wiederholt den letzten AQUASTAT-Wert, bis ein Land
neu meldet (2022 echt neu: nur 51 von 166 Ländern bei den Sektoranteilen; Pakistan Anteile von 2008).
Erledigt: Meldejahr je Land in `water-sectors` und auf der Seite; Werte 10 oder mehr Jahre alt rot
markiert (71 Länder); Hinweis, dass das Modell sinkendes Grundwasser nicht kennt (GRACE: Verluste z. B.
in Indien, Pakistan, Iran). Prüfen: neuere Werte direkt aus AQUASTAT, Flussgebiete aus
WRI Aqueduct (Lizenzen vorher prüfen).

## Prototyp als Referenz
reference/engine.js enthält das bisherige Wassermodell. Alle Zahlen darin sind erfunden.
reference/generate.js erzeugt referenz.json (byte-gleich) und Zusatzfälle in reference/cases/.
Die Weboberfläche des Prototyps liegt als Artifact „Wasser Simulation“ vor (Vorlage für M2).
Bekannte Schwächen:
- "Mehrheit" bedient kleine Gruppen immer zuletzt; eine Variante mit Minderheitenschutz fehlt
- Gruppen reagieren nicht strategisch
- Mitsprachebonus und Blockadeverlust prägen das Ergebnis stark

## Größe und Tempo der Webseite (Stand 5. Dez. 2026)
Die Seite ist eine einzige Datei mit allem darin (offline nutzbar, keine Nachladung).
- Heute: 9,2 MB roh, 3,2 MB gepackt (gzip); GitHub Pages liefert gepackt aus. Größte Teile: Paket
  Altersgruppen 2,7 MB (gzip 1,2), Paket Bevölkerung 3,1 MB (gzip 1,1), Engine 1,35 MB (als Text 1,8),
  CShapes 0,43 MB, Natural Earth 0,24 MB.
- Grenzen: bis etwa 8–10 MB **übertragen** (gzip) gut für Schulnetze und Handys; das Laden selbst ist
  nicht das Problem, sondern wie oft die Engine die Daten anfasst.
- Maßnahme 1 ✅ (5. Dez. 2026): Pakete nur **einmal** laden (`load_packs`, Funktionen `*_loaded`);
  ein Paket behält jede gelesene CSV-Datei und Zeitreihe. Ergebnisse byte-gleich (check.mjs).
  Gemessen in Node: „Was wäre wenn“ Altersgruppen 499 → 119 ms, Nachspielen 1950–2100 613 → 228 ms,
  Rückwärtstest 432 → 34 ms, Bevölkerung 33 → 15 ms (docs/web.md).
- Maßnahme 2, ab etwa **15 MB roh**: kompakter speichern – breite CSV (Region und Jahr nur einmal je
  Zeile), Pakete in der Datei gzip-gepackt und im Browser mit `DecompressionStream` entpackt.
- Maßnahme 3, ab etwa **30 MB roh oder mit Meilenstein 6** (Nahrung, Energie, Klima): Pakete online erst
  bei Bedarf nachladen; daneben bleibt eine Offline-Datei für Schulen zum Herunterladen.
- Paket `fao_cereals_2025`: 0,32 MB roh (nur im Bau `open`).
- Paket `wdi_water_sectors_2026`: 0,40 MB roh (nur im Bau `open`); Seite damit 10,4 MB roh (5. Dez. 2026).
- Paket `fao_land_use_2026`: 0,28 MB roh (nur im Bau `open`); Seite damit 10,7 MB roh (6. Dez. 2026).
- Paket `fao_food_balances_2026`: 0,29 MB roh (nur im Bau `open`); Seite damit 11,0 MB roh (6. Dez. 2026).
- Engine: mit dem Modul `stock_flow` (Modelldateien) 1,76 MB statt 1,45 MB (5. Dez. 2026). Kleiner machen,
  sobald es zählt: `opt-level = "s"` für den Browserbau oder `wasm-opt`; vorher prüfen, dass
  check.mjs byte-gleich bleibt.
- Rest der Rechenzeit (Altersgruppen ~120–230 ms): die Rechnung selbst und das große JSON-Ergebnis;
  erst angehen, wenn es auf der Seite spürbar wird.

## Veröffentlichung
- Entschieden: nur unveränderte Standardlizenzen, keine eigenen Vertragstexte (keine juristische Prüfung nötig).
  Engine Apache-2.0; Doku, Lernmaterial und Szenarien CC BY 4.0; Daten je Paket eigene Lizenz.
  Jeder darf alles, auch kommerziell. Das eigene Spiel (Design, Grafik, Texte, KI-Gegner) ist ein
  eigenes, geschlossenes Projekt und von der Engine-Lizenz nicht betroffen.
  NC-Daten erlaubt, aber nur im Lizenzprofil `open`; das Profil `commercial` lädt sie nie (docs/data.md).
- Vor dem ersten Push: Lizenztexte in LICENSES/, Rechteinhaber-Name in REUSE.toml bestätigen,
  keine Zugangsdaten im Repository
- Später: Wortmarke „SystemiMundi“ beim DPMA erwägen
- Veröffentlichen nur nach ausdrücklicher Freigabe

## Entscheidungen
- [x] Projektname: SystemiMundi
- [x] Entwicklungsrechner: Windows 11, Projekt unter C:\dev\SystemiMundi (außerhalb des Defender-Ordnerschutzes)
- [x] Zielalter Schulmaterial: gestuft, Sek I und Sek II
- [x] Sprache im Code: Englisch
- [x] Hauptsprache Doku und Oberfläche: Englisch; Doku zusätzlich Deutsch, Oberfläche vorerst nur Englisch
- [x] Plugins: Rust-Trait jetzt, Modelldateien später
- [x] Lizenz: Apache-2.0 (Code), CC BY 4.0 (Doku, Szenarien), Daten je Paket
