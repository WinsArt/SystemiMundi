# The world model

*German translation: [de/weltmodell.md](de/weltmodell.md)*

Nine models of the project in one run: people, education, economy, climate, water, cereals, poverty, health and
public debt. A setting in one of them reaches all others. It is shown on the globe ([globe.md](globe.md)).

- Scenario: `scenarios/world_model.toml` (159 countries, 2025–2050). It contains no new model: every part is the
  model file of its own scenario, this one only joins them.
- Data: the packs of the parts (World Bank, FAO and IMF: profile `open` only).
- Formulas: [formulas/world_model.md](formulas/world_model.md). Assumptions:
  [assumptions/world_model.md](assumptions/world_model.md).

```
systemimundi --data data run --scenario scenarios/world_model.toml
systemimundi --data data run --scenario scenarios/world_model.toml --set modules.stock_flow.co2.constants.intensity_extra.value=-0.03
```

## What is linked

| From | To | Through | Where it comes from |
|---|---|---|---|
| education | births, skills of workers, child mortality | the education path (SSP1, SSP2, SSP3) | [education_health.md](education_health.md) |
| people | workers, water, grain, CO₂ | people and their age | the single models |
| economy | CO₂ | GDP × CO₂ per dollar | [climate_economy.md](climate_economy.md) |
| climate | economy, **a year later** | damage of the warming to GDP | [climate_damage.md](climate_damage.md) |
| climate | water, droughts | CMIP6 change per degree and country | [climate_water.md](climate_water.md) |
| climate, water | cereal yields | heat, missing irrigation water, drought years | [climate_water_harvest.md](climate_water_harvest.md) |
| harvests | food of every country | a world market with a price | [food_prices.md](food_prices.md) |
| economy | poverty | GDP per person | [poverty.md](poverty.md) |
| economy, poverty, education | child mortality | income, median income, schooling | [health.md](health.md), [poverty_health.md](poverty_health.md) |
| child mortality | people, **a year later** | deaths aged 0–14 | [health_population.md](health_population.md) |
| economy | public debt | GDP growth | [finance.md](finance.md) |

**Off by default:** food → child mortality, because its size is uncertain ([hunger_mortality.md](hunger_mortality.md)).

**Not linked**, because the project has no source for the size: water to health; food or water to GDP or conflict; debt to
growth; prices of grain to poverty. Conflict, forests, fish, meat, towns and disasters are not part of it.

## Countries
The 159 countries with at least 1 million people hold 99.7 % of the people of the world. Kosovo is left out (no education
projection), and Puerto Rico (its emissions are counted in the USA). 107 countries have data for every part. The other
52 lack some start values, which are filled in: 641 of 13,515 in all, 249 of them from another year or another free
source, 392 estimated, mostly as the median of similar countries. Every one is listed with its origin
([assumptions/world_estimates.md](assumptions/world_estimates.md)); on the globe these countries are hatched and their
values carry a “≈”.

## Results (30 Dec 2026)
Values of 2050 for the 159 countries together (file values in 2025: 8.24 billion people, 1.39 °C, 855 million poor):

| Setting | warming | people | GDP (trillion USD) | extreme poverty | child mortality | debt (% of GDP) |
|---|---|---|---|---|---|---|
| **file values** | **2.05 °C** | **9.66 bn** | **291.5** | **1,063 m** | **22.7 ‰** | **182** |
| no climate damage | 2.06 °C | 9.66 bn | 294.6 | 1,054 m | 22.6 ‰ | 181 |
| damage of Howard and Sterner | 2.05 °C | 9.66 bn | 288.0 | 1,075 m | 22.9 ‰ | 184 |
| CO₂ per dollar −3 % a year more | 1.91 °C | 9.66 bn | 292.2 | 1,061 m | 22.7 ‰ | 182 |
| CO₂ per dollar −6 % a year more | 1.83 °C | 9.66 bn | 292.6 | 1,060 m | 22.7 ‰ | 182 |
| fast education (`education_path = 1`) | 2.06 °C | 9.59 bn | 296.3 | 957 m | 19.7 ‰ | 180 |
| stalled education (`−1`) | 2.05 °C | 9.70 bn | 284.4 | 1,125 m | 24.7 ‰ | 186 |
| incomes 20 % less spread | 2.05 °C | 9.67 bn | 291.6 | 855 m | 21.4 ‰ | 182 |
| productivity +0.5 % a year | 2.09 °C | 9.67 bn | 345.8 | 912 m | 20.4 ‰ | 161 |
| births ×0.8 | 2.05 °C | 8.91 bn | 283.2 | 879 m | 21.4 ‰ | 187 |

- **Growth and climate pull in opposite directions:** more productivity means less poverty and debt, but 0.04 °C more
  warming. Together with less CO₂ per dollar both can improve.
- **Education acts broadly:** fewer child deaths, less poverty, more GDP; the CO₂ rises slightly with the GDP.
- **The warming moves little until 2050,** whatever is done: the CO₂ of the past stays.
- **The world grain price stays at 1** in all these runs: the 159 countries together offer more than they ask for.

## Limits
- Links that are missing above are missing in the results, as is hunger while its link is off: hunger, water shortage and heat harm people more than
  shown. The model says how the parts it has act on each other, not how the world will be in 2050.
- Some countries give implausible results although their data are published: the income of Ireland triples by 2050
  (profits of foreign companies in the GDP), the debt of Libya and Sudan grows without limit.
- With climate damage the people differ slightly from the UN projection, because the reference path of the health
  model has no damage. The UN projection may already contain some of it.
- The limits of every single model apply ([poverty.md](poverty.md), [climate_damage.md](climate_damage.md) ...).
