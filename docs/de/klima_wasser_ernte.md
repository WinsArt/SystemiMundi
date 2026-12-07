# Klima, Wasser und Ernte: Hitze, Wassermangel und Dürren

*Englisches Original: [../climate_water_harvest.md](../climate_water_harvest.md)*

Das fünfte gekoppelte Modell verbindet die drei davor: Klima → Ernte ([klima_ernte.md](klima_ernte.md)),
Klima → Wasser und Dürren ([klima_wasser.md](klima_wasser.md)) und Wasser → Ernte
([wasser_ernte.md](wasser_ernte.md), bisher für ein Land). Es fragt: **Wie viel Getreide kosten Hitze,
Wassermangel und häufigere Dürren jedes Land bis 2050?** In einem Szenario erwärmt das CO₂-Modell die Erde;
das Wassermodell liest die Erwärmung desselben Jahres und gibt jedem Land seinen Wasserstress und seine
Wahrscheinlichkeit eines Dürrejahres; das Getreidemodell liest alle drei. Nur eine Richtung: Die Ernte
ändert weder das Wasser noch das CO₂.

- Szenario: `scenarios/food_water_climate.toml` (140 Länder, 2025–2050). „Was wäre, wenn“ mit
  `--set modules.stock_flow.cereals.constants.drought_loss.value=0.05`, `ky`, `heat_scale` und allen
  Faktoren des CO₂-, Wasser- und Bevölkerungsmodells.
- Webseite: Abschnitt „Climate“, die Zeile „Harvest with water and droughts“ mit den drei Ursachen und dem
  gewählten Land; die Regler der Zeilen „Harvest“ und „Water“ ändern sie mit ([web.md](web.md)).
- Daten: wie klima_ernte.md und klima_wasser.md, dazu `fao_land_use_2026` (Ackerland und für Bewässerung
  ausgestattete Fläche, FAOSTAT; nur Profil `open`). Seine Regionsmenge enthält jetzt jedes Land mit beiden
  Flächen in 2014–2024 (187 statt 136).
- Formeln: [formeln/klima_wasser_ernte.md](formeln/klima_wasser_ernte.md). Annahmen:
  [annahmen/klima_wasser_ernte.md](annahmen/klima_wasser_ernte.md).

```
systemimundi --data data run --scenario scenarios/food_water_climate.toml
```

## Drei Ursachen
```
Ertrag = Trendertrag × Hitzefaktor × Bewässerungsfaktor × Dürrefaktor
```
- **Hitze**: wie in [klima_ernte.md](klima_ernte.md): Mais 7,4 %, Weizen 6,0 %, Reis 3,2 % je Grad über der
  Erwärmung von 2024 (Zhao u. a. 2017), gewichtet mit den Fruchtarten des Landes.
- **Bewässerungswasser**: Solange ein Land höchstens sein erneuerbares Wasser entnimmt (Wasserstress
  höchstens 100 %), gilt seine Bewässerung als gedeckt. Über 100 % sinkt der Anteil der Entnahme, den das
  erneuerbare Wasser noch deckt, gegenüber dem von 2022, mit dem der Ertragstrend erreicht wurde. Auf dem
  bewässerten Anteil des Ackerlands kostet das Ertrag wie in [wasser_ernte.md](wasser_ernte.md) (FAO, ky = 1).
- **Dürren**: Ein Dürrejahr kostet ein Land etwa 10 % seiner Getreideernte (Lesk u. a. 2016: Dürren
  1964–2007, −10,1 % der nationalen Produktion). Der Trend von 2015–2024 enthält die Dürrejahre dieses Klimas
  schon, daher zählt nur die Änderung der Wahrscheinlichkeit: Marokko 45 → 70 % kostet 2,6 %, Indien
  12 → 11 % gewinnt 0,2 %. Das Modell gibt die erwartete Ernte eines Jahres, kein einzelnes trockenes oder
  nasses Jahr.

## Ergebnisse (6. Dez. 2026)
| 2050, 140 Länder | Erwärmung | Welt (Mrd. t) | unter dem Trend | nur Hitze | nur Dürren | nur Bewässerung | Ägypten | Marokko | Spanien | Indien |
|---|---|---|---|---|---|---|---|---|---|---|
| Werte der Datei | 2,03 °C | 3,67 | −4,3 % | −3,84 % | −0,46 % | −0,06 % | −14,5 % | −6,5 % | −5,7 % | −2,9 % |
| `drought_loss` 0,05 / 0,15 | 2,03 °C | 3,68 / 3,66 | −4,1 / −4,6 % | −3,84 % | −0,23 / −0,70 % | −0,06 % | −13,5 / −15,5 % | −5,3 / −7,8 % | −4,9 / −6,5 % | −3,0 / −2,9 % |
| `ky = 1.25` | 2,03 °C | 3,67 | −4,4 % | −3,84 % | −0,46 % | −0,08 % | −16,6 % | −6,5 % | −5,7 % | −2,9 % |
| halbe Hitzeverluste, `heat_scale = 0.5` | 2,03 °C | 3,74 | −2,4 % | −1,92 % | −0,46 % | −0,06 % | −12,8 % | −4,6 % | −3,7 % | −1,4 % |
| Entnahme wie 2022, `withdrawal_growth = 0` | 2,03 °C | 3,67 | −4,3 % | −3,84 % | −0,46 % | −0,02 % | −8,6 % | −6,5 % | −5,7 % | −2,9 % |
| langsames Wassersparen, `water_saving = −0.003` | 2,03 °C | 3,67 | −4,4 % | −3,84 % | −0,46 % | −0,10 % | −18,6 % | −6,5 % | −5,7 % | −2,9 % |
| saubere Luft, `so2_change = −0.05` | 2,32 °C | 3,60 | −6,2 % | −5,49 % | −0,68 % | −0,07 % | −17,2 % | −9,1 % | −8,2 % | −4,2 % |
| weniger CO₂, `intensity_extra = −0.03` | 1,90 °C | 3,70 | −3,5 % | −3,11 % | −0,37 % | −0,06 % | −13,2 % | −5,4 % | −4,6 % | −2,4 % |

„Nur“: die Welternte mit nur diesem Faktor, gegen den Trend. Der Trend beträgt 3,83 Mrd. t (Kap Verde,
dessen Ertragstrend 0 ist, zählt mit 0).

- **Hitze kostet am meisten, überall.** Sie nimmt 3,8 der 4,3 % der Welt.
- **Dürren fügen ein Zehntel hinzu.** Weltweit 0,5 %, aber in Nordafrika und im Nahen Osten 2–3 % (Marokko,
  Tunesien, Algerien, Jordanien, Saudi-Arabien, Ägypten), wo die Dürre-Wahrscheinlichkeit am stärksten steigt.
- **Wassermangel trifft wenige Länder hart.** Nur 6 Länder haben 2050 zu wenig Bewässerungswasser (Ägypten,
  Jordanien, Turkmenistan, Algerien, Libyen, Tunesien): Sie entnehmen schon mehr als ihr erneuerbares Wasser,
  und ihre Städte und Industrie entnehmen mehr, während das Wasser sinkt ([klima_wasser.md](klima_wasser.md),
  „Entnahme“). Ägypten, dessen Ackerland zu 95 % bewässert ist, verliert dadurch 8,8 %; mit Hitze und Dürren
  14,5 %, am meisten von allen 140 Ländern, danach Jordanien (10,2 %). Für die Welt sind es 0,06 %. Mit der
  Entnahme wie 2022 verlöre Ägypten 8,6 %; mit langsamem Wassersparen (0,3 % pro Jahr) 18,6 %, und 10 Länder
  hätten zu wenig Bewässerungswasser.

## Grenzen
- **Wie in den drei Modellen, die es verbindet**: Landesmittel, Pattern Scaling, Verluste je Grad ohne
  Anpassung, Landwirtschaft entnimmt wie 2022 ([klima_ernte.md](klima_ernte.md), [klima_wasser.md](klima_wasser.md),
  [wasser_ernte.md](wasser_ernte.md)).
- **Hitze und Dürre zählen vielleicht doppelt.** Zhao u. a. 2017 enthalten Studien, deren warme Jahre auch
  trocken waren; Lesk u. a. 2016 trennen Dürren von Hitzewellen, aber beide kommen oft zusammen. Die Summe
  ist vielleicht etwas zu groß.
- **Der Dürreindex übertreibt in Wüsten** ([klima_wasser.md](klima_wasser.md)): Die Dürreverluste von
  Ägypten, Libyen und den Golfstaaten sind eher Obergrenzen.
- **Mangel wird gleich verteilt.** Deckt das erneuerbare Wasser die Entnahme nicht mehr, bekommt jeder Sektor
  denselben Anteil weniger; die Bauern bekommen vielleicht weniger als die Städte (oder mehr).
- **Bewässerungswasser fehlt erst über 100 % Wasserstress.** Ein Land bei 80 % kann in trockenen Gegenden
  und Jahreszeiten schon Wasser fehlen; ein Land bei 140 % kann mit Wiederverwendung und fossilem
  Grundwasser auskommen, solange sein Wasser nicht sinkt. Das Modell zählt nur die Änderung gegenüber 2022.
- **Erwartungswerte.** Ein Dürrejahr kostet 10 % in diesem Jahr; das Modell verteilt das mit der
  Wahrscheinlichkeit über die Jahre. Einzelne schlechte Jahre, Lager und Handel sind nicht darin
  ([weltmarkt.md](weltmarkt.md)).
