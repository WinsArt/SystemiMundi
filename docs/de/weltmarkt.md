# Ernährungsbilanz mit Weltmarkt

*Englisches Original: [../food_market.md](../food_market.md)*

Die Ernährungsbilanz ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) hält den Getreidehandel jedes Landes
so fest, wie er 2014–2023 war. Dann kauft ein Land, dessen Bevölkerung wächst, nicht mehr als vorher,
selbst wenn andere Getreide übrig haben. Dieses Modell ergänzt einen Weltmarkt ohne Preise: Jedes Land
möchte so viel Getreide je Person wie 2014–2023, kauft, was seine Ernte nicht deckt, und bietet an, was
es übrig hat. Es fragt: **Gibt es auf der Welt genug Getreide, damit jedes Land seine Versorgung je
Person halten kann?**

- Szenario: `scenarios/food_market.toml` (132 Länder, 2024–2050). „Was wäre wenn“ mit
  `--set modules.stock_flow.cereals.constants.harvest_factor.value=0.9` (ein Zehntel weniger Ernte
  überall), `rest_of_world_factor` (Lieferung der Länder außerhalb des Sets), `shock_factor` (ein
  schlechtes Jahr überall 2026, [getreidelager.md](getreidelager.md)) oder den Faktoren des
  Bevölkerungsmodells.
- Webseite: Abschnitt „Is there enough to eat?“, „Trade: world market“ ([web.md](web.md)).
- Neu in Modelldateien: `total(name)`, die Summe über alle Regionen ([modelldateien.md](modelldateien.md)).
- Der Markt selbst ist die Modelldatei `models/cereal_world_market.toml`; das Szenario bindet sie
  zusammen mit `cereal_harvest`, `cereal_balance` und `cereal_no_stocks` (Lager unverändert) ein.
- Daten wie in der Ernährungsbilanz, dazu `un_wpp_2024_population` für die Menschen von 2014–2023.
- Formeln: [formeln/weltmarkt.md](formeln/weltmarkt.md). Annahmen:
  [annahmen/weltmarkt.md](annahmen/weltmarkt.md).

## Die Regel
1. **Wunsch.** Ein Land möchte die Getreideversorgung je Person von 2014–2023 für die Menschen des
   Jahres.
2. **Zuerst die eigene Ernte.** Ist seine Ernte (in Bilanzmengen) kleiner, fragt es die Lücke auf dem
   Weltmarkt nach; ist sie größer, bietet es den Überschuss an.
3. **Übrige Welt.** Die Länder außerhalb der 132 (vor allem Russland, Ukraine und Kasachstan mit 89 der
   108 Mio. t; sie haben keine lückenlose Ernte-Reihe seit 1961) bieten so viel an wie 2014–2023: 108 Mio. t im Jahr.
4. **Markt.** Gehandelt wird das Kleinere von allen Angeboten und allen Wünschen. Jedes Einfuhrland
   bekommt denselben Anteil seines Wunsches, jedes Ausfuhrland verkauft denselben Anteil seines
   Überschusses. Was nicht verkauft wird, behalten die Ausfuhrländer.

Ohne Preise und Geld: Wer Getreide will, bekommt einen Anteil, ein armes Land so viel wie ein reiches. Auf
dem wirklichen Markt steigen die Preise, wenn Getreide knapp ist, und arme Länder können weniger kaufen.

## Prüfung an 2024
Modell 2024 gegen FAO 2024 für die 132 Länder (aus den FAO-Werten von 2024 wird nicht gelernt):

| | Median | Median der Fehlergröße | 80 % der Länder zwischen |
|---|---|---|---|
| Nahrungsenergie je Person, alle Lebensmittel | −1,5 % | 3,1 % | −6,9 % … +4,5 % |
| Getreide als Nahrung je Person | −0,8 % | 5,6 % | −12,1 % … +15,5 % |
| Verfügbares Getreide (supply) | −0,5 % | 9,0 % | −15,1 % … +22,3 % |

Etwas näher als mit festem Handel (−2,9 %, −4,3 %, −4,4 %): 2024 haben Länder tatsächlich mehr gekauft,
wenn ihre Bevölkerung gewachsen ist.

## Ergebnisse (6. Dez. 2026)
Länder unter 2100 kcal je Person und Tag (Menschen, die dort leben), Anteil aller Einfuhrwünsche, den
der Markt erfüllt, und mittlere Nahrungsenergie der 132 Länder (nach Bevölkerung gewichtet):

| | 2024 | 2050 | Wünsche erfüllt 2024 / 2050 | kcal 2050 |
|---|---|---|---|---|
| Fester Handel ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) | 10 (0,33 Mrd.) | 27 (1,10 Mrd.) | – | 3069 |
| Weltmarkt | 4 (0,11 Mrd.) | 4 (0,19 Mrd.) | 100 % / 100 % | 3033 |
| Weltmarkt, Geburten × 0,8 | 4 (0,11 Mrd.) | 4 (0,17 Mrd.) | 100 % / 100 % | 3142 |
| Weltmarkt, Geburten × 1,2 | 4 (0,11 Mrd.) | 4 (0,22 Mrd.) | 100 % / 100 % | 2938 |
| Übrige Welt liefert nichts | 6 (0,13 Mrd.) | 4 (0,19 Mrd.) | 91 % / 100 % | 3010 |
| Ein Zehntel weniger Ernte überall | 18 (0,43 Mrd.) | 4 (0,19 Mrd.) | 65 % / 100 % | 2915 |
| Beides zusammen | 29 (0,56 Mrd.) | 4 (0,19 Mrd.) | 40 % / 100 % | 2878 |
| Ein Fünftel weniger Ernte überall | 32 (0,61 Mrd.) | 13 (0,70 Mrd.) | 34 % / 77 % | 2782 |

Die vier Länder unter dem Bedarf bei funktionierendem Markt (Lesotho, Madagaskar, Mosambik, Jemen) lagen
schon 2014–2023 darunter: Der Markt hält ihre Versorgung je Person, er hebt sie nicht.

Angebot gegen Wünsche: 2024 ist das Angebot 1,17-mal so groß wie die Wünsche, ohne die übrige Welt nur
0,91-mal; bis 2050 2,0-mal, weil die Erträge auf ihren Trends weiter steigen und die Zahl der Menschen
langsamer wächst.

## Was das bedeutet
- **Es gibt genug Getreide auf der Welt.** Wenn der Handel mit dem Bedarf wachsen kann, hält fast jedes
  Land seine Nahrung je Person bis 2050. Der Rückgang im Modell mit festem Handel kommt von Handel, der
  nicht wächst, nicht von zu wenig Getreide.
- **Der Spielraum ist heute knapp, später größer.** 2024 ließe ein Zehntel weniger Ernte überall ein
  Drittel aller Einfuhrwünsche offen und 18 Länder unter dem Bedarf: Die Einfuhrländer tragen den ganzen
  Verlust, weil jedes Land zuerst sich selbst versorgt. Die Regel bildet nach, was Ausfuhrländer 2008
  und 2022 getan haben, als einige ihre Ausfuhren stoppten.
- **Die Lieferung von außen zählt.** Russland, die Ukraine und Kasachstan gehören nicht zu den 132
  Ländern; ohne ihr Getreide reicht der Markt 2024 nicht.
- **Ob Länder bezahlen können, bleibt offen.** Der Markt gibt jedem Einfuhrland seinen Anteil. Ägypten
  würde 2050 40 Mio. t einführen (2024: 23); ob es das bezahlen kann, steht nicht im Modell.

## Grenzen
- **Keine Preise, kein Geld, keine Transportkosten.** Die Anteile richten sich nach den Wünschen.
  Mit einem Weltmarktpreis, der bei Knappheit steigt, und ärmeren Ländern, die weniger kaufen:
  [weltmarkt_preise.md](weltmarkt_preise.md).
- **Die Wünsche bleiben bei der Versorgung je Person von 2014–2023**: keine reichere Ernährung, kein
  zusätzliches Futter für mehr Fleisch, nicht weniger Verschwendung. Ausfuhrländer behalten, was sie
  nicht verkaufen können (mehr Nahrung und Futter für sie).
- **Die übrige Welt ist eine feste Menge** und reagiert nicht auf den Markt; ihre eigene Ernte ist nicht
  modelliert.
- **Keine Lager.** Ein schlechtes Jahr wird nicht durch eingelagertes Getreide gemildert; mit Lagern:
  [getreidelager.md](getreidelager.md).
- `harvest_factor` wirkt im selben Jahr gleich auf jedes Land; wirkliche schlechte Jahre sind regional.
- Die Grenzen der Ernährungsbilanz ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) gelten:
  Landesmittel, Nahrungsangebot statt Verzehr, andere Lebensmittel je Person fest.
