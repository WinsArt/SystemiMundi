# Weltmarkt mit Weltmarktpreis (`scenarios/food_prices.toml`): Formeln

*Englische Fassung (Hauptsprache): [../../formulas/food_prices.md](../../formulas/food_prices.md)*

Wie der Weltmarkt ([weltmarkt.md](weltmarkt.md)), mit dem Wunsch jedes Landes zu einem Weltmarktpreis statt
zum Preis der Lernjahre. Die Formeln sind genau die der Modelldateien `cereal_world_market` und
`cereal_prices`. Ergebnisse und Grenzen: [../weltmarkt_preise.md](../weltmarkt_preise.md).

Für das Land `r` und das Jahr `Y`; `m(x)` ist der Mittelwert der 10 Jahre vor dem ersten simulierten Jahr;
`Σ` ist `total(...)`, die Summe über die 132 Länder. `own`, `wanted`, `F`, `R` wie in [weltmarkt.md](weltmarkt.md).
```
I             = m(BIP / Bevölkerung)                 Einkommen je Person, USD2021PPP (wdi_gdp_2026,
                                                     un_wpp_2024_population); ohne WDI-Werte:
                                                     m(BIP / Bevölkerung) aus pwt_11_0 · ppp_per_national;
                                                     in keiner Quelle: Median der PWT-Werte
e             = price_response · min(e_max, max(0, s · ln(I0 / I)))      Preiselastizität

free_wish(Y)    = max(0, wanted(Y) + F(Y) − own(Y))          Wunsch zum alten Preis
free_surplus(Y) = max(0, own(Y) − wanted(Y) − F(Y))          Angebot zum alten Preis
gap(Y)        = max(0, Σ free_wish(Y) + max(0, −R) − Σ free_surplus(Y) − max(0, R))
cut(Y)        = Σ e · wanted(Y)                       weniger gewünscht bei einem um 1 höheren Preis
p(Y)          = 1 + gap(Y) / cut(Y)        wenn cut(Y) > 0,   sonst 1     Weltmarktpreis
demand(Y)     = max(0, wanted(Y) · (1 − e · (p(Y) − 1)))
wish(Y)       = max(0, demand(Y) + F(Y) − own(Y))
surplus(Y)    = max(0, own(Y) − demand(Y) − F(Y))
cut_share(Y)  = 1 − demand(Y) / wanted(Y)
```
Alles nach `wish` und `surplus` (Angebot, Nachfrage, Handel, Ein- und Ausfuhr, Versorgung) wie in
[weltmarkt.md](weltmarkt.md).

`s` = 0,10739, `I0` = 127 460 USD2021PPP je Person und Jahr, `e_max` = 0,5024, `ppp_per_national` = 1,034,
`price_response` = 1 ([../annahmen/weltmarkt_preise.md](../annahmen/weltmarkt_preise.md)).

- Der Wunsch jedes Landes sinkt um `e · wanted · (p − 1)`; über alle Länder ist das `cut · (p − 1) = gap`. Der
  Preis schließt die Lücke also genau, solange kein Land mehr als seinen ganzen Wunsch einsparen würde und kein
  Einfuhrland zum Ausfuhrland wird. Der Rest wird anteilig verteilt (wie im Weltmarkt).
- Werden alle Elastizitäten mit `price_response` skaliert, ändert sich `cut` um denselben Faktor und `p − 1`
  um den Kehrwert: `e · (p − 1)` bleibt für jedes Land gleich. Der Faktor ändert den Preis, nicht die Anteile.
- Mit `cereal_no_prices` (Szenarien `food_market` und `food_stocks`) ist `e` = 0, also `cut` = 0, `p` = 1 und
  `demand` = `wanted · 1` = `wanted`: Die Ergebnisse sind bitgleich die des Weltmarkts ohne Preis (Test
  `food_prices.rs`).

Zusätzlich zu denen des Weltmarkts in die Welt geschrieben: `cereals.elasticity` (1), `cereals.world_price`
(1, für jedes Land gleich), `cereals.cut_share` (1).
