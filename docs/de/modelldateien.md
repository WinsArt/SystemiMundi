# Modelldateien: Bestands-/Flussmodelle ohne Rust

*Englisches Original: [../model_files.md](../model_files.md)*

Ein Modell kann als Text in der Szenariodatei stehen statt als Rust-Modul. Die Engine liest es,
prüft jeden Namen und jede Einheit und rechnet es nach denselben Regeln wie jedes andere Modul
(Modul `stock_flow`, Code in `modules/stock_flow/`). Gedacht ist das für alle, die ein Modell
beschreiben können, aber kein Rust schreiben: Lehrkräfte, Schülerinnen und Schüler, Fachleute.

**Beweis, dass richtig gerechnet wird:** Das Bevölkerungsmodell gibt es zweimal, als Rust-Modul
(`scenarios/population_model.toml`) und als Modelldatei (`scenarios/population_file_model.toml`).
Beide liefern bitgleich dieselben Zahlen, für jedes Land und Jahr, mit den UN-Daten und mit den
„Was wäre wenn“-Faktoren (`modules/stock_flow/tests/population_as_file.rs`); Terminal und Browser
geben byte-gleiche Ausgaben (`crates/wasm/check.mjs`).

## Die Bausteine
Ein Modell ist ein Abschnitt `[modules.stock_flow.<name>]`. Der Name ist der erste Teil jeder
Variablen, die es schreibt (`grain.store`).

| Teil | Was es ist | Beispiel |
|---|---|---|
| `constants` | jede Zahl des Modells, mit Einheit, Bereich und Quelle; erscheint als Annahme | `need = { value = 0.25, unit = "t/people/year", range = [0.15, 0.35], source = "..." }` |
| `data` | eine Zeitreihe eines Datenpakets: Wert des simulierten Jahres, mit `year = "previous"` des Vorjahres | `un_births = { pack = "un_wpp_2024_population", series = "births", unit = "people/year" }` |
| `learned` | ein Wert, gelernt aus einer Zeitreihe eines Datenpakets in den Jahren vor dem ersten simulierten Jahr: `last`, `mean`, `median`, `slope` (pro Jahr) oder `trend_end` (die Trendgerade im Jahr vor dem ersten); nichts Späteres wird gelesen. Mit `per = { pack, series }` wird die Zeitreihe vorher Jahr für Jahr durch eine zweite geteilt (z. B. BIP je Person). Mit `until = <Jahr>` enden die Jahre in diesem Jahr oder im Jahr vor dem ersten, je nachdem, was früher ist: für eine Quelle, die vor dem Jahr vor dem ersten endet. Mit `missing = "median"` bekommt eine Region ohne Wert in einem der Jahre den Median der anderen Regionen; mit `missing = "<anderer gelernter Wert>"` und `missing_factor = "<Konstante>"` diesen Wert (eine zweite Quelle) mal der Konstante, deren Einheit das eine ins andere umrechnet ([weltmarkt_preise.md](weltmarkt_preise.md)); ohne `missing` ist eine Lücke ein Fehler. `estimates = "<Paket>"` im Modell nennt ein Paket mit Ersatzwerten: Eine Region mit Lücke bekommt den Wert der Reihe `<Modell>.<gelernter Wert>` für das Jahr vor dem ersten; die Zusammenfassung zählt sie (`estimated_values`, [annahmen/weltschaetzungen.md](annahmen/weltschaetzungen.md)) | `yield_gain = { pack = "fao_cereals_2025", series = "cereal_yield", unit = "t/ha/year", method = "slope", years = 10 }` |
| `reads` | eine Variable eines anderen Moduls: dieses Jahr (das Modul rechnet vorher) oder mit `year = "previous"` das Vorjahr (für Rückkopplungen); mit `element = "<Name>"` nur ein Element einer Variable mit Gruppen, derselbe Wert für jede Region ([wasser_ernte.md](wasser_ernte.md)) | `people = { variable = "population.total", unit = "people" }` |
| `auxiliaries` | Hilfsgröße mit Formel; nur intern, außer mit `write = true` | `wanted = { unit = "t/year", formula = "need * people" }` |
| `flows` | Menge pro Jahr, mit Formel | `eaten = { unit = "t/year", formula = "min(wanted, store / dt + harvest)" }` |
| `stocks` | Bestand, der sich nur durch Flüsse ändert | `store = { unit = "t", initial = "start", change = "harvest - eaten", nonnegative = true }` |

Mit `per_region = true` hat jeder Wert einen Wert je Region des Szenarios (`[regions]`), sonst einen
für die ganze Welt. Konstanten haben dann einen Wert für alle Regionen (`value`) oder einen je
Region (`per_region = { DEU = ..., FRA = ... }`). Datenreihen brauchen immer `per_region = true`.

## So wird ein Jahr gerechnet
Für jede Region (Formeln: [formeln/bestand_fluss.md](formeln/bestand_fluss.md)):

1. Daten und gelesene Variablen des Jahres werden übernommen.
2. Hilfsgrößen und Flüsse werden mit ihrer Formel berechnet. Bestände haben ihren Wert vom Ende des
   Vorjahres. Eine Formel rechnet nach den Hilfsgrößen und Flüssen, die sie benutzt; unter denen,
   die bereit sind, kommt der alphabetisch erste zuerst.
3. Jeder Bestand: `Bestand(Y) = Bestand(Y−1) ± Fluss × dt ± …` in der Reihenfolge von `change`, mit
   `dt` = 1 Jahr. Mit `nonnegative = true` wird ein Ergebnis unter 0 auf 0 gesetzt und in der
   Zusammenfassung gezählt (`clamped_region_years`).

Mehrere Modelle in einem Szenario (`[modules.stock_flow.co2]`, `[modules.stock_flow.cereals]`) werden
jedes Jahr nacheinander berechnet. Ein Modell, das eine Variable dieses Jahres eines anderen Modells
liest, läuft nach ihm (`cereals` liest `co2.warming`, also kommt `co2` zuerst, [klima_ernte.md](klima_ernte.md));
sonst gilt die alphabetische Reihenfolge. Zwei Modelle, die gegenseitig Werte desselben Jahres lesen, sind
ein Fehler: Eines muss das Vorjahr lesen (`year = "previous"`).

Vor dem ersten Jahr bekommt jeder Bestand seinen Wert `initial`: eine Formel aus Konstanten, Daten
(des Jahres vor dem ersten), gelernten Werten und gelesenen Variablen des laufenden Jahres. Bestände
und Flüsse werden in die Welt geschrieben und stehen in den Ergebnissen (Flüsse sind vor dem ersten
Jahr 0); `write = false` hält einen intern, seine Einheit muss dann nicht in der Liste der Engine stehen.

Ein Modell für einen Rückwärtstest lernt mit `learned` und liest keine Datenreihen späterer Jahre; ein
Test rechnet es mit und ohne die späteren Zeilen des Pakets und verlangt gleiche Ergebnisse (Beispiel:
Getreide, [nahrung.md](nahrung.md)).

## Formeln
```
birth_rate_factor * un_births * scale
min(need * people, store / dt + harvest)
if(un_previous > 0, total / un_previous, 1)
```
- `+ - * /` mit üblichem Vorrang und Klammern, ein Minuszeichen vor einem Wert.
- Funktionen: `min(a, b)`, `max(a, b)`, `if(bedingung, a, b)` mit `<  <=  >  >=  ==  !=`,
  `exp(x)`, `ln(x)`, `normal(x)` (der Anteil einer Standardnormalverteilung unter `x`, 0 bis 1;
  gerechnet als `erfc(-x / √2) / 2` mit `libm`, z. B. der Anteil der Menschen unter einer
  Einkommensgrenze, [armut.md](armut.md)). `exp`, `ln` und `normal` brauchen einen Wert ohne Einheit.
  Bei `if` wird nur die gewählte Seite gerechnet.
- `total(name)`: die Summe von `name` über alle Regionen des Szenarios, für jede Region derselbe Wert
  (innen genau ein Name, keine Formel; ein Wert, der für alle Regionen gleich ist, zählt einmal je
  Region). Damit können Länder etwas teilen, z. B. einen Weltmarkt ([weltmarkt.md](weltmarkt.md)). Der
  Name wird vorher berechnet, wie jeder andere Name, den die Formel nutzt.
- `dt` ist der Zeitschritt, 1 Jahr.
- **Zahlen: nur 0 und 1.** Jede andere Zahl ist eine Konstante mit Einheit, Bereich und Quelle, so
  versteckt sich keine Modellzahl in einer Formel.

## Einheiten werden geprüft
Jedes Element hat eine Einheit aus Zeichen mit `*` und `/`: `t`, `t/year`, `t/ha/year`, `people`,
`1` (ohne Einheit), `1/year`. Vor dem ersten Jahr bestimmt die Engine die Einheit jeder Formel und
lehnt das Modell ab, wenn sie nicht passt:

- `+`, `-`, `min`, `max`, `if` und Vergleiche brauchen auf beiden Seiten dieselbe Einheit (`0` passt
  zu jeder);
- `*` und `/` multiplizieren und teilen Einheiten: `need * people` ist
  `t/people/year × people = t/year`;
- `exp` und `ln` brauchen einen Wert ohne Einheit;
- eine Formel muss die Einheit ihres Elements ergeben; die Flüsse eines Bestands in `t` müssen in
  `t/year` sein.

Einheiten werden nie umgerechnet: `t` und `kg` sind verschiedene Zeichen. `%` ist ein eigenes Zeichen für
Anteile wie veröffentlicht (z. B. der Wasserstress der Weltbank): `%` ist nicht `1`, und `% / %` ist `1`. Alles, was in die Welt
geschrieben wird (Bestände, Flüsse, Hilfsgrößen mit `write = true`), braucht eine Einheit aus der
Liste der Engine ([kopplung.md](kopplung.md)); interne Hilfsgrößen und Konstanten dürfen jede so
geschriebene Einheit haben.

## Was die Engine ablehnt
Mit einer Meldung, die das Element nennt: einen unbekannten Namen, einen doppelten Namen, eine andere
Zahl als 0 oder 1 in einer Formel, unpassende Einheiten, Formeln, die sich im selben Jahr gegenseitig
brauchen (die Schleife mit einem Bestand oder einem Vorjahreswert auflösen), eine Konstante ohne
Quelle, einen fehlenden Wert in einer Datenreihe und – während des Laufs – ein Ergebnis, das keine
endliche Zahl ist (z. B. Teilen durch 0), mit Jahr und Region.

## Beispiel: das Bevölkerungsmodell als Datei
Gekürzt aus `scenarios/population_file_model.toml` (Formeln aus [formeln/bevoelkerung.md](formeln/bevoelkerung.md)):
```toml
[modules.stock_flow.population]
per_region = true

[modules.stock_flow.population.constants]
birth_rate_factor = { value = 1.0, unit = "1", range = [0.5, 1.5], source = "scenario choice; ..." }

[modules.stock_flow.population.data]
un_population = { pack = "un_wpp_2024_population", series = "population", unit = "people" }
un_previous = { pack = "un_wpp_2024_population", series = "population", unit = "people", year = "previous" }
un_births = { pack = "un_wpp_2024_population", series = "births", unit = "people/year" }

[modules.stock_flow.population.auxiliaries]
scale = { unit = "1", formula = "if(un_previous > 0, total / un_previous, 1)" }

[modules.stock_flow.population.flows]
births = { unit = "people/year", formula = "birth_rate_factor * un_births * scale" }

[modules.stock_flow.population.stocks]
total = { unit = "people", initial = "un_population", change = "births - deaths + net_migration + adjustment", nonnegative = true }
```
Eine Konstante ändern wie jeden Wert des Szenarios:
```
systemimundi --data data run --scenario scenarios/population_file_model.toml \
  --set modules.stock_flow.population.constants.birth_rate_factor.value=0.8
```

## Modelldateien, die Szenarien einbinden
Ein Modell, das mehrere Szenarien nutzen, steht einmal im Ordner `models/` und wird mit seinem Namen
eingebunden, statt kopiert zu werden. Eine Modelldatei enthält das Innere eines Modellabschnitts
(`per_region`, `learned`, `constants`, `data`, `reads`, `flows`, `stocks`, `auxiliaries`) ohne den Teil
`[modules.stock_flow.<name>]`:
```toml
# scenarios/food_balance.toml (gekürzt)
[modules.stock_flow.cereals]
description = "Cereal harvest per country, then supply, use and food energy per person."
include = ["cereal_harvest", "cereal_balance", "cereal_trade_fixed"]

[modules.stock_flow.cereals.reads]
people = { variable = "population_ages.total", unit = "people" }
```
Die Modelldateien in `models/`:

| Datei in `models/` | Was sie enthält | Genutzt von |
|---|---|---|
| `cereal_harvest` | Fläche, Ertragstrend, Ernte, Getreide je Person (braucht `people`) | allen Getreide-Szenarien außer dem Rückwärtstest, `world_model` |
| `cereal_balance` | Verwendung des Angebots, Nahrung je Person, Nahrungsenergie, Bedarf | `food_balance`, `food_market`, `world_model` |
| `cereal_trade_fixed` | Nettoeinfuhr wie 2014–2023 mal `trade_factor`, Angebot | `food_balance` |
| `cereal_world_market` | der Weltmarkt aus [weltmarkt.md](weltmarkt.md) mit wählbarem schlechtem Jahr, Angebot; braucht `refill_wish`, `stock_intake`, `stock_release` und `elasticity` | `food_market`, `food_stocks`, `food_prices`, `world_model` |
| `cereal_no_stocks` | Lager unverändert: die drei Lagergrößen sind 0 ([weltmarkt.md](weltmarkt.md)) | `food_market`, `food_prices`, `world_model` |
| `cereal_no_prices` | kein Preis: die Elastizität ist 0, der Preis bleibt 1 ([weltmarkt.md](weltmarkt.md)) | `food_market`, `food_stocks` |
| `cereal_prices` | Preiselastizität jedes Landes aus seinem Einkommen je Person; der Preis steigt, wenn Getreide knapp ist ([weltmarkt_preise.md](weltmarkt_preise.md)) | `food_prices`, `food_climate_market`, `world_model` |
| `cereal_heat` | Ertragsverlust je Grad Erwärmung, nach den Anteilen der Früchte im Land (braucht `warming`; gibt `heat_factor`) ([klima_weltmarkt.md](klima_weltmarkt.md)) | `food_climate_market` |
| `warming_path` | Erwärmung auf einer Geraden von 2024 zu einer gewählten Erwärmung 2050 (braucht `years_run`) ([klima_weltmarkt.md](klima_weltmarkt.md)) | `food_climate_market` |
| `cereal_stocks` | Getreidelager von 2023/24 (USDA) als Puffer nach dem Weltmarkt, danach aufgefüllt ([getreidelager.md](getreidelager.md)) | `food_stocks` |
| `co2_kaya` | CO₂ mit der Kaya-Identität ([klima_co2.md](klima_co2.md)); braucht `people` | `climate_co2`, `climate_co2_backtest`, `climate_economy`, `water_economy` (BIP aus `economy_growth`), `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `climate_research`, `world_model` |
| `co2_kaya_energy` | CO₂ mit der Kaya-Identität mit Energie (Energie je Dollar, CO₂ je Energie); braucht `people` | `climate_energy`, `climate_energy_backtest` |
| `co2_land_use` | CO₂ aus Landnutzungsänderung je Land (Mittel dreier Buchhaltungsmodelle, dann ein jährlicher Anteil) | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_gases` | Methan und Lachgas je Land (Gerade von 2014–2023, gelernt mit `until = 2023`) als CO₂-erwärmungsgleicher Ausstoß (GWP*) | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_warming` | Erwärmung aus dem aufsummierten CO₂ der Welt (TCRE) und aus Methan und Lachgas; braucht `co2`, `co2_land_use` und `co2_gases`, Start 2025 | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_air` | CO₂ in der Luft als Bestand mit Senken in Ozean und Land, die mit Erwärmung schwächer werden; braucht `co2_warming` | `climate_co2`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `education_births` | Geburten, geändert durch die Schulbildung junger Frauen (Wittgenstein Centre), [bildung.md](bildung.md) | `education_population`, `education_economy`, `education_health`, `world_model` |
| `education_skills` | Änderung des Humankapitals je Arbeitskraft durch den Bildungspfad (Index der Penn World Table aus den mittleren Schuljahren), [bildung_wirtschaft.md](bildung_wirtschaft.md); braucht `education_births` im selben Modell | `education_economy`, `education_health`, `world_model` |
| `education_mortality` | Änderung der Kindersterblichkeit aus dem Anteil junger Frauen mit oberer Sekundarstufe auf dem Pfad gegen SSP2 ([bildung_gesundheit.md](bildung_gesundheit.md)); braucht `education_births` im selben Modell | `education_health`, `world_model` |
| `livestock_meat` | Fleisch je Person mit dem Einkommen und das Futter dafür ([tierhaltung.md](tierhaltung.md)); braucht `people` | `food_livestock`, `food_livestock_economy` (BIP aus `economy_growth`), `livestock_climate` |
| `livestock_methane` | Methan des Fleisches, das über eine Referenz hinaus gegessen wird (Einkommen auf der Geraden, keine Änderung der Ernährung), ein Methanwert je kg Fleisch für alle Länder ([tierhaltung_klima.md](tierhaltung_klima.md)); braucht `livestock_meat` im selben Modell | `livestock_climate` |
| `economy_growth` | BIP aus Kapital, Arbeitskräften von 15–64 Jahren, Fähigkeiten und Produktivität (Solow, Penn World Table; [wirtschaft.md](wirtschaft.md)); braucht `people`, `young`, `older` | `economy_growth`, `economy_backtest`, `economy_research`, `climate_economy`, `food_livestock_economy`, `water_economy`, `health_population`, `education_economy`, `climate_damage`, `education_health`, `finance_climate`, `poverty_health`, `climate_research`, `world_model` |
| `climate_damage` | Schaden der Erwärmung des Vorjahres am BIP-Index (quadratisch, nur die Änderung gegenüber 2024; eine Sichtweise; [klimaschaeden.md](klimaschaeden.md)); braucht `economy_growth` im selben Modell und `warming_before` | `climate_damage`, `finance_climate`, `world_model` |
| `health_mortality` | Kindersterblichkeit und Lebenserwartung mit Einkommen und einfacher Sanitärversorgung ([gesundheit.md](gesundheit.md)); braucht `gdp_per_person` und `births` | `health_economy`, `health_population`, `education_health`, `poverty_health`, `world_model` |
| `health_deaths` | Kindersterblichkeit auf einem Referenzpfad und die Änderung der Sterbefälle von 0–14 dagegen ([gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md)); braucht `health_mortality` im selben Modell und `gdp_reference` | `health_population`, `education_health`, `world_model` |
| `finance_debt` | Staatsschuld als Anteil am BIP mit wirksamem Zinssatz, Primärsaldo und fiskalischer Reaktion ([staatsfinanzen.md](staatsfinanzen.md)); braucht `gdp_growth` | `finance_debt`, `finance_backtest`, `finance_climate`, `world_model` |
| `sea_level` | mittlerer Meeresspiegel aus der Erwärmung (halb-empirisch), Menschen höchstens 5 m über dem Meeresspiegel ([meeresspiegel.md](meeresspiegel.md)); braucht `warming`, `people` | `climate_sea_level`, `disaster_sea` |
| `forest_species` | Waldfläche mit dem Trend der zehn Jahre vor dem ersten, Aufforstung und die Waldarten in Gefahr aus der Arten-Flächen-Beziehung ([wald.md](wald.md)); braucht nichts | `forest_species`, `forest_backtest`, `forest_climate` |
| `forest_carbon` | CO₂ einer Waldfläche, die von ihrem Trend abweicht (Referenzwald, junger Wald, der seinen Kohlenstoff aufbaut; [wald_klima.md](wald_klima.md)); braucht `forest_species` im selben Modell | `forest_climate` |
| `fish_production` | Wildfang des Jahres vor dem ersten, Aquakultur mit dem Trend der zehn Jahre davor, Fisch je Person ([fischerei.md](fischerei.md)); braucht `people` | `fish_production`, `fish_backtest` |
| `disaster_displacement` | erwartete neue Vertreibungen durch Katastrophen aus dem mittleren Anteil der zehn Jahre vor dem ersten, Menschen und Schutz ([naturkatastrophen.md](naturkatastrophen.md)); braucht `people` | `disaster_climate`, `disaster_backtest`, `disaster_sea` |
| `disaster_climate` | dasselbe mit der Erwärmung, nach `disaster_displacement` ([naturkatastrophen.md](naturkatastrophen.md)); braucht `warming`, `people` | `disaster_climate`, `disaster_sea` |
| `disaster_sea` | Küstenfluten werden mit dem Meeresspiegel häufiger: der Küstenanteil der Vertreibungen verdoppelt sich je `flood_doubling` Anstieg ([naturkatastrophen_meer.md](naturkatastrophen_meer.md)); braucht `disaster_climate` und `sea_rise` | `disaster_sea` |
| `governance_war` | Rechtsstaatlichkeit mit wählbarer Reform und als Sichtweise die Wahrscheinlichkeit eines Kriegsjahres aus einer logistischen Anpassung ([regierungsfuehrung.md](regierungsfuehrung.md)); braucht nichts | `governance_war`, `governance_conflict` |
| `urban_share` | Stadtanteil mit dem Wachstumsunterschied Stadt–Land, Stadt- und Landbevölkerung ([verstaedterung.md](verstaedterung.md)); braucht `people` | `urban_population`, `urban_backtest`, `urban_water` |
| `urban_water` | Haushaltswasser je Person wächst mit dem Stadtanteil: Menschen in Städten brauchen `urban_water_ratio`-mal so viel wie auf dem Land ([stadt_wasser.md](stadt_wasser.md)); braucht `water_climate` und `urban_share` | `urban_water` |
| `conflict_migration` | Nettowanderung der Geflüchteten über Flucht und Rückkehr von 2015–2024 hinaus, für das Bevölkerungsmodell (Option `migration_change`) ([konflikt_bevoelkerung.md](konflikt_bevoelkerung.md)); braucht `conflict_displacement` | `conflict_population` |
| `conflict_displacement` | Geflüchtete und Asylsuchende aus und in jedem Land: Flucht und Rückkehr wie 2015–2024, Kriege als Sichtweise ([konflikt.md](konflikt.md)); braucht `people` und `risk_factor` | `conflict_displacement`, `governance_conflict`, `conflict_population` |
| `conflict_steady` | setzt `risk_factor` auf 1, für das Konfliktmodell allein ([konflikt.md](konflikt.md)); braucht nichts | `conflict_displacement`, `conflict_population` |
| `poverty_income` | log-normale Einkommen, extreme Armut und ob gesunde Ernährung bezahlbar ist ([armut.md](armut.md)); braucht `gdp_per_person` und `people` | `poverty_economy`, `poverty_health`, `world_model` |
| `poverty_health` | Medianeinkommen des Armutsmodells gegenüber dem bei der Anfangsstreuung, für Kindersterblichkeit und Lebenserwartung ([armut_gesundheit.md](armut_gesundheit.md)); braucht `health_mortality`, `poverty_mean` und `poverty_median` | `poverty_health`, `world_model` |
| `food_mortality` | Kindersterblichkeit mit der Nahrung je Person, zunächst aus ([hunger_sterblichkeit.md](hunger_sterblichkeit.md)); braucht `cereal_balance` im selben Modell | `world_model` |
| `research_productivity` | zusätzliches Produktivitätswachstum aus zusätzlicher FuE, im Land und über Spillover ([forschung.md](forschung.md)); braucht `economy_growth` im selben Modell und das `tfp_growth` des Szenarios | `economy_research`, `climate_research` |
| `research_efficiency` | der Produktivitätsgewinn aus Forschung senkt auch das CO₂ je Dollar, zum Anteil `efficiency_share` ([forschung_effizienz.md](forschung_effizienz.md)); braucht `co2_kaya` und `research_gain` | `climate_research` |

Die Regeln, in dieser Reihenfolge:
1. Die Dateien aus `include` werden in der Reihenfolge der Liste zusammengesetzt. Zwei Dateien dürfen
   demselben Schlüssel keine verschiedenen Werte geben; die Engine bricht ab und nennt beide Dateien.
2. Die eigenen Schlüssel des Szenarios in diesem Abschnitt kommen darüber. So ändert ein Szenario ein
   eingebundenes Modell: `scenarios/water_harvest_egypt.toml` bindet `cereal_harvest` ein und gibt einen
   eigenen `yield` an (Trendertrag mal Wasserfaktor).
3. Danach kommen die Änderungen mit `--set`; sie erreichen also auch eingebundene Werte, z. B.
   `--set modules.stock_flow.cereals.constants.trade_factor.value=0`.

Eine Modelldatei kann keine andere Modelldatei einbinden. Die Kommandozeile liest die Dateien aus
`--models <Ordner>` (Standard `models`); die Webseite hat sie eingebaut. Beide setzen sie mit demselben
Engine-Code ein (`crates/core/src/models.rs`), und `crates/wasm/check.mjs` verlangt byte-gleiche
Ergebnisse. Die Szenarien mit eingebundenen Dateien rechnen genau die Zahlen der kopierten Fassungen
vorher (bitgenau geprüft am 6. Dez. 2026). `scenarios/food_cereals_backtest.toml` behält das ganze
Modell in der Datei, weil die Webseite diesen Text in ihrem Modell-Editor zeigt.

## Auf der Webseite
Das Getreidemodell lässt sich auf der Webseite ändern und rechnen (Abschnitt „Food“, Bau `open`;
[web.md](web.md)): Dieselbe Engine prüft und rechnet das getippte Modell, und „Download as scenario
file“ liefert die Datei für das Terminal. `crates/wasm/check.mjs` rechnet ein geändertes Modell in beiden
und verlangt byte-gleiche Ergebnisse.

## Grenzen (vorerst)
- Der Zeitschritt ist ein Jahr; keine kleineren Schritte.
- Modelldateien werden nur eine Ebene tief eingebunden (eine Modelldatei bindet keine andere ein).
- Ein Modell mit einem Wert für die Welt kann keine Variablen je Region lesen; ein Modell je Region
  kann seine eigenen Elemente mit `total(...)` über die Regionen summieren.
- Alle Modelle eines Szenarios rechnen als ein Modul: Liest ein Modell eine Variable eines anderen
  Moduls für das laufende Jahr, rechnen alle Modelle nach diesem Modul.
- Noch keine Verzögerungen, Tabellen (Kurven zum Nachschlagen) oder Zufallszahlen; sie kommen, wenn
  ein Modell sie braucht, mit denselben Regeln (dokumentiert, geprüft, deterministisch).
