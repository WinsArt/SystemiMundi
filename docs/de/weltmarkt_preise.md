# Weltmarkt mit Weltmarktpreis

*Englische Fassung (Hauptsprache): [../food_prices.md](../food_prices.md)*

Der Weltmarkt ([weltmarkt.md](weltmarkt.md)) kennt keine Preise: Ist Getreide knapp, bekommt jedes
Einfuhrland denselben Anteil seines Wunsches, ein armes Land so viel wie ein reiches, und Länder, die sich
selbst versorgen, geben nichts ab. Dieses Modell fügt einen Weltmarktpreis hinzu. Wird weniger Getreide
angeboten als gewünscht, steigt der Preis, und **jedes** Land kauft oder isst weniger, ob Einfuhrland,
Ausfuhrland oder Selbstversorger. Ärmere Länder sparen mehr, weil sie einen höheren Preis schwerer bezahlen.
Die Frage: **Wer trägt einen Mangel, wenn Getreide einen Preis hat?**

- Szenario: `scenarios/food_prices.toml` (132 Länder, 2024–2050): `food_market` mit der Modelldatei
  `cereal_prices` statt `cereal_no_prices`. „Was wäre wenn“ mit
  `--set modules.stock_flow.cereals.constants.harvest_factor.value=0.9` (ein Zehntel weniger Ernte überall),
  `rest_of_world_factor` oder `price_response` (wie stark Länder reagieren, 0 = kein Preis).
- Webseite: Abschnitt „Is there enough to eat?“, „Trade: world market with a price“ ([web.md](web.md)).
- Neue Daten: Einkommen je Person aus `wdi_gdp_2026` (Weltbank, Kaufkraft), für Taiwan, Venezuela, Jemen und
  Neukaledonien aus `pwt_11_0` (Penn World Table); die Preiselastizitäten stammen aus einer Schätzung des
  US-Landwirtschaftsministeriums (ERS) für 144 Länder, als zwei Konstanten.
- Neu in Modelldateien: `missing` für gelernte Werte, eine zweite Quelle für Länder ohne Daten
  ([modelldateien.md](modelldateien.md)).
- Formeln: [formeln/weltmarkt_preise.md](formeln/weltmarkt_preise.md). Annahmen:
  [annahmen/weltmarkt_preise.md](annahmen/weltmarkt_preise.md).

## Die Regel
1. **Wünsche zum alten Preis.** Wie im Weltmarkt: Jedes Land will das Getreide je Person von 2014–2023 für
   die Menschen dieses Jahres, kauft die Lücke im Ausland oder bietet an, was es übrig hat.
2. **Reicht es?** Decken alle Angebote alle Wünsche, bleibt der Preis bei dem von 2014–2023 (1), und alles
   ist wie im Weltmarkt ohne Preise.
3. **Preis.** Sonst steigt der Preis, bis die Lücke geschlossen ist: Jedes Land will weniger, um seine
   **Preiselastizität** mal den Anstieg des Preises. Einfuhrländer fragen weniger nach, Ausfuhrländer und
   Selbstversorger essen und verfüttern weniger und bieten den Rest an.
4. **Elastizität aus dem Einkommen.** Die Elastizität eines Landes sinkt mit seinem BIP je Person: etwa 0,5
   für die ärmsten (10 % höherer Preis, 5 % weniger Getreide), 0,3 für Indien, 0,23 für Ägypten, 0,07 für die
   USA. Sie ist eine Gerade im Logarithmus des Einkommens, angepasst an die ERS-Schätzungen für 2005 (R² 0,81).
5. Was danach übrig bleibt (ein Land kann nicht mehr als alles einsparen), wird anteilig verteilt, wie im
   Weltmarkt.

## Ergebnisse (10. Dez. 2026)
2024, die 132 Länder: Länder unter 2100 kcal je Person und Tag (Menschen dort), Anteil der erfüllten
Einfuhrwünsche, mittlere Nahrungsenergie (nach Bevölkerung gewichtet) und Preis (1 = 2014–2023):

| | unter dem Bedarf | Wünsche erfüllt | kcal | Preis |
|---|---|---|---|---|
| Trendernte (mit oder ohne Preis) | 4 (0,11 Mrd.) | 100 % | 2945 | 1,00 |
| Ein Zehntel weniger Ernte, ohne Preis ([weltmarkt.md](weltmarkt.md)) | 18 (0,43 Mrd.) | 65 % | 2834 | – |
| Ein Zehntel weniger Ernte, mit Preis | 12 (0,40 Mrd.) | 100 % | 2822 | 1,32 |
| Übrige Welt liefert nichts, mit Preis | 6 (0,13 Mrd.) | 100 % | 2902 | 1,07 |
| Beides, ohne Preis | 29 (0,56 Mrd.) | 40 % | 2771 | – |
| Beides, mit Preis | 18 (0,50 Mrd.) | 100 % | 2751 | 1,54 |
| Ein Fünftel weniger Ernte, ohne Preis | 32 (0,61 Mrd.) | 34 % | 2699 | – |
| Ein Fünftel weniger Ernte, mit Preis | 24 (0,78 Mrd.) | 100 % | 2670 | 1,79 |

Mit einem Fünftel weniger Ernte in jedem Jahr bleibt der Preis bis 2050 über 1 (1,22); mit einem Zehntel
weniger ist er bis dahin wieder bei 1, weil die Erträge schneller steigen als die Zahl der Menschen
([weltmarkt.md](weltmarkt.md)).

Ein Zehntel weniger Ernte 2024, ohne und mit Preis (kcal je Person und Tag):

| | ohne Preis | mit Preis | Elastizität |
|---|---|---|---|
| Jemen | 1549 | 1735 | 0,50 |
| Ägypten | 2753 | 2981 | 0,23 |
| Japan | 2625 | 2878 | 0,11 |
| Indien | 2515 | 2387 | 0,31 |
| Bangladesch | 2403 | 2338 | 0,32 |
| China | 3283 | 3219 | 0,21 |
| USA | 3816 | 3798 | 0,07 |

## Was das bedeutet
- **Die Last wandert von den Einfuhrländern zu den Armen überall.** Ohne Preis tragen die Einfuhrländer den
  ganzen Verlust: Ägypten, Japan und Jemen bekommen zwei Drittel ihres Wunsches. Mit Preis essen auch
  Indien, Bangladesch und China weniger, die sich selbst versorgen, und Ausfuhrländer verkaufen mehr (278 statt
  216 Mio. t). Weniger Länder fallen unter den Bedarf, bei tiefem Mangel aber mehr Menschen: mit einem
  Fünftel weniger Ernte 0,78 statt 0,61 Mrd., weil Bangladesch und Tansania darunter fallen.
- **Reiche Einfuhrländer kommen gut durch.** Japan und Ägypten können zahlen; ihre Nahrungsenergie sinkt kaum.
- **Der Preis steigt steil, wenn wenig übrig ist.** Ein Zehntel weniger Ernte überall hebt ihn um etwa ein
  Drittel, ein Fünftel um vier Fünftel. 2007/08 und 2022 stiegen die Weltmarktpreise für Weizen, Mais und
  Reis bei kleineren Engpässen um die Hälfte bis über das Doppelte, wegen Ausfuhrsperren, Hamsterkäufen und
  Spekulation, die das Modell nicht hat.
- `price_response` ändert, wie hoch der Preis steigt, nicht wer was bekommt: Werden alle Elastizitäten
  gleich skaliert, schließen dieselben Anteile dieselbe Lücke. Halbe Reaktion gibt einen Preis von 1,63,
  doppelte 1,16, bei gleicher Nahrung für jedes Land.

## Grenzen
- **Ein Preisindex, keine Dollar.** 1 ist der Preis von 2014–2023; es gibt keine Einfuhrrechnungen, keine
  Einkommen, die in einer Krise sinken, und kein Geld für Hilfe.
- **Der Preis schließt die Lücke innerhalb des Jahres** in einem Schritt: Die Einsparung ist eine Gerade im
  Preis, ein Land, das seinen ganzen Wunsch einsparen würde, zählt nur einmal (Schritt 5).
- **Der Preis steigt nur.** Gibt es mehr als genug, bleibt er 1, und Ausfuhrländer behalten den Rest, wie im
  Weltmarkt.
- **Die Elastizitäten sind die der Haushalte 2005** (ERS, unbedingt, mit konstantem Grenznutzen des
  Einkommens), angewandt auf das ganze Getreide einschließlich Futter. Futter wird in Wirklichkeit schneller
  gekürzt, Nahrung langsamer. Das Einkommen bleibt auf 2014–2023; Wachstum ändert es nicht.
- **Venezuela**: Die Penn World Table setzt sein BIP je Person nach der Hyperinflation auf etwa 200 $, daher
  bekommt es die größte Elastizität (0,50, die Obergrenze). **Neukaledonien** ist in keiner Quelle und bekommt
  den Median der anderen.
- Keine Ausfuhrsperren, keine Lager mit Preisen, keine Handelskosten; ein Preis für alles Getreide.
- Die Grenzen des Weltmarkts ([weltmarkt.md](weltmarkt.md)) gelten.
