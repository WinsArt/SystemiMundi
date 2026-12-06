# Ernährungsbilanz (`scenarios/food_balance.toml`): Formeln

*Englisches Original: [../../formulas/food_balance.md](../../formulas/food_balance.md)*

Das Getreidemodell aus [getreide.md](getreide.md) mit der Bevölkerung des Altersgruppen-Modells
([../nahrung_bevoelkerung.md](../nahrung_bevoelkerung.md)), danach die Ernährungsbilanz. Die Formeln
unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../ernaehrungsbilanz.md](../ernaehrungsbilanz.md).

Für das Land `r` und das Jahr `Y`; `m(x)` ist das Mittel der Reihe `x` über die 10 Jahre vor dem
ersten simulierten Jahr `S` (S−10 … S−1), aus dem Paket `fao_food_balances_2026`, wenn nicht anders
angegeben:
```
P(Y)          = A · yield(Y) / dt                         Ernte, t/Jahr (getreide.md)
N(Y)          = population_ages.total(Y)                  Menschen (Altersgruppen-Modell, gleiches Jahr)
b             = m(production) / m(cereal_production)      Bilanzmenge je geernteter Tonne;
                                                          cereal_production aus fao_cereals_2025
M             = trade_factor · (m(imports) − m(exports))  Nettoeinfuhr, t/Jahr
supply(Y)     = max(0, P(Y) · b + M)                      verfügbares Getreide, t/Jahr
food(Y)       = supply(Y) · m(food) / m(domestic_supply)  t/Jahr
feed(Y)       = supply(Y) · m(feed) / m(domestic_supply)  t/Jahr
q(Y)          = food(Y) · 1000 kg/t / N(Y)                Getreide als Nahrung, kg je Person und Jahr
e_c(Y)        = q(Y) · m(food_kcal) / m(food_per_person)  Nahrungsenergie aus Getreide, kcal/Person/Tag
e(Y)          = e_c(Y) + m(all_food_kcal) − m(food_kcal)  Nahrungsenergie aller Lebensmittel, kcal/Person/Tag
covered(Y)    = e(Y) / need                               Anteil am Bedarf (1 = genau der Bedarf)
```
`trade_factor` = 1, `need` = 2100 kcal je Person und Tag ([../annahmen/ernaehrungsbilanz.md](../annahmen/ernaehrungsbilanz.md)).

Warum diese Schritte:
- `b` gleicht aus, was die beiden FAO-Datensätze verschieden zählen: Die Ernte zählt Reis ungeschält,
  die Bilanz geschält (etwa zwei Drittel des Gewichts); `b` liegt in Reisländern unter 1, sonst nahe 1.
- Die FAO-Bilanz lautet `Inlandsversorgung = Erzeugung + Einfuhr − Ausfuhr − Lagerveränderung`, mit
  Lagerveränderung über 0, wenn die Lager wachsen. Das Modell lässt die Lager unverändert
  (Lagerveränderung 0).
- `m(food_kcal) / m(food_per_person)` ist die Nahrungsenergie je kg der Getreidenahrung des Landes
  (sie hängt von der Mischung aus Weizen, Reis, Mais … ab); die FAO-Bevölkerung kürzt sich heraus.
- `m(all_food_kcal) − m(food_kcal)` ist die Nahrungsenergie aller anderen Lebensmittel je Person,
  festgehalten.

In die Welt geschrieben (mit den Ernte-Werten des Getreidemodells): `cereals.net_imports`,
`cereals.supply`, `cereals.food`, `cereals.feed` (t/year), `cereals.food_per_person` (kg/people/year),
`cereals.cereal_kcal`, `cereals.kcal` (kcal/people/day), `cereals.need_covered` (1).
