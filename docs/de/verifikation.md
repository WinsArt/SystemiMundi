# Wie wir die Zahlen prüfen

*Übersetzung. Maßgeblich ist die englische Fassung: [verification.md](../verification.md)*

Zwei verschiedene Fragen, die oft vermischt werden:

| Frage | Name | Beantwortet durch |
|---|---|---|
| Rechnet das Programm, was die Formeln sagen? | **Verifikation** | Tests, dieses Dokument |
| Beschreiben die Formeln die wirkliche Welt? | **Validierung** | Vergleich mit echten Daten (spätere Meilensteine) |

## Was die Referenz in `reference/` beweist – und was nicht

`reference/engine.js` ist der JavaScript-Prototyp, mit dem das Modell begann. Die Golden-Tests
(`modules/water_allocation/tests/golden.rs`) verlangen, dass die Rust-Engine seine Ergebnisse Bit für
Bit nachrechnet. Das beweist **eine** Sache: Bei der Übertragung von JavaScript nach Rust ging nichts
verloren. Es beweist **nicht**, dass der Prototyp richtig war – ein Fehler darin würde genauso exakt
nachgerechnet. Als Wächter bleiben die Golden-Tests nützlich: Jede unbeabsichtigte Änderung im
Rechenweg fällt sofort auf.

Das Bevölkerungsmodell hat eigene Prüfungen in `modules/population/tests/population.rs`: genaue
Wiedergabe der UN-Daten (ohne Toleranz), die Bilanz von Bestand und Flüssen in jedem Jahr, eine
Handrechnung und die Grenzfälle ([formeln/bevoelkerung.md](formeln/bevoelkerung.md)). Das
Altersgruppen-Modell wird in `modules/population/tests/ages.rs` geprüft (genaue Wiedergabe,
Handrechnung, Alterung, Grenzfälle, Raten des Jahres) und gegen die UN-Daten in `ages_un_data.rs`
([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)). Der Rückwärtstest
(`backtest_un_data.rs`) prüft, dass das Modell keine Daten nach 1990 liest
([rueckwaertstest.md](rueckwaertstest.md)).

Modelldateien (`modules/stock_flow/tests/`): Das Bevölkerungsmodell als Modelldatei liefert bitgleich
dieselben Zahlen wie das Rust-Modul, für jedes Land und Jahr und fünf Sätze von Faktoren
(`population_as_file.rs`); kleine erfundene Modelle werden von Hand nachgerechnet, auf die Bilanz
jedes Bestands und auf die Fehler geprüft, die eine Modelldatei melden muss (`models.rs`,
[modelldateien.md](modelldateien.md)). Das Getreidemodell liest im Rückwärtstest keine FAOSTAT-Daten
nach 1990 (gerechnet mit allen Daten und ohne jede spätere Zeile, bitgleich) und vergleicht alle 141
Länder (`cereals_fao_data.rs`, [nahrung.md](nahrung.md)). Das Wassermodell mit echten Ländern wird für
Ägypten von Hand nachgerechnet, für jedes Land seines Regionen-Sets geprüft, und der Text für das
Szenario sowie das Beispielszenario müssen dieselben Zahlen wie die Daten ergeben (`sectors.rs`,
[wasser_sektoren.md](wasser_sektoren.md)). Wasser und Ernte gekoppelt: In jedem Jahr des
Ägypten-Szenarios werden Wasserfaktor, Ertrag und Bewässerungsanteil aus dem Wert des Wassermodells und
dem Paket von Hand nachgerechnet, bitgenau; mit zehnmal so viel Wasser ist die Ernte gleich dem Trend;
eine unbekannte Gruppe ist ein Fehler, der die Gruppen nennt (`water_harvest.rs`,
[wasser_ernte.md](wasser_ernte.md)). Klima und Ernte gekoppelt: Die 158 Länder sind genau die CO₂-Länder mit Getreidedaten in jedem
Lernjahr; Hitzefaktor und Ertrag werden aus der Erwärmung desselben Jahres und den Anteilen von Weizen,
Reis und Mais aus den Paketen von Hand nachgerechnet, bitgenau; jedes Land verliert zwischen dem Verlust von
Reis und Mais, Bangladesch weniger als die USA; mit `heat_scale = 0` ist die Ernte bitgleich zum Trend; die Erwärmung liegt innerhalb von
0,01 °C am Klimaszenario; zwei Modelle, die sich im selben Jahr gegenseitig lesen, werden abgelehnt
(`climate_harvest.rs`, [klima_ernte.md](klima_ernte.md)). Klima und Wasser gekoppelt: Die 152 Länder sind genau
die CO₂-Länder mit Wasser- und CMIP6-Daten; Wasserfaktor und Wasserstress werden aus der Erwärmung desselben
Jahres und den Paketen von Hand nachgerechnet, bitgenau; Spanien und Marokko werden trockener, Indien
feuchter; ohne Empfindlichkeit und Wachstum der Entnahme ist der Wasserstress bitgleich zu den Daten; der
Entnahmefaktor (Haushalte mit den Menschen, Industrie mit dem BIP, 1 % Sparen pro Jahr) wird bitgenau
nachgerechnet; der mittlere Dürreindex und die
Wahrscheinlichkeit eines Dürrejahres werden bitgenau nachgerechnet, die meisten Länder bekommen häufiger
Dürrejahre, eine Schwelle von −2 senkt jede Wahrscheinlichkeit und lässt das Wasser gleich; die Erwärmung liegt weniger als
0,01 °C am Klimaszenario (`climate_water.rs`, [klima_wasser.md](klima_wasser.md)). Klima, Wasser und Ernte
gekoppelt: Die 140 Länder sind die der Ernte- und Wasserszenarien mit Bewässerungsdaten in jedem Jahr
2014–2024; Bewässerungsdeckung, Bewässerungs-, Dürre- und Hitzefaktor und der Ertrag werden bitgenau aus den
Werten desselben Jahres nachgerechnet; ohne Wasser- und Dürreverluste ist der Ertrag bitgleich Trend × Hitze
(`climate_water_harvest.rs`, [klima_wasser_ernte.md](klima_wasser_ernte.md)). Wirtschaft an CO₂, Fleisch und Wasser
gekoppelt: Die 138, 108 und 131 Länder sind die der CO₂-, Fleisch- und Wasserszenarien, die im Wachstumsmodell
stehen; das BIP, das CO₂-, Fleisch- und Wassermodell nutzen, ist bitgenau das des Wachstumsmodells desselben
Jahres, und CO₂ = BIP × CO₂ je Dollar bitgenau; die Reste der weggelassenen Länder stimmen mit den Paketen
überein; die Ernte bleibt die des Fleischszenarios; schnellere Produktivität gibt mehr CO₂, Erwärmung, Fleisch,
Futter und Entnahme (`climate_economy.rs`, `livestock_economy.rs`, `water_economy.rs`,
[klima_wirtschaft.md](klima_wirtschaft.md)). Gesundheit und Bevölkerung gekoppelt: Mit den Dateiwerten ist die
Änderung der Kindersterbefälle bitgenau 0 und die Bevölkerung bitgenau die von `health_economy.toml`; die
Referenzsterblichkeit bewegt sich nicht mit dem Szenario; die Änderung wird bitgenau nachgerechnet; 2024 ändert sich
nichts, 2025 unterscheiden sich die Kinder von 0–14 um die UN-Sterbefälle mal die Änderung von 2024 (auf ein
Millionstel); mehr Sanitärversorgung gibt weniger gestorbene Kinder und mehr Menschen (`health_population.rs`,
[gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md)). Bildung und Wirtschaft gekoppelt: Auf dem mittleren Pfad
sind BIP, Fähigkeiten und Bevölkerung bitgenau die von `economy_growth.toml`; die Änderung der Fähigkeiten wird
bitgenau aus dem Paket nachgerechnet, und die Fähigkeiten sind die des mittleren Pfades mal 1 + Änderung; vor
2026 ändert sich nichts; schnellere Bildung gibt mehr BIP je Person, stockende weniger; ein falsches
`birth_change_year` wird abgelehnt (`education_economy.rs`, [bildung_wirtschaft.md](bildung_wirtschaft.md)). Der
Neubau von `wic_education_2023` aus den heruntergeladenen WIC-Dateien ergibt die früheren Spalten byteweise gleich. Bildung und Bevölkerung gekoppelt:
Die Regionen sind die 200 Länder des Wittgenstein-Pakets; auf dem Mittelweg sind Bevölkerung, Geburten und
Kinder bitgleich zu denen ohne Bildungsmodell; auf den Pfaden 1, −1 und 0,5 werden die Bildung der Frauen,
der Fruchtbarkeitsindex und die Änderung der Geburten bitgenau aus dem Paket nachgerechnet, die Pfade
beginnen 2025 gemeinsam, schnellere Schulbildung ergibt 2050 und 2100 weniger Menschen, stockende mehr; ohne
ursächliche Wirkung ändert sich nichts (`education_population.rs`, [bildung.md](bildung.md)). Fleisch und Futter: Die Regionen sind die 127 Länder
des Fleischpakets, alle in der Ernährungsbilanz; Fleisch je Person, Futterfaktor, Futter und Nahrung werden
bitgenau aus den Paketen und dem BIP je Person des Jahres nachgerechnet; die Ernte ist bitgleich die der
Ernährungsbilanz; mit jährlich 2 % weniger Fleisch füttert jedes Land 2050 weniger und isst mehr Getreide
(`food_livestock.rs`, [tierhaltung.md](tierhaltung.md)). Wirtschaft: Die Regionen sind die 140 Länder des
Pakets der Penn World Table; Kapital, Produktivität, Fähigkeiten, Arbeitskräfte, BIP-Index, BIP und BIP je
Person werden bitgenau aus den Paketen und dem Bevölkerungsmodell nachgerechnet; mehr Investitionen oder
Produktivität geben mehr BIP, kein Wachstum der Fähigkeiten weniger; der Rückwärtstest liest keine
Wirtschaftsdaten nach 2013 (bitgenau gleich ohne diese Zeilen), schlägt die naive Vorhersage und verfehlt das
Welt-BIP 2023 um −1,2 %, weniger als die Gerade (−3,6 %) (`economy.rs`, [wirtschaft.md](wirtschaft.md)).
Forschung: Mit der FuE von 2014–2023 ist jeder Wert bitgleich zum Wachstumsmodell; FuE-Anteil und
Produktivität werden mit 1,5-facher FuE bitgenau nachgerechnet; verdoppeln nur die USA ihre FuE, gewinnt jedes
andere Land weniger als die USA und ohne Spillover nichts (`research.rs`, [forschung.md](forschung.md)).
Gesundheit: Die Regionen sind die 133 Länder des Gesundheitspakets; Kindersterblichkeit, Lebenserwartung und
gestorbene Kinder werden bitgenau aus den Paketen sowie BIP je Person und Geburten des Jahres nachgerechnet;
schnellere Sanitärversorgung oder schnelleres Wachstum senken die Sterblichkeit in jedem Land (`health.rs`,
[gesundheit.md](gesundheit.md)). Armut: Die Regionen sind die 122 Länder des PIP-Pakets; mittleres und
medianes Einkommen, die Anteile unter Armuts- und Ernährungsgrenze, die Menschen darin und der Gini-Index
werden bitgenau aus den Paketen und dem BIP je Person des Jahres nachgerechnet; eine kleinere Streuung hält
den Mittelwert bitgleich und senkt den Gini-Index, teurere Lebensmittel heben den Anteil ohne gesunde
Ernährung, schnelleres Wachstum senkt die Armut in jedem Land (`poverty.rs`, [armut.md](armut.md)).
Konflikte: Flucht, Rückkehr, Menschen im Ausland (gleich dem Bestand des nächsten Jahres), aufgenommene
Menschen und Kampftote werden für alle 237 Länder bitgenau nachgerechnet; Frieden in den Ländern mit Krieg
lässt die übrigen Länder bitgleich und senkt die Zahlen nur, mehr Rückkehr senkt sie ebenfalls (`conflict.rs`,
[konflikt.md](konflikt.md)). Verstädterung: Die Regionen sind die 204 Länder des Stadtpakets; Stadtanteil, Stadt-
und Landbevölkerung werden mit der gelernten Steigung von ln(Stadt / Land) bitgenau nachgerechnet; mit Tempo 0
bleibt der Anteil bitgleich bei dem von 2024, schneller geht weiter in dieselbe Richtung; das erste Jahr des
Rückwärtstests folgt bitgenau aus 2004–2013 (`urban.rs`, [verstaedterung.md](verstaedterung.md)).
Staatsfinanzen: Die Regionen sind die 129 Länder des IWF-Pakets; Zinssatz, Primärsaldo, stabiler Saldo und
Schuld werden für jedes Jahr mit dem Median-Zinssatz und dem BIP-Wachstum des Wachstumsmodells bitgenau
nachgerechnet, auch im Rückwärtstest aus 2004–2013; Sparen senkt die Schuld jedes Landes, ein höherer Zinssatz
erhöht sie (`finance.rs`, [staatsfinanzen.md](staatsfinanzen.md)). Meeresspiegel: Anstiegsrate, Anstieg seit 2024
und seit 1993 und die Menschen nahe am Meeresspiegel werden aus der Erwärmung und den Menschen der anderen Modelle
für alle 177 Länder bitgenau nachgerechnet; der Anstieg ist in jedem Land gleich; 5 mm im Jahr mehr Schmelzen
ergeben bis 2050 13 cm mehr und lassen Erwärmung und Menschen bitgleich (`sea_level.rs`,
[meeresspiegel.md](meeresspiegel.md)). Wälder: Die Regionen sind die 201 Länder des Waldpakets; Wald, Anteil,
Wald gegenüber 1993 und Arten in Gefahr werden aus der Steigung der zehn Jahre vor dem ersten bitgenau
nachgerechnet; mit Änderungsfaktor 0 bleibt jeder Wald wie im Jahr davor; der Rückwärtstest lernt nur bis 2013
(`forest.rs`, [wald.md](wald.md)). Wald und Klima gekoppelt: Die Regionen sind die 171 CO₂-Länder mit
Walddaten, und die Reste enthalten die weggelassenen Länder; auf dem Trend ist das CO₂ des Waldes genau 0 und die
Landnutzung jedes Landes bitgenau die von `climate_co2.toml`; die Landnutzung ist bitgenau die des Trends plus das
CO₂ des Waldes; Stopp und Verdopplung des Trends ändern das erste Jahr um denselben Betrag in entgegengesetzte
Richtungen; weniger Rodung und neuer Wald senken die Erwärmung, mehr Rodung hebt sie (`forest_climate.rs`,
[wald_klima.md](wald_klima.md)). Klimaschäden gekoppelt: Regionen und Reste sind die von `climate_economy.toml`;
ohne Schaden ist jeder Wert bitgenau derselbe; der Schadensfaktor wird bitgenau aus der Erwärmung des Vorjahres
nachgerechnet (1 im ersten Jahr, wo das BIP das ohne Schaden ist); ein stärkerer Schaden gibt weniger BIP, CO₂ und
Erwärmung, DICE-2023 etwa 1 % weniger BIP 2050 (`climate_damage.rs`, [klimaschaeden.md](klimaschaeden.md)). Fleisch und Klima gekoppelt: Die Regionen sind die 124 CO₂-Länder mit
Fleisch- und Gasdaten, und die Reste enthalten die weggelassenen Länder; auf der Referenz ist das zusätzliche Methan
genau 0 und Methan und GWP*-Ausstoß jedes Landes bitgenau die von `climate_co2.toml`; das Methan ist bitgenau das der
Referenz plus das zusätzliche Methan, mit einem Methanwert je kg Fleisch für alle Länder; weniger Fleisch senkt die
Erwärmung, mehr hebt sie (`livestock_climate.rs`, [tierhaltung_klima.md](tierhaltung_klima.md)). Bildung und Gesundheit gekoppelt: Auf dem
mittleren Pfad ist jeder Wert bitgenau der von `health_population.toml`; die Änderung der Kindersterblichkeit wird
bitgenau aus dem Paket nachgerechnet, und die Kindersterblichkeit ist die ohne den Bildungsweg mal 1 + Änderung,
solange Geburten und Einkommen gleich sind; vor 2026 ändert sich nichts; schnellere Bildung gibt weniger gestorbene
Kinder, Stillstand mehr, und der Weg wirkt zusätzlich zu Geburten und Einkommen (`education_health.rs`,
[bildung_gesundheit.md](bildung_gesundheit.md)). Schulden mit Klimaschäden: Die Regionen sind die 127 CO₂-Länder
des Wachstumsmodells und des Schuldenpakets, und die Reste enthalten die weggelassenen Länder; im ersten Jahr ändert
der Schaden keine Schuld; im zweiten Jahr hebt er die Schuldenquote jedes Landes mit Schulden; ein stärkerer Schaden
gibt eine höhere Schuldenquote aller Länder zusammen (`finance_climate.rs`,
[staatsfinanzen_klima.md](staatsfinanzen_klima.md)). Weltmodell: Die Länder sind die mit mindestens 1 Million Menschen, jeder Wert von `world_estimates` füllt eine Lücke und eine Lücke ohne ihn ist ein Fehler, die Reste stimmen mit den Paketen überein, ohne Schaden sind BIP und Menschen bitgenau die von `climate_economy`, die Kreise wirken ein Jahr später, die Verbindung von Nahrung zu Kindersterblichkeit ist genau 0, solange sie aus ist, und wird sonst bitgenau nachgerechnet, und Bildung, weniger CO₂ und gleichere Einkommen erreichen die anderen Teile (`world_model.rs`, [weltmodell.md](weltmodell.md)). Geflüchtete und Bevölkerung: Mit allen Faktoren 1 ist die
Wanderungsänderung genau 0 und jeder Wert bitgenau der des Konfliktszenarios; im ersten Jahr ändern sich die
Menschen nicht; im zweiten Jahr unterscheiden sie sich um die Änderung des Vorjahres; Frieden gibt der Ukraine,
Syrien, Afghanistan und dem Sudan mehr Menschen und Deutschland und den USA weniger, mehr Krieg das Gegenteil
(`conflict_population.rs`, [konflikt_bevoelkerung.md](konflikt_bevoelkerung.md)). Städte und Haushaltswasser: Die Regionen sind die 149
Länder des Wasserszenarios mit Daten zur Verstädterung, und die Reste enthalten die weggelassenen Länder; mit
`urban_water_ratio = 1` ist jeder Wert bitgenau der des Szenarios ohne Kopplung; mit einem Verhältnis von 2 steigt
der Wasserstress, wo der Stadtanteil seit 2022 stieg, und sinkt, wo er sank; schnellere Verstädterung gibt mehr
Haushaltswasser (`urban_water.rs`, [stadt_wasser.md](stadt_wasser.md)). Ungleichheit und Gesundheit: Die Regionen sind die 118
Länder des Armutspakets mit Gesundheitsdaten; mit `spread_factor = 1` ist die Einkommenslücke genau 0 und jeder Wert
bitgenau der des Szenarios ohne Kopplung; weniger Ungleichheit gibt in jedem Land eine geringere Kindersterblichkeit
und ein längeres Leben, mehr Ungleichheit das Gegenteil (`poverty_health.rs`, [armut_gesundheit.md](armut_gesundheit.md)). Forschung und CO₂ je Dollar: Mit der FuE von
2014–2023 ist jeder Wert bitgenau der von `climate_economy.toml`; mehr FuE gibt in jedem Land mehr BIP und weniger CO₂
je Dollar; ohne die Einsparung bleibt das CO₂ je Dollar wie mit der FuE von 2014–2023 und das CO₂ ist höher
(`climate_research.rs`, [forschung_effizienz.md](forschung_effizienz.md)). Meeresspiegel und Naturkatastrophen:
Mit `sea_effect = 0` ist jeder Wert bitgenau der von `disaster_climate.toml`; mit dem Meeresspiegel hat kein Land
weniger Vertreibungen und mehr als 100 Länder haben mehr; weniger Anstieg je Verdopplung und ein schnellerer Anstieg
geben mehr (`disaster_sea.rs`, [naturkatastrophen_meer.md](naturkatastrophen_meer.md)). Fisch: Die Regionen sind die 204 Länder des Fischpakets; Fang, Aquakultur,
gezüchteter Anteil und Fisch je Person werden aus dem Paket und den Menschen des Bevölkerungsmodells bitgenau
nachgerechnet; mit Zuchtfaktor 0 bleibt die Aquakultur wie 2024; der Rückwärtstest lernt nur bis 2013
(`fishery.rs`, [fischerei.md](fischerei.md)). Naturkatastrophen: Die Regionen sind die des Klimamodells; die
erwarteten Vertreibungen, je 1000 Menschen und durch die Erwärmung werden aus dem IDMC-Anteil, den Menschen und
der Erwärmung bitgenau nachgerechnet; ohne den Erwärmungsterm folgen sie nur den Menschen, und das Klima bleibt
bitgleich; der Rückwärtstest lernt nur bis 2017 (`disaster.rs`, [naturkatastrophen.md](naturkatastrophen.md)). Regierungsführung: Die Regionen sind die 205
Länder des Governance-Pakets; Wert und Wahrscheinlichkeit eines Kriegsjahres werden bitgenau nachgerechnet,
auch wenn der Wert fällt; ohne Reform bleibt der Wert wie 2024; ohne Verbindung hat jedes Land die
Wahrscheinlichkeit bei einem Wert von 50 (`governance.rs`, [regierungsfuehrung.md](regierungsfuehrung.md)). Regierungsführung und Konflikte: Ohne Reform
rechnet das Konfliktmodell für die 205 Länder bitgleich wie allein; mit Reform sind Flucht und Kampftote die des
Konfliktmodells allein mal dem Risikoverhältnis, bitgenau, und weniger Menschen sind im Ausland
(`governance_conflict.rs`).
Bevölkerung und Nahrung gekoppelt: Mit allen Faktoren 1 ist Getreide
je Person bitgleich zur Fortschreibung mit UN-Bevölkerung und wird aus dem Bevölkerungsmodell von Hand
nachgerechnet; mit weniger Geburten bleibt die Ernte bitgleich, und jedes Land hat weniger Menschen und
mindestens so viel je Person (`food_population.rs`, [nahrung_bevoelkerung.md](nahrung_bevoelkerung.md)).
Ernährungsbilanz: Ernte, Menschen und Getreide je Person sind für jedes der 132 Länder bitgleich zur
Fortschreibung mit dem Bevölkerungsmodell; Nahrung je Person und Anteil am Bedarf werden von Hand
nachgerechnet, bitgenau; Verfügbares, Nahrung und Futter sind nie unter 0, Nahrung und Futter zusammen
nie über dem Verfügbaren; ohne Getreidehandel hat jedes Einfuhrland weniger Nahrungsenergie und jedes
Ausfuhrland mindestens so viel (`food_balance.rs`, [ernaehrungsbilanz.md](ernaehrungsbilanz.md)). Weltmarkt: Die Ernte ist bitgleich zur
Ernährungsbilanz; in jedem Jahr führt kein Land zugleich ein und aus, niemand handelt mehr als angeboten
oder nachgefragt, und jedes Einfuhrland bekommt denselben Anteil seines Wunsches; mit den Werten des
Szenarios wird jeder Wunsch genau erfüllt, mit einem Zehntel weniger Ernte überall nicht, und niemand hat
mehr Nahrungsenergie (`food_market.rs`, [weltmarkt.md](weltmarkt.md)). Getreidelager: Ohne schlechtes Jahr rechnet der
Weltmarkt mit Lagern bitgleich wie ohne; in einem schlechten Jahr ist der Markt derselbe, die Lager ändern
sich bitgenau um Ein- und Auslagerung, fallen nie unter die Arbeitsbestände und werden wieder aufgefüllt;
2026 11 statt 16 Länder unter dem Bedarf (`grain_stocks.rs`, [getreidelager.md](getreidelager.md)). Weltmarktpreis: mit
`price_response = 0` und mit der Trendernte (genug Getreide, Preis 1) ist jeder Wert bitgleich der des Weltmarkts
ohne Preis; mit einem Zehntel weniger Ernte steigt der Preis (1,32), der Markt wird geräumt, jedes Land spart genau
seine Elastizität mal den Preisanstieg, und ärmere Länder haben die größeren Elastizitäten; die Länder ohne
WDI-Einkommen bekommen eines aus der Penn World Table; unbekannte oder verschachtelte `missing`-Quellen und eine
falsche Einheit von `missing_factor` sind Fehler (`food_prices.rs`, [weltmarkt_preise.md](weltmarkt_preise.md)). Klima im
Weltmarkt: mit `heat_scale = 0` und ohne Erwärmung über 2024 hinaus ist jeder Wert bitgleich der von `food_prices`;
die Erwärmung folgt ihrem Pfad bis 2,033 K, die Welternte 2050 liegt 3 bis 5 % unter den Trends, Maisländer
verlieren mehr als Reisländer, und ein schlechtes Jahr 2045 hebt den Preis stärker als ohne Erwärmung
(`food_climate_market.rs`, [klima_weltmarkt.md](klima_weltmarkt.md)). `total(...)` wird in `formula.rs`
von Hand nachgerechnet. CO₂ (Kaya-Identität): BIP und CO₂ werden aus den geschriebenen Faktoren und der
UN-Bevölkerung von Hand nachgerechnet, bitgenau, für alle 177 Länder und Jahre; ein schnellerer Rückgang
des CO₂ je Dollar und kein Wachstum ergeben weniger CO₂; beide Rückwärtstests (ab 2000 und 2010) liegen
für die Welt und das mittlere Land näher als die naive Vorhersage; ein gelernter Wert, geteilt durch eine
Reihe in der falschen Einheit, wird abgelehnt; CO₂ der Welt und Erwärmung werden aus dem CO₂ der Länder
von Hand nachgerechnet, bitgenau; mit dem Altersgruppen-Modell der Engine (alle Faktoren 1) sind CO₂ und
Erwärmung bitgleich zu einem Lauf mit der UN-Reihe, weniger Geburten ergeben weniger; CO₂ in der Luft, die Stärke der Senken (schwächer mit Erwärmung), Aufnahme und Anteil in der Luft werden bitgenau nachgerechnet, Senken, die nicht schwächer werden, lassen weniger CO₂ in der Luft, Methan, Lachgas und F-Gase von 177 Ländern werden bitgenau aus dem Paket nachgerechnet (Geraden gelernt bis 2023 mit `until`; ein späteres `until` endet trotzdem im Jahr vor dem ersten), ihr CO₂-erwärmungsgleicher Ausstoß (GWP*) kommt bitgenau zur Erwärmung hinzu und lässt das CO₂ in der Luft unverändert, weniger Methan senkt die Erwärmung (`climate_gases.rs`), SO₂ von 177 Ländern (ein Rückgang um einen Anteil des Mittels, ein Anstieg um eine Menge) und die Aerosol-Erwärmung werden mit und ohne zusätzliche Änderung bitgenau aus dem Paket nachgerechnet, SO₂ kommt nie unter 0, Länder ohne Daten bleiben 0, sauberere Luft wärmt und lässt das CO₂ in der Luft unverändert (`climate_aerosols.rs`),
2025 liegt weniger als 1 ppm neben der Messung der NOAA, der Anteil sinkt mit sinkenden Emissionen, und die
Konzentration erreicht vor 2050 ihren Höchststand, wenn CO₂ schnell sinkt (`climate_co2.rs`). Mit Energie: BIP, CO₂ je Person,
CO₂ je Dollar und Energie je Person werden aus den geschriebenen Werten bitgenau nachgerechnet, für 175
Länder; sauberere Energie lässt die Energie bitgleich und senkt CO₂ in jedem Land, mehr Effizienz senkt
beides; der Rückwärtstest ab 2010 liegt für die Welt näher als die naive Vorhersage (`climate_energy.rs`).
Landnutzung: Der Startwert jedes Landes wird aus dem Paket nachgerechnet (Mittel der drei Modelle über
2020–2024), dazu jedes Jahr mit und ohne jährliche Änderung, bitgenau; die 177 Länder ergeben 4,40–4,43 Gt,
Brasilien über 1 Gt, China unter 0; das CO₂ der Welt für die Erwärmung addiert die Landnutzung der Länder in
der Reihenfolge der Formel, und weniger Landnutzung senkt die Erwärmung; Aruba, Bermuda, Hongkong und Macao
sind 0, sodass alle drei Klimaszenarien laufen (`climate_land_use.rs`, [klima_co2.md](klima_co2.md)).

## Unabhängige Prüfungen (`modules/water_allocation/tests/verification.rs`)

Diese Tests nutzen den Prototyp nicht. Sie vergleichen die Engine mit
[formeln/wasser.md](formeln/wasser.md):

1. **Von Hand gerechnet.** Eingaben, die klein genug für Papier oder exakte Brüche sind:
   - Mehrheit mit 80 Einheiten: Stadt und Bauern bekommen ihre vollen 75, Oberlauf 3, Fischer 2.
   - Veto mit 80 Einheiten: alle bekommen 80 %; mit 70 Einheiten blockiert es, 56 Einheiten bleiben,
     je 56 %.
   - Rat mit 100 und 60 Einheiten: Grundanteil nach Köpfen, Rest nach offenem Bedarf (exakte Brüche).
   - Zufriedenheit 70 → 55 → 44,5 → 37,15 → 32,005 und der Abspaltungswunsch in Jahr 4.
   - Mitsprachebonus nur bei Veto und Rat; verlorenes Wasser 20 % (Veto blockiert) und 3 % (Rat).
2. **Invarianten** für alle vier Regeln, 300 Parametersätze aus den dokumentierten Bereichen, je
   30 Jahre: Niemand bekommt mehr als seinen Bedarf, es wird nicht mehr Wasser verteilt als vorhanden,
   die Zufriedenheit bleibt zwischen 0 und 100, Mehrheit und Los verschwenden nichts, ein nicht
   blockiertes Veto gibt allen denselben Anteil, nur Veto blockiert, die Mehrheit bedient zuerst ihre
   Mitglieder, das Los bedient höchstens eine Gruppe teilweise, alle Regeln erleben beim selben
   Startwert dasselbe Wetter.
3. **Grenzfälle.** Kein Wasser: alle bekommen 0, keine Division durch null, nichts zählt als
   verloren. Reichlich Wasser: jede Regel hält den Frieden, die Zufriedenheit nähert sich 100 wie
   `100 − 30 · 0,7ⁿ`.
4. **Statistik des Wetters** (20 000 bzw. 40 000 Jahre, Grenze 4 Standardfehler, feste Startwerte, daher
   deterministisch): mittleres Wasser `mean` ohne Dürren und
   `mean · (1 − drought/100 · (1 − drought_factor))` mit Dürren (85 → 79,9); Dürrejahre kommen mit
   der angenommenen Wahrscheinlichkeit; das Los setzt jede von vier gleichen Gruppen in einem Viertel
   der Jahre an die erste Stelle.

Von Hand gerechnete Dezimalwerte (0,3, 0,97 …) sind im binären Gleitkomma nicht exakt. Diese Tests
erlauben deshalb gegenüber Handwerten eine Abweichung von 1e-9, ausdrücklich in der Testdatei
angegeben. Ergebnisse der Engine untereinander (Terminal, Browser, Golden-Daten) bleiben bitgenau.

**Fangen die Tests Fehler?** Geprüft am 4. Dez. 2026, indem zwei Fehler ins Modell eingebaut und danach
wieder entfernt wurden: „die Mehrheit bilden die kleinsten Gruppen“ → 4 Tests schlagen fehl; „der
Grundanteil im Rat folgt dem Bedarf statt der Kopfzahl“ → 1 Test schlägt fehl.

## Befunde

- **Rundungskrümel bei der Mehrheit.** Reicht das Wasser nicht einmal für die Mehrheit, sollten die
  anderen nichts bekommen. Sie bekommen etwa 1e-17 ihres Bedarfs: „Wasser minus Anteil der Mehrheit“
  ist nach dem Runden nicht genau null. Die Formel stimmt; der Effekt liegt weit unter allem
  Sichtbaren und bleibt, weil auch die Golden-Daten des Prototyps ihn enthalten. Der Invarianten-Test
  erlaubt bis 1e-12 und würde alles Echte finden.

## Validierung – was möglich ist

Die Zahlen des Wassermodells sind erfunden ([annahmen/wasser.md](annahmen/wasser.md)); es lässt sich
daher nicht an Messwerten validieren, es ist ein Lehrmodell über Regeln. Prüfen lässt sich:

- **Plausibilität:** Bewegen sich die Ergebnisse in die erwartete Richtung? (Mehr Wasser → mehr
  Frieden; mehr Dürren → weniger Frieden. Beides im Regelvergleich sichtbar.)
- **Sensitivität:** Welche Schlüsse an welchen erfundenen Zahlen hängen ([sensitivitaet.md](sensitivitaet.md)).
- **Begutachtung:** Die Formeln sind kurz und öffentlich; jede und jeder kann nachrechnen.

Echte Validierung beginnt mit echten Daten: Bevölkerung (Meilenstein 4) und der Rückwärtstest ab 1990
mit getrennten Kalibrier- und Testzeiträumen (Meilenstein 5) – siehe `PLAN.md`.

## Ausführen

```
cargo test -p systemimundi-water-allocation --test verification
```

Teil von `cargo test --workspace` und damit der CI.
