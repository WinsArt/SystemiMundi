# Climate damage: the warming lowers GDP

*German translation: [de/klimaschaeden.md](de/klimaschaeden.md)*

A coupled model that closes a loop. In [climate_economy.md](climate_economy.md) the GDP of the growth model drives
the CO₂ and the warming, but the warming does not act back. In this scenario **the warming of the year before
lowers the GDP of the growth model**: GDP → CO₂ → warming → GDP. Less GDP also means less investment and so less
capital in the years after.

How much damage a degree of warming does is disputed: estimates differ by a factor of ten and more. So the damage
is a **view** with three settings, not a fact (rules of the realism mode in `PLAN.md`):

| view | `damage_coefficient` | GDP lost at 2 °C / 3 °C | source |
|---|---|---|---|
| none | 0 | 0 / 0 | the scenario is then exactly `climate_economy.toml` |
| **DICE-2023** (file value) | **0.003467** | **1.4 % / 3.1 %** | Barrage and Nordhaus 2024 |
| meta-analysis | 0.007438 | 3.0 % / 6.7 % | Howard and Sterner 2017 |

- Scenario: `scenarios/climate_damage.toml` (138 countries, 2025–2050), as `climate_economy.toml` plus the model
  file `climate_damage`. "What if" with `damage_coefficient`, all constants of the growth model, of the CO₂ model
  and the factors of the population model.
- Data: as [climate_economy.md](climate_economy.md).
- Formulas: [formulas/climate_damage.md](formulas/climate_damage.md). Assumptions:
  [assumptions/climate_damage.md](assumptions/climate_damage.md).

```
systemimundi --data data run --scenario scenarios/climate_damage.toml
systemimundi --data data run --scenario scenarios/climate_damage.toml --set modules.stock_flow.economy.constants.damage_coefficient.value=0.007438
```

## How the coupling is made
The share of GDP lost at a warming T (relative to 1850–1900) is `damage_coefficient × T²`, the damage function of
the DICE model. The growth of 2014–2023 that the growth model carries on already holds the damage of today's
warming, so only the change against the warming of 2024 (1.36 °C) counts:

```
damage factor = (1 − a × T²) / (1 − a × 1.36²)         T = warming of the year before
GDP index     = productivity × capital^α × (workers × skills)^(1−α) × damage factor
```

The CO₂ model runs after the growth model, so the growth model reads the warming of the year before
(`year = "previous"`, [model_files.md](model_files.md)). In 2025 that is the warming of 2024: no change yet.

## Results (10 Dec 2026)
| 2050, 138 countries | GDP (trillion USD 2021 PPP) | CO₂ (Gt) | warming | damage factor |
|---|---|---|---|---|
| no damage (= `climate_economy.toml`) | 288.3 | 34.9 | 2.048 °C | 1 |
| **DICE-2023** | **285.4 (−1.0 %)** | **34.6** | **2.046 °C** | **0.992** |
| Howard and Sterner | 282.0 (−2.2 %) | 34.1 | 2.044 °C | 0.983 |
| DICE-2023, CO₂ per dollar −3 %/year (`intensity_extra = -0.03`) | 286.0 (−0.8 %) | 15.4 | 1.911 °C | 0.994 |
| Howard and Sterner, CO₂ per dollar −3 %/year | 283.3 (−1.7 %) | 15.3 | 1.910 °C | 0.987 |

Losses in brackets against no damage with the same CO₂ per dollar.

- **The loss grows with the capital.** In 2050 the damage of the year is 0.8 % (DICE), but GDP is 1.0 % lower:
  the lost GDP of earlier years was not invested.
- **Less CO₂ means less damage.** With CO₂ per dollar falling by 3 % a year the warming of 2050 is 0.14 °C lower
  and the loss of GDP a fifth smaller.
- **The loop barely changes the warming by 2050** (−0.002 to −0.004 °C): a GDP lower by 1–2 % emits 1–2 % less.

## Limits
- **One damage for all countries.** Studies find hot and poor countries lose more per degree and cold ones
  less, some even gain (Burke, Hsiang and Miguel 2015). The model has only the global warming, no temperature
  per country.
- **Level, not growth.** The damage lowers the level of GDP of each year. Studies that find damages to the growth
  rate give much larger losses after decades; they are not in the model.
- **No tipping points, no sea level, no disasters in the damage.** The damage function is a smooth curve fitted to
  estimates for up to about 3–4 °C.
- **The rests stay fixed:** the 39 countries outside the 138 keep their emissions with and without damage.
