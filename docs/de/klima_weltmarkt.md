# Klima im Weltmarkt

*Englische Fassung (Hauptsprache): [../food_climate_market.md](../food_climate_market.md)*

Die Hitze einer wärmeren Welt senkt die Getreideerträge ([klima_ernte.md](klima_ernte.md)), und der Weltmarkt mit
Weltmarktpreis verteilt einen Mangel, wobei ärmere Länder mehr abgeben ([weltmarkt_preise.md](weltmarkt_preise.md)).
Dieses Modell setzt beides zusammen. Die Frage: **Wird Getreide durch die Erwärmung bis 2050 knapp, und was macht
sie aus einem schlechten Jahr?**

- Szenario: `scenarios/food_climate_market.toml` (132 Länder, 2024–2050): `food_prices` mit den Modelldateien
  `cereal_heat` (Verluste je Grad, wie `food_climate`) und `warming_path`. „Was wäre wenn“ mit
  `--set modules.stock_flow.cereals.constants.warming_2050.value=3.0` (Erwärmung 2050), `heat_scale` (Anteil
  der Verluste, der nicht durch Anpassung ausgeglichen wird) oder einem schlechten Jahr (`shock_factor`,
  `shock_after`).
- Webseite: Abschnitt „Is there enough to eat?“, „Trade: world market, climate and price“ ([web.md](web.md)).
- Formeln: [formeln/klima_weltmarkt.md](formeln/klima_weltmarkt.md). Annahmen:
  [annahmen/klima_weltmarkt.md](annahmen/klima_weltmarkt.md).

## Die Regel
1. **Erwärmungspfad.** Von 1,36 °C 2024 auf einer Geraden zur Erwärmung 2050. Vorgabe ist 2,03 °C, die Erwärmung
   2050 des Klimamodells mit allen Werten seiner Dateien ([klima_co2.md](klima_co2.md)); sein Pfad ist leicht
   gebogen (1,68 °C 2035, die Gerade gibt 1,64 °C).
2. **Hitze.** Jedes Grad über 2024 senkt den Getreideertrag eines Landes um die Verluste seiner Früchte: Mais
   7,4 %, Weizen 6,0 %, Reis 3,2 %, übriges Getreide 6 % je Grad (Zhao u. a. 2017), gewichtet mit ihren Anteilen
   an seiner Ernte 2014–2023.
3. **Markt mit Preis.** Wie in [weltmarkt_preise.md](weltmarkt_preise.md): Reicht das Angebot nicht für die Wünsche,
   steigt ein Weltmarktpreis, und jedes Land spart nach seiner Preiselastizität.

Warum nicht das Klimamodell selbst: Es braucht CO₂- und BIP-Daten je Land, und 8 der 132 Länder des Markts haben
in seinen Paketen keine (Afghanistan, Namibia, Neukaledonien, Syrien, Osttimor, Taiwan, Venezuela, Jemen). Sie
wegzulassen würde den Markt ändern; deshalb kommt die Erwärmung als Pfad, und die CO₂-Regler des Klimateils
wirken hier nicht.

## Ergebnisse (10. Dez. 2026)
2050 ohne schlechtes Jahr: verlorenes Getreide gegen die Trends, Angebot (mit der übrigen Welt) als Vielfaches
aller Einfuhrwünsche und Preis. Dann ein schlechtes Jahr 2045 mit einem Zehntel oder einem Fünftel weniger Ernte
überall: Preis und Länder unter 2100 kcal je Person und Tag (Menschen dort):

| Erwärmung 2050 | Getreide verloren 2050 | Angebot / Wünsche 2050 | Schlechtes Jahr −10 %: Preis, unter dem Bedarf | Schlechtes Jahr −20 %: Preis, unter dem Bedarf |
|---|---|---|---|---|
| keine über 2024 hinaus (1,36 °C, = `food_prices`) | 0 % | 2,04 | 1,00, 4 (0,18 Mrd.) | 1,36, 12 (0,64 Mrd.) |
| 2,03 °C (Klimamodell) | 3,8 % | 1,74 | 1,00, 4 (0,18 Mrd.) | 1,48, 15 (0,75 Mrd.) |
| 2,5 °C | 6,5 % | 1,54 | 1,09, 6 (0,20 Mrd.) | 1,57, 18 (0,79 Mrd.) |
| 3,0 °C | 9,3 % | 1,35 | 1,19, 7 (0,23 Mrd.) | 1,66, 20 (0,80 Mrd.) |
| 3,5 °C | 12,2 % | 1,17 | 1,30, 11 (0,62 Mrd.) | 1,75, 24 (1,18 Mrd.) |

In allen Fällen ist der Preis 2050 ohne schlechtes Jahr wieder 1. Verluste je Land 2050 bei 2,03 °C: USA 4,8 %,
Brasilien 4,6 %, Deutschland 4,1 %, Ägypten und Nigeria 3,9 %, China 3,8 %, Indien 3,1 %, Bangladesch 2,4 %
(vor allem Reis).

## Was das bedeutet
- **Die Erwärmung allein macht Getreide bis 2050 nicht knapp.** Die Erträge steigen auf ihren Trends schneller als
  die Zahl der Menschen; das Angebot bleibt selbst bei 3,5 °C größer als die Wünsche.
- **Sie frisst den Puffer für schlechte Jahre.** Bei 2,03 °C ist das Angebot 1,74- statt 2,04-mal so groß wie die
  Wünsche; ein schlechtes Jahr, das der Markt ohne Erwärmung auffängt, kostet jetzt mehr: Mit einem Fünftel weniger
  Ernte 2045 steigt der Preis auf 1,48 statt 1,36, und 15 statt 12 Länder fallen unter den Bedarf. Bei 3 °C hebt
  schon ein Zehntel weniger Ernte den Preis.
- **Maisländer verlieren am meisten**, aber der Preis gibt den Verlust an die Ärmsten weiter, wo immer sie leben.

## Grenzen
- **Die Erwärmung ist ein Pfad, nicht das Klimamodell.** Sie folgt nicht den CO₂-Reglern und ist weniger gebogen
  als die Erwärmung des Modells.
- **Nur Hitze.** Wassermangel und Dürren fehlen; in [klima_wasser_ernte.md](klima_wasser_ernte.md) kosten sie bis
  2050 etwa ein halbes Prozent der Welternte zusätzlich. Keine CO₂-Düngung, keine Anpassung, außer `heat_scale`
  wird gesenkt.
- Ein Verlust je Grad für jedes Land (weltweite Werte je Frucht von Zhao u. a.); heiße Länder verlieren in
  Wirklichkeit mehr.
- Die Ertragstrends 2014–2023 enthalten die Erwärmung bis etwa 2023; das Modell zählt die Erwärmung über der von 2024.
- Die Grenzen des Weltmarkts mit Preis ([weltmarkt_preise.md](weltmarkt_preise.md)) gelten.
