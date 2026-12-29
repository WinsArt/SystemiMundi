# Regions, units and coupling (design)

*German translation: [de/kopplung.md](de/kopplung.md)*

**Status: decided (4 Dec 2026).** Required by `PLAN.md` before the second module. All five decisions
at the end are taken; section 5 lists the implementation steps.

## Starting point

What the engine core (`crates/core`) does today ([architecture.md](architecture.md)):

- One step = one year. A scenario has `start_year` and `years`.
- The world is a set of named variables (`World`). A variable has a unit (free text), a description
  and one value per element; elements carry free labels (`water.satisfaction`: one per group).
- A module declares what it writes and reads; reads are current year (`reads`, creates an order)
  or previous year (`reads_previous`, resolves feedback loops). Every variable has exactly one writer.
- There are no regions, no checked units, and the only module (water) is a standalone teaching model.

What the next modules need (milestones 4–6): population per region from real data, food and energy
that depend on population, climate that is global, an economy with money values – all comparable
with real statistics from 1990 on (backtest, milestone 5).

## 1. Time

- **Keep one step = one year.** Almost all candidate data (UN WPP, World Bank, FAOSTAT, Penn World
  Table, Global Carbon Project) is annual. A module that needs finer steps (e.g. a reservoir by
  month) loops internally within its `step` and writes yearly results.
- Values are **end-of-year stocks** (population on 31 Dec) or **flows during the year** (births in
  the year). The unit says which: `people` vs. `people/year`.
- The backtest starts from data at the end of 1990 (initial state) and simulates from 1991
  (`start_year = 1991`; the start year is the first simulated year, [backtest.md](backtest.md)).

## 2. Regions

### One region set per scenario

```toml
[regions]
set = "countries"                # present-day countries, about 240 (decision 4 Dec 2026)
# or a subset for a smaller scenario:
# ids = ["DEU", "FRA", "POL"]
```

**Decided (4 Dec 2026): countries from the start.** The simulation units are the present-day
countries and territories as listed by UN WPP (about 240), identified by ISO 3166-1 alpha-3 codes
(`DEU`, `IND`, `SSD`). World regions exist only as a way to *show* and *sum up* results, not as units
of calculation.

- A scenario has **one** region set (or none – the water model needs none). All modules use the same
  regions; the order in the scenario is the order of the values everywhere (determinism).
- Modules get the list through `ctx.regions()`.
- A region set and the mapping from countries to regions come from a **data pack** (with source and
  licence, [data.md](data.md)), not from code.

### Three kinds of variables

| Kind | Example | Elements |
|---|---|---|
| scalar | `climate.co2_concentration` | 1 |
| per region | `population.total` | one per scenario region, labels = region ids |
| per category | `water.satisfaction` | own labels (groups, age classes …) |

`VarMeta` gets a field saying which kind it is. The engine fills in the labels of per-region variables
itself, so a module cannot get the order wrong.

**Only one dimension.** Something like "population per region and age class" is written as several
per-region variables (`population.age_0_14`, `population.age_15_64`, …) instead of a table with two
dimensions. Simpler to read in code and output; a second dimension can be added later if a module
really needs it.

### Different resolutions

- Global quantities (CO₂ concentration, temperature) are **scalars**. A module that needs a world
  total from per-region values sums them itself with `num::sum` in region order (fixed rounding).
- World regions (continents, UN regions) are summaries for display: a mapping pack assigns each
  country to a region, and the output sums up in country order. Modules always calculate per country.
- Data that exists only for larger areas (some FAOSTAT or energy series) must be split to countries
  by a documented key (e.g. by population); such values carry a note in the assumption register.

### Borders: present-day units, historical states on top

**Decided (4 Dec 2026): show the borders of the time wherever possible; where not, say that results
may deviate because of the data.**

The catch: almost all statistics (UN WPP, World Bank) are published for **present-day** countries,
also for past years – the Soviet Union in 1990 appears as its 15 successor states. Calculating in
historical states would therefore mean having no data for them. Proposal, in two layers:

1. **Calculation:** always in present-day countries (stable ids, data available for every year).
2. **Display and summaries:** a data pack `historical_states` says, for each year, which states
   existed and which present-day units they consisted of. Results are summed up to the states of the
   chosen year, and the list of changes is shown:

   ```toml
   [[state]]
   id = "SUN"                       # Soviet Union
   name = "Soviet Union"
   from = 1922
   to = 1990                        # last year at whose end it existed (dissolved 26 Dec 1991)
   members = ["RUS", "UKR", "BLR", "KAZ", "UZB", "TKM", "KGZ", "TJK", "GEO", "ARM", "AZE",
              "MDA", "LTU", "LVA", "EST"]
   exact = true                     # the state is exactly the union of the present-day units

   [[state]]
   id = "DDR"                       # East Germany
   name = "German Democratic Republic"
   from = 1949
   to = 1989                        # reunification 3 Oct 1990, so it did not exist at the end of 1990
   members = ["DEU"]                # part of DEU – the data does not separate it
   exact = false
   note = "Data for present-day Germany; East and West Germany are not separated before 1991."
   ```

   - `exact = true`: the historical state is exactly a sum of present-day units – the shown values are
     as good as the data (Soviet Union, Yugoslavia, Czechoslovakia, Sudan before 2011, Serbia and
     Montenegro …).
   - `exact = false`: the historical state is only *part* of a present-day unit (East/West Germany,
     North/South Yemen before May 1990 – under the end-of-year rule both end in 1989, before the table
     starts in 1990) or
     borders moved within countries. The page and the output then show the note: *"Results for this
     state may deviate because the data is only available for present-day borders."*
   - Change during a year (reunification in October): the year counts for the state that existed at
     the end of the year, like end-of-year stocks (section 1).

Since 1990 the list of changes is short and well documented (e.g. Germany 1990, Yemen 1990, Soviet
Union 1991, Yugoslavia from 1991, Czechoslovakia 1993, Eritrea 1993, Timor-Leste 2002, Montenegro
2006, Kosovo 2008, South Sudan 2011). The membership table (which state consisted of which
present-day countries, from when to when) records well-documented historical facts; the project writes
it itself, with a source per entry, under CC BY 4.0 like the other documentation – so it is usable in
both licence profiles. Disputed territories (e.g. Kosovo, Western Sahara,
Taiwan) follow the data source and are marked as such; the project takes no position. (The UN data
lists Kosovo, Taiwan, Western Sahara and Palestine as separate units, see `data/countries/README.md`.)

**Drawn maps** (outlines on a map) are a separate, later topic of the user interface. They need
geometry data with their own licence:

| Data | Content | Licence | Profile |
|---|---|---|---|
| CShapes 2.0 (ETH Zurich) | borders and capitals of states and dependent territories 1886–2019, yearly changes | **CC BY-NC-SA 4.0** (checked 4 Dec 2026 on the official page) | `open` only |
| Natural Earth | present-day outlines | public domain | `open` and `commercial` |

CShapes fits the request "borders of the time" very well, but it is **NonCommercial** and
**ShareAlike** ([data.md](data.md)):
- Usable in the `open` profile (school, research, the free web page), with attribution: Schvitz,
  Rüegger, Girardin, Cederman, Weidmann, Gleditsch (2022), *Mapping The International System,
  1886–2017: The CShapes 2.0 Dataset*, Journal of Conflict Resolution 66(1): 144–61.
- Never in the `commercial` profile (e.g. a game that is sold). There, Natural Earth with present-day
  outlines plus the note on deviations is the alternative.
- ShareAlike: anything derived from CShapes (simplified outlines for the browser, cut-outs) must be
  published under the same licence and kept in its own data pack, separate from our CC BY files.
- The calculation never depends on NC data: the engine calculates in present-day units. For the map
  before 1990, the pack `cshapes_2_0` adds the outlines and a generated membership list (present-day
  units by overlap, not checked by hand); it is display only and also NC-SA. Implemented 5 Dec 2026
  (`systemimundi_core::borders`, docs/web.md).

This is a reading of the licence terms, not a legal review.

## 3. Units

Mixed-up units are a classic source of silent errors. Proposal: **checked, never converted.**

- A small fixed list of units in core (`units.rs`), each with a plain explanation, e.g.

  | Unit | Meaning |
  |---|---|
  | `1` | dimensionless share (0.25 = 25 %) |
  | `%` | percent of a total (25 = a quarter), for shares as published (e.g. World Bank) |
  | `people`, `people/year` | persons; persons per year |
  | `children/woman` | children per woman (total fertility rate) |
  | `per1000/year` | persons per 1000 persons per year (rates such as births per 1000) |
  | `t` | tonnes (a stock, e.g. grain in store) |
  | `ha` | hectares (area of land, e.g. harvested with cereals) |
  | `t/ha` | tonnes per hectare (crop yield) |
  | `t/year` | tonnes per year |
  | `kg/people/year` | kilograms per person per year (e.g. cereals per person) |
  | `kcal/people/day` | kilocalories per person per day (food energy) |
  | `km3` | cubic kilometres (a stock of water, e.g. a reservoir) |
  | `km3/year` | cubic kilometres per year (water) |
  | `EJ/year` | exajoules per year (energy) |
  | `GtCO2/year`, `ppm`, `K` | emissions, concentration, temperature difference |
  | `USD2017PPP/year` | money in constant 2017 international dollars (purchasing power parity) |
  | `tCO2/year`, `tCO2/people/year` | CO₂ emissions of a country, per person |
  | `tCH4/year`, `tN2O/year` | methane and nitrous oxide emissions of a country |
  | `tCH4/year/year` | change of methane emissions from one year to the next (for GWP*) |
  | `%/year`, `t/ha/year`, `tCO2/year/year` and other units per year | trends: change per year (replacement values of `world_estimates`) |
  | `USD2021PPP/year`, `USD2021PPP/people/year` | GDP in constant 2021 international dollars (purchasing power parity), per person |
  | `tCO2/USD2021PPP` | CO₂ per dollar of GDP (carbon intensity) |
  | `MJ/USD2021PPP` | energy per dollar of GDP (energy intensity) |
  | `tCO2/TJ` | CO₂ per unit of energy (carbon intensity of energy) |
  | `GJ/people/year` | energy per person |
  | `m`, `m/year` | metres, metres per year (rise of the sea level) |
  | `1/year` | share per year (growth or depreciation rate) |
  | `year` | years (e.g. capital per GDP, life expectancy) |
  | `per1000births` | deaths per 1000 live births (under-five mortality) |
  | `USD2021PPP/people/day` | 2021 international dollars per person per day (household income or consumption, World Bank PIP) |
  | `USD2021` | constant 2021 US dollars at national prices (e.g. capital stock) |
  | `USD2021/year` | constant 2021 US dollars at national prices per year (e.g. GDP for growth rates) |
  | `points` | score 0–100 (teaching models) |
  | `units/year` | invented quantity per year (teaching models only) |
  | `flag` | 0 or 1 (yes/no) |

- A variable must use a unit from the list; unknown units are an error when the engine is built.
- A module declares the unit it **expects** for each variable it reads. If it differs from the
  writer's unit, building the engine fails with a message naming both modules. **No automatic
  conversion**: if a module needs another unit, it converts itself with a documented formula.
- **Shares in the world are fractions** (0..1). Percent appears only in parameters and in the user
  interface. (The water model already follows this: `water.supply_ratio` has unit `1`.)
- **Money** always in constant prices with the base year in the unit name.

## 4. Coupling

What stays: modules talk only through variables, one writer per variable, `reads` vs.
`reads_previous`, order by dependencies, alphabetical id on ties.

New:

### Inputs instead of missing modules

A module may need a variable that no module of the scenario writes – e.g. a food module without a
population module. Today that is an error. Proposal: a generic **`inputs` module** that writes such
variables from a data pack (historical series, a UN projection) or from constants in the scenario:

```toml
[modules.inputs]
"population.total" = { pack = "un_wpp_2024_population", variant = "medium" }
"climate.temperature_anomaly" = { constant = 1.2 }
```

This lets every module run and be tested on its own, and makes "what if population followed the UN
high variant" a scenario change rather than a code change.

### Feedback loops

Loops between modules (population ↔ food) always go through `reads_previous` – one year delay, like
delays in system dynamics. A loop without a delay is rejected (as today).

### Balances

Modules with stocks and flows (water in a reservoir, population) get a **balance test**:
`stock(end) = stock(start) + inflows − outflows`, checked every year in the module's tests. Errors
that keep the totals plausible but lose or create quantities are caught that way.

### The water model

Stays a standalone teaching model with its own groups (per-category variables). It is not coupled to
regions; if a real water module comes, it will be a new module using `km3/year` per region.
Since 5 Dec 2026 a model file can read one group of it by name (`element = "Agriculture"`), and the
cereal model of one country reads the water agriculture gets ([water_harvest.md](water_harvest.md)).

## 5. What changes in the code (when the second module starts)

1. `Scenario`: optional `[regions]` section; data pack loader for the country list and the
   `historical_states` pack (with milestone 4).
2. `VarMeta`: field for the kind (scalar / per region / per category); unit from the fixed list.
3. `Declaration.reads` and `reads_previous`: variable id **and expected unit**.
4. `Context::regions()`.
5. Module `inputs` (constants first, data packs with the loader).
6. Water module: its units today are free text (`water units/year`, `1`, `points (0-100)`, `0/1`).
   They become list entries (`units/year` for invented teaching quantities, `1`, `points`, `flag`).
   Only the unit labels in the output change; the numbers stay bit-identical (golden tests).

Each step gets its own tests; a scenario that runs today runs unchanged afterwards.

**Done (4 Dec 2026):** steps 2, 3, 4 and 6; step 1 for explicit `ids` (region sets from data packs
follow with the loader); step 5 for constants (`value`, `per_region`; `pack` follows with the
loader). Example: `scenarios/inputs_example.toml`. Water results unchanged and bit-identical.

**Done (4 Dec 2026, data loader):** step 1 for region sets from data packs (`[regions] set = "..."`,
read from `regions.csv` of that pack); licence profiles (`profile = "commercial"` refuses NC packs);
the pack `data/historical_states` with its checks (`crates/core/src/history.rs`, end-of-year rule;
entries checked on 5 Dec 2026 against the Gleditsch–Ward dates in CShapes 2.0); the packs `countries` (237 units of UN WPP 2024)
and `un_wpp_2024_population`; `pack =`/`series =` in the `inputs` module, which reads data through
`Context::data`. Every step of this section is done.

## Decisions for the owner

1. ✅ **Countries from the start** (about 240), decided 4 Dec 2026.
2. ✅ **Units checked, not converted** – agreed 4 Dec 2026.
3. ✅ **Only one dimension** (several variables instead of region × age tables) – decided
   4 Dec 2026 (option A).
4. ✅ **Borders of the time where possible**, with notes where the data does not allow it – decided
   4 Dec 2026 (two layers as described above).
5. ✅ **`inputs` module** for variables without a writing module – agreed 4 Dec 2026.
