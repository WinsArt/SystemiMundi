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
senkt ihn. Energie (Energie je Dollar, CO₂ je Energieeinheit) ist der nächste Schritt: Die üblichen
Energiedaten (Energy Institute) haben Bedingungen, die noch nicht geprüft sind.

- Modell: `models/co2_kaya.toml`; Erwärmung aus dem aufsummierten CO₂: `models/co2_warming.toml`, CO₂ in
  der Luft: `models/co2_air.toml` (nur Vorausschau, siehe „Erwärmung“ und „CO₂ in der Luft“ unten). Szenarien: `scenarios/climate_co2.toml` (2025–2050) und
  `scenarios/climate_co2_backtest.toml` (Rückwärtstest ab 2000, oder ab 2010 mit
  `--set start_year=2010 --set years=15`).
- Daten: `gcb_co2_2026` (Global Carbon Budget 2026, CO₂ aus fossilen Brennstoffen und Zement, CC BY 4.0),
  `wdi_gdp_2026` (Weltbank, BIP in konstanten internationalen Dollar von 2021, CC BY 4.0; vorerst nur
  Profil `open`) und `un_wpp_2024_population` ([daten.md](daten.md)). 177 Länder mit CO₂ und BIP in
  jedem Jahr 1990–2024.
- Neu in Modelldateien: Ein gelernter Wert kann aus einer Zeitreihe geteilt durch eine andere gelernt
  werden, z. B. BIP je Person: `per = { pack = "un_wpp_2024_population", series = "population" }`
  ([modelldateien.md](modelldateien.md)).
- Auf der Webseite (nur Bau `open`): Abschnitt „Climate“ mit Land, CO₂ oder CO₂ je Person, der Erwärmung
  der Welt und vier Reglern ([web.md](web.md)).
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

## Erwärmung
`models/co2_warming.toml` summiert das CO₂ der ganzen Welt seit Ende 2024 auf und rechnet es mit der TCRE
(Erwärmung je aufsummierter CO₂-Menge) in Grad um: Je 1000 Gt CO₂ erwärmt sich die Erde um etwa 0,45 °C
(IPCC AR6, wahrscheinlich 0,27–0,63 °C). Die ganze Welt sind die 177 Länder plus eine feste Menge für das,
was sie nicht abdecken: fossiles CO₂ außerhalb der Ländermenge, vor allem Schiffe und Flugzeuge auf
internationalen Strecken (1,73 Gt pro Jahr, Global Carbon Budget 2015–2024), und Landnutzung (4,1 Gt pro
Jahr, Global Carbon Budget 2014–2023). Der Start ist die menschengemachte Erwärmung 2024, 1,36 °C
(Forster u. a. 2025); die Datei passt deshalb nur zu Szenarien, die 2025 beginnen, der Rückwärtstest
bindet sie nicht ein.

| 2050 | CO₂ 2025–2050, ganze Welt | Erwärmung gegenüber 1850–1900 |
|---|---|---|
| Trends von 2015–2024 | 1051 Gt | 1,83 °C |
| `intensity_extra = −0.03` | 763 Gt | 1,70 °C |
| `growth_factor = 0` | 848 Gt | 1,74 °C |
| Geburten × 0,8 / × 1,2 | 1025 / 1076 Gt | 1,82 / 1,84 °C |
| Trends, TCRE 0,27 / 0,63 °C je 1000 Gt | 1051 Gt | 1,64 / 2,02 °C |

Weniger Geburten ändern die Erwärmung bis 2050 kaum: Die bis dahin geborenen Kinder stoßen vor 2050 wenig
aus, und das meiste CO₂ hängt davon ab, wie viel jede Person ausstößt. Auch ein schneller Rückgang des CO₂ bremst die Erwärmung nur: Sie hört erst auf, wenn das CO₂ der Welt
nahe null ist.

## CO₂ in der Luft
`models/co2_air.toml`: Das CO₂ in der Luft ist ein Bestand. Jedes Jahr kommt das ausgestoßene CO₂ hinzu,
und Ozean, Pflanzen und Böden nehmen einen festen Anteil des CO₂ über den vorindustriellen 278 ppm auf
(die Senkenrate, 0,022 pro Jahr). Die Rate ist kalibriert: 2014–2023 nahmen die Senken 2,9 + 3,2 GtC pro
Jahr auf (Global Carbon Budget 2024), während die Luft 130,7 ppm (277,5 GtC) über 278 ppm enthielt (NOAA).
2,124 Gt Kohlenstoff (7,78 Gt CO₂) ergeben 1 ppm. Start: 422,79 ppm, das globale Mittel 2024 der NOAA.

| | CO₂ in der Luft | Anteil des CO₂ des Jahres, der in der Luft bleibt |
|---|---|---|
| NOAA, gemessen 2024 / 2025 | 422,8 / 425,6 ppm | 2014–2023: 48 % (Global Carbon Budget) |
| Modell 2025 (nicht daraus gelernt) | 425,0 ppm | 41 % |
| Modell 2050, Trends | 462 ppm | 17 % |
| 2050 mit `intensity_extra = −0.03` | 432 ppm (höchstens 437 ppm im Jahr 2039) | unter 0: die Luft verliert CO₂ |
| 2050 mit Senkenrate 0,018 / 0,026 | 476 / 449 ppm | 27 % / 9 % |

Die Senken wachsen mit dem CO₂ in der Luft; sinken die Emissionen, steigt die Konzentration langsamer und
fällt dann. Die Erwärmung fällt nicht mit: Sie folgt den aufsummierten Emissionen (TCRE). Mit einem festen
Anteil von 48 %, der in der Luft bleibt (die erste Fassung dieser Datei), läge 2050 bei 488 ppm.

Grenzen: Die Senken werden nicht schwächer, wenn sich der Ozean erwärmt und Böden austrocknen, und ein
CO₂-Stoß wird nicht in mehreren Geschwindigkeiten aufgenommen (schnelle Oberfläche, langsamer tiefer
Ozean). Beides macht die wirklichen Senken auf lange Sicht kleiner; die Konzentration des Modells ist also
eher zu niedrig; 2025 liegt sie 0,6 ppm unter der Messung.

## Rückwärtstest
Aus zehn Jahren gelernt, mit der echten Bevölkerung gerechnet, mit dem Global Carbon Budget verglichen:

| Start | Welt 2024 | naiv (CO₂ bleibt wie im letzten Lernjahr) | Länder 2024: Median der Fehlergröße (naiv) |
|---|---|---|---|
| 2000 (gelernt 1990–1999) | −27 % | −36 % | 43 % (51 %) |
| 2010 (gelernt 2000–2009) | +4,5 % | −19 % | 31 % (35 %) |

Ab 2000 verpasst das Modell Chinas Aufschwung nach 2001, und die 1990er sind vom Ende der Sowjetunion
gestört; ab 2010 bleibt die Welt innerhalb von 10 %. Einzelne Länder liegen weit daneben (kleine
Wirtschaften mit Öl, Gas oder einem großen Werk). Eine Fortschreibung, keine Vorhersage.

## Grenzen
- Noch keine Energie: Das Modell kann nicht sagen, ob CO₂ durch weniger Energie oder sauberere Energie
  sinkt.
- Territoriale Emissionen: CO₂, das im Land ausgestoßen wird; Emissionen für eingeführte Waren zählen
  beim ausführenden Land.
- Landnutzung ist eine feste Menge für die ganze Welt, nicht je Land; andere Treibhausgase, Aerosole
  (die kühlen) und die Konzentration in der Luft fehlen. Der Startwert von 2024 enthält sie alle; nach
  2024 kommt die Erwärmung allein aus CO₂.
- Die TCRE ist eine Gerade: Sie gilt bis etwa 2 °C Erwärmung und solange die Emissionen nicht auf null
  fallen; die langsame Antwort des tiefen Ozeans ist nicht darin.
- BIP je Person geht auf einer Geraden weiter, CO₂ je Dollar um einen festen Anteil: keine Krisen,
  keine Politikwechsel, keine Grenzen der Ressourcen.
