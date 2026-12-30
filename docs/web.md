# Browser version (milestone 2)

*German translation: [de/web.md](de/web.md)*

The engine runs in the browser as WebAssembly. The crate `crates/wasm` is a thin wrapper that calls
exactly the same functions as the command line tool. Text in (scenario as TOML), text out (result
as JSON).

## Interface for JavaScript

| Function | Result | Terminal equivalent |
|---|---|---|
| `version()` | version number | `systemimundi --version` |
| `modules()` | list of modules (JSON) | `systemimundi modules` |
| `run(scenario, overrides)` | full run: summary and time series (JSON) | `run --format json` |
| `assumptions(scenario, overrides)` | all assumptions with value, unit, range, source | `assumptions --format json` |
| `compare_water(scenario, overrides, runs)` | comparison of all water rules | `compare --format json` |
| `sweep_water(scenario, overrides, param, steps, runs, metric, tie)` | ranking of the rules across one assumption's range ([sensitivity.md](sensitivity.md)) | `sweep --format json` |
| `run_with_data(scenario, overrides, packs)` | full run with data packs (JSON) | `--data data run --format json` |
| `backtest(scenario, overrides, packs)` | run and comparison with observed values ([backtest.md](backtest.md)) | `--data data backtest --format json` |
| `data_table(packs, pack, file)` | one CSV file of a pack as `{header, rows}` | – |
| `historical_states(packs)` | the checked table of historical states | – |
| `load_packs(packs)` | keeps the packs in the engine (replacing any kept before); returns their number | – |
| `add_packs(packs)` | adds packs to the kept ones (a pack kept before is an error); returns the number kept in all | – |
| `load_models(models)` | keeps the model files of `models/` (JSON `{name: text}`) that scenarios include ([model_files.md](model_files.md)); every function uses them; returns their number | `--models models` |
| `run_loaded`, `assumptions_loaded`, `backtest_loaded`, `data_table_loaded`, `historical_states_loaded`, `historical_sums_loaded`, `borders_sums_loaded` | the same as the functions above, with the packs given to `load_packs` (without the `packs` argument) | as above |

`packs` is a JSON text `{ "<pack id>": { "<file name>": "<text>" } }` with the files of `data/`.
`web/packs.mjs` reads them exactly as the command line does; the build puts them into the page (or
next to it, on the web site), and both sides build the catalog with the same function (`Catalog::from_texts`).

The page gives the engine the packs of a topic with `add_packs` when the topic is opened, and then calls
only the `*_loaded` functions, so the pack texts are not copied and read again for every calculation.
Packs added one by one give the same results as all packs at once (test `added_packs_give_the_same_text`
in `crates/wasm`): a run reads only the packs its scenario names. A pack keeps every CSV file and
series it has read once; what it keeps is exactly what reading gives. `check.mjs` compares both
kinds with the command line (e.g. the age-group "what if" from 2024: 499 ms before, 119 ms with
loaded packs; the backtest: 432 ms before, 34 ms).

`overrides` is a TOML text shaped like the scenario file and changes only the values it names,
e.g. `seed = 7` or

```toml
[modules.water_allocation.params]
mean = 90
```

In the terminal the same works with `--set modules.water_allocation.params.mean=90` (repeatable).
Both paths use `Scenario::from_toml_with_overrides` in `crates/core`. Errors arrive in JavaScript as
an `Error` with a message.

## Building

Install the tool once, in **exactly** the version from `Cargo.lock` (otherwise engine and generated
JavaScript do not fit together):

```
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

The 3D globe needs three.js and esbuild from `web/package-lock.json`: run `npm ci` in `web/` once before
`node web/build.mjs` ([globe.md](globe.md)).

## Check: terminal and browser compute the same

`crates/wasm/check.mjs` runs the WebAssembly build in Node.js (the same WebAssembly engine as Chrome)
and compares it with the command line tool – character by character:

- 100 full runs (seeds 1–25, all four rules)
- changed assumptions up to the range limits, each with run, rule comparison and assumption list
- sensitivity sweeps: all three metrics, a whole-number parameter, different tie margins, with overrides
- the target values of the JavaScript prototype (`reference/referenz.json`), bit by bit
- invalid input must arrive as an error message

```
cargo build -p systemimundi-cli --release
cargo build -p systemimundi-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target nodejs --out-dir target/wasm-check target/wasm32-unknown-unknown/release/systemimundi_wasm.wasm
node crates/wasm/check.mjs target/release/systemimundi target/wasm-check
```

CI runs this check on every push on Linux and Windows.

## The web page

```
node web/build.mjs
```

builds everything (engine, glue code) and writes the page twice, from the same sources:

- **The offline file** `target/web/systemimundi.html` (about 20 MB): everything in one file – engine,
  scenarios, data packs, styles, program. It opens with a double click, needs no server and no internet,
  and can be copied to a USB stick for school computers.
- **The web site** `target/web/site/`: `index.html` (about 0.6 MB: scripts, texts, scenarios, model
  files), the engine `engine.<hash>.wasm` (about 1.9 MB) and every data pack as `packs/<id>.<hash>.json`,
  plus the offline file for download. The hash in the file names is part of the content's SHA-256, so a
  browser never mixes a cached old pack with a new page. GitHub Pages publishes this folder
  (`.github/workflows/pages.yml`).

### Topics and loading

The page opens with a start page and has one part per topic: *Sharing water* (the teaching model),
*Population*, *Food*, *Climate and environment*, *Economy and society*, *Conflicts and governance*. The
address names the open topic (`#/food`), so links and the back button work. `web/topics.js` does the
loading: a topic gets its data packs and runs its models **only when it is opened for the first time**;
the start page needs neither. On the web site the engine is fetched at once in the background and the
packs of a topic when it is opened (about 1 s for the larger topics); in the offline file the packs are
built in, and only the calculations wait for the topic. Both builds run the same scripts and give the
engine the same texts, so the results do not depend on the build.

Which packs a topic needs is worked out by `web/build.mjs`: the packs its scenarios name (also in the
model files they include), the packs its scripts read directly (`TOPIC_SCRIPT_PACKS`) and, for every
topic with countries, the country list and the UN population. A new scenario needs a place in
`TOPIC_SCENARIOS` there; the build reports packs that no topic uses.

One country choice serves the whole page: the parts with a list of their own (food, food balance,
climate) and the list at the top of *Population*, *Economy and society* and *Conflicts and governance*
follow each other where the country exists in both.

### Look and handling (style B, 9 Dec 2026)

The owner chose style B ("dashboard") from two mockups. Dark where the system is dark, light otherwise; the
settings menu (gear, top right) can fix light or dark and holds the beginner/expert view, the engine version
and the link to the source code. Both choices are written to the browser's storage only when changed.

- **Header:** the topics with an icon and a colour each; narrower screens show the icons only (the name stays
  for screen readers and as a tooltip); on phones the topics are a tab bar at the bottom.
- **Start page:** a short introduction, four world numbers, tiles for the topics and questions to try. The
  world numbers (people, CO₂ and warming, sea level, refugees abroad) are computed by the engine with the
  packs of the build while `web/build.mjs` runs (a Node version of the same engine, `target/web-node`); a
  number whose packs a build leaves out is not shown.
- **Topic head:** icon, name, one line, the country search (a text field with the names of the list; the
  list itself stays for the scripts) and "Copy a link to these settings".
- **Parts:** under the head a row of pills, one per heading of the topic; the part in view is marked.
  The row stays right under the page header, whose height is measured (`--head-h`), so large text on
  phones does not cover it; pills that do not fit scroll sideways, and the right edge fades.
- **Links with settings:** the address can hold the country and the sliders that differ from their defaults,
  e.g. `#/population?country=NGA&births=0.8` (for *Population* the short names `births`, `deaths`,
  `migration`) or `#/food?country=NGA&food_birth_rate_factor=0.8` (other sliders: their element name without
  `r_`). A slider the address does not name goes back to its default. The sliders of *Sharing water* are not
  part of links (they depend on the place and the rule). The questions on the start page are such links;
  "Copy a link" makes one from what is shown. Nothing of it is sent anywhere.
- **Shared settings** (29 Dec 2026, `web/levers.js`): the same assumption used to have a slider in several
  parts that knew nothing of each other (births four times, productivity four times). Now 15 settings are
  shared: moving one slider moves the others, in other topics when they are opened. A sign at the slider says
  so, and a line above the topics lists the changed settings with one button to take them back. A slider with
  a smaller range stops at its end and leaves the setting as it is. Every part still runs its own scenario;
  results do not flow from one part to another. An address with settings resets what it does not name; a topic
  link without settings keeps what was set.
- **Calculations in the background** (29 Dec 2026, `web/background.js`): slider runs happen in a Web Worker
  with the same engine, model files and packs, so the page stays usable. While a run is going on, only the
  newest further request of a part is kept. Without a worker the page's own engine runs. The first run of a
  topic, the cereal backtest and the water topic still use the page's own engine.
- **Population as the template:** key figures (1950, 2023, UN 2100, the model with your factors), the
  "what if" sliders beside the chart, the difference to the UN projection as a coloured area and the value
  of a year at the pointer. The calculation explained under "How is this calculated?".
- **Every topic follows it:** each "what if" part shows key figures (first year, last year with the default
  values, last year with your settings, coloured green or red where more or less is clearly better) and a
  chart of one variable of the chosen country, default values against your settings, with the difference as
  an area; the sliders stand beside it. Climate and food have key figures for the world and the chosen
  country, *Sharing water* for the run shown. The page only draws what the engine computed.

**Feedback:** every topic ends with a link to start a discussion on GitHub (Discussions, category
*General*, title prefilled with the topic); the start page links to all discussions. They are plain
links: the page loads nothing from GitHub, and only a click leaves it.

| File | Content |
|---|---|
| `web/index.html` | page skeleton |
| `web/i18n.js` | all texts (currently English only) |
| `web/style.css` | styles, light and dark mode, phone layout |
| `web/core.js` | shared helpers: engine calls, texts, number formats, browser storage |
| `web/background.js` | slider runs in a second copy of the engine in a Web Worker |
| `web/levers.js` | settings shared by several parts and topics |
| `web/water.js` | water model: rules, sliders, one run, comparison, sensitivity, terminal command |
| `web/place.js` | "Whose water?": a real country's water sectors |
| `web/harvest.js` | water and harvest: the cereal model together with the water model |
| `web/population.js` | population: countries, age groups, backtest, history |
| `web/map.js` | world map |
| `web/food.js` | food: cereals and the model editor |
| `web/balance.js` | food balance: is there enough to eat? |
| `web/climate.js` | climate: CO₂ by country with the Kaya identity |
| `web/world.js` | topic *World*: what the globe shows, years, numbers of a country ([globe.md](globe.md)) |
| `web/missions.js` | three missions with the world model ([missions.md](missions.md)) |
| `web/globe/globe.mjs` | the 3D globe (three.js), bundled into a script of its own |
| `web/topics.js` | topics: start page, navigation, loading engine and packs per topic, feedback links |
| `web/main.js` | `start()`: shows the topic of the address, starts the engine and wires the buttons (runs last) |
| `web/types.d.ts` | types of the engine JSON and of the build's globals (only for the type check) |
| `web/build.mjs` | builds the engine, the offline file and the web site; works out the packs of every topic |

The page scripts compute nothing themselves. They are plain scripts that share one global scope, not
ES modules with `import`: a page opened from `file://` cannot load modules from other files. The
build puts each one into the page as its own inline `<script>`, in the order of `index.html`
(core, background, levers, water, place, harvest, population, map, food, balance, climate, coupled, world, missions, webmcp, topics, main); a new script needs a line in both places
and in `web/tsconfig.json`.

**Type check:** the scripts carry JSDoc comments (`@param`, `@type`, ...) that TypeScript checks
without turning anything into TypeScript and without changing the page. It finds, for example, a
misspelt field of the engine JSON. From the `web/` folder:

```
npm ci
npm run typecheck
```

`npm run typecheck` runs `tsc -p .` with `web/tsconfig.json` (`checkJs`, `strict` except
`strictNullChecks`, `noEmit`) and must report no errors; CI runs it too. The dependencies are pinned
in `web/package.json` and `web/package-lock.json`: `typescript` (Apache-2.0) and `esbuild` (MIT) are tools and
nothing of them goes into the page; `three` (MIT) goes into the globe's script with its licence text. `deny.toml` covers only Rust crates, so npm
dependencies are reviewed by hand: only add ones with licences from `deny.toml`. If the engine JSON
changes, change `web/types.d.ts` as well.

**Languages:** the page is currently **English only** (owner's decision, 4 Dec 2026). All texts are
in `web/i18n.js`, so more languages can be added later: a table next to `en` with the same keys plus a
language menu. A German version existed (commit e53fa03) and can be restored from the git history.

**Schools and privacy:** the page loads nothing from other sites (no fonts, no CDN, no statistics) and
sets no cookies. A Content-Security-Policy in the page header forbids the browser any outside connection:
the offline file allows none at all, the web site only its own files (`connect-src 'self'`, for the engine
and the packs). The GitHub links (source code, discussions) are plain links.
The view (beginner/expert) is written to the browser's local storage **only when the user changes it**,
never on page load; user-chosen interface settings need no consent, so there is no cookie banner.
The page currently has no privacy notice (owner's decision, 4 Dec 2026); a draft is in the git
history (commit 299ca25).

**Beginner view:** choose a rule, two assumptions (mean water, drought years), one run in detail,
comparison of all rules, questions to think about.

**Weather run (both views):** the run in detail belongs to one *weather run no.* (the seed). It can be
typed in, stepped with ◀ ▶ or drawn with *Random weather* (numbers 1–9999; the page only picks the
number, the run itself stays reproducible with it). Below the run a sentence describes its weather –
lowest, highest and average water per year, its share of the groups' total demand, the number of
years with less water than that, the driest year – and a bar per year shows the water against the
total demand. All of this is read from the engine's output `water.supply`; the page adds nothing to the
model. Whether a year was a *drought year* in the model's sense is not an output of the engine yet, so
the page does not claim it.

**Expert view:** all assumptions with default, range and source (straight from the engine),
duration, number of runs, groups (share, demand). Plus:
- the matching **terminal command** – it gives the same result character by character
- **save result as JSON** – same bytes as `systemimundi run --out file.json`
- **self-test** – checks the target values from `reference/referenz.json` bit by bit in this browser
- **sensitivity** – sweeps one assumption across its range (21 steps, 500 runs, tie margin 0.1) and
  shows the ranking of the rules per value, the reversals and the matching `sweep` command
  ([sensitivity.md](sensitivity.md)); takes about half a second

New assumptions of a module appear automatically; for a translated name add an entry under `param`
in `web/i18n.js`.

**Verified (4 Dec 2026)** in the Chromium browser of the development machine: self-test 12/12
bit-identical; run and rule comparison with changed assumptions have the same SHA-256 hash as the
output of the displayed terminal command; phone width 375 px without sideways scrolling; light and
dark mode. **Again on 6 Dec 2026** at 375 px with a real country chosen: the country list was wider than
the screen (fixed); chart labels were about 5 px high and are now 16 units on screens up to 520 px
(about 9 px), with no label overlapping another or leaving its section.

**Firefox (4 Dec 2026):** Firefox 161 (Windows, headless, driven via WebDriver BiDi): self-test 12/12
bit-identical; a run (weather run 1971), a rule comparison (mean 60, 100 runs) and a sensitivity sweep
(mean, peace, 21 steps, 500 runs) have the same SHA-256 hash as the terminal output.

**Accessibility, checked without a screen reader (4 Dec 2026):** `lang="en"`; headings in order
(h1 → h2 → h3); every control has a name (label, `aria-label` or text); charts are `role="img"` with
a label and have a table with the same values; the rule choice is a radio group with one Tab stop and
arrow keys; status texts (verdict, self-test, sensitivity) are polite live regions, the weather text
deliberately not (it changes with every slider move); text contrast at least 7.9 : 1 in dark mode and
5.8 : 1 in light mode; no sideways scrolling at 375 px.

### Population of the world's countries (real data)
The topic *Population* shows the population of every country and area from 1950 to 2100
(UN World Population Prospects 2024, packs `countries` and `un_wpp_2024_population`, built into the
page; about 1 MB more). Choose a country: the chart shows UN estimates up to 2023 as a solid line and
the medium projection as a dashed line; pointing at it gives the value of a year; a table holds all
values. Under "Borders of the time" the page lists the historical states the unit belonged to since
1990 (pack `historical_states`, dates checked against the Gleditsch–Ward list in CShapes 2.0) and the UN's note on the
area. The attribution of every pack is shown below, as the licences require. The engine computes the
values; the equality check compares this run with the command line byte for byte.

**World map.** Below the chart, a map (Natural Earth 1:50m, pack `natural_earth_map`, display only)
colours every unit by its population in the chosen year (1950–2100). From 1990 on it shows the states
of that time: members of a historical state are drawn as one area without inner borders and coloured
by the state's total, which the engine sums (`historical_sums`). Clicking a country chooses it. Borders
are those drawn by Natural Earth (de facto). Gibraltar and Tokelau have no outline at this scale.
Before 1990 the borders of the time come from CShapes 2.0 (pack `cshapes_2_0`, CC BY-NC-SA 4.0, so
non-commercial and open profile only; credit below the map). The engine groups the present-day units
under the states and dependencies of the year and sums them (`borders_sums`). Population figures exist
only for present-day units, so a state that covered only part of one (the GDR, North and South
Vietnam, North Yemen ...) is hatched as "no separate data", and the state holding that unit shows all
of it (e.g. the FRG shows all of Germany, marked as deviating). Present-day units outside every record
of the year (many small islands, Greenland) keep their present-day outline. The matching is generated
by overlap and not checked by hand (data/cshapes_2_0/README.md).

`node web/build.mjs --profile commercial` writes `target/web/systemimundi-commercial.html` and
`target/web/site-commercial/` without non-commercial packs; its map starts in 1990, and a topic with no
data left (food, climate, economy, conflicts) says so instead of staying empty.

**Age groups.** A chart stacks the people aged 0–14, 15–49, 50–64 and 65+ of the chosen country,
1950–2100 (pack `un_wpp_2024_ages`, computed by the age-group model with all factors 1). Pointing at
it gives the shares of a year and the number of people aged 65+ per 100 aged 15–64.

**History: the year in numbers (historical mode).** A year slider (1950–2100) shows the rates of the
chosen country in that year as the UN data gives them: births, deaths and net migration per 1000 people
and births per 1000 people aged 15–49. The sliders only show values and cannot be moved; they are the
values the factors of "What if?" multiply. A chart shows the three rates from 1950 to 2100; a click
chooses the year. The engine computes the rates (age-group model with all factors 1, formulas in
[formulas/population_ages.md](formulas/population_ages.md#rates-of-the-year)); the page only shows
them. The year slider and the map share the year.

**Backtest.** Below "What if?" a button runs the backtest from 1990 ([backtest.md](backtest.md)) with
5, 10 or 20 calibration years (about one second) and a switch for each of its three formulas
(mortality, migration, fertility). The page shows the world population 1991–2023 of the
model, the UN estimate and the naive forecast, the key figures over all countries and the result for
the chosen country. The engine computes everything (`backtest`); the expert view shows the command.

**What if? (age-group model).** Three sliders (births, deaths, migration, each as a factor of the UN
data) run the age-group model ([formulas/population_ages.md](formulas/population_ages.md)) from 2024 to
2100 for all countries. The population chart adds the model line for the chosen country, the age chart
follows the factors from 2024, and a line gives the world population in 2100 against the UN
projection. All factors 1 equal the UN projection of every age group exactly. The expert view shows the
matching terminal command.

**What if? Schooling of young women.** Two sliders run `scenarios/education_population.toml`
([education.md](education.md)) from 2025 to 2100 for the 200 countries of the Wittgenstein Centre: the
education path (−1 stalled, 0 middle as the UN projection, +1 faster) and the share of the difference in
births between education levels that schooling causes (0–1). A line gives, for the chosen country, the share
of women aged 20–39 with upper secondary education in 2050 (and on the middle path), the change of the births
in 2050 and the people in 2100 against the middle path, and the world in 2100. The expert view shows the
terminal command; the source line names the Wittgenstein Centre.

**What if? Economy: capital, workers, skills, productivity.** Only in the build with profile `open` (pack
`wdi_gdp_2026`, `wdi_research_2026`). Four sliders run `scenarios/economy_research.toml` ([economy.md](economy.md),
[research.md](research.md)) from 2024 to 2050 for the 140 countries of the Penn World Table: the investment
(0.5–1.5 × that of 2014–2023), an extra growth of productivity (−2 to +2 % per year), the growth of skills (0–2 ×
that of 2014–2023) and the spending on research and development (0–2 × that of 2014–2023; at 1 the numbers of
`economy_growth.toml`). A line gives,
for the chosen country, the GDP per person in 2024 and 2050 with its growth per year, the straight line of
2014–2023 for comparison, how capital, workers, skills and productivity changed against 2023 and the R&D share; a second
line the GDP of the 140 countries. The expert view shows the terminal command; the source line names the
Penn World Table and the World Bank.

**What if? Health: child mortality and life expectancy.** Only in the build with profile `open` (packs
`wdi_gdp_2026`, `wdi_health_2026`). Two sliders run `scenarios/health_economy.toml` ([health.md](health.md)) from
2024 to 2050 for 133 countries: the spread of basic sanitation (0–5 × that of 2014–2023) and an extra growth of
productivity (−2 to +2 % per year). A line gives, for the chosen country, under-five mortality, life expectancy
and basic sanitation in 2024 and 2050; a second line the children who die before the age of five in 2024–2050
and the difference to the file values. The expert view shows the terminal command.

**What if? Poverty and a healthy diet.** Only in the build with profile `open` (packs `wdi_gdp_2026`,
`wb_pip_2026`). Three sliders run `scenarios/poverty_economy.toml` ([poverty.md](poverty.md)) from 2024 to 2050
for 122 countries: the spread of incomes (0.7–1.3 × that of 2023, same mean), the price of a healthy diet
(0.5–2 × that of 2021) and an extra growth of productivity (−2 to +2 % per year). A line gives, for the chosen
country, the share below $3.00 a day, the share who cannot afford a healthy diet, the average income and the
Gini index in 2024 and 2050; a second line the people of all 122 countries below $3.00 a day and without an
affordable healthy diet in 2050, and the difference to the file values. The expert view shows the terminal
command.

**What if? Public debt.** Only in the build with profile `open` (pack `imf_weo_fiscal_2026`). Four sliders run
`scenarios/finance_debt.toml` ([finance.md](finance.md)) from 2024 to 2050 for 129 countries: the primary
balance (−5 to +5 % of GDP against 2023), the interest rate (−3 to +5 percentage points), how strongly
governments save when the debt rises (0–10 % of GDP per 100 % of debt) and the extra growth of productivity
of the growth model. A line gives, for the chosen country, the debt in 2024 and 2050, the primary balance of
2024 and the balance that would keep the debt steady; a second line the debt of all 129 countries together
in % of their GDP and how many are above 100 %. The expert view shows the terminal command.

**What if? Sea level.** Only in the build with profile `open` (packs `wdi_coast_2026`, `wdi_gdp_2026`). Two
sliders run `scenarios/climate_sea_level.toml` ([sea_level.md](sea_level.md)) from 2025 to 2050 for 177
countries: the extra melt of the ice sheets (0–20 mm a year) and the extra change of CO₂ per dollar of the
climate model. A line gives, for the chosen country, the people living 5 metres or less above sea level in
2050; a second line the rise of the sea since 2024 and since 1993, its yearly rise and the warming in 2050, and
the people near sea level of all 177 countries. The expert view shows the terminal command.

**What if? Forests and species.** Only in the build with profile `open` (pack `wdi_forest_2026`). Two sliders
run `scenarios/forest_species.toml` ([forest.md](forest.md)) from 2024 to 2050 for 201 countries: the change
of the forest area (−1 to 2 × the yearly change of 2014–2023) and new forest planted (0–1 % of the land a
year). A line gives, for the chosen country, the forest in % of the land and the share of its forest species
at risk in the long run; a second line the forest of all 201 countries and how many have more than 5 % of
their forest species at risk. The expert view shows the terminal command.

**What if? Fish.** Only in the build with profile `open` (pack `wdi_fish_2026`). Two sliders run
`scenarios/fish_production.toml` ([fishery.md](fishery.md)) from 2025 to 2050 for 204 countries: the wild catch
(0–1.5 × the catch of 2024) and the growth of aquaculture (−1 to 3 × the yearly change of 2015–2024). A line
gives, for the chosen country, the fish produced per person, the wild catch and aquaculture and the share
farmed; a second line the fish of all 204 countries, the share farmed and the fish per person. The expert view
shows the terminal command.

**What if? Natural disasters.** Only in the build with profile `open` (packs `wdi_disaster_2026`,
`wdi_gdp_2026`, `wdi_coast_2026`). Three sliders run `scenarios/disaster_sea.toml` ([disasters.md](disasters.md),
[disaster_sea.md](disaster_sea.md)) from 2025 to 2050 for 177 countries: the share of the displacements avoided by
protection (0–90 %), the growth of the displacements per degree of warming (0–30 %) and the sea-level rise that
doubles coastal floods (5–50 cm). A line gives, for the chosen country, the expected displacements by disasters a
year, per 1000 people, from the warming and from the higher sea; a second line those of all 177 countries, the
sea-level rise and the warming. The expert view shows the terminal command.

**Coupled models.** Only in the build with profile `open`. At the end of the topics "Population", "Climate and
environment" and "Economy and society" one "What if?" part per coupled scenario, made by `web/coupled.js` from one
list: schooling of mothers and child health (`education_health`, [education_health.md](education_health.md)), towns
and household water (`urban_water`, [urban_water.md](urban_water.md)); forests and the climate (`forest_climate`,
[forest_climate.md](forest_climate.md)), meat and methane (`livestock_climate`, [livestock_climate.md](livestock_climate.md)),
research and CO₂ (`climate_research`, [research_efficiency.md](research_efficiency.md)); climate damage and the economy
(`climate_damage`, [climate_damage.md](climate_damage.md)), climate damage and public debt (`finance_climate`,
[finance_climate.md](finance_climate.md)), inequality and health (`poverty_health`, [poverty_health.md](poverty_health.md)).
Each has one or two sliders, key figures and a chart for the chosen country and a line about all its countries; the
damage of the warming is a choice of three views (none, DICE-2023, Howard and Sterner). A part runs the engine only
when it first comes into view. The expert view shows the terminal command.

**What if? Rule of law and war.** Only in the build with profile `open` (pack `wb_wgi_2026`). Two sliders run
`scenarios/governance_conflict.toml` ([governance.md](governance.md)) from 2025 to 2050 for 205 countries: the yearly
change of the rule-of-law score (−1 to 1 points) and the strength of the link between rule of law and war (0–1.5).
A line gives, for the chosen country, the score and the chance of a war year; a second line the expected war
years of all 205 countries and how many have a chance above 10 %. Both lines add the people abroad and the battle
deaths of the conflict model, which change with the chance. The expert view shows the terminal command.

**What if? Towns and cities.** Only in the build with profile `open` (pack `wdi_urban_2026`). One slider runs
`scenarios/urban_population.toml` ([urban.md](urban.md)) from 2025 to 2050 for 204 countries: the speed of
urbanization (0–3 × the urban-rural growth difference of 2015–2024). A line gives, for the chosen country, the
urban share in 2025 and 2050 and the urban and rural people in 2050; a second line the urban and rural people of
all 204 countries. The expert view shows the terminal command.

**What if? Wars and refugees.** Only in the build with profile `open` (pack `unhcr_displacement_2026`). Three
sliders run `scenarios/conflict_population.toml` ([conflict.md](conflict.md), [conflict_population.md](conflict_population.md)) from 2025 to 2050 for 237
countries: the wars of 2015–2024 (0–3 × as violent), the flight from the other countries (0–3 ×) and the returns
(0–5 × those of 2015–2024). A line gives, for the chosen country, the refugees and asylum-seekers from it and in
it in 2025 and 2050 with their share of its people, for a country with a war its battle deaths, and its people
in 2050 against flight and returns as in 2015–2024 (the UN projection); a second
line the people abroad of all countries in 2050, the difference to the file values and the battle deaths. The
expert view shows the terminal command.

### Whose water? Real countries in the water model
Only in the build with profile `open` (pack `wdi_water_sectors_2026`; [water_sectors.md](water_sectors.md)).
Above the rules a list chooses between the invented example and 166 countries. For a country the engine
reads its groups (agriculture, industry, households) and its water (`water_sectors_loaded`, same JSON as
`systemimundi water-sectors`); the page puts them over the scenario like any other change, so the run,
the comparison, the sensitivity analysis and the terminal command use them unchanged. The sliders start
at the country's values with ranges around them, the list of assumptions names the data, and a short
text gives the shares, the water stress, the year each was last reported (in red when 10 or more years old), a note that the model does not know falling groundwater, and the source. Changes made for one country are dropped when
another is chosen. `check.mjs` compares terminal and browser for four countries (values, run,
comparison, assumptions, sweep).

### Harvest: what the rule does to the cereals
Only in the build with profile `open`, and only for a country chosen under "Whose water?" that has
cereal and irrigation data (packs `fao_cereals_2025`, `fao_land_use_2026`; [water_harvest.md](water_harvest.md)).
Below the comparison of the rules the page runs `scenarios/water_harvest_egypt.toml` with the page's
water settings (groups, water, assumptions), the weather run and the rule written out, and the country
as the only region (`[regions] ids`). A chart shows the harvest of this run against the trend; a table
gives the harvest of every rule over the weather runs 1–100 (calculated 0.3 s after the last change,
about 0.7 s), with the current rule marked. The expert view shows the same run as a terminal command.
`check.mjs` compares terminal and browser for Egypt and India with the page's settings and the scenario
file under two rules.

### Food: cereals (real data)
Only in the build with profile `open`: the FAO pack `fao_cereals_2025` is for that profile only, and
without it the section stays hidden ([food.md](food.md)). Choose a country, the first simulated year
(1981, 1991 or 2001) and the number of years the model learns from (5, 10 or 20). The chart shows the
FAO harvest 1961–2024, the shaded years the model learns from, the model of the backtest up to 2023,
the naive forecast and the trends of 2014–2023 carried on to 2050. Below: the key figures of the
backtest over all 141 countries, the result for the chosen country, its harvest and cereals per person
in 2024 and 2050, and the limits. "The model as a file" shows the model exactly as written in
`scenarios/food_cereals_backtest.toml`, and it can be changed there: "Run this model" runs the backtest
with the typed model, the engine checks names and units as for any scenario file, and a mistake is shown
below the text with the element and the reason (the results of the last model that ran stay). With a
changed model the years to learn from are part of its text (the choice is switched off), and the trends
to 2050 stay those of the original model. "Download as scenario file" saves the whole scenario as run,
for `systemimundi backtest` in the terminal; "Back to the original" restores the file's model. The engine computes everything (`backtest` for the key figures,
`run` of the same scenario for the model line, `run` of `scenarios/food_population.toml` for 2050 –
with all factors 1 the same numbers as `scenarios/food_cereals.toml`); only the sum of the 141
countries in 2024 and 2050 is added on the page, left to right like `num::sum`. "What if fewer or more
people share the harvest?" has the three factors of the population model (births, deaths, migration);
the engine runs the coupled scenario again with them (about 40 ms) and the page compares people and
cereals per person in 2050 with the UN projection ([food_population.md](food_population.md)). The
expert view shows the commands; `check.mjs` compares terminal and browser for these settings.

### Is there enough to eat? (real data)
Only in the build with profile `open` (packs `fao_cereals_2025` and `fao_food_balances_2026`; without
them the section stays hidden). The page runs `scenarios/food_balance.toml` (about 40 ms) and shows,
for the chosen country, the food energy per person and day of all foods in 2024 and 2050, the part
from cereals, the share of the need and the cereals it buys or sells abroad. The chart has FAO's food
energy 2010–2024 from the pack, the model 2024–2050 and the need as a dotted line. Three sliders change
the scenario: cereal trade (`trade_factor`, 0–2), births (`birth_rate_factor` of the population model,
0.5–1.5) and the need (1800–2500 kcal); with a change the engine runs the scenario again, the chart adds
a line "with your changes" and the text gives the numbers of the file for comparison. Below: how many
countries and people are below the need in 2024 and 2050 (the page adds the people of these countries,
left to right) and their names, then the limits ([food_balance.md](food_balance.md)). The expert view
shows the command; `check.mjs` compares terminal and browser for the file's values, for no trade with
births × 1.2, and for a need of 2500 kcal. "Trade:" switches to the world market
(`scenarios/food_market.toml`, [food_market.md](food_market.md)): its sliders are the harvest everywhere
(0.5–1.5 × trend), the supply of the countries outside the set (0–2 ×), births and the need, and the
text adds the share of all import wishes the market meets; `check.mjs` compares three settings of it.
"World market with grain stocks" runs `scenarios/food_stocks.toml` ([grain_stocks.md](grain_stocks.md)) with
two more sliders: the stocks every country wants to keep (0–3 × 2023/24) and the working stocks (0–1). Both
market modes have a slider for the harvest in a bad year 2026 (0.5–1 × trend); the text then adds the
countries below the need in that year, and with stocks a line on the chosen country's stocks and those of
all countries. `check.mjs` compares three settings with stocks. "World market with a price" runs
`scenarios/food_prices.toml` ([food_prices.md](food_prices.md)) with the sliders of the world market and one
more, how strongly countries buy less when the price rises (0–2 × the estimates); a line gives the world price
in the first and last year and at its highest, the chosen country's elasticity and the share of its cereals it
gives up then. `check.mjs` compares three settings with the price. "World market, climate and price" runs
`scenarios/food_climate_market.toml` ([food_climate_market.md](food_climate_market.md)) with sliders for the
warming of 2050 (1.36–3.5 °C), the heat losses not made up (0–1.5) and a bad harvest in a chosen year
(2024–2050, 0.5–1 × trend); the line adds the warming and what the heat costs the chosen country and the world.
`check.mjs` compares three settings.

**Meat and feed** (pack `fao_meat_2026`, [livestock.md](livestock.md)): below the limits, two sliders run
`scenarios/food_livestock.toml` (127 countries, fixed trade): the change of diets (−5 to +2 % per year) and
the growth of income (0–2 ×). A line gives, for the chosen country, meat per person in 2024 and 2050, the feed
against 2014–2023 and the share of the need, and for all 127 countries the meat, the cereal feed and how many
are below the need, against the same countries with feed as a fixed share. The expert view shows the
command; `check.mjs` compares three settings.

Later addition (decided 4 Dec 2026): loading one's own data pack folder on the page, e.g. for data we
may not ship.

### Climate: how much CO₂ does a country emit? (real data)
Only in the build with profile `open` (pack `wdi_gdp_2026`; without it the section stays hidden). The page
runs `scenarios/climate_co2.toml` with the model file `models/co2_kaya.toml` and shows, for the chosen
country, CO₂ in 2025 and 2050, CO₂ per person, GDP per person and CO₂ per dollar (in grams). The chart has
the Global Carbon Budget's CO₂ of 1990–2025 from the pack and the model 2025–2050, as CO₂ of the country
(million t) or per person (t; the Budget's values divided by the UN population). Sliders change the
scenario: growth of GDP per person (`growth_factor`, 0–2) and an extra change of CO₂ per dollar
(`intensity_extra`, −10 to +5 % per year; the file holds the share, e.g. −0.03); a third one sets the
births of the engine's population model (`modules.population_ages.birth_rate_factor`, 0.5–1.5). With a change the
engine runs again, the chart adds a line "with your changes" and the text gives the world total of the
file for comparison. The world total is the sum of the 177 countries ([climate_co2.md](climate_co2.md)).
Below it, the warming of the world (`models/co2_warming.toml`): the CO₂ of the whole world in 2025 and
2050, the sum, the warming over 1850–1900, the CO₂ in the air (ppm, `models/co2_air.toml`) in 2050 and the share of the
year's CO₂ that stays in the air (or, when it falls, its highest year), the part of the warming that comes
from methane, nitrous oxide and F-gases with the world's methane in 2025 and 2050 (`models/co2_gases.toml`),
the world's SO₂ in 2025 and 2050 and the warming from its change (`models/co2_aerosols.toml`), and how much weaker the sinks are because of the warming. The country text adds its land use
(clearing minus regrowth, `models/co2_land_use.toml`) in 2025 and 2050, the world text that of all countries;
a slider sets its extra change (`land_use_change`, −20 to +5 % per year), one the extra change of methane
(`ch4_change`, −10 to +5 % per year), one the extra change of SO₂ (`so2_change`, −20 to +5 % per year;
less SO₂ warms), another the warming per 1000 Gt CO₂
(`tcre`, 0.27–0.63 °C, the file holds degrees per Gt), another how much the sinks weaken per degree
(`sink_weakening`, 0–25 %, the file holds the share). Then the harvest (`scenarios/food_climate.toml`,
[climate_harvest.md](climate_harvest.md)): cereals of 158 countries in 2050 with the warming and on the
trend; the text adds the loss of the chosen country; one more slider sets the share of the losses per degree that is
not made up (`heat_scale`, 0–150 %, the file holds the share) and
changes only this run, the other sliders change both runs. Then the water (`scenarios/water_climate.toml`,
[climate_water.md](climate_water.md)): how many of 152 countries have less renewable water in 2050 and how
many withdraw more than their renewable water in 2025 and 2050, in how many the withdrawal grows (with
people and GDP), and how many have drought years more
often and how many more than one year in three; for the chosen country its change of water and of
withdrawal, its water stress and its chance of a drought year; two more sliders set the yearly change of the water
needed per dollar and per person (`water_saving`, −3 to 0 % a year) and how strongly runoff follows rain
(`runoff_elasticity`, 1–3); they change only the water runs. Then the harvest with water and droughts (`scenarios/food_water_climate.toml`,
[climate_water_harvest.md](climate_water_harvest.md)): cereals of 140 countries in 2050 below the trend,
and how much of it the heat, the drought years and the missing irrigation water each cost alone (how many
countries lack irrigation water); for the chosen country its three losses; the sliders of the harvest and
water lines change it too. The expert view shows the commands. `check.mjs` compares terminal and browser for the
file's values, −3 % a year, half the growth from 2020, births × 0.8 with −1 % a year, the highest
TCRE with land use falling by 20 % a year, a sink rate of 0.018 with −8 % a year, the strongest weakening of the sinks from 1.0 °C, and methane falling by 10 % a year with nitrous oxide
rising by 5 % and the fossil GWP of methane, and SO₂ falling by 8 % a year with the strongest aerosol effect
and F-gases falling by 5 % a year; for the harvest the file's values and 150 % of the losses with a maize loss of 10 % and the highest
TCRE; for the water the file's values, the strongest runoff sensitivities with SO₂ falling by 10 % a year, severe droughts (threshold −1.5) with a spread of 1.2, slow water saving with more births and faster growth,
and the withdrawal of 2022; for the harvest with water and droughts the
file's values and ky 1.25 with 15 % drought loss, runoff elasticity 3 and SO₂ falling by 10 % a year.

A choice above the sliders switches to the model with energy (`scenarios/climate_energy.toml`,
`models/co2_kaya_energy.toml`, "With energy" in [climate_co2.md](climate_co2.md)): 175 countries, the
country text adds energy per person, energy per dollar (MJ) and CO₂ per unit of energy (t per TJ), the world
text adds the energy of 2025 and 2050 (EJ). The slider for CO₂ per dollar is replaced by two: an extra change
of energy per dollar (efficiency, `efficiency_extra`, −10 to +5 % per year) and of CO₂ per unit of energy
(cleaner energy, `carbon_extra`, −20 to +5 % per year). The harvest and its slider are hidden with this
model (the harvest runs with the three-factor model). Andorra and Tuvalu have no energy data; the text says
so. The run of this model is made the first time it is chosen.

## Publishing (GitHub Pages)

Address: **https://systemimundi.wins.software/** (`https://winsart.github.io/SystemiMundi/` redirects
there).

Custom domain setup (done 4 Dec 2026):
- DNS at Cloudflare: `CNAME systemimundi → winsart.github.io`, proxy status **DNS only** (grey cloud),
  so GitHub can check the domain and issue the HTTPS certificate. If the proxy is ever switched on,
  Cloudflare's SSL/TLS mode must be *Full* or *Full (strict)*, never *Flexible* (redirect loop).
- Repository Settings → Pages → Custom domain `systemimundi.wins.software`, *Enforce HTTPS* on.
- `wins.software` is a verified domain in the GitHub account, so no one else can take over its
  subdomains for their own Pages site.
- With deployment via GitHub Actions no `CNAME` file is needed in the repository.

`.github/workflows/pages.yml` publishes automatically:
- only after the CI workflow succeeded on `main`, and from exactly the commit CI tested – a version
  where browser and terminal differ is never published
- manual start: Actions tab → Pages → Run workflow

One-time setup (owner): repository Settings → Pages → Source: **GitHub Actions**.

Hosting by GitHub means GitHub sees the IP addresses of visitors. For
schools, the downloaded single file remains the option without any data transfer.

### Found by search engines (10 Dec 2026)

The topics of the page are addresses like `#/food`. Search engines treat everything after `#` as one
page, so `web/build.mjs` adds the following to the site (not to the offline file, which only gets the
title and description):
- **One page per topic:** `water/`, `population/`, `food/`, `climate/`, `economy/` and `conflict/`, each
  with `index.html`. It is the same page with its own title, description (`meta_<topic>` in
  `web/i18n.js`) and canonical address, and with that topic shown from the start. A small script at the
  top turns its address into the start page's (`food/` becomes `/#/food`) before anything is fetched.
  So the engine and the packs come from the same place, and links and the back button work as on the
  start page.
- **Texts in the HTML:** the texts of elements marked `data-i18n` and `data-i18n-html` are written into
  the HTML when the page is built. The page sets them again when it starts. This way search engines and
  tools that run no scripts can read them. Texts with `{placeholders}` are still left to the scripts.
- **Head:** `<meta name="description">`, `<link rel="canonical">`, Open Graph tags for shared links, and
  on the start page a schema.org `WebApplication` block (data only, browsers do not run it).
- **`sitemap.xml`** lists the start page and the topic pages, and **`robots.txt`** points to it.

The site is only listed once a search engine has found it. That is quickest when the owner adds the
domain in Google Search Console and Bing Webmaster Tools and submits
`https://systemimundi.wins.software/sitemap.xml` there.

### Tools for AI agents (WebMCP)

In browsers with WebMCP the page offers tools to the browser's AI assistant: list the scenarios, read
their assumptions, run them with changed assumptions, and show a topic ([webmcp.md](webmcp.md)).

## Still open in milestone 2
- Self-test in Safari (iPad) – needs an Apple device
- Listen through the page with a screen reader (NVDA on Windows); the structure check above does not
  replace it
- Teaching material: draft in [teaching/](teaching/README.md) – try it out in a class
