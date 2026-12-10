# Klimaschäden (`scenarios/climate_damage.toml`): Formeln

*English original: [../../formulas/climate_damage.md](../../formulas/climate_damage.md)*

`models/climate_damage.toml`, je Land, jedes Jahr, nach `models/economy_growth.toml` im selben Modell.
Ergebnisse und Grenzen: [../klimaschaeden.md](../klimaschaeden.md). Annahmen:
[../annahmen/klimaschaeden.md](../annahmen/klimaschaeden.md).

Alles andere wie in [klima_wirtschaft.md](klima_wirtschaft.md): BIP aus [wirtschaft.md](wirtschaft.md), CO₂ und
Erwärmung aus [klima_co2.md](klima_co2.md).

Für das Land `r` und das Jahr `Y`, mit `T(Y − 1)` = `co2.warming` des Vorjahres (gelesen mit
`year = "previous"`; für jedes Land gleich):
```
damage_warming(Y) = T(Y − 1), wenn über 0, sonst warming_reference                   (K; erstes Jahr: 1,36)
damage_factor(Y)  = (1 − damage_coefficient · damage_warming²) / (1 − damage_coefficient · warming_reference²)
output(r, Y)      = tfp · capital^capital_share · (labour · skills)^(1 − capital_share) · damage_factor(Y)
```
Die Zeile `output` des Szenarios ersetzt die von `economy_growth`; `gdp`, `gdp_growth` und die Investition des
nächsten Jahres (`output_level`) folgen daraus wie bisher. Mit `damage_coefficient = 0` ist der Faktor genau 1 und
jeder Wert bitgenau der von `climate_economy.toml` (`climate_damage.rs`).

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `economy.damage_factor` | 1 |
