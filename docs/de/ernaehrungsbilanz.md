# Ernährungsbilanz: Ist genug zu essen da?

*Englisches Original: [../food_balance.md](../food_balance.md)*

Die Getreide-Fortschreibung ([nahrung.md](nahrung.md), [nahrung_bevoelkerung.md](nahrung_bevoelkerung.md))
sagt, wie viel Getreide ein Land je Person erntet. Das ist nicht, was die Menschen essen: Ein Land
kauft und verkauft auch Getreide, füttert Tiere, behält Saatgut, verliert unterwegs etwas und macht
Bier oder Treibstoff daraus. Die Ernährungsbilanzen der FAO halten all das für jedes Land und Jahr
fest. Dieses Modell setzt die fortgeschriebene Ernte in die Bilanz von 2014–2023 und fragt: **Wie viel
Nahrungsenergie je Person gibt es, und reicht sie?**

- Szenario: `scenarios/food_balance.toml` (132 Länder, 2024–2050). „Was wäre wenn“ mit
  `--set modules.stock_flow.cereals.constants.trade_factor.value=0` (kein Getreidehandel) oder den
  Faktoren des Bevölkerungsmodells (`--set modules.population_ages.birth_rate_factor=0.8`).
- Webseite: Abschnitt „Is there enough to eat?“ mit Reglern für Handel, Geburten und Bedarf
  ([web.md](web.md)).
- Daten: `fao_food_balances_2026` (FAOSTAT-Ernährungsbilanzen 2010–2024, neu), `fao_cereals_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`. FAOSTAT: nur Profil `open` ([daten.md](daten.md)).
- Formeln: [formeln/ernaehrungsbilanz.md](formeln/ernaehrungsbilanz.md). Annahmen:
  [annahmen/ernaehrungsbilanz.md](annahmen/ernaehrungsbilanz.md).

## Das Modell in Kürze
Für jedes Land, alles aus den Mittelwerten von 2014–2023 gelernt:
1. Die Ernte des Getreidemodells wird in Bilanzmengen umgerechnet (Reis geschält statt ungeschält).
2. Die Nettoeinfuhr (Einfuhr − Ausfuhr) bleibt wie 2014–2023, mal `trade_factor`; die Lager ändern
   sich nicht. Ernte + Nettoeinfuhr = im Land verfügbares Getreide (`supply`).
3. Das Verfügbare wird aufgeteilt wie 2014–2023: Nahrung, Futter und der Rest (Saatgut, Verluste,
   Verarbeitung, andere Verwendung).
4. Die Nahrung je Person (mit der Bevölkerung der Engine) ergibt die Nahrungsenergie aus Getreide,
   mit den kcal je kg von 2014–2023. Die Nahrungsenergie aller anderen Lebensmittel bleibt je Person
   wie 2014–2023.
5. Die Nahrungsenergie je Person wird mit **2100 kcal je Person und Tag** verglichen, dem
   Planungswert von WHO, UNHCR, IFRC und WFP für die Versorgung einer ganzen Bevölkerung.

Die 132 Länder sind die der Getreide-Fortschreibung (141) mit vollständiger Bilanz 2014–2023. Wegen
Lücken in der FAO-Bilanz fehlen: Bhutan, Brunei, Burundi, Zentralafrikanische Republik, Kuba,
Nicaragua, Nordkorea, Puerto Rico, Somalia.

## Prüfung an 2024
Die FAO hat die Bilanz von 2024 schon; das Modell lernt nicht daraus. Für die 132 Länder:

| Modell 2024 gegen FAO 2024 | Median | Median der Fehlergröße | 80 % der Länder zwischen |
|---|---|---|---|
| Nahrungsenergie je Person, alle Lebensmittel | −2,9 % | 3,3 % | −9,2 % … +2,3 % |
| Getreide als Nahrung je Person | −4,3 % | 8,0 % | −18,2 % … +9,4 % |
| Verfügbares Getreide (supply) | −4,4 % | 9,3 % | −21,1 % … +16,8 % |

Das Modell liegt eher etwas zu tief: 2024 haben viele Länder mehr eingeführt als im Mittel
2014–2023. Die gesamte Nahrungsenergie trifft besser als das Getreide, weil die anderen Lebensmittel
auf ihrem jüngsten Stand gehalten werden.

## Ergebnisse (6. Dez. 2026)
Nahrungsenergie je Person und Tag, kcal, alle Lebensmittel. Die 132 Länder sind nach ihrer
Bevölkerung gewichtet.

| | FAO 2024 | Modell 2024 | 2050 | 2050 Geburten × 0,8 | 2050 Geburten × 1,2 | 2050 ohne Getreidehandel |
|---|---|---|---|---|---|---|
| 132 Länder | 3034 | 2970 | 3069 | 3203 | 2949 | 2962 |
| Ägypten | 3194 | 2967 | 2503 | 2638 | 2385 | 1922 |
| Nigeria | 2443 | 2444 | 2195 | 2288 | 2118 | 2094 |
| Kenia | 2190 | 2104 | 1836 | 1925 | 1760 | 1522 |
| Pakistan | 2517 | 2540 | 2629 | 2796 | 2489 | 2726 |
| Indien | 2717 | 2670 | 3277 | 3439 | 3131 | 3369 |
| Japan | 2933 | 2946 | 3161 | 3222 | 3103 | 2182 |
| Deutschland | 3632 | 3548 | 3610 | 3652 | 3570 | 3619 |
| Jemen | 1701 | 1754 | 1361 | 1442 | 1293 | 858 |
| Madagaskar | 1952 | 1749 | 1351 | 1437 | 1279 | 1230 |

Länder unter 2100 kcal je Person und Tag (Menschen, die dort leben):

| | 2024 | 2050 | Geburten × 0,8 | Geburten × 1,2 | ohne Getreidehandel |
|---|---|---|---|---|---|
| Länder | 10 | 27 | 21 | 30 | 55 |
| Menschen | 0,33 Mrd. | 1,10 Mrd. | 0,79 Mrd. | 1,50 Mrd. | 2,02 Mrd. |

Vom verfügbaren Getreide der 132 Länder sind 47 % Nahrung und 34 % Futter (2024).

## Was das bedeutet
- **Im Mittel ist genug da, mehr als genug.** Die 132 Länder haben etwa 3000 kcal je Person und Tag,
  weit über dem Bedarf. Hunger ist eine Frage der Verteilung zwischen und in den Ländern, nicht der
  Weltmenge.
- **Wo die Bevölkerung schneller wächst als die Ernte, sinkt die Nahrung je Person.** In 27 Ländern
  mit 1,1 Mrd. Menschen 2050 (Ägypten, Kenia, Madagaskar, Jemen und viele Länder Afrikas südlich der
  Sahara) läge die mittlere Nahrungsenergie je Person unter dem Bedarf, wenn der Handel bliebe, wie er
  war. Das Mittel eines Landes sagt wenig über einzelne Menschen: Nicht jeder in einem Land unter
  2100 kcal hungert, und viele Menschen hungern in Ländern darüber.
- **Handel ernährt viele Länder.** Ägypten führt fast die Hälfte seines Getreides ein, Japan mehr als
  zwei Drittel, Jemen neun Zehntel. Ohne Getreidehandel lägen 2050 55 Länder mit 2 Mrd. Menschen
  unter dem Bedarf. Ausfuhrländer (Indien, Pakistan) hätten mehr.
- **Weniger Geburten helfen genau dort, wo es nötig ist.** Mit einem Fünftel weniger Geburten lägen
  2050 6 Länder und 0,3 Mrd. Menschen weniger unter dem Bedarf.

## Grenzen
- **Handel ist festgehalten, nicht modelliert** (ein Weltmarkt: [weltmarkt.md](weltmarkt.md)). Die Nettoeinfuhr bleibt beim Mittel von 2014–2023:
  Ein Land, das mehr braucht, kauft nicht mehr, und Preise spielen keine Rolle. `trade_factor` ändert
  alle Länder zugleich.
- **Anteile fest.** Futter, Saatgut, Verluste und andere Verwendung bleiben derselbe Anteil am
  Verfügbaren; mehr Fleisch (mehr Futter) oder weniger Verschwendung gibt es im Modell nicht.
- **Andere Lebensmittel je Person fest.** Knollen, Hülsenfrüchte, Öle, Fleisch und alles andere geben
  je Person dieselbe Nahrungsenergie wie 2014–2023, egal was mit dem Getreide geschieht, und
  `trade_factor` berührt sie nicht.
- **Angebot ist nicht Verzehr.** Das Nahrungsangebot der FAO ist die im Handel verfügbare Nahrung; was
  Haushalte wegwerfen, steckt noch darin. Das Mittel eines Landes verdeckt, wie die Nahrung darin
  verteilt ist. Das FAO-Maß für Unterernährung nutzt die Streuung des Verzehrs in einem Land; dieses
  Modell nicht.
- **Der Bedarf ist eine Zahl für alle Länder.** 2100 kcal sind ein Planungswert; der wirkliche Bedarf
  hängt von Alter, Körpergröße und Arbeit ab (Bereich 1800–2500 in den Annahmen).
- Die Grenzen der Getreidetrends ([nahrung.md](nahrung.md)) und des Bevölkerungsmodells
  ([nahrung_bevoelkerung.md](nahrung_bevoelkerung.md)) gelten.
