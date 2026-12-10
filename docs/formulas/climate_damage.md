# Climate damage (`scenarios/climate_damage.toml`): formulas

*German translation: [../de/formeln/klimaschaeden.md](../de/formeln/klimaschaeden.md)*

`models/climate_damage.toml`, per country, every year, after `models/economy_growth.toml` in the same model.
Results and limits: [../climate_damage.md](../climate_damage.md). Assumptions:
[../assumptions/climate_damage.md](../assumptions/climate_damage.md).

Everything else as in [climate_economy.md](climate_economy.md): GDP from [economy.md](economy.md), CO₂ and warming
from [climate_co2.md](climate_co2.md).

For the country `r` and the year `Y`, with `T(Y − 1)` = `co2.warming` of the year before (read with
`year = "previous"`; the same for every country):
```
damage_warming(Y) = T(Y − 1)  if it is above 0,  otherwise warming_reference          (K; first year: 1.36)
damage_factor(Y)  = (1 − damage_coefficient · damage_warming²) / (1 − damage_coefficient · warming_reference²)
output(r, Y)      = tfp · capital^capital_share · (labour · skills)^(1 − capital_share) · damage_factor(Y)
```
The line `output` of the scenario replaces that of `economy_growth`; `gdp`, `gdp_growth` and the investment of the
next year (`output_level`) follow from it as before. With `damage_coefficient = 0` the factor is exactly 1 and
every value equals `climate_economy.toml` bit for bit (`climate_damage.rs`).

## Written variables
| Variable | Unit |
|---|---|
| `economy.damage_factor` | 1 |
