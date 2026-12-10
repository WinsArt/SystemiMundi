# Meeresspiegel: wie hoch das Meer steigt

*Englisches Original: [../sea_level.md](../sea_level.md)*

Das fünfzehnte gekoppelte Modell. Es fragt: **Wie hoch steigt das Meer mit der Erwärmung des Klimamodells, und wie
viele Menschen leben nahe am Meeresspiegel?** Satelliten maßen von 1993 bis 2024 einen Anstieg des mittleren
Meeresspiegels um 10 cm, mit 3,0 mm im Jahr 1993–2003 und 4,1 mm im Jahr 2014–2024. Etwa 320 Millionen Menschen
der 177 Länder leben, wo das Land höchstens 5 Meter über dem Meeresspiegel liegt.

- Szenario: `scenarios/climate_sea_level.toml` (177 Länder, 2025–2050): das Bevölkerungsmodell, das Klimamodell
  ([klima_co2.md](klima_co2.md)) und die Modelldatei `models/sea_level.toml`. „Was wäre wenn“ mit
  `--set modules.stock_flow.sea.constants.ice_extra.value=0.005` (die Eisschilde geben 5 mm im Jahr mehr) oder
  `--set modules.stock_flow.co2.constants.intensity_extra.value=-0.03` (CO₂ je Dollar sinkt 3 % im Jahr schneller).
- Webseite: Abschnitt „Population“, Teil „What if? Sea level“ ([web.md](web.md)).
- Daten: `wdi_coast_2026` (Weltbank WDI aus CIESIN LECZ v3) ([daten.md](daten.md)), nur Profil `open`. Die zwei
  Konstanten des Meeresspiegels sind mit `tools/fit_sea_level.py` an NOAA-Daten angepasst; diese Daten werden
  gelesen, aber nicht im Repository abgelegt.
- Formeln: [formeln/meeresspiegel.md](formeln/meeresspiegel.md). Annahmen:
  [annahmen/meeresspiegel.md](annahmen/meeresspiegel.md).

```
systemimundi --data data run --scenario scenarios/climate_sea_level.toml --set modules.stock_flow.sea.constants.ice_extra.value=0.005
```

## Das Modell
Wärmere Ozeane dehnen sich aus, Gletscher und Eisschilde schmelzen. Das halb-empirische Modell von Rahmstorf (2007)
fasst das in einer Zeile zusammen: Das Meer steigt umso schneller, je wärmer die Welt über einer Temperatur ist, bei
der es gleich bliebe.

```
Anstieg je Jahr = Empfindlichkeit × (Erwärmung − t0) + zusätzliches Schmelzen der Eisschilde
```

- **Empfindlichkeit und t0** sind an den von Satelliten gemessenen Meeresspiegel 1993–2024 (NOAA Laboratory for
  Satellite Altimetry) und die globale Temperatur (NOAA NCEI) angepasst: 3,36 mm im Jahr für jedes Grad Erwärmung
  über −0,08 °C (gegenüber 1850–1900). Rahmstorf fand 3,4 mm im Jahr je Grad für 1880–2001.
- **Die Erwärmung** kommt aus dem Klimamodell: CO₂, Methan, Lachgas, F-Gase und Aerosole.
- **Das zusätzliche Schmelzen** ist eine Wahl im Szenario für Eisschilde, die schneller Eis verlieren als bisher.
- **Menschen nahe am Meeresspiegel:** Jedes Land behält seinen Anteil von 2015 an Menschen, die höchstens 5 Meter
  über dem Meeresspiegel leben (nur Land, das mit der Küste verbunden ist); die Menschen kommen aus dem
  Bevölkerungsmodell.

## Ergebnisse (7. Dez. 2026)
| | Erwärmung 2050 | Anstieg 2025–2050 | seit 1993 | Anstieg je Jahr 2050 |
|---|---|---|---|---|
| Werte der Datei | 2,03 °C | 16 cm | 26 cm | 7,1 mm |
| Eisschilde 5 mm im Jahr mehr, `ice_extra = 0.005` | 2,03 °C | 29 cm | 39 cm | 12,1 mm |
| CO₂ je Dollar sinkt 3 % im Jahr schneller, `intensity_extra = -0.03` | 1,90 °C | 15 cm | 25 cm | 6,6 mm |

- **Der Anstieg wird schneller**, von 4,9 mm im Jahr 2025 auf 7,1 mm 2050, weil die Welt weiter wärmer wird.
- **Im Vergleich mit dem IPCC:** Gegenüber 1995–2014 gibt das Modell 23 cm für 2050. Der IPCC (AR6
  Synthesebericht, Abbildung 3.4) nennt als wahrscheinlichen Bereich 15–23 cm im Szenario mit den niedrigsten und
  20–29 cm im Szenario mit den höchsten Emissionen.
- **Weniger CO₂ ändert das Meer bis 2050 kaum:** Das Meer folgt der Erwärmung verzögert, und die Erwärmung folgt
  dem aufsummierten CO₂. Der Unterschied wächst nach 2050.
- **Menschen höchstens 5 Meter über dem Meeresspiegel** werden von 322 Millionen 2025 zu 352 Millionen 2050: China
  69 → 61 Millionen (weniger Menschen), Indien 28 → 32, Vietnam 30 → 33, Ägypten 20 → 27, Bangladesch 15 → 18,
  Nigeria 9 → 13, die Niederlande 10 → 10 (54 % der Menschen).

## Kein Rückwärtstest
Die Satellitenreihe ist 32 Jahre lang. Nur an 1993–2013 angepasst, ergibt sich sogar eine Empfindlichkeit unter 0:
Die Schwankungen von Jahr zu Jahr (El Niño, La Niña) sind für die halbe Reihe zu groß. Die Anpassung nutzt daher alle
Jahre, und das Modell wird stattdessen an den Projektionen des IPCC geprüft.

## Grenzen
- **Eine Zahl für das ganze Meer.** An jeder Küste steigt das Meer anders (Land, das sinkt oder sich hebt,
  Strömungen, die Anziehung der Eisschilde). Das Modell hat nur den globalen Mittelwert.
- **Eisschilde.** Ein halb-empirisches Modell lernt aus der Vergangenheit; ein schnellerer Eisverlust Grönlands und
  der Antarktis ist nur der Regler `ice_extra`. Nach 2050 wächst diese Unsicherheit schnell.
- **Menschen nahe am Meeresspiegel sind nicht Menschen in Gefahr.** Deiche schützen viele von ihnen (Niederlande),
  und der Anteil von 2015 bleibt gleich. Küstenfluten folgen dem Meeresspiegel nur in
  [naturkatastrophen_meer.md](naturkatastrophen_meer.md); Wegziehen ist nicht modelliert.
- **Temperaturen.** Die Anpassung nutzt die gemessene Temperatur, das Modell die vom Menschen verursachte Erwärmung
  des Klimamodells; sie unterscheiden sich um natürliche Schwankungen.
