# Regions, units and coupling (design)

*German translation: [de/kopplung.md](de/kopplung.md)*

**Status: proposal (4 Dec 2026).** Required by `PLAN.md` before the second module. Nothing here is
implemented yet; the decisions at the end need the owner's approval. Code stays as it is until then.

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
- The backtest uses `start_year = 1990`. Year 1990 is filled from data (initial state), simulation
  starts with 1991.

## 2. Regions

### One region set per scenario

```toml
[regions]
set = "world_regions_8"          # id of a region set from a data pack
# or explicitly:
# ids = ["AFR", "ASI", "EUR", "LAC", "NAM", "OCE", "WEU", "MEA"]
```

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
- Countries inside regions: data packs deliver country data, the loader aggregates to the scenario's
  regions with the mapping table. Modules never see countries unless the region set *is* countries.

### Borders

Throughout all years the **present-day borders** are used (as UN WPP does: the Soviet Union in 1990
appears as today's successor states). This is an assumption and is documented as such.

## 3. Units

Mixed-up units are a classic source of silent errors. Proposal: **checked, never converted.**

- A small fixed list of units in core (`units.rs`), each with a plain explanation, e.g.

  | Unit | Meaning |
  |---|---|
  | `1` | dimensionless share (0.25 = 25 %) |
  | `people`, `people/year` | persons; persons per year |
  | `t/year` | tonnes per year |
  | `km3/year` | cubic kilometres per year (water) |
  | `EJ/year` | exajoules per year (energy) |
  | `GtCO2/year`, `ppm`, `K` | emissions, concentration, temperature difference |
  | `USD2017PPP/year` | money in constant 2017 international dollars (purchasing power parity) |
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

## 5. What changes in the code (when the second module starts)

1. `Scenario`: optional `[regions]` section; data pack loader for region sets (with milestone 4).
2. `VarMeta`: field for the kind (scalar / per region / per category); unit from the fixed list.
3. `Declaration.reads` and `reads_previous`: variable id **and expected unit**.
4. `Context::regions()`.
5. Module `inputs` (constants first, data packs with the loader).
6. Water module: its units today are free text (`water units/year`, `1`, `points (0-100)`, `0/1`).
   They become list entries (`units/year` for invented teaching quantities, `1`, `points`, `flag`).
   Only the unit labels in the output change; the numbers stay bit-identical (golden tests).

Each step gets its own tests; a scenario that runs today runs unchanged afterwards.

## Decisions for the owner

1. **Regions for the first real module (population):** about 8 world regions first (fast, readable,
   also in the browser), countries later – or countries from the start (about 240, more data work and
   larger output)? *Proposal: world regions first.*
2. **Units checked, not converted** – agreed?
3. **Only one dimension** (several variables instead of region × age tables) – agreed?
4. **Present-day borders** for all years – agreed?
5. **`inputs` module** for variables without a writing module – agreed?
