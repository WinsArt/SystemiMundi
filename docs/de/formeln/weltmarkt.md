# Ernährungsbilanz mit Weltmarkt (`scenarios/food_market.toml`): Formeln

*Englisches Original: [../../formulas/food_market.md](../../formulas/food_market.md)*

Wie [ernaehrungsbilanz.md](ernaehrungsbilanz.md), mit der Nettoeinfuhr aus einem Weltmarkt statt dem
Mittel der Lernjahre. Die Formeln unten sind genau die der Szenariodatei. Ergebnisse und Grenzen:
[../weltmarkt.md](../weltmarkt.md).

Für das Land `r` und das Jahr `Y`; `m(x)` ist das Mittel der 10 Jahre vor dem ersten simulierten Jahr;
`Σ` ist `total(...)`, die Summe über die 132 Länder des Regionen-Sets, von links nach rechts in ihrer
Reihenfolge (`num::sum`). `P`, `b`, `N` und alles nach `supply` wie in
[ernaehrungsbilanz.md](ernaehrungsbilanz.md).
```
own(Y)        = P(Y) · harvest_factor · shock(Y) · b                      eigene Ernte in Bilanzmengen, t/Jahr
wanted(Y)     = m(domestic_supply) / m(population) · N(Y)      Versorgung je Person der Lernjahre für
                                                                die Menschen des Jahres, t/Jahr
                                                                (population: un_wpp_2024_population)
wish(Y)       = max(0, wanted(Y) + F(Y) − own(Y))                   im Ausland nachgefragt
surplus(Y)    = max(0, own(Y) − wanted(Y) − F(Y))                   im Ausland angeboten
R             = rest_of_world_factor · Σ (m(imports) − m(exports))
                                                                Nettolieferung der Länder außerhalb des
                                                                Sets (ihre Ausfuhr an die 132)
offered(Y)    = Σ surplus(Y) + max(0, R)
asked(Y)      = Σ wish(Y) + max(0, −R)
traded(Y)     = min(offered(Y), asked(Y))
imports(Y)    = wish(Y)               wenn traded ≥ asked,   sonst wish(Y) · traded(Y) / asked(Y)
exports(Y)    = surplus(Y)            wenn traded ≥ offered, sonst surplus(Y) · traded(Y) / offered(Y)
wish_met(Y)   = 1                     wenn traded ≥ asked,   sonst traded(Y) / asked(Y)
M(Y)          = imports(Y) − exports(Y)                        Nettoeinfuhr, t/Jahr
supply(Y)     = max(0, own(Y) + M(Y) − In(Y) + Out(Y))
```

`shock(Y)` ist 1 außer in einem schlechten Jahr (`shock_factor`, Vorgabe 1); `F`, `In` und `Out` sind der
Auffüllwunsch, die Ein- und die Auslagerung der Getreidelager. In `scenarios/food_market.toml` sind sie 0
(`models/cereal_no_stocks.toml`); mit Lagern siehe [getreidelager.md](getreidelager.md). In der Modelldatei nutzen
`wish` und `surplus` `demand`, den Wunsch zum Weltmarktpreis; ohne Preis (`models/cereal_no_prices.toml`,
Elastizität 0) ist `demand` genau `wanted`, die Formeln oben gelten also; mit Preis siehe
[weltmarkt_preise.md](weltmarkt_preise.md).
`harvest_factor` = 1, `rest_of_world_factor` = 1, `need` = 2100 kcal je Person und Tag
([../annahmen/weltmarkt.md](../annahmen/weltmarkt.md)).

- In den Lernjahren ergeben die Nettoeinfuhren der Länder zusammen `Σ (m(imports) − m(exports))`; was sie
  mehr ein- als ausführen, muss von den Ländern außerhalb des Sets kommen (oder aus statistischen
  Unterschieden zwischen den Ein- und Ausfuhrzahlen der FAO).
- `if(traded ≥ asked, wish, …)` macht einen voll erfüllten Wunsch genau zum Wunsch (keine Rundung durch
  `· traded / asked`) und teilt nur, wenn `asked` über `traded ≥ 0` liegt.

Zusätzlich zu denen der Ernährungsbilanz in die Welt geschrieben: `cereals.import_wish`,
`cereals.surplus`, `cereals.imports`, `cereals.exports`, `cereals.traded` (t/year, für jedes Land
gleich), `cereals.wish_met` (1, für jedes Land gleich).
