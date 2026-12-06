# Ernährungsbilanz: Annahmen

*Englisches Original: [../../assumptions/food_balance.md](../../assumptions/food_balance.md)*

Modell: [../ernaehrungsbilanz.md](../ernaehrungsbilanz.md), Formeln:
[../formeln/ernaehrungsbilanz.md](../formeln/ernaehrungsbilanz.md). Die Annahmen des Getreidemodells
([getreide.md](getreide.md)) und des Bevölkerungsmodells ([bevoelkerung.md](bevoelkerung.md)) gelten
unverändert.

| Wahl | Wert | Warum |
|---|---|---|
| `need`, benötigte Nahrungsenergie | 2100 kcal je Person und Tag, Bereich 1800–2500 | Planungswert für eine ganze Bevölkerung in WHO, UNHCR, IFRC, WFP (2004): *Food and nutritional needs in emergencies*. Der Mindestbedarf, den die FAO für Länder ansetzt, ist niedriger (etwa 1700–2000), der mittlere Bedarf eines aktiven Erwachsenen höher |
| `trade_factor` | 1, Bereich 0–2 | Wahl im Szenario: 1 = Nettoeinfuhr wie 2014–2023, 0 = kein Getreidehandel |
| Nettoeinfuhr | Mittel 2014–2023, in jedem Jahr gleich | Handel hängt von Preisen, Geld und Politik ab, die nicht modelliert sind; das Mittel über zehn Jahre gleicht einzelne Jahre aus |
| Lager | unverändert (Lagerveränderung 0) | über viele Jahre können Lager nicht unbegrenzt wachsen oder schrumpfen |
| Verwendung | Nahrung, Futter und Rest dieselben Anteile am Verfügbaren wie 2014–2023 | die einfachste Wahl; Ernährung und Fütterung ändern sich langsam |
| andere Lebensmittel | Nahrungsenergie je Person wie 2014–2023 | nur Getreide ist modelliert; es liefert etwa die Hälfte der Nahrungsenergie der Welt |
| Energie je kg | kcal je kg Getreidenahrung wie 2014–2023 | hängt von der Getreidemischung ab, die sich langsam ändert |
| Bilanzmengen | Bilanz-Erzeugung / Ernte, Mittel 2014–2023 | die beiden FAO-Datensätze zählen Reis verschieden (geschält / ungeschält) |
| Ausfuhr, wo die FAO keine angibt | 0, wo die Bilanz ohne sie aufgeht (bis auf 2000 t) | 37 Land-Jahre; sonst leer, und das Land fehlt, wenn das in 2014–2023 fällt (`tools/make_fao_fbs_pack.py`) |
| Angebot und Verzehr | Nahrungsangebot der FAO, wie es ist | es ist die im Handel verfügbare Nahrung, einschließlich dessen, was Haushalte wegwerfen |
