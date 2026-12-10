# Towns and household water

*German translation: [de/stadt_wasser.md](de/stadt_wasser.md)*

A coupled model. In the water model ([climate_water.md](climate_water.md)) the household withdrawal grew with the
number of people. But people in towns and cities use more water at home than people in the countryside: they more
often have taps in the house instead of a well or a public tap. In this scenario **the household water grows with
the people weighted by the urban share** of the urbanization model ([urban.md](urban.md)).

- Scenario: `scenarios/urban_water.toml` (149 countries, 2025–2050): `water_climate.toml` plus the model files
  `urban_share` and `urban_water`. "What if" with `urban_water_ratio` (how much more water urban people use),
  `speed_factor` of the urbanization model and the constants of the water and CO₂ models.
- Data: `wdi_urban_2026` and those of [climate_water.md](climate_water.md) (profile `open` only).
- Formulas: [formulas/urban_water.md](formulas/urban_water.md). Assumptions:
  [assumptions/urban_water.md](assumptions/urban_water.md).

```
systemimundi --data data run --scenario scenarios/urban_water.toml
systemimundi --data data run --scenario scenarios/urban_water.toml --set modules.stock_flow.urban.constants.speed_factor.value=2
```

## How the coupling is made
The model file `urban_water` gives `domestic_scale`: the household water per person of the year relative to 2022,
because more or fewer people live in towns. With the urban share u and the ratio k (urban to rural water per
person):

```
domestic_scale = (1 + (k − 1) · u) / (1 + (k − 1) · u in 2022)
```

The scenario multiplies the people in the household part of `withdrawal_factor` by it. With `urban_water_ratio = 1`
the scale is exactly 1 and every value is that of the scenario without the coupling (tested).

## Countries
The 149 countries of the water scenario (152) that have urbanization data. Left out are Bahrain, Kuwait and
Singapore (all people urban); with them 28 of the 177 CO₂ countries are left out, and their emissions are held
constant in the rests.

## Results (10 Dec 2026)
Household water per person in 2050 relative to 2022 because of urbanization (`domestic_scale`), and water stress:

| 2050 | urban share | ratio 1 (no coupling) | **ratio 2** (file value) | ratio 3 | ratio 2, cities grow twice as fast | water stress, ratio 1 → 2 |
|---|---|---|---|---|---|---|
| India | 44 % | 1 | **1.069** | 1.110 | 1.137 | 63.4 → 63.7 % |
| China | 85 % | 1 | **1.119** | 1.171 | 1.176 | 41.8 → 42.4 % |
| Nigeria | 80 % | 1 | **1.117** | 1.169 | 1.181 | 10.6 → 11.2 % |
| Ethiopia | 39 % | 1 | **1.130** | 1.219 | 1.273 | 32.9 → 33.3 % |
| Pakistan | 49 % | 1 | **1.080** | 1.125 | 1.154 | 108.9 → 109.4 % |
| Burundi | 69 % | 1 | **1.379** | 1.641 | 1.582 | — |

- **Towns raise household water by 7 to 13 %** in large countries by 2050, beyond the growth of the people; in
  fast-urbanizing Burundi and Rwanda by more than a third.
- **The water stress changes little**, by less than one point: households used 18 % of the withdrawal in the middle
  country in 2022, farming and industry the rest, and the water saving lowers all of it.
  The number of countries at 75 % stress or more stays 19.
- **In 15 countries the scale falls below 1**, where the urban share fell since 2022.

## Limits
- **One ratio for all countries.** The difference between town and countryside is larger where rural people have no
  taps, and small in rich countries.
- **The ratio is an assumption** from service levels, not a measured value per country (no data split by town and
  countryside).
- **Towns do not save water** by themselves (leaks, meters); the water saving of the water model applies to both.
