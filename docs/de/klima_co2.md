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

- Modell: `models/co2_kaya.toml`. Szenarien: `scenarios/climate_co2.toml` (2025–2050) und
  `scenarios/climate_co2_backtest.toml` (Rückwärtstest ab 2000, oder ab 2010 mit
  `--set start_year=2010 --set years=15`).
- Daten: `gcb_co2_2026` (Global Carbon Budget 2026, CO₂ aus fossilen Brennstoffen und Zement, CC BY 4.0),
  `wdi_gdp_2026` (Weltbank, BIP in konstanten internationalen Dollar von 2021, CC BY 4.0; vorerst nur
  Profil `open`) und `un_wpp_2024_population` ([daten.md](daten.md)). 177 Länder mit CO₂ und BIP in
  jedem Jahr 1990–2024.
- Neu in Modelldateien: Ein gelernter Wert kann aus einer Zeitreihe geteilt durch eine andere gelernt
  werden, z. B. BIP je Person: `per = { pack = "un_wpp_2024_population", series = "population" }`
  ([modelldateien.md](modelldateien.md)).
- Auf der Webseite (nur Bau `open`): Abschnitt „Climate“ mit Land, CO₂ oder CO₂ je Person und zwei
  Reglern ([web.md](web.md)).
- Formeln: [formeln/klima_co2.md](formeln/klima_co2.md). Annahmen:
  [annahmen/klima_co2.md](annahmen/klima_co2.md).

```
systemimundi --data data run --scenario scenarios/climate_co2.toml
systemimundi --data data run --scenario scenarios/climate_co2.toml --set modules.stock_flow.co2.constants.intensity_extra.value=-0.03
systemimundi --data data backtest --scenario scenarios/climate_co2_backtest.toml
```

## Wie die Faktoren weitergehen
- **Menschen:** die UN-Projektion (mittlere Variante).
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

Beispiele 2025 → 2050: China 12,1 → 9,9 Gt, USA 4,7 → 2,6 Gt, Indien 3,1 → 4,5 Gt, Indonesien
0,8 → 1,5 Gt, Deutschland 0,54 → 0,13 Gt. Die Welt sinkt nur langsam, weil wachsende Wirtschaften in
Asien und Afrika den Rückgang in Europa, Nordamerika und China ausgleichen.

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
- Ohne Landnutzung und ohne andere Treibhausgase; noch keine Konzentration oder Temperatur.
- BIP je Person geht auf einer Geraden weiter, CO₂ je Dollar um einen festen Anteil: keine Krisen,
  keine Politikwechsel, keine Grenzen der Ressourcen.
