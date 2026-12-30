# The 3D globe

*German translation: [de/globus.md](de/globus.md)*

The topic *World* (`#/world`) shows results of the engine on a globe: colour and height of a country are the
value of the chosen year. The globe only draws; every number comes from the engine.

## What it shows

One button per view, each one variable of one scenario (`WORLD_LAYERS` in `web/world.js`):

| View | Scenario | Variable |
|---|---|---|
| CO₂ per person | `climate_economy` | `co2.co2_per_person` |
| Income per person | `climate_economy` | `co2.gdp_per_person` |
| People (1950–2100) | `population_ages` | `population_ages.total` |
| Food | `food_market` | `cereals.need_covered` |
| Water stress | `water_climate` | `freshwater.water_stress` |
| Child mortality | `health_economy` | `health.child_mortality` |
| Extreme poverty | `poverty_economy` | `poverty.poverty_share` |
| Public debt | `finance_debt` | `finance.debt_percent` |
| Forest | `forest_species` | `forest.forest_share` |
| Refugees living there | `conflict_population` | `conflict.hosted_share` |
| Refugees from there | `conflict_population` | `conflict.displaced_share` |

- Six classes from dark to bright; the limits are chosen by hand and the same in every year, so years can be
  compared. The height follows the place between the limits, so it is **not** proportional to the value.
- Grey and flat: the scenario has no data for the country.
- The build with profile `commercial` shows only the views whose packs it has (people).

## The world model and its sliders
The topic opens with the **world model** ([world_model.md](world_model.md)): nine models in one run for 159 countries.
Hatched countries and “≈” mark values that rest on estimates; the panel lists the replaced start values
([assumptions/world_estimates.md](assumptions/world_estimates.md)).
Below the globe are ten sliders (harvest, hunger, education, sanitation, births, productivity, inequality, CO₂ per dollar, heat losses, view of
the damage). They are the shared settings of the other topics (`web/levers.js`) and run in the background. The cards
above the globe show the world numbers of the year and the change against the file values.
*Single models* shows the scenarios of the table instead, with more countries and without sliders; forest and refugees
always come from there.

## Small models
Small models stand on every country with data. **Their number shows the value,** not their size:

| View | Models |
|---|---|
| Forest | trees on as much of the land as the forest covers |
| Refugees living there, refugees from there | tents among figures: the share of the people, to scale |
| Extreme poverty | orange figures among grey ones: the share of the people |
| Public debt | 1 stack of coins = 20 % of GDP: debt, revenue and spending |
| Water stress | 1 drop = 10 % of the renewable water: used and left over |
| People | 1 figure = 10 million |
| CO₂, income, food, child mortality | 1 chimney = 1 t, 1 stack of coins = $10,000, 1 sheaf = 20 % of the need, 1 candle = 5 deaths per 1000 births |

- **Shares:** a country has 14 to 150 evenly spread places, more on more land. The first of them, from its centre
  outwards, belong to the share. A part of a place is a model with that part of the picture size: 0.5 % refugees on 40
  places are one tent of a fifth. Nothing is enlarged to be seen better.
- **Numbers:** the last model is drawn smaller in the same way; at most 150 for each kind.
- A model's place means nothing: trees do not stand where the forest is. The models lean to the north so that they are
  not seen only from above, and are smaller in small countries.
- **Compare:** where a view has several kinds, buttons show all or only one of them.
- Revenue and spending are the figures of the IMF for 2024. The model calculates only the debt, so they stay the same in
  every year.
- "Refugees living there" are refugees and asylum-seekers after UNHCR. Palestine refugees under UNRWA, Venezuelans and
  others with another status and people displaced within their country are not counted. In 2025 they are 0.5 % of the
  people of the world and below 1 % in 186 of 237 countries and areas; Lebanon has the most (13.7 %).

`tools/make_globe_models.py` builds the eight models in Blender from few simple shapes with plain colours and baked shade (own
work, no pictures) and writes `web/globe/models.glb` (90 KB). The file is in the repository: only who changes a model
needs Blender 5.3:

```
blender --background --factory-startup --python tools/make_globe_models.py -- target/models.png
```

## Light and surfaces
The sun moves with the camera and throws shadows; a soft light comes from all sides. Land and sea get their fine relief
from normal maps, which `web/globe/surfaces.mjs` calculates when the globe starts: no picture files, nothing to download.
This is decoration: the relief is a pattern, not mountains, and the sea is lighter near every larger coast, not a depth
chart. The light is set so that the countries keep the colours of the legend. The graphics driver prepares the materials
in the background.

## Using it

Drag to turn, scroll or two fingers to zoom, click a country to choose it (the country of the whole page).
The play button runs through the years.
*Tour of all views* shows every view and each of its comparisons for 6 seconds while the globe turns, until somebody
chooses something or touches the globe. With the keyboard: arrow keys turn, plus and minus zoom. The five
highest and lowest countries are buttons, the country search reaches every country, and a chart shows its
years, so nothing depends on the globe. Without WebGL a note takes its place. With "reduce motion" in the
system nothing moves by itself. The globe draws only while something changes and the topic is open.

## Technique

- `web/globe/globe.mjs` with **three.js** (MIT). `web/build.mjs` bundles both with esbuild into one plain script
  of about 780 KB (uncompressed; with the small models) and the licence text of three.js. The site loads it as a file of its own
  when the topic is opened; the offline file has it built in. No other site is contacted.
- Outlines: pack `natural_earth_map`, as on the map. Each country is cut into triangles; edges longer than 5
  degrees are split in the middle so the land follows the curve. A country rises by being scaled from the centre
  of the Earth. Outlines with fewer than three points (tiny islands) are not on the globe, only in the lists.
