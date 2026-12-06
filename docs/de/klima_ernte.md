# Klima und Ernte: Erwärmung senkt die Getreideerträge

*Englisches Original: [../climate_harvest.md](../climate_harvest.md)*

Das dritte gekoppelte Modell ([wasser_ernte.md](wasser_ernte.md) und
[nahrung_bevoelkerung.md](nahrung_bevoelkerung.md) sind die ersten beiden). Es fragt: **Wie viel Getreide
kostet die Erwärmung der CO₂-Vorausschau bis 2050?** In einem Szenario erwärmt das CO₂-Modell
([klima_co2.md](klima_co2.md)) die Erde, und das Getreidemodell ([nahrung.md](nahrung.md)) liest die
Erwärmung desselben Jahres: Jedes Grad über der Erwärmung von 2024 senkt den Ertrag jedes Landes um einen
Anteil, der von seinen Fruchtarten abhängt: Mais verliert am meisten, Reis am wenigsten. Nur in eine
Richtung: Die Ernte ändert das CO₂ nicht.

- Szenario: `scenarios/food_climate.toml` (158 Länder, 2025–2050). „Was wäre, wenn“ mit
  `--set modules.stock_flow.cereals.constants.heat_scale.value=0.5` und allen Faktoren des CO₂-Modells
  und des Bevölkerungsmodells.
- Webseite: Abschnitt „Climate“, die Zeile „Harvest“ mit dem Verlust des gewählten Landes und der Regler
  „Share of the yield losses per degree not made up by adaptation“ ([web.md](web.md)).
- Daten: `gcb_co2_2026`, `wdi_gdp_2026`, `fao_cereals_2025` und `fao_cereal_crops_2025` (nur Profil `open`),
  `un_wpp_2024_population`, `un_wpp_2024_ages`.
- Formeln: [formeln/klima_ernte.md](formeln/klima_ernte.md). Annahmen:
  [annahmen/klima_ernte.md](annahmen/klima_ernte.md).

```
systemimundi --data data run --scenario scenarios/food_climate.toml
```

## Verluste je Fruchtart und Land
Zhao u. a. 2017 (PNAS 114) haben vier Arten von Studien zusammengeführt (globale und örtliche
Pflanzenmodelle, Statistik, Feldversuche mit Erwärmung): Jedes Grad globaler Erwärmung senkt die
Welterträge von Mais um 7,4 %, Weizen um 6,0 % und Reis um 3,2 %, ohne CO₂-Düngung, wirksame Anpassung
und Züchtung. Das Szenario gewichtet diese Verluste mit den Anteilen der Fruchtarten am Getreide jedes
Landes (Paket `fao_cereal_crops_2025`, FAOSTAT, Mittel 2015–2024); übriges Getreide (Gerste, Sorghum,
Hirse, Hafer …), für das die Studie keinen Wert nennt, verliert 6 % wie Weizen. Weltweit war das Getreide
zu 26 % Weizen, 26 % Reis und 39 % Mais.

| Getreideertrag verloren je Grad | Länder |
|---|---|
| 3,2–3,8 % (vor allem Reis) | Malaysia, Korea, Bangladesch 3,5, Vietnam 3,6, Thailand 3,8 |
| 4,2–4,6 % | Indonesien 4,2, Indien 4,6 |
| 5,5–6,3 % | Pakistan 5,5, China 5,7, Nigeria 5,7, Ägypten 5,9, Deutschland 6,1, Russland 6,1, Frankreich 6,3 |
| 6,6–7,2 % (vor allem Mais) | Ukraine 6,6, Argentinien 6,9, Brasilien 6,9, Mexiko 7,0, USA 7,1, Südafrika 7,2 |

Bis 2050 (0,61 °C über 2024) sind das 2,1 % für Bangladesch, 2,8 % für Indien, 3,5 % für China und 4,3 %
für die USA.

Die Werte der Studie sind Weltmittel je Grad *globaler* Erwärmung; dieselbe Fruchtart verliert in einem
heißen Land mehr als in einem kühlen, und die Länderwerte der Studie sind nicht frei zugänglich. Die
Temperatur eines Landes zählt deshalb noch nicht, nur seine Fruchtarten.

Ein Regler und die Konstante `heat_scale` (1 = die Verluste der Studie, 0 = alles durch Anpassung,
CO₂-Düngung und Züchtung ausgeglichen, bis 1,5) stehen für die große Unsicherheit.

## Länder
Beide Modelle müssen für dieselben Länder rechnen. Die 158 Länder sind die der CO₂-Menge
(`gcb_co2_2026`, 177) mit Getreidefläche und -ertrag in jedem Jahr 2015–2024. Es fehlen 19 kleine Länder
und Gebiete (z. B. Singapur, Bahrain, Malta, Hongkong); ihr CO₂ (0,145 Gt pro Jahr) kommt zu
`other_fossil`, ihre Landnutzung (0,015 Gt) zu `land_use_rest` und ihr Methan, Lachgas, ihre F-Gase und
ihr SO₂ zu `ch4_rest` (8,52 Mt), `n2o_rest` (0,287 Mt), `fgases_rest` (0,040 Gt) und `so2_rest` (5,78 Mt)
hinzu, sodass der Ausstoß der Welt fast gleich bleibt. Die Erwärmung 2050 weicht von
`climate_co2.toml` um weniger als 0,001 °C ab (Test `climate_harvest.rs`). Das Getreide ist aus 2015–2024
gelernt (in `food_cereals.toml` aus 2014–2023), die Trends weichen also etwas von den Nahrungsseiten ab.

## Ergebnisse (6. Dez. 2026)
| 2050, 158 Länder | Getreide | weniger als der Trend |
|---|---|---|
| Trend von 2015–2024, keine weitere Erwärmung | 3,96 Mrd. t | – |
| Erwärmung 2,03 °C, Verluste je Fruchtart | 3,80 Mrd. t | 3,9 % |
| `heat_scale` 0,5 / 1,5 | 3,88 / 3,73 Mrd. t | 1,9 % / 5,8 % |
| `so2_change = −0.05` (sauberere Luft, 2,32 °C) | 3,74 Mrd. t | 5,5 % |

Der Verlust ist klein gegen das Wachstum des Trends (3,13 Mrd. t im Jahr 2025), weil die Vorausschau bis
2050 nur 0,67 °C hinzufügt (0,16 °C davon aus Methan, Lachgas und F-Gasen, 0,03 °C aus weniger SO₂). Er
trifft jedes Land mit einem Anteil nach seinen Fruchtarten; 153 Mio. t sind etwa das Getreide, das
410 Millionen Menschen in einem Jahr essen. Mit CO₂ allein und einem Verlust von 6 % für alle (bis 6. Dez. 2026) waren es 3,84 Mrd. t, mit
6 % für alle und Methan und Lachgas 3,81 Mrd. t; mit Verlusten je Fruchtart, Methan und Lachgas
3,82 Mrd. t.

## Grenzen
- Die Verluste je Fruchtart sind Weltmittel; heiße Länder verlieren mehr als kühle (manche kühle
  gewinnen), was das Modell noch nicht kennt. Übriges Getreide verliert 6 %, eine Annahme.
- Keine Anpassung (andere Sorten, Saattermine, Bewässerung) und keine CO₂-Düngung, die beide einen Teil
  des Verlusts ausgleichen; `heat_scale = 0` steht für „alles ausgeglichen“.
- Der Ertragstrend 2015–2024 enthält schon die Erwärmung dieser Jahre (etwa 0,25 °C je Jahrzehnt); nur
  die Erwärmung über 2024 zählt. Da der Trend weitergeht, steckt die Wirkung der bisherigen
  Erwärmungsgeschwindigkeit im Trend, und der Verlust wird teilweise doppelt gezählt; bei 0,61 °C ist der
  Fehler klein.
- Keine Dürren, Fluten oder Hitzewellen einzelner Jahre; die Erwärmung ist eine glatte Linie.
