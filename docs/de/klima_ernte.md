# Klima und Ernte: Erwärmung senkt die Getreideerträge

*Englisches Original: [../climate_harvest.md](../climate_harvest.md)*

Das dritte gekoppelte Modell ([wasser_ernte.md](wasser_ernte.md) und
[nahrung_bevoelkerung.md](nahrung_bevoelkerung.md) sind die ersten beiden). Es fragt: **Wie viel Getreide
kostet die Erwärmung der CO₂-Vorausschau bis 2050?** In einem Szenario erwärmt das CO₂-Modell
([klima_co2.md](klima_co2.md)) die Erde, und das Getreidemodell ([nahrung.md](nahrung.md)) liest die
Erwärmung desselben Jahres: Jedes Grad über der Erwärmung von 2024 senkt den Ertrag jedes Landes um einen
Anteil. Nur in eine Richtung: Die Ernte ändert das CO₂ nicht.

- Szenario: `scenarios/food_climate.toml` (158 Länder, 2025–2050). „Was wäre, wenn“ mit
  `--set modules.stock_flow.cereals.constants.heat_loss.value=0.03` und allen Faktoren des CO₂-Modells
  und des Bevölkerungsmodells.
- Webseite: Abschnitt „Climate“, die Zeile „Harvest“ und der Regler „Cereal yield lost per degree of
  warming“ ([web.md](web.md)).
- Daten: `gcb_co2_2026`, `wdi_gdp_2026` und `fao_cereals_2025` (nur Profil `open`),
  `un_wpp_2024_population`, `un_wpp_2024_ages`.
- Formeln: [formeln/klima_ernte.md](formeln/klima_ernte.md). Annahmen:
  [annahmen/klima_ernte.md](annahmen/klima_ernte.md).

```
systemimundi --data data run --scenario scenarios/food_climate.toml
```

## Länder
Beide Modelle müssen für dieselben Länder rechnen. Die 158 Länder sind die der CO₂-Menge
(`gcb_co2_2026`, 177) mit Getreidefläche und -ertrag in jedem Jahr 2015–2024. Es fehlen 19 kleine Länder
und Gebiete (z. B. Singapur, Bahrain, Malta, Hongkong); ihr CO₂ (0,145 Gt pro Jahr) kommt zu
`other_fossil`, ihre Landnutzung (0,015 Gt) zu `land_use_rest` und ihr Methan und Lachgas zu `ch4_rest`
(8,52 Mt) und `n2o_rest` (0,287 Mt) hinzu, sodass der Ausstoß der Welt fast gleich bleibt. Die Erwärmung 2050 weicht von
`climate_co2.toml` um weniger als 0,001 °C ab (Test `climate_harvest.rs`). Das Getreide ist aus 2015–2024
gelernt (in `food_cereals.toml` aus 2014–2023), die Trends weichen also etwas von den Nahrungsseiten ab.

## Ergebnisse (6. Dez. 2026)
| 2050, 158 Länder | Getreide | weniger als der Trend |
|---|---|---|
| Trend von 2015–2024, keine weitere Erwärmung | 3,96 Mrd. t | – |
| Erwärmung 1,97 °C, Verlust 6 % je Grad | 3,81 Mrd. t | 3,7 % |
| Verlust 3 % / 8 % je Grad | 3,88 / 3,76 Mrd. t | 1,8 % / 4,9 % |

Der Verlust ist klein gegen das Wachstum des Trends (3,13 Mrd. t im Jahr 2025), weil die Vorausschau bis
2050 nur 0,61 °C hinzufügt (0,13 °C davon aus Methan und Lachgas). Er trifft jedes Land mit demselben
Anteil; 145 Mio. t sind etwa das Getreide, das 390 Millionen Menschen in einem Jahr essen. Mit CO₂ allein
(bis 6. Dez. 2026) waren es 3,84 Mrd. t.

## Grenzen
- Ein Anteil für alle Getreide und alle Länder; in Wirklichkeit verliert Mais mehr als Reis, und heiße
  Länder verlieren mehr als kühle (manche kühle gewinnen).
- Keine Anpassung (andere Sorten, Saattermine, Bewässerung) und keine CO₂-Düngung, die beide einen Teil
  des Verlusts ausgleichen; `heat_loss = 0` steht für „alles ausgeglichen“.
- Der Ertragstrend 2015–2024 enthält schon die Erwärmung dieser Jahre (etwa 0,25 °C je Jahrzehnt); nur
  die Erwärmung über 2024 zählt. Da der Trend weitergeht, steckt die Wirkung der bisherigen
  Erwärmungsgeschwindigkeit im Trend, und der Verlust wird teilweise doppelt gezählt; bei 0,61 °C ist der
  Fehler klein.
- Keine Dürren, Fluten oder Hitzewellen einzelner Jahre; die Erwärmung ist eine glatte Linie.
