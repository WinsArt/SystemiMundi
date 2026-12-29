# Model files: stock-and-flow models without Rust

*German translation: [de/modelldateien.md](de/modelldateien.md)*

A model can be written as text in the scenario file instead of as a Rust module. The engine reads
it, checks every name and every unit, and computes it with the same rules as any other module
(module `stock_flow`, code in `modules/stock_flow/`). This is meant for anyone who can describe a
model but does not write Rust: teachers, students, subject experts.

**Proof that it calculates right:** the population model exists twice, as a Rust module
(`scenarios/population_model.toml`) and as a model file (`scenarios/population_file_model.toml`).
Both give the same numbers bit for bit, for every country and year, with the UN data and with the
"what if" factors (`modules/stock_flow/tests/population_as_file.rs`); terminal and browser give
byte-identical output (`crates/wasm/check.mjs`).

## The building blocks
A model is a section `[modules.stock_flow.<name>]`. The name is the first part of every variable it
writes (`grain.store`).

| Part | What it is | Example |
|---|---|---|
| `constants` | every number of the model, with unit, range and source; listed as assumptions | `need = { value = 0.25, unit = "t/people/year", range = [0.15, 0.35], source = "..." }` |
| `data` | a series of a data pack: the value of the simulated year, or with `year = "previous"` of the year before | `un_births = { pack = "un_wpp_2024_population", series = "births", unit = "people/year" }` |
| `learned` | a value learned from a series of a data pack in the years before the first simulated year: `last`, `mean`, `median`, `slope` (per year) or `trend_end` (the trend line in the year before the first); nothing later is read. With `per = { pack, series }` the series is first divided by a second one, year by year (e.g. GDP per person). With `until = <year>` the years end at that year or at the year before the first, whichever is earlier: for a source that ends before the year before the first. With `missing = "median"` a region without a value in one of the years gets the median of the other regions; with `missing = "<other learned value>"` and `missing_factor = "<constant>"` it gets that value (a second source) times the constant, whose unit converts one into the other ([food_prices.md](food_prices.md)); without `missing` a gap is an error. `estimates = "<pack>"` in the model names a pack with replacement values: a region with a gap gets the value of its series `<model>.<learned value>` for the year before the first; the summary counts them (`estimated_values`, [assumptions/world_estimates.md](assumptions/world_estimates.md)) | `yield_gain = { pack = "fao_cereals_2025", series = "cereal_yield", unit = "t/ha/year", method = "slope", years = 10 }` |
| `reads` | a variable of another module: this year (that module runs first) or with `year = "previous"` the year before (for feedback loops); with `element = "<label>"` only one element of a variable with groups, the same value for every region ([water_harvest.md](water_harvest.md)) | `people = { variable = "population.total", unit = "people" }` |
| `auxiliaries` | a value calculated with a formula; internal unless `write = true` | `wanted = { unit = "t/year", formula = "need * people" }` |
| `flows` | an amount per year, calculated with a formula | `eaten = { unit = "t/year", formula = "min(wanted, store / dt + harvest)" }` |
| `stocks` | an amount that changes only through flows | `store = { unit = "t", initial = "start", change = "harvest - eaten", nonnegative = true }` |

`per_region = true` makes every value one value per region of the scenario (`[regions]`); otherwise
the model has one value for the whole world. Constants may then have one value for all regions
(`value`) or one per region (`per_region = { DEU = ..., FRA = ... }`). Data series always need
`per_region = true`.

## How a year is calculated
For every region (formulas: [formulas/stock_flow.md](formulas/stock_flow.md)):

1. Data and reads of the year are taken.
2. Auxiliaries and flows are calculated, each with its formula. Stocks have their value from the
   end of the year before. A formula runs after the auxiliaries and flows it uses; among those that
   are ready, the alphabetically first goes first.
3. Every stock: `stock(Y) = stock(Y−1) ± flow × dt ± …` in the order written in `change`, with
   `dt` = 1 year. With `nonnegative = true` a result below 0 is set to 0 and counted in the summary
   (`clamped_region_years`).

Several models in one scenario (`[modules.stock_flow.co2]`, `[modules.stock_flow.cereals]`) are
calculated one after the other every year. A model that reads a variable of this year written by another
model runs after it (`cereals` reads `co2.warming`, so `co2` goes first, [climate_harvest.md](climate_harvest.md));
otherwise they go in alphabetical order. Two models that read each other's values of the same year are an
error: one of them must read the year before (`year = "previous"`).

Before the first year, every stock gets its `initial` value: a formula of constants, data (of the
year before the first), learned values and reads of the current year. Stocks and flows are written to
the world and appear in the results (flows are 0 before the first year); `write = false` keeps one
internal, and its unit then need not be in the engine's list.

A model for a backtest learns with `learned` and reads no data series of later years; a test runs it
with and without the later rows of the pack and requires equal results (example: cereals,
[food.md](food.md)).

## Formulas
```
birth_rate_factor * un_births * scale
min(need * people, store / dt + harvest)
if(un_previous > 0, total / un_previous, 1)
```
- `+ - * /` with the usual precedence and brackets, a minus sign in front of a value.
- Functions: `min(a, b)`, `max(a, b)`, `if(condition, a, b)` with `<  <=  >  >=  ==  !=`,
  `exp(x)`, `ln(x)`, `normal(x)` (the share of a standard normal distribution below `x`, 0 to 1;
  calculated as `erfc(-x / √2) / 2` with `libm`, e.g. the share of people below an income line,
  [poverty.md](poverty.md)). `exp`, `ln` and `normal` need a value without unit. In `if` only the
  chosen side is calculated.
- `total(name)`: the sum of `name` over all regions of the scenario, the same value for every region
  (one name inside, no formula; a value that is the same for all regions counts once per region). It
  lets countries share something, e.g. a world market ([food_market.md](food_market.md)). The name
  must be calculated before, like any other name it uses.
- `dt` is the time step, 1 year.
- **Numbers: only 0 and 1.** Every other number is a constant with unit, range and source, so no
  model number hides in a formula.

## Units are checked
Every element has a unit, written as symbols with `*` and `/`: `t`, `t/year`, `t/ha/year`,
`people`, `1` (no unit), `1/year`. Before the first year the engine works out the unit of every
formula and refuses the model if it does not fit:

- `+`, `-`, `min`, `max`, `if` and comparisons need the same unit on both sides (`0` fits every unit);
- `*` and `/` multiply and divide units: `need * people` is `t/people/year × people = t/year`;
- `exp` and `ln` need a value without unit;
- a formula must give the unit of its element; the flows of a stock in `t` must be in `t/year`.

Units are never converted: `t` and `kg` are different symbols. `%` is a symbol of its own, for shares
as published (e.g. the water stress of the World Bank): `%` is not `1`, and `% / %` is `1`. Everything written to the world
(stocks, flows, auxiliaries with `write = true`) must use a unit from the engine's list
([coupling.md](coupling.md)); internal auxiliaries and constants may use any unit written this way.

## What the engine refuses
With a message that names the element: an unknown name, a name used twice, a number other than 0 or
1 in a formula, units that do not fit, formulas that need each other in the same year (break the
loop with a stock or a read of the previous year), a constant without source, a missing value in a
data series, and – while running – a result that is not a finite number (e.g. a division by 0),
with the year and region.

## Example: the population model as a file
Shortened from `scenarios/population_file_model.toml` (formulas of [formulas/population.md](formulas/population.md)):
```toml
[modules.stock_flow.population]
per_region = true

[modules.stock_flow.population.constants]
birth_rate_factor = { value = 1.0, unit = "1", range = [0.5, 1.5], source = "scenario choice; ..." }

[modules.stock_flow.population.data]
un_population = { pack = "un_wpp_2024_population", series = "population", unit = "people" }
un_previous = { pack = "un_wpp_2024_population", series = "population", unit = "people", year = "previous" }
un_births = { pack = "un_wpp_2024_population", series = "births", unit = "people/year" }

[modules.stock_flow.population.auxiliaries]
scale = { unit = "1", formula = "if(un_previous > 0, total / un_previous, 1)" }

[modules.stock_flow.population.flows]
births = { unit = "people/year", formula = "birth_rate_factor * un_births * scale" }

[modules.stock_flow.population.stocks]
total = { unit = "people", initial = "un_population", change = "births - deaths + net_migration + adjustment", nonnegative = true }
```
Change a constant like any scenario value:
```
systemimundi --data data run --scenario scenarios/population_file_model.toml \
  --set modules.stock_flow.population.constants.birth_rate_factor.value=0.8
```

## Model files that scenarios include
A model used by several scenarios lives once in the folder `models/` and is included by name, so it is
not copied. A model file holds the inside of a model section (`per_region`, `learned`, `constants`,
`data`, `reads`, `flows`, `stocks`, `auxiliaries`) without the `[modules.stock_flow.<name>]` part:
```toml
# scenarios/food_balance.toml (shortened)
[modules.stock_flow.cereals]
description = "Cereal harvest per country, then supply, use and food energy per person."
include = ["cereal_harvest", "cereal_balance", "cereal_trade_fixed"]

[modules.stock_flow.cereals.reads]
people = { variable = "population_ages.total", unit = "people" }
```
The model files in `models/`:

| File in `models/` | What it holds | Used by |
|---|---|---|
| `cereal_harvest` | area, yield trend, production, cereals per person (needs `people`) | all cereal scenarios except the backtest, `world_model` |
| `cereal_balance` | uses of the supply, food per person, food energy, need | `food_balance`, `food_market`, `world_model` |
| `cereal_trade_fixed` | net imports as in 2014-2023 times `trade_factor`, supply | `food_balance` |
| `cereal_world_market` | the world market of [food_market.md](food_market.md) with an optional bad year, supply; needs `refill_wish`, `stock_intake`, `stock_release` and `elasticity` | `food_market`, `food_stocks`, `food_prices`, `world_model` |
| `cereal_no_stocks` | stocks unchanged: the three stock terms are 0 ([food_market.md](food_market.md)) | `food_market`, `food_prices`, `world_model` |
| `cereal_no_prices` | no price: the elasticity is 0, the price stays 1 ([food_market.md](food_market.md)) | `food_market`, `food_stocks` |
| `cereal_prices` | price elasticity of every country from its income per person; the price rises when grain is short ([food_prices.md](food_prices.md)) | `food_prices`, `food_climate_market`, `world_model` |
| `cereal_heat` | yield lost per degree of warming, by the crop shares of the country (needs `warming`; gives `heat_factor`) ([food_climate_market.md](food_climate_market.md)) | `food_climate_market` |
| `warming_path` | warming on a straight line from 2024 to a chosen warming in 2050 (needs `years_run`) ([food_climate_market.md](food_climate_market.md)) | `food_climate_market` |
| `cereal_stocks` | grain stocks of 2023/24 (USDA) as a buffer after the world market, refilled afterwards ([grain_stocks.md](grain_stocks.md)) | `food_stocks` |
| `co2_kaya` | CO₂ with the Kaya identity ([climate_co2.md](climate_co2.md)); needs `people` | `climate_co2`, `climate_co2_backtest`, `climate_economy`, `water_economy` (GDP from `economy_growth`), `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `climate_research`, `world_model` |
| `co2_kaya_energy` | CO₂ with the Kaya identity including energy (energy per dollar, CO₂ per energy); needs `people` | `climate_energy`, `climate_energy_backtest` |
| `co2_land_use` | CO₂ from land-use change per country (mean of three bookkeeping models, then a yearly share) | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_gases` | methane and nitrous oxide per country (line of 2014–2023, learned with `until = 2023`) as CO₂-warming-equivalent emissions (GWP*) | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_warming` | warming from the summed-up CO₂ of the world (TCRE) and from methane and nitrous oxide; needs `co2`, `co2_land_use` and `co2_gases`, start in 2025 | `climate_co2`, `climate_energy`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `co2_air` | CO₂ in the air as a stock with ocean and land sinks that weaken with warming; needs `co2_warming` | `climate_co2`, `food_climate`, `forest_climate`, `climate_damage`, `livestock_climate`, `finance_climate`, `world_model` |
| `education_births` | births changed by the schooling of young women (Wittgenstein Centre), [education.md](education.md) | `education_population`, `education_economy`, `education_health`, `world_model` |
| `education_skills` | change of the human capital per worker from the education path (Penn World Table index of the mean years of schooling), [education_economy.md](education_economy.md); needs `education_births` in the same model | `education_economy`, `education_health`, `world_model` |
| `education_mortality` | change of under-five mortality from the share of young women with upper secondary schooling on the path against SSP2 ([education_health.md](education_health.md)); needs `education_births` in the same model | `education_health`, `world_model` |
| `livestock_meat` | meat per person with the income and the feed it needs ([livestock.md](livestock.md)); needs `people` | `food_livestock`, `food_livestock_economy` (GDP from `economy_growth`), `livestock_climate` |
| `livestock_methane` | methane of the meat eaten beyond a reference (income on the line, no change of diet), one methane per kg of meat for all countries ([livestock_climate.md](livestock_climate.md)); needs `livestock_meat` in the same model | `livestock_climate` |
| `economy_growth` | GDP from capital, workers aged 15–64, skills and productivity (Solow, Penn World Table; [economy.md](economy.md)); needs `people`, `young`, `older` | `economy_growth`, `economy_backtest`, `economy_research`, `climate_economy`, `food_livestock_economy`, `water_economy`, `health_population`, `education_economy`, `climate_damage`, `education_health`, `finance_climate`, `poverty_health`, `climate_research`, `world_model` |
| `climate_damage` | damage of the warming of the year before to the GDP index (quadratic, only the change against 2024; a view; [climate_damage.md](climate_damage.md)); needs `economy_growth` in the same model and `warming_before` | `climate_damage`, `finance_climate`, `world_model` |
| `health_mortality` | under-five mortality and life expectancy with income and basic sanitation ([health.md](health.md)); needs `gdp_per_person` and `births` | `health_economy`, `health_population`, `education_health`, `poverty_health`, `world_model` |
| `health_deaths` | under-five mortality on a reference path and the change of the deaths aged 0–14 against it ([health_population.md](health_population.md)); needs `health_mortality` in the same model and `gdp_reference` | `health_population`, `education_health`, `world_model` |
| `finance_debt` | public debt as a share of GDP with the effective rate, the primary balance and a fiscal reaction ([finance.md](finance.md)); needs `gdp_growth` | `finance_debt`, `finance_backtest`, `finance_climate`, `world_model` |
| `sea_level` | global mean sea level from the warming (semi-empirical), people 5 m or less above sea level ([sea_level.md](sea_level.md)); needs `warming`, `people` | `climate_sea_level`, `disaster_sea` |
| `forest_species` | forest area with the trend of the ten years before the first, planting, and the forest species at risk from the species-area relationship ([forest.md](forest.md)); needs nothing | `forest_species`, `forest_backtest`, `forest_climate` |
| `forest_carbon` | CO₂ of a forest area that differs from its trend (reference forest, young forest growing its carbon; [forest_climate.md](forest_climate.md)); needs `forest_species` in the same model | `forest_climate` |
| `fish_production` | wild catch of the year before the first, aquaculture with the trend of the ten years before, fish per person ([fishery.md](fishery.md)); needs `people` | `fish_production`, `fish_backtest` |
| `disaster_displacement` | expected new displacements by disasters from the mean share of the ten years before the first, people and protection ([disasters.md](disasters.md)); needs `people` | `disaster_climate`, `disaster_backtest`, `disaster_sea` |
| `disaster_climate` | the same with the warming, after `disaster_displacement` ([disasters.md](disasters.md)); needs `warming`, `people` | `disaster_climate`, `disaster_sea` |
| `disaster_sea` | coastal floods come more often as the sea rises: the coastal share of the displacements doubles with every `flood_doubling` of rise ([disaster_sea.md](disaster_sea.md)); needs `disaster_climate` and `sea_rise` | `disaster_sea` |
| `governance_war` | rule-of-law score with an optional reform, and as a view the chance of a war year from a logistic fit ([governance.md](governance.md)); needs nothing | `governance_war`, `governance_conflict` |
| `urban_share` | urban share with the urban-rural growth difference, urban and rural people ([urban.md](urban.md)); needs `people` | `urban_population`, `urban_backtest`, `urban_water` |
| `urban_water` | household water per person grows with the urban share: urban people use `urban_water_ratio` times as much as rural people ([urban_water.md](urban_water.md)); needs `water_climate` and `urban_share` | `urban_water` |
| `conflict_migration` | net migration of the refugees beyond the flight and returns of 2015–2024, for the population model (option `migration_change`) ([conflict_population.md](conflict_population.md)); needs `conflict_displacement` | `conflict_population` |
| `conflict_displacement` | refugees and asylum-seekers from and in every country: flight and returns of 2015–2024, wars as a view ([conflict.md](conflict.md)); needs `people` and `risk_factor` | `conflict_displacement`, `governance_conflict`, `conflict_population` |
| `conflict_steady` | sets `risk_factor` to 1, for the conflict model on its own ([conflict.md](conflict.md)); needs nothing | `conflict_displacement`, `conflict_population` |
| `poverty_income` | log-normal incomes, extreme poverty and the affordability of a healthy diet ([poverty.md](poverty.md)); needs `gdp_per_person` and `people` | `poverty_economy`, `poverty_health`, `world_model` |
| `poverty_health` | median income of the poverty model against the one at the starting spread, for child mortality and life expectancy ([poverty_health.md](poverty_health.md)); needs `health_mortality`, `poverty_mean` and `poverty_median` | `poverty_health`, `world_model` |
| `food_mortality` | child mortality with the food per person, off by default ([hunger_mortality.md](hunger_mortality.md)); needs `cereal_balance` in the same model | `world_model` |
| `research_productivity` | extra growth of productivity from extra R&D, at home and through spillovers ([research.md](research.md)); needs `economy_growth` in the same model and the scenario's `tfp_growth` | `economy_research`, `climate_research` |
| `research_efficiency` | the productivity gain from research also lowers the CO₂ per dollar, by the share `efficiency_share` ([research_efficiency.md](research_efficiency.md)); needs `co2_kaya` and `research_gain` | `climate_research` |

The rules, in this order:
1. The files of `include` are put together in the order of the list. Two files may not give the same
   key different values; the engine stops and names both files.
2. The scenario's own keys in that section are put over them. This is how a scenario changes an
   included model: `scenarios/water_harvest_egypt.toml` includes `cereal_harvest` and gives its own
   `yield` (the trend yield times the water factor).
3. Then come the `--set` changes, so they also reach included values, e.g.
   `--set modules.stock_flow.cereals.constants.trade_factor.value=0`.

A model file cannot include another model file. The command line reads the files from `--models <dir>`
(default `models`); the web page has them built in. Both put them in with the same engine code
(`crates/core/src/models.rs`), and `crates/wasm/check.mjs` requires byte-identical results. The
included scenarios give exactly the numbers of the copied versions before (checked bit for bit on
6 Dec 2026). `scenarios/food_cereals_backtest.toml` keeps the whole model in the file, because the
web page shows that text in its model editor.

## On the web page
The cereal model can be changed and run on the web page (section "Food", build `open`;
[web.md](web.md)): the same engine checks and runs the typed model, and "Download as scenario file"
gives the file for the terminal. `crates/wasm/check.mjs` runs a changed model in both and requires
byte-identical results.

## Limits (for now)
- The time step is one year; no smaller steps.
- Model files are included one level deep only (a model file cannot include another).
- A model with one value for the world cannot read per-region variables; a per-region model can sum
  its own elements over the regions with `total(...)`.
- All models of a scenario run as one module: if one model reads a variable of another module for
  the current year, all models run after that module.
- No delays, tables (lookup curves) or random numbers yet; these come when a model needs them, with
  the same rules (documented, checked, deterministic).
