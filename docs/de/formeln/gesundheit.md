# Gesundheit (`scenarios/health_economy.toml`): Formeln

*English original: [../../formulas/health.md](../../formulas/health.md)*

Die Formeln unten sind genau die von `models/health_mortality.toml`. Das Einkommen stammt aus dem
Wachstumsmodell ([wirtschaft.md](wirtschaft.md)). Ergebnisse und Grenzen: [../gesundheit.md](../gesundheit.md).

Für das Land `r` und das Jahr `Y`, mit `B` dem Jahr vor dem ersten, `g(r, Y)` = `economy.gdp_per_person` desselben
Jahres und `g(r, B)` dem BIP (`wdi_gdp_2026`) je Person (`un_wpp_2024_population`) in `B`:
```
sanitation_change(r, Y) = min(sanitation_factor · max(0, sanitation_gain(r)), (full_access − sanitation_level(r, Y−1)) / dt)
sanitation(r, Y)        = sanitation_level(r, Y−1) + sanitation_change(r, Y) · dt,     sanitation_level(r, B) = sanitation(r, B)
income_change(r, Y)     = ln(g(r, Y) / g(r, B))
shift_m(Y)              = shift_m(Y−1) + mortality_shift · dt,   shift_m(B) = 0
shift_l(Y)              = shift_l(Y−1) + life_shift · dt,        shift_l(B) = 0
child_mortality(r, Y)   = m(r, B) · exp(mortality_income · income_change + mortality_sanitation · (sanitation(r, Y) − sanitation(r, B)) + shift_m(Y))   per1000births
life_expectancy(r, Y)   = l(r, B) + life_income · income_change + life_sanitation · (sanitation(r, Y) − sanitation(r, B)) + shift_l(Y)            year
child_deaths(r, Y)      = child_mortality(r, Y) · births(r, Y) / 1000                                                                             people/year
```
`sanitation_gain` ist die Steigung des Anteils mit einfacher Sanitärversorgung über die zehn Kalibrierjahre
(2014–2023), `m`, `l` und `sanitation` von `B` die Werte des Pakets `wdi_health_2026`, `births` =
`population_ages.births`. In der Modelldatei ist `shift(Y)` als Bestand des Vorjahres plus jährliche
Verschiebung mal `dt` geschrieben.

## Die Anpassung (tools/make_wdi_health_pack.py)
Über die 133 Länder, mit den Mitteln von 2014–2023 (`x̄`):
```
ln(m̄) = a + mortality_income · ln(ḡ) + mortality_sanitation · s̄      (kleinste Quadrate, R² 0,85)
l̄     = c + life_income · ln(ḡ) + life_sanitation · s̄                (kleinste Quadrate, R² 0,83)
mortality_shift = Mittel über die Länder von (ln m(2023) − ln m(2014) − mortality_income · (ln g(2023) − ln g(2014)) − mortality_sanitation · (s(2023) − s(2014))) / 9
life_shift      = dasselbe mit l
```

## Geprüft
`modules/stock_flow/tests/health.rs`: Die Regionen sind die 133 des Pakets; Kindersterblichkeit, Lebenserwartung
und gestorbene Kinder jedes Landes und Jahres werden bitgenau aus den Paketen sowie BIP je Person und Geburten
des Jahres nachgerechnet; die Sanitärversorgung wächst gleichmäßig bis 100 %; schnellere Sanitärversorgung oder
schnelleres Wachstum senken die Sterblichkeit in jedem Land, keine hebt sie. Terminal und Browser:
`crates/wasm/check.mjs` (drei Läufe).
