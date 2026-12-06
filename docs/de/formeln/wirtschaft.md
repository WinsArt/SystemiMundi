# Wirtschaft (`scenarios/economy_growth.toml`): Formeln

*English original: [../../formulas/economy.md](../../formulas/economy.md)*

Die Formeln unten sind genau die von `models/economy_growth.toml`. Ergebnisse und Grenzen:
[../wirtschaft.md](../wirtschaft.md). Annahmen: [../annahmen/wirtschaft.md](../annahmen/wirtschaft.md).

Für das Land `r` und das Jahr `Y`, mit den Mittelwerten `x̄` über die zehn Kalibrierjahre (2014–2023; im
Rückwärtstest 2004–2013) der Reihen des Pakets `pwt_11_0` und `B` dem letzten Kalibrierjahr:
```
a(r)       = capital_share̅(r)                       Kapitalanteil (1 − Lohnquote)
δ(r)       = depreciation̅(r)                        1/year
s(r)       = investment_rate̅(r)                     Investition / BIP des Vorjahres
κ(r)       = capital_output(r, B)                    Kapital / BIP in B                          year
g_A(r)     = max(tfp_low, min(tfp_high, tfp_growth̅(r))) + tfp_extra                              1/year
g_h(r)     = skill_factor · human_capital_growth̅(r)                                             1/year

capital_change(r, Y) = investment_factor · s(r) · output(r, Y−1) / κ(r) − δ(r) · capital(r, Y−1)
capital(r, Y)  = capital(r, Y−1) + capital_change(r, Y) · dt,     capital(r, B) = 1
tfp(r, Y)      = tfp(r, Y−1) + g_A(r) · tfp(r, Y−1) · dt,          tfp(r, B) = 1
skills(r, Y)   = skills(r, Y−1) + g_h(r) · skills(r, Y−1) · dt,    skills(r, B) = 1
labour(r, Y)   = (age_15_49(r, Y) + age_50_64(r, Y)) / (Menschen 15–49(r, B) + Menschen 50–64(r, B))
output(r, Y)   = tfp(r, Y) · exp(a(r) · ln(capital(r, Y))) · exp((1 − a(r)) · ln(labour(r, Y) · skills(r, Y))),   output(r, B) = 1
gdp_growth(r, Y) = output(r, Y) / output(r, Y−1) − 1
gdp(r, Y)      = gdp(r, B) · output(r, Y)                                                  USD2021PPP/year
gdp_per_person(r, Y) = gdp(r, Y) / people(r, Y)                                            USD2021PPP/people/year
trend_gdp_per_person(r, Y) = level(r, Y−1) + max(0, gdp_pp_gain(r)) · dt,  level(B) = gdp_pp_start(r)   (wie co2_kaya)
```
`age_15_49`, `age_50_64` und `people` sind `population_ages.age_15_49`, `population_ages.age_50_64` und
`population_ages.total` desselben Jahres; die Menschen von `B` sind die des Pakets `un_wpp_2024_ages` am Ende
von `B`, `gdp(r, B)` das BIP von `wdi_gdp_2026` in `B`.

## Die Reihen des Pakets (tools/make_pwt_pack.py)
Mit `Y` = rgdpna, `K` = rnna, `L` = emp, `h` = hc und `δ` = delta der Penn World Table 11.0:
```
capital_share(t)        = 1 − labsh(t)   (Median der Länder mit Lohnquote, wo ein Land keine hat)
capital_output(t)       = K(t) / Y(t)
investment_rate(t)      = (K(t) − (1 − δ(t)) · K(t−1)) / Y(t−1)
human_capital_growth(t) = h(t) / h(t−1) − 1
tfp_growth(t)           = exp(r) − 1,  r = ln(Y(t)/Y(t−1)) − ā · ln(K(t)/K(t−1)) − (1 − ā) · (ln(L(t)/L(t−1)) + ln(h(t)/h(t−1))),
                          ā = (capital_share(t) + capital_share(t−1)) / 2
```
Damit gibt das Modell den Kapitalstock der Penn World Table aus dem BIP der Vorjahre wieder und das Wachstum
des BIP aus dem Wachstum seiner Teile (mit den Erwerbstätigen statt der Menschen von 15–64 Jahren).

## Geprüft
`modules/stock_flow/tests/economy.rs`: jeder geschriebene Wert jedes Landes und Jahres bitgenau
nachgerechnet; mehr Investitionen oder Produktivität geben mehr BIP, kein Wachstum der Fähigkeiten weniger;
der Rückwärtstest liest keine Daten von `pwt_11_0` und `wdi_gdp_2026` nach 2013 (bitgenau gleich ohne diese
Zeilen), schlägt die naive Vorhersage und liegt näher am Welt-BIP 2023 als die Gerade. Terminal und Browser:
`crates/wasm/check.mjs` (drei Läufe und der Rückwärtstest).
