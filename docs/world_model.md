# The world model

*German translation: [de/weltmodell.md](de/weltmodell.md)*

Nine models of the project in one run: people, education, economy, climate, water, cereals, poverty, health and
public debt. A setting in one of them reaches all others. It is shown on the globe ([globe.md](globe.md)).

- Scenario: `scenarios/world_model.toml` (87 countries, 2025–2050). It contains no new model: every part is the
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

**Not linked**, because the project has no source for the size: food or water to health, GDP or conflict; debt to
growth; prices of grain to poverty. Conflict, forests, fish, meat, towns and disasters are not part of it.

## Countries
The 87 countries with data for every part hold 83 % of the people of the world. Of the 177 countries with CO₂ data
90 are missing, the largest Russia, Ethiopia, Thailand, Myanmar, Sudan, Korea, Iraq, Argentina and Ukraine. Their
emissions are held constant, their grain trade is that of 2015–2024 (`rest_of_world`).

## Results (29 Dec 2026)
Values of 2050 for the 87 countries together (file values in 2025: 6.89 billion people, 1.39 °C, 629 million poor):

| Setting | warming | people | GDP (trillion USD) | extreme poverty | child mortality | debt (% of GDP) |
|---|---|---|---|---|---|---|
| **file values** | **2.03 °C** | **7.92 bn** | **253.6** | **729 m** | **21.5 ‰** | **197** |
| no climate damage | 2.03 °C | 7.92 bn | 256.2 | 723 m | 21.4 ‰ | 195 |
| damage of Howard and Sterner | 2.03 °C | 7.91 bn | 250.7 | 737 m | 21.6 ‰ | 198 |
| CO₂ per dollar −3 % a year more | 1.91 °C | 7.92 bn | 254.1 | 728 m | 21.5 ‰ | 196 |
| CO₂ per dollar −6 % a year more | 1.84 °C | 7.92 bn | 254.4 | 727 m | 21.4 ‰ | 196 |
| fast education (`education_path = 1`) | 2.03 °C | 7.87 bn | 257.7 | 662 m | 18.8 ‰ | 194 |
| stalled education (`−1`) | 2.02 °C | 7.95 bn | 247.0 | 768 m | 23.2 ‰ | 200 |
| incomes 20 % less spread | 2.03 °C | 7.92 bn | 253.7 | 575 m | 20.3 ‰ | 196 |
| productivity +0.5 % a year | 2.06 °C | 7.92 bn | 300.7 | 623 m | 19.3 ‰ | 174 |
| births ×0.8 | 2.02 °C | 7.33 bn | 246.3 | 603 m | 20.3 ‰ | 201 |

- **Growth and climate pull in opposite directions:** more productivity means less poverty and debt, but 0.03 °C more
  warming. Together with less CO₂ per dollar both can improve.
- **Education acts broadly:** fewer child deaths, less poverty, more GDP; the CO₂ rises slightly with the GDP.
- **The warming moves little until 2050,** whatever is done: the CO₂ of the past stays, and the missing countries
  are held constant.
- **The world grain price stays at 1** in all these runs: the 87 countries together offer more than they ask for.

## Limits
- Links that are missing above are missing in the results: hunger, water shortage and heat harm people more than
  shown. The model says how the parts it has act on each other, not how the world will be in 2050.
- With climate damage the people differ slightly from the UN projection, because the reference path of the health
  model has no damage. The UN projection may already contain some of it.
- The limits of every single model apply ([poverty.md](poverty.md), [climate_damage.md](climate_damage.md) ...).
