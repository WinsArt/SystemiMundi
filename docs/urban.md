# Urbanization: people in towns and cities

*German translation: [de/verstaedterung.md](de/verstaedterung.md)*

The thirteenth coupled model. It asks: **how many people will live in towns and cities, and how many in
the countryside?** In 2025 about 58 % of the people of the 204 countries live in urban areas: 36 % in India,
67 % in China, 82 % in Germany. Every country uses its own definition of "urban", so the shares compare
only roughly.

- Scenario: `scenarios/urban_population.toml` (204 countries, 2025–2050): the population model and the model
  file `models/urban_share.toml`. Ask "what if" with
  `--set modules.stock_flow.urban.constants.speed_factor.value=0.5`, where towns grow against the
  countryside half as fast as in 2015–2024.
- Backtest: `scenarios/urban_backtest.toml` learns 2004–2013 and simulates 2014–2023
  ([backtest.md](backtest.md)).
- Web page: section "Population", the part "What if? Towns and cities" ([web.md](web.md)).
- Data: `wdi_urban_2026` (World Bank WDI, from the UN World Urbanization Prospects) ([data.md](data.md)).
  Profile `open` only.
- Formulas: [formulas/urban.md](formulas/urban.md). Assumptions: [assumptions/urban.md](assumptions/urban.md).

```
systemimundi --data data run --scenario scenarios/urban_population.toml --set modules.stock_flow.urban.constants.speed_factor.value=0.5
```

## The model
The UN project urbanization with the **urban-rural growth difference**: urban people grow faster than
rural people by some percent a year. Then ln(urban / rural) rises by that difference every year, and the
urban share follows an S-curve. It rises slowly at first, fastest at 50 %, and slowly again near 100 %. It
never reaches 0 or 100 %.

```
ln(urban / rural) = value of 2024 + growth difference × speed factor × years
urban share       = urban/rural / (1 + urban/rural)
urban people      = urban share × people of the population model
```

Each country keeps its growth difference of 2015–2024, the slope of a straight line through ln(urban / rural).
The UN instead let every country's difference move slowly towards a world pattern. That is a step for later.

## Results (7 Dec 2026)
| 204 countries | urban 2050 | share | rural 2050 | India | China | Nigeria | Ethiopia | Germany |
|---|---|---|---|---|---|---|---|---|
| 2025 | 4.74 billion | 57.7 % | 3.48 billion | 36 % | 67 % | 64 % | 24 % | 82 % |
| file values | 6.26 billion | 64.9 % | 3.38 billion | 44 % | 85 % | 80 % | 39 % | 86 % |
| half as fast, `speed_factor = 0.5` | 5.81 billion | 60.2 % | 3.83 billion | 40 % | 77 % | 72 % | 31 % | 84 % |
| twice as fast, `speed_factor = 2` | 6.99 billion | 72.5 % | 2.65 billion | 53 % | 94 % | 91 % | 56 % | 88 % |
| no change, `speed_factor = 0` | 5.31 billion | 55.0 % | 4.33 billion | 35 % | 66 % | 63 % | 24 % | 82 % |

- **Towns and cities gain 1.5 billion people by 2050**, while the countryside stays at about 3.4 billion.
- **Without urbanization the world share falls** from 57 % to 55 %: the population grows fastest in
  countries where most people still live in the countryside.
- The UN (World Urbanization Prospects 2018) expected 68 % for the whole world in 2050. The model gives
  65 % for these 204 countries, without the city states.

## Backtest (2014–2023)
The model learns the growth difference of 2004–2013 and simulates 2014–2023. In 2023 the median error
is 2.1 % of the share; keeping the share of 2013 gives 3.7 %. 151 of the 204 countries are within 5 % and
133 are closer than keeping the share. The largest errors come from countries whose published share
changed its course: Saint Lucia (−54 %), Rwanda (−40 %), Nepal, Uganda and Kenya (+24 to +26 %). For most
countries the published values after the last census are themselves UN estimates, so the test checks the
model against a smooth curve more than against counts.

## Limits
- **Own definitions.** A town of 2,000 people counts as urban in some countries but not in others. The UN
  are moving to one definition for all countries (Degree of Urbanisation), which gives other numbers.
- **The growth difference stays.** Countries that urbanized fast in 2015–2024 carry on. Rwanda, for
  example, goes from 32 % in 2025 to 76 % in 2050.
- **No consequences yet** for household water, energy or cropland. Towns use more water per person in
  households and cover farmland. The model gives the urban and rural people these links will need.
- **No migration between countries** beyond that of the population model.
