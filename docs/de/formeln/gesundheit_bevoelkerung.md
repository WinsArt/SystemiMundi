# Gesundheit und Bevölkerung (`scenarios/health_population.toml`): Formeln

*English original: [../../formulas/health_population.md](../../formulas/health_population.md)*

Die Formeln unten sind genau die der Szenariodatei und von `models/health_deaths.toml`. Ergebnisse und
Grenzen: [../gesundheit_bevoelkerung.md](../gesundheit_bevoelkerung.md).

Gesundheit: [gesundheit.md](gesundheit.md). BIP: [wirtschaft.md](wirtschaft.md), zweimal: `economy` mit den
Menschen des Bevölkerungsmodells, `economy_reference` mit den Menschen der UN-Vorausschau (Pakete
`un_wpp_2024_population`, `un_wpp_2024_ages`, Reihen des simulierten Jahres). Für das Land `r` und das Jahr `Y`:
```
S_ref(r, Y)          = S_ref(r, Y−1) + min(max(0, sanitation_gain(r)), (100 − S_ref(r, Y−1)) / dt) · dt   S_ref(2023) = sanitation_start
m_ref(r, Y)          = mortality_start(r) · exp(mortality_income · ln(g_ref(r, Y) / gdp_pp_start(r))
                       + mortality_sanitation · (S_ref(r, Y) − sanitation_start(r)) + shift(Y))           per1000births
child_death_change(r, Y) = child_mortality(r, Y) / m_ref(r, Y) − 1                                     1
```
mit `g_ref` = `economy_reference.gdp_per_person` und `shift(Y)` der jährlichen Verschiebung aus
[gesundheit.md](gesundheit.md). Im Bevölkerungsmodell ([bevoelkerung_alter.md](bevoelkerung_alter.md)):
```
deaths_0-14(r, Y) = death_rate_factor · deaths_0-14,UN(r, Y) · scale_0-14(r, Y) · max(0, 1 + child_death_change(r, Y−1))
```
mit `child_death_change(r, 2023) = 0`. Reihenfolge im Jahr: Bevölkerung, beide Wachstumsmodelle, Gesundheit. Mit
den Dateiwerten sind `m_ref` und `child_mortality` dieselben Rechenschritte mit denselben Zahlen, die Änderung
ist also bitgenau 0 und die Bevölkerung gleich der UN-Vorausschau (`health_population.rs`).
