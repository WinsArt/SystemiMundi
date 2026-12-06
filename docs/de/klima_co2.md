# Klima: CO₂ je Land mit der Kaya-Identität

*Englisches Original: [../climate_co2.md](../climate_co2.md)*

Das erste Modell zu „Energie und Klima“ (Meilenstein 6), als Modelldatei ohne Rust
([modelldateien.md](modelldateien.md)). Es fragt: **Wie viel CO₂ stößt jedes Land bis 2050 aus, wenn
Bevölkerung, Wohlstand und die Kohlenstoffintensität der Wirtschaft so weitergehen wie in den zehn
Jahren davor?**

Die Kaya-Identität zerlegt das CO₂ eines Landes in drei Faktoren:
```
CO₂ = Menschen × BIP je Person × CO₂ je Dollar BIP
```
Mehr Menschen und mehr Wohlstand erhöhen den Ausstoß; eine sauberere Wirtschaft (weniger CO₂ je Dollar)
senkt ihn. Mit Energie (EIA-Daten) hat die Identität vier Faktoren, siehe „Mit Energie“ unten.

- Modell: `models/co2_kaya.toml`; Landnutzung je Land: `models/co2_land_use.toml`, Methan, Lachgas und
  F-Gase je Land: `models/co2_gases.toml`, Schwefeldioxid (Aerosole) je Land: `models/co2_aerosols.toml`,
  Erwärmung aus dem aufsummierten CO₂: `models/co2_warming.toml`, CO₂ in der Luft: `models/co2_air.toml`
  (nur Vorausschau, siehe „Landnutzung“, „Andere Gase“, „Aerosole“, „Erwärmung“ und „CO₂ in der Luft“
  unten). Szenarien: `scenarios/climate_co2.toml` (2025–2050) und
  `scenarios/climate_co2_backtest.toml` (Rückwärtstest ab 2000, oder ab 2010 mit
  `--set start_year=2010 --set years=15`).
- Daten: `gcb_co2_2026` (Global Carbon Budget 2026, CO₂ aus fossilen Brennstoffen und Zement, CC BY 4.0),
  `wdi_gdp_2026` (Weltbank, BIP in konstanten internationalen Dollar von 2021, CC BY 4.0; vorerst nur
  Profil `open`), `gcb_land_use_2026` (Global Carbon Budget 2026, Landnutzungsänderung, CC BY 4.0),
  `primap_gases_2024` (PRIMAP-hist v2.6, Methan, Lachgas und F-Gase, CC BY 4.0), `ceds_so2_2025`
  (CEDS v_2025_03_18, Schwefeldioxid, CC BY 4.0) und
  `un_wpp_2024_population` ([daten.md](daten.md)). 177 Länder mit CO₂ und BIP in
  jedem Jahr 1990–2024.
- Neu in Modelldateien: Ein gelernter Wert kann aus einer Zeitreihe geteilt durch eine andere gelernt
  werden, z. B. BIP je Person: `per = { pack = "un_wpp_2024_population", series = "population" }`, und aus
  einer Zeitreihe, die früher endet: `until = 2023` ([modelldateien.md](modelldateien.md)).
- Auf der Webseite (nur Bau `open`): Abschnitt „Climate“ mit Land, CO₂ oder CO₂ je Person, der Erwärmung
  der Welt und Reglern ([web.md](web.md)).
- Formeln: [formeln/klima_co2.md](formeln/klima_co2.md). Annahmen:
  [annahmen/klima_co2.md](annahmen/klima_co2.md).

```
systemimundi --data data run --scenario scenarios/climate_co2.toml
systemimundi --data data run --scenario scenarios/climate_co2.toml --set modules.stock_flow.co2.constants.intensity_extra.value=-0.03
systemimundi --data data backtest --scenario scenarios/climate_co2_backtest.toml
```

## Wie die Faktoren weitergehen
- **Menschen:** das eigene Altersgruppen-Modell der Engine ([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)),
  das in jedem Jahr zuerst läuft und `population_ages.total` schreibt; das CO₂-Modell liest es. Mit allen
  Faktoren 1 ergibt es genau die UN-Projektion (mittlere Variante), und CO₂ und Erwärmung sind bitgleich
  zu einem Lauf mit der UN-Reihe (Test `climate_co2.rs`). „Was wäre, wenn“ mit
  `--set modules.population_ages.birth_rate_factor=0.8` (auch `death_rate_factor`, `migration_factor`).
  Der Rückwärtstest nutzt die echte Bevölkerung (UN-Reihe).
- **BIP je Person:** auf der Geraden von 2015–2024, wie der Getreideertrag; eine fallende Gerade wird
  nicht fortgeschrieben. `growth_factor` (1) ändert das Wachstum.
- **CO₂ je Dollar:** sinkt jedes Jahr um denselben Anteil wie 2015–2024 (Steigung der Geraden geteilt
  durch ihren letzten Wert); ein steigender Anteil wird nicht fortgeschrieben. `intensity_extra`
  (0 pro Jahr) gibt eine zusätzliche Änderung, z. B. −0,03 für 3 % pro Jahr schneller.

## Ergebnisse (6. Dez. 2026)
| | CO₂ der 177 Länder |
|---|---|
| Global Carbon Budget 2024 / 2025 (erste Schätzung) | 36,9 / 37,2 Gt |
| Modell 2025 | 36,1 Gt (−2,9 %; Länder: Median −2,0 %, die Hälfte innerhalb ±4,5 %) |
| Modell 2050 | 32,1 Gt |
| 2050 mit `intensity_extra = −0,03` | 14,3 Gt |
| 2050 ohne Wachstum des BIP je Person (`growth_factor = 0`) | 20,3 Gt |
| 2050 mit Geburten × 0,8 / × 1,2 (Menschen 8,6 / 10,1 statt 9,3 Mrd.) | 30,3 / 34,0 Gt |

Beispiele 2025 → 2050: China 12,1 → 9,9 Gt, USA 4,7 → 2,6 Gt, Indien 3,1 → 4,5 Gt, Indonesien
0,8 → 1,5 Gt, Deutschland 0,54 → 0,13 Gt. Die Welt sinkt nur langsam, weil wachsende Wirtschaften in
Asien und Afrika den Rückgang in Europa, Nordamerika und China ausgleichen.

## Landnutzung
`models/co2_land_use.toml`: Netto-CO₂ aus Landnutzungsänderung je Land, gerodete Wälder und anderes
umgewandeltes Land abzüglich nachwachsender Wälder (Paket `gcb_land_use_2026`, [daten.md](daten.md)). Das
Global Carbon Budget schätzt es mit drei Buchhaltungsmodellen (BLUE, OSCAR, LUCE) und nimmt ihr Mittel; die
Datei auch. Start: das Mittel von 2020–2024, danach ändert es sich jedes Jahr um `land_use_change` (0: bleibt).
Fünf statt zehn Jahre, weil die Landnutzung gesunken ist: 6,5 Gt CO₂ 2015 (ein trockenes El-Niño-Jahr mit
vielen Bränden), 4,3 Gt 2024 (Global Carbon Budget 2026); ein Zehnjahresmittel begänne 15 % über den letzten
Jahren. Landnutzung außerhalb der 177 Länder (Gebiete ohne Land, andere Länder) ist die feste Größe
`land_use_rest`, 0,033 Gt pro Jahr.

```
systemimundi --data data run --scenario scenarios/climate_co2.toml --set modules.stock_flow.co2.constants.land_use_change.value=-0.05
```

| 2025, Gt CO₂ pro Jahr | |
|---|---|
| 177 Länder (Global Carbon Budget 2026, Mittel 2020–2024, alle Gebiete: 4,45) | 4,41 |
| Brasilien / Indonesien / DR Kongo / Russland / Kolumbien | 1,43 / 0,57 / 0,55 / 0,29 / 0,18 |
| China / Indien / Frankreich (mehr wächst nach, als gerodet wird) | −0,16 / −0,08 / −0,04 |
| 2050 mit `land_use_change = −0.05` (jedes Jahr 5 % weniger) | 1,16 |

Bis zum 6. Dez. 2026 war Landnutzung eine feste Menge für die Welt, 4,1 Gt pro Jahr (Global Carbon Budget
2024 für 2014–2023). Das Budget 2026 nennt für dieselben Jahre mehr, 5,3 Gt; mit dem Mittel von 2020–2024
beginnt das Modell bei 4,45 Gt, nahe am alten Wert, und die Erwärmung 2050 stieg von 1,83 auf 1,84 °C.

## Andere Gase
`models/co2_gases.toml`: Methan (CH₄, vor allem aus Rinderhaltung, Reis, Abfall, Kohle, Öl und Gas),
Lachgas (N₂O, vor allem aus gedüngten Böden und Gülle) und F-Gase (HFKW, FKW, SF₆ und NF₃ aus Kühlung,
Dämmschäumen und elektrischen Anlagen) je Land (Paket `primap_gases_2024`, PRIMAP-hist v2.6, Landessummen
ohne Landnutzung). Jedes Land setzt die Gerade durch seinen Ausstoß von 2014–2023 fort,
wie beim BIP je Person; die Quelle endet 2023, daher wird die Gerade bis 2023 gelernt (`until = 2023`) und
ein Jahr bis 2024 weitergeführt. Ein Regler fügt eine jährliche Änderung um einen Anteil hinzu
(`ch4_change`, `n2o_change`, `fgases_change`). Gase außerhalb der 177 Länder sind fest (`ch4_rest`
7,55 Mt, `n2o_rest` 0,27 Mt, `fgases_rest` 0,033 Gt CO₂-Äquivalent pro Jahr).

Methan und Lachgas wärmen anders als CO₂. Methan bleibt etwa 12 Jahre in der Luft: Eine gleichbleibende Menge
hält die von ihr verursachte Erwärmung fast gleich, eine steigende wärmt schnell, eine fallende kühlt.
GWP* (Smith, Cain und Allen 2021) macht daraus CO₂-erwärmungsgleichen Ausstoß, den die TCRE wie CO₂
aufsummieren kann:
```
Methan: GWP100 × (0,28 × E + 85 Jahre × jährliche Änderung von E)        Lachgas: GWP100 × E
```
mit GWP100 = 27 für Methan und 273 für Lachgas (IPCC AR6). Lachgas bleibt etwa 110 Jahre, zählt also wie
CO₂. Die F-Gase kommen als CO₂-Äquivalent mit ihrem GWP100 (IPCC AR6) und zählen ebenfalls wie CO₂. Das
Ergebnis geht in die Erwärmung (`gases_warming`), nicht in das CO₂ in der Luft. Ozon bleibt wie 2024;
Aerosole: siehe „Aerosole“.

| | Methan | Lachgas | F-Gase (CO₂-Äq.) | CO₂-erwärmungsgleich | Erwärmung bis 2050 |
|---|---|---|---|---|---|
| 2023, PRIMAP-hist (Welt) | 317 Mt | 10,5 Mt | 1,55 Gt | | |
| 2025 (177 Länder) | 316 Mt | 10,3 Mt | 1,60 Gt | 12,3 Gt | |
| 2050 auf den Trends | 378 Mt | 12,0 Mt | 2,98 Gt | 14,9 Gt | 0,16 °C |
| `ch4_change = −0.03` (3 % weniger Methan pro Jahr) | 189 Mt | 12,0 Mt | 2,98 Gt | 0,9 Gt | −0,04 °C |
| `n2o_change = −0.03` | 378 Mt | 5,9 Mt | 2,98 Gt | 13,2 Gt | 0,15 °C |
| `fgases_change = −0.05` | 378 Mt | 12,0 Mt | 1,24 Gt | 13,2 Gt | 0,15 °C |

Methan steigt auf dem Trend um 2,5 Mt pro Jahr, mehr als die Hälfte davon in China (70 → 103 Mt), dann
Mexiko und Pakistan; es fällt in den USA, Kanada und Nigeria. Sechs Länder erreichen auf ihrer Geraden vor
2050 die 0 (der Bestand bleibt bei 0). Der Anstieg zählt viel mehr als die Menge. 3 % weniger pro Jahr
(etwa die Globale Methan-Zusage, 30 % weniger bis 2030) senkt die Erwärmung 2050 um 0,2 °C, so viel wie
etwa 450 Gt weniger CO₂.

F-Gase verdoppeln sich auf dem Trend bis 2050 fast (1,60 → 2,98 Gt CO₂-Äquivalent): Die Gerade von
2014–2023 weiß nichts vom Kigali-Abkommen, das bis Ende der 2040er 80–85 % weniger HFKW verlangt. Ihre
Erwärmung ist klein: 0,03 °C bis 2050. Sie wie CO₂ zu zählen ist grob: Die meistgenutzten HFKW bleiben
15 Jahre oder weniger, daher wärmt wie bei Methan eine gleichbleibende Menge weniger als so gerechnet, und
eine fallende kühlt.

## Aerosole
`models/co2_aerosols.toml`: Schwefeldioxid (SO₂, vor allem aus Kohle und Öl und aus Hütten) je Land (Paket
`ceds_so2_2025`, CEDS v_2025_03_18). In der Luft bildet SO₂ winzige Sulfatteilchen, die Sonnenlicht
zurückwerfen und Wolken heller machen: Sie kühlen. Sie bleiben nur Tage bis Wochen, daher wärmt weniger SO₂
innerhalb weniger Jahre: Sauberere Luft deckt einen Teil der Erwärmung durch die Treibhausgase auf.

Jedes Land macht ab 2023 weiter (gelernt bis 2023, `until = 2023`): Ein Land, dessen SO₂ 2014–2023 fiel,
fällt weiter jedes Jahr um denselben Anteil seines Mittels (Steigung / Mittel, höchstens 38 % pro Jahr,
Malta), kommt also nie unter 0; ein Land, dessen SO₂ stieg, steigt weiter jedes Jahr um dieselbe Menge
(eine Gerade, kein Anteil: Ein Anstieg um einen Anteil würde ohne Grenze wachsen). Ein Regler fügt eine
jährliche Änderung um einen Anteil hinzu (`so2_change`). Schiffe, Flugzeuge und Länder außerhalb der 177
sind fest (`so2_rest` 5,55 Mt pro Jahr, davon 2,59 Mt Schiffe und Flugzeuge, nach den neuen Grenzen für
Schwefel im Schiffstreibstoff von 2020).

Die Erwärmung: Alle Aerosole (auch Ruß, Nitrat und organische Teilchen) änderten die Energiebilanz der Erde
von 1750 bis 2019 um −1,3 W/m² (IPCC AR6, sehr wahrscheinlich −2,0 bis −0,6), während das SO₂ der Welt von
0,38 auf 78,2 Mt stieg. Das Modell nimmt an, dass sich die Wirkung im Verhältnis zum SO₂ der Welt ändert,
und rechnet die Änderung mit der vorübergehenden Klimaantwort (TCR, 1,8 °C für 3,93 W/m², IPCC AR6) in Grad
um:
```
Aerosol-Erwärmung = TCR / F2x × Aerosolwirkung × (SO₂ der Länder − SO₂ der Länder 2024) / (SO₂ 2019 − SO₂ 1750)
```

| 2050 | SO₂ der Welt | Aerosol-Erwärmung bis 2050 | Erwärmung 2050 |
|---|---|---|---|
| 2023, CEDS (Welt) | 69,1 Mt | | |
| 2025 (177 Länder und Rest) | 66,7 Mt | | |
| Trends | 63,3 Mt | +0,03 °C | 2,03 °C |
| `so2_change = −0.05` (5 % weniger pro Jahr) | 25,2 Mt | +0,33 °C | 2,33 °C |
| Trends, Aerosolwirkung −0,6 / −2,0 W/m² | 63,3 Mt | +0,02 / +0,05 °C | 2,01 / 2,05 °C |

Auf den Trends fällt SO₂ zuerst (China 10,8 Mt 2023 → 0,7 Mt 2050, die USA 1,5 → 0,07 Mt) und steigt dann
wieder mit Indien (9,9 → 10,3 Mt), Bangladesch, Vietnam und anderen wachsenden Wirtschaften. 5 % weniger
pro Jahr überall wärmt die Erde bis 2050 um 0,3 °C mehr: so viel wie etwa 650 Gt mehr CO₂.

## Erwärmung
`models/co2_warming.toml` summiert das CO₂ der ganzen Welt seit Ende 2024 auf und rechnet es mit der TCRE
(Erwärmung je aufsummierter CO₂-Menge) in Grad um: Je 1000 Gt CO₂ erwärmt sich die Erde um etwa 0,45 °C
(IPCC AR6, wahrscheinlich 0,27–0,63 °C). Die ganze Welt sind die 177 Länder plus eine feste Menge für das,
was sie nicht abdecken: fossiles CO₂ außerhalb der Ländermenge, vor allem Schiffe und Flugzeuge auf
internationalen Strecken (1,73 Gt pro Jahr, Global Carbon Budget 2015–2024), dazu die Landnutzung der
Länder und der Rest (siehe „Landnutzung“). Methan, Lachgas und F-Gase fügen ihre Erwärmung hinzu (siehe
„Andere Gase“), ebenso weniger SO₂ (siehe „Aerosole“). Der Start ist die menschengemachte Erwärmung 2024, 1,36 °C
(Forster u. a. 2025); die Datei passt deshalb nur zu Szenarien, die 2025 beginnen, der Rückwärtstest
bindet sie nicht ein.

| 2050 | CO₂ 2025–2050, ganze Welt | Erwärmung gegenüber 1850–1900 (davon andere Gase / Aerosole) |
|---|---|---|
| Trends von 2015–2024 | 1060 Gt | 2,03 °C (0,16 / 0,03) |
| `intensity_extra = −0.03` | 772 Gt | 1,90 °C |
| `growth_factor = 0` | 857 Gt | 1,94 °C |
| Geburten × 0,8 / × 1,2 | 1034 / 1085 Gt | 2,02 / 2,05 °C |
| `land_use_change = −0.05` | 1007 Gt | 2,01 °C |
| `land_use_change = −0.05` und `intensity_extra = −0.03` | 719 Gt | 1,88 °C |
| `ch4_change = −0.03` | 1060 Gt | 1,83 °C (−0,04 / 0,03) |
| `so2_change = −0.05` | 1060 Gt | 2,33 °C (0,16 / 0,33) |
| Trends, TCRE 0,27 / 0,63 °C je 1000 Gt | 1060 Gt | 1,78 / 2,29 °C (0,10 / 0,23, Aerosole 0,03) |

Bis zum 6. Dez. 2026 kam die Erwärmung allein aus CO₂, 1,84 °C im Jahr 2050 auf den Trends; mit Methan und
Lachgas waren es 1,97 °C, mit F-Gasen und Aerosolen sind es 2,03 °C.

Weniger Geburten ändern die Erwärmung bis 2050 kaum: Die bis dahin geborenen Kinder stoßen vor 2050 wenig
aus, und das meiste CO₂ hängt davon ab, wie viel jede Person ausstößt. Auch ein schneller Rückgang des CO₂ bremst die Erwärmung nur: Sie hört erst auf, wenn das CO₂ der Welt
nahe null ist.

## CO₂ in der Luft
`models/co2_air.toml`: Das CO₂ in der Luft ist ein Bestand. Jedes Jahr kommt das ausgestoßene CO₂ hinzu,
und Ozean, Pflanzen und Böden nehmen einen Anteil des CO₂ über den vorindustriellen 278 ppm auf
(die Senkenrate, 0,022 pro Jahr). Die Rate ist kalibriert: 2014–2023 nahmen die Senken 2,9 + 3,2 GtC pro
Jahr auf (Global Carbon Budget 2024), während die Luft 130,7 ppm (277,5 GtC) über 278 ppm enthielt (NOAA).
2,124 Gt Kohlenstoff (7,78 Gt CO₂) ergeben 1 ppm. Start: 422,79 ppm, das globale Mittel 2024 der NOAA.

Die Senken werden schwächer, wenn sich die Erde erwärmt: Wärmeres Wasser hält weniger CO₂, Hitze und
Trockenheit bremsen Pflanzen und lassen Böden mehr abgeben. Nach dem Global Carbon Budget 2024 hat der
Klimawandel die Landsenke 2014–2023 um 0,87 GtC pro Jahr verkleinert und die Ozeansenke um 0,17 GtC:
zusammen 1,04 der 6,1 GtC, die die Senken aufnahmen, bei einer menschengemachten Erwärmung von 1,19 °C
gegenüber 1850–1900 (Forster u. a. 2024). Das Modell nimmt das als Gerade: Für jedes Grad über der
Erwärmung von 2014–2023 verliert die Senkenrate `sink_weakening` = 14 % ihres Werts (1,04 / 6,1 / 1,19 =
0,143). Es zählt die Erwärmung zu Jahresbeginn (`co2_warming`). Geschrieben als `sink_strength`: 1 bei
1,19 °C, 0,976 im Jahr 2025 (1,36 °C Ende 2024), 0,912 im Jahr 2050.

| | CO₂ in der Luft | Anteil des CO₂ des Jahres, der in der Luft bleibt |
|---|---|---|
| NOAA, gemessen 2024 / 2025 | 422,8 / 425,6 ppm | 2014–2023: 48 % (Global Carbon Budget) |
| Modell 2025 (nicht daraus gelernt) | 425,1 ppm | 43 % |
| Modell 2050, Trends | 468 ppm | 23 % |
| 2050 mit `intensity_extra = −0.03` | 436 ppm (höchstens 440 ppm im Jahr 2041) | unter 0: die Luft verliert CO₂ |
| 2050 mit Senkenrate 0,018 / 0,026 | 481 / 455 ppm | 33 % / 15 % |
| 2050 mit `sink_weakening` 0 (Senken, die nicht schwächer werden) / 0,25 | 463 / 472 ppm | 18 % / 28 % |

Die Senken wachsen mit dem CO₂ in der Luft; sinken die Emissionen, steigt die Konzentration langsamer und
fällt dann. Die Erwärmung fällt nicht mit: Sie folgt den aufsummierten Emissionen (TCRE). Auch die
schwächeren Senken ändern die Erwärmung nicht: Die TCRE ist an Modellen mit schwächer werdenden Senken
bestimmt und enthält das schon; hier ändern sie nur, wie viel CO₂ in der Luft bleibt. Mit einem festen
Anteil von 48 %, der in der Luft bleibt (die erste Fassung dieser Datei), läge 2050 bei 488 ppm.

Grenzen: Die Schwächung ist eine Gerade, an ein Jahrzehnt angepasst; Modelle des Kohlenstoffkreislaufs
sind sich sehr uneins, wie schnell die Landsenke schwächer wird (Bereich 0–25 % je Grad am Regler).
Dürren und Brände einzelner Jahre und eine Landsenke, die zur Quelle wird, sind nicht enthalten. Ein
CO₂-Stoß wird nicht in mehreren Geschwindigkeiten aufgenommen (schnelle Oberfläche, langsamer tiefer
Ozean); das macht die wirklichen Senken auf lange Sicht kleiner, die Konzentration des Modells ist also
eher zu niedrig; 2025 liegt sie 0,5 ppm unter der Messung.

## Rückwärtstest
Aus zehn Jahren gelernt, mit der echten Bevölkerung gerechnet, mit dem Global Carbon Budget verglichen:

| Start | Welt 2024 | naiv (CO₂ bleibt wie im letzten Lernjahr) | Länder 2024: Median der Fehlergröße (naiv) |
|---|---|---|---|
| 2000 (gelernt 1990–1999) | −27 % | −36 % | 43 % (51 %) |
| 2010 (gelernt 2000–2009) | +4,5 % | −19 % | 31 % (35 %) |

Ab 2000 verpasst das Modell Chinas Aufschwung nach 2001, und die 1990er sind vom Ende der Sowjetunion
gestört; ab 2010 bleibt die Welt innerhalb von 10 %. Einzelne Länder liegen weit daneben (kleine
Wirtschaften mit Öl, Gas oder einem großen Werk). Eine Fortschreibung, keine Vorhersage.

## Mit Energie
`models/co2_kaya_energy.toml` zerlegt CO₂ je Dollar in zwei Faktoren:
```
CO₂ = Menschen × BIP je Person × Energie je Dollar × CO₂ je Energieeinheit
```
Energie je Dollar sinkt mit Effizienz (bessere Maschinen, mehr Dienstleistungen, weniger Schwerindustrie);
CO₂ je Energieeinheit sinkt mit saubererer Energie (Wind, Sonne, Wasser, Kernkraft statt Kohle, Öl und
Gas). Beide ändern sich jedes Jahr um denselben Anteil wie 2015–2024, wie CO₂ je Dollar im Modell mit drei
Faktoren; `efficiency_extra` und `carbon_extra` fügen eine zusätzliche Änderung hinzu. Energie: gesamter
Energieverbrauch (Primärenergie) der EIA (Paket `eia_energy_2026`, gemeinfrei, [daten.md](daten.md));
175 Länder (ohne Andorra und Tuvalu, die keine Energiereihe haben).

- Szenarien: `scenarios/climate_energy.toml` (2025–2050, mit Erwärmung und CO₂ in der Luft) und
  `scenarios/climate_energy_backtest.toml` (Rückwärtstest ab 2010; die Energiereihen der Nachfolgestaaten
  der Sowjetunion beginnen 1992).
- Geschrieben neben den Variablen von `co2_kaya`: `co2.energy` (EJ/Jahr), `co2.energy_intensity` (MJ je
  Dollar), `co2.carbon_intensity` (t CO₂ je TJ), `co2.energy_per_person` (GJ).

```
systemimundi --data data run --scenario scenarios/climate_energy.toml --set modules.stock_flow.co2.constants.carbon_extra.value=-0.03
```

| 2050, 175 Länder | CO₂ | Energie | Erwärmung | CO₂ in der Luft |
|---|---|---|---|---|
| 2025 (erstes Jahr) | 36,2 Gt | 616 EJ | 1,39 °C | 425 ppm |
| Trends von 2015–2024 | 31,3 Gt | 594 EJ | 2,03 °C | 467 ppm |
| sauberere Energie, `carbon_extra = −0.03` | 14,1 Gt | 594 EJ | 1,90 °C | 436 ppm |
| mehr Effizienz, `efficiency_extra = −0.02` | 18,4 Gt | 348 EJ | 1,94 °C | 445 ppm |
| beides | 8,3 Gt | 348 EJ | 1,85 °C | 423 ppm |

Auf den Trends braucht die Welt 2050 etwa so viel Energie wie 2025 (Wachstum und Effizienz heben sich auf),
und CO₂ je Energieeinheit sinkt von 58,7 auf 52,8 t je TJ. Deutschland: 54,2 → 45,9 t je TJ, 1,92 MJ je
Dollar.

Rückwärtstest ab 2010 (gelernt 2000–2009) für dieselben 175 Länder, verglichen mit dem Global Carbon Budget:

| Modell | Welt 2024 | naiv | mittleres Land (naiv) |
|---|---|---|---|
| drei Faktoren (`co2_kaya`) | +4,5 % | −19 % | 31 % (36 %) |
| mit Energie (`co2_kaya_energy`) | +1,3 % | −19 % | 37 % (36 %) |

Mit Energie liegt die Welt näher, aber einzelne Länder liegen weiter daneben: Zwei fortgeschriebene Anteile
statt einem addieren ihre Fehler. Deshalb bleibt das Modell mit drei Faktoren die Hauptvorausschau
(`climate_co2.toml`, die Webseite), und das Modell mit Energie beantwortet die Frage „Effizienz oder
sauberere Energie?“.

## Grenzen
- Das Modell mit drei Faktoren kann nicht sagen, ob CO₂ durch weniger Energie oder sauberere Energie
  sinkt; das Modell mit Energie kann es, aber seine Länder liegen im Rückwärtstest weiter daneben.
- Territoriale Emissionen: CO₂, das im Land ausgestoßen wird; Emissionen für eingeführte Waren zählen
  beim ausführenden Land.
- Landnutzung je Land geht auf dem Stand von 2020–2024 weiter (oder um einen festen Anteil); keine
  Verbindung zur Ernte, zu Preisen oder zur Waldpolitik.
- Andere Gase und Aerosole: Methan, Lachgas, F-Gase und SO₂ gehen auf ihren eigenen Trends weiter, nicht
  mit Wirtschaft oder Energie des Landes. Ozon bleibt wie 2024. Die Aerosolwirkung folgt nach der Annahme
  dem SO₂ der Welt; Ruß, Nitrat und organische Teilchen, wo sie ausgestoßen werden und wie Wolken darauf
  reagieren, fehlen. Die TCR rechnet die Änderung der Aerosolwirkung sofort in Grad um; die wirkliche
  Antwort braucht einige Jahre bis Jahrzehnte.
- Die TCRE ist eine Gerade: Sie gilt bis etwa 2 °C Erwärmung und solange die Emissionen nicht auf null
  fallen; die langsame Antwort des tiefen Ozeans ist nicht darin.
- BIP je Person geht auf einer Geraden weiter, CO₂ je Dollar um einen festen Anteil: keine Krisen,
  keine Politikwechsel, keine Grenzen der Ressourcen.
