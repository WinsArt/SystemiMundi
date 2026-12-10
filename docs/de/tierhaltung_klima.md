# Fleisch und Klima: Das gegessene Fleisch ändert das Methan der Tierhaltung

*English original: [../livestock_climate.md](../livestock_climate.md)*

Ein gekoppeltes Modell. Bisher liefen das Tiermodell ([tierhaltung.md](tierhaltung.md)) und das CO₂-Modell
([klima_co2.md](klima_co2.md)) nebeneinander: Weniger Fleisch änderte das Methan nicht. In diesem Szenario **ändert
Fleisch, das über seinen Trend hinaus gegessen wird, das Methan der Tierhaltung** desselben Jahres und damit die
Erwärmung. Nur in eine Richtung: Die Erwärmung ändert das Fleisch nicht.

- Szenario: `scenarios/livestock_climate.toml` (124 Länder, 2025–2050) mit den Modelldateien `livestock_meat` und
  `livestock_methane` und den CO₂-Dateien von `climate_co2.toml`. „Was wäre wenn“ mit den Konstanten des
  Tiermodells (`diet_change`, `growth_factor`), von `livestock_methane` (`methane_share`) und des CO₂-Modells
  (`ch4_change` …).
- Daten: `fao_meat_2026`, `primap_gases_2024` (mit der neuen Reihe `ch4_livestock`), `gcb_co2_2026`,
  `gcb_land_use_2026`, `ceds_so2_2025`, `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (nur Profil
  `open`, wie die anderen FAOSTAT-Daten).
- Formeln: [formeln/tierhaltung_klima.md](formeln/tierhaltung_klima.md). Annahmen:
  [annahmen/tierhaltung_klima.md](annahmen/tierhaltung_klima.md).

```
systemimundi --data data run --scenario scenarios/livestock_climate.toml --set modules.stock_flow.livestock.constants.diet_change.value=-0.02
systemimundi --data data run --scenario scenarios/livestock_climate.toml --set modules.stock_flow.livestock.constants.growth_factor.value=0
```

## Wie gekoppelt wird
Das Methan des CO₂-Modells folgt der Geraden von 2014–2023; diese enthält schon das Fleisch eines wachsenden
Einkommens. Deshalb führt die Modelldatei `livestock_methane` neben dem Fleisch des Szenarios ein
**Referenzfleisch** (Einkommen auf der Geraden der Lernjahre, keine Änderung der Ernährung) und gibt nur das Methan
des **Unterschieds**:

```
zusätzliches Methan = (Fleisch je Person − Referenzfleisch je Person) × Menschen × Methan je kg Fleisch
```

**Methan je kg Fleisch** ist ein Wert für alle Länder: 0,6 (Anteil des Tiermethans aus Fleisch, nicht aus Milch
oder Eiern; FAO GLEAM) × das Methan der Tierhaltung der 124 Länder (PRIMAP-hist Kategorie 3.A: Verdauung und Dung,
98 Mt CH₄ im Jahr 2014–2023) ÷ das Fleisch, das sie gegessen haben. Das ergibt 0,20 kg Methan je kg Fleisch. Ein Wert
je Land wäre falsch, wo Rinder für Milch oder Arbeit gehalten werden: Indien hat viel Tiermethan und isst wenig
Fleisch.

Auf der Referenz ist das zusätzliche Methan genau 0 und das Methan jedes Landes bitgenau das von
`climate_co2.toml`. Das Szenario ersetzt zwei Zeilen von `co2_gases`: Methan = Gerade + zusätzliches Methan, und die
Änderung des Methans gegenüber dem Vorjahr (für GWP*) = die der Geraden + die des zusätzlichen Methans. Das
Tiermodell rechnet im selben Jahr vor dem CO₂-Modell.

## Länder
Die 124 Länder der CO₂-Länder (177), die auch im Fleischpaket (127) sind. Weggelassen sind 53 Länder und Gebiete
ohne Fleisch- oder BIP-Daten für alle Jahre 2014–2023, darunter Russland, Ukraine, Kasachstan, Äthiopien, Belgien
und Tschechien. Ihr Ausstoß steht fest in den Resten des Szenarios (der Test `livestock_climate.rs` rechnet sie aus
den Paketen nach). Weil diese Länder nicht mehr ihren Trends folgen, ist die Erwärmung 2050 auf der Referenz
2,015 °C, gegenüber 2,033 °C in `climate_co2.toml`.

## Ergebnisse (10. Dez. 2026)
| 2050, 124 Länder | Fleisch (Mt) | zusätzliches Methan (Mt CH₄) | Methan (Mt CH₄) | Erwärmung |
|---|---|---|---|---|
| **Referenz** (Einkommen auf der Geraden, keine Änderung der Ernährung) | **400** | **0** | **330** | **2,015 °C** |
| 2 % weniger Fleisch im Jahr, `diet_change = -0.02` | 237 | −32 | 298 | 1,983 °C |
| 5 % weniger Fleisch im Jahr, `diet_change = -0.05` | 105 | −58 | 274 | 1,960 °C |
| 1 % mehr Fleisch im Jahr, `diet_change = 0.01` | 518 | +23 | 353 | 2,040 °C |
| kein Einkommenswachstum, `growth_factor = 0` | 345 | −11 | 319 | 2,003 °C |
| Methan 3 % weniger im Jahr (`ch4_change = -0.03`) | 400 | 0 | 165 | 1,836 °C |
| beides: 2 % weniger Fleisch und Methan 3 % weniger | 237 | −32 | 135 | 1,813 °C |

- **Weniger Fleisch kühlt schnell.** Methan lebt etwa 12 Jahre; sinkendes Methan zählt mit GWP* als Abkühlung.
  2 % weniger Fleisch im Jahr senken die Erwärmung 2050 um 0,03 °C, fast doppelt so viel wie ein Stopp aller
  Waldrodung (0,018 °C, [wald_klima.md](wald_klima.md)).
- **Die meiste Änderung liegt dort, wo viel Fleisch gegessen wird:** China (−9 Mt CH₄ im Jahr 2050), die USA (−4),
  Brasilien (−2).
- **Anderes Methan ist größer.** Alles Methan um 3 % im Jahr zu senken (Öl, Gas, Kohle, Abfall, Reis und Tiere)
  wirkt etwa sechsmal so stark wie 2 % weniger Fleisch.

## Grenzen
- **Ein Methanwert je kg für alles Fleisch.** Rindfleisch verursacht je kg viel mehr Methan als Schweinefleisch,
  Hähnchen fast keines. Das Modell trennt Fleisch nicht nach Art; ein Wechsel von Rind zu Huhn zeigt sich nicht.
- **Gegessen, nicht erzeugt.** Das Methan ändert sich in dem Land, das das Fleisch isst, nicht dort, wo die Tiere
  leben; Ausfuhren (Brasilien, Australien) und Einfuhren werden nicht verfolgt.
- **Nur Methan.** Lachgas aus Dung und Futter, Fläche für Weide und Futter und das CO₂ der Rodung dafür sind noch
  nicht mit dem Fleisch verbunden.
- **Milch und Eier** sind nicht im Tiermodell; ihr Methan (40 %) bleibt auf der Geraden.
