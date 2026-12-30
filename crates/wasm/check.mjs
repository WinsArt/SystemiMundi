// Checks the determinism promise "same seed, same result in the terminal and in the browser".
//
// Runs the WebAssembly build (in Node.js, which uses the same WebAssembly engine as Chrome) and the
// native command line tool on many cases and requires byte-identical JSON output. In addition, the
// WebAssembly build must reproduce the reference values of the JavaScript prototype bit for bit.
//
// Build first (see docs/web.md):
//   cargo build -p systemimundi-cli --release
//   cargo build -p systemimundi-wasm --target wasm32-unknown-unknown --release
//   wasm-bindgen --target nodejs --out-dir target/wasm-check target/wasm32-unknown-unknown/release/systemimundi_wasm.wasm
// Then:
//   node crates/wasm/check.mjs target/release/systemimundi target/wasm-check

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";

const [cliArg, pkgArg] = process.argv.slice(2);
if (!cliArg || !pkgArg) {
  console.error("usage: node crates/wasm/check.mjs <path to systemimundi cli> <wasm-bindgen nodejs output dir>");
  process.exit(2);
}
const root = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, "$1")), "../..");
const cli = path.resolve(cliArg);
const wasm = createRequire(import.meta.url)(path.resolve(pkgArg, "systemimundi_wasm.js"));

const scenarioFile = path.join(root, "scenarios/water_reference.toml");
const scenarioText = readFileSync(scenarioFile, "utf8");

let checks = 0;
let failures = 0;

function cliOutput(args) {
  // The CLI ends its output with exactly one newline (println).
  return execFileSync(cli, args, { encoding: "utf8", maxBuffer: 1 << 28 }).replace(/\n$/, "");
}

function expectSame(label, native, browser) {
  checks++;
  if (native === browser) return;
  failures++;
  let i = 0;
  while (i < native.length && native[i] === browser[i]) i++;
  console.error(`DIFFERENT: ${label} (first difference at character ${i})`);
  console.error(`  terminal: ${JSON.stringify(native.slice(Math.max(0, i - 40), i + 40))}`);
  console.error(`  browser:  ${JSON.stringify(browser.slice(Math.max(0, i - 40), i + 40))}`);
}

// Turns ["seed=3", "modules.water_allocation.rule=\"veto\""] into a TOML override text.
// Only used for the simple keys in this file: top-level keys and one table path per key.
function overridesToml(sets) {
  const tables = new Map();
  for (const s of sets) {
    const [key, value] = s.split(/=(.*)/s);
    const parts = key.split(".");
    const table = parts.slice(0, -1).join(".");
    if (!tables.has(table)) tables.set(table, []);
    tables.get(table).push(`${parts.at(-1)} = ${value}`);
  }
  let text = (tables.get("") || []).join("\n") + "\n";
  for (const [table, lines] of tables) if (table) text += `[${table}]\n${lines.join("\n")}\n`;
  return text;
}

function setArgs(sets) {
  return sets.flatMap((s) => ["--set", s]);
}

// 1. Full runs: every rule, many seeds.
const rules = ["majority", "veto", "lottery", "council"];
for (let seed = 1; seed <= 25; seed++) {
  for (const rule of rules) {
    const sets = [`seed=${seed}`, `modules.water_allocation.rule="${rule}"`];
    expectSame(
      `run seed ${seed} ${rule}`,
      cliOutput(["run", "--scenario", scenarioFile, "--format", "json", ...setArgs(sets)]),
      wasm.run(scenarioText, overridesToml(sets)),
    );
  }
}

// 2. Changed assumptions (what the expert view does), including edge values.
const variants = [
  ["modules.water_allocation.params.mean=60"],
  ["modules.water_allocation.params.drought=60", "modules.water_allocation.params.drought_factor=0.35"],
  ["modules.water_allocation.params.spread=0", "modules.water_allocation.params.voice=0"],
  ["modules.water_allocation.params.veto_at=95", "modules.water_allocation.params.veto_loss=50"],
  ["modules.water_allocation.params.base=0", "modules.water_allocation.params.council_loss=0"],
  ["modules.water_allocation.params.base=100", "years=80", "seed=123456789"],
];
for (const sets of variants) {
  for (const rule of rules) {
    const all = [...sets, `modules.water_allocation.rule="${rule}"`];
    expectSame(
      `run ${all.join(" ")}`,
      cliOutput(["run", "--scenario", scenarioFile, "--format", "json", ...setArgs(all)]),
      wasm.run(scenarioText, overridesToml(all)),
    );
  }
  expectSame(
    `compare ${sets.join(" ")}`,
    cliOutput(["compare", "--scenario", scenarioFile, "--runs", "100", "--format", "json", ...setArgs(sets)]),
    wasm.compare_water(scenarioText, overridesToml(sets), 100),
  );
  expectSame(
    `assumptions ${sets.join(" ")}`,
    cliOutput(["assumptions", "--scenario", scenarioFile, "--format", "json", ...setArgs(sets)]),
    wasm.assumptions(scenarioText, overridesToml(sets)),
  );
}

// 3. Sensitivity sweeps: every metric, several parameters (incl. an integer one), with overrides.
const sweeps = [
  ["mean", "peace", 11, 60, "0.1", []],
  ["council_loss", "worst", 6, 40, "0.1", []],
  ["split_years", "lost", 7, 30, "0", []],
  ["drought", "peace", 5, 25, "0.5", ["modules.water_allocation.params.mean=70", "years=40"]],
];
for (const [param, metric, steps, runs, tie, sets] of sweeps) {
  expectSame(
    `sweep ${param} ${metric} ${sets.join(" ")}`,
    cliOutput([
      "sweep", "--scenario", scenarioFile, "--param", param, "--metric", metric, "--steps", String(steps),
      "--runs", String(runs), "--tie", tie, "--format", "json", ...setArgs(sets),
    ]),
    wasm.sweep_water(scenarioText, overridesToml(sets), param, steps, runs, metric, Number(tie)),
  );
}

// 4. Reference values of the JavaScript prototype (reference/referenz.json), bit for bit.
// The prototype labels rules in German; labels are translated, numbers must match exactly.
const ENGLISH = { Mehrheit: "Majority", Veto: "Veto", Los: "Lottery", Nutzerrat: "Council" };
const reference = JSON.parse(readFileSync(path.join(root, "reference/referenz.json"), "utf8"));
const rows = JSON.parse(wasm.compare_water(scenarioText, "", 500));
for (const [i, expected] of reference.compare500.entries()) {
  for (const key of ["rule", "name", "peace", "worst", "lost"]) {
    checks++;
    // Object.is compares numbers exactly (JSON numbers are parsed to the nearest f64).
    const want = key === "name" ? ENGLISH[expected.name] : expected[key];
    if (!Object.is(want, rows[i][key])) {
      failures++;
      console.error(`DIFFERENT: referenz.json compare500[${i}].${key}: ${want} vs ${rows[i][key]}`);
    }
  }
}

// 5. Data packs: the page gets the files of data/ built in (web/packs.mjs); the CLI reads data/.
// Population of all countries 1950-2100, and shorter runs.
const { readPacks, readModels } = await import(pathToFileURL(path.join(root, "web/packs.mjs")).href);
// The command line reads packs and model files from these folders, the browser gets their texts.
const folders = ["--data", path.join(root, "data"), "--models", path.join(root, "models")];
wasm.load_models(JSON.stringify(readModels(path.join(root, "models"))));
const packs = JSON.stringify(readPacks(path.join(root, "data")));
// The page loads the packs once (load_packs) and then calls the *_loaded functions; every run below
// is checked both ways: packs passed as text, and packs loaded once.
wasm.load_packs(packs);
// Compares the CLI output with the wasm result for packs as text and for loaded packs.
function expectSameBoth(label, cli, withText, loaded) {
  expectSame(label, cli, withText());
  expectSame(`${label} (loaded packs)`, cli, loaded());
}
const popFile = path.join(root, "scenarios/population_un_wpp.toml");
const popText = readFileSync(popFile, "utf8");
for (const sets of [[], ["start_year=1950", "years=151"], ["start_year=2000", "years=5"]]) {
  expectSameBoth(
    `run with data ${sets.join(" ")}`,
    cliOutput([...folders, "run", "--scenario", popFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(popText, overridesToml(sets), packs),
    () => wasm.run_loaded(popText, overridesToml(sets)),
  );
}

// Population model: replay of the UN data and "what if" factors as the page sets them.
const modelFile = path.join(root, "scenarios/population_model.toml");
const modelText = readFileSync(modelFile, "utf8");
const factors = (b, d, m) => [
  `modules.population.birth_rate_factor=${b}`,
  `modules.population.death_rate_factor=${d}`,
  `modules.population.migration_factor=${m}`,
];
for (const sets of [
  [],
  ["start_year=2024", "years=77", ...factors(0.8, 1, 1)],
  ["start_year=2024", "years=77", ...factors(1.35, 0.55, 0)],
  ["start_year=1990", "years=20", ...factors(0.5, 1.5, 2)],
]) {
  expectSameBoth(
    `population model ${sets.join(" ")}`,
    cliOutput([...folders, "run", "--scenario", modelFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(modelText, overridesToml(sets), packs),
    () => wasm.run_loaded(modelText, overridesToml(sets)),
  );
}

// The same population model written as a model file (docs/model_files.md), with the same factors.
const fileModelFile = path.join(root, "scenarios/population_file_model.toml");
const fileModelText = readFileSync(fileModelFile, "utf8");
const fileFactors = (b, d, m) => [
  `modules.stock_flow.population.constants.birth_rate_factor.value=${b}`,
  `modules.stock_flow.population.constants.death_rate_factor.value=${d}`,
  `modules.stock_flow.population.constants.migration_factor.value=${m}`,
];
for (const sets of [
  [],
  ["start_year=2024", "years=77", ...fileFactors(0.8, 1, 1)],
  ["start_year=1990", "years=20", ...fileFactors(0.5, 1.5, 2)],
]) {
  expectSameBoth(
    `population model file ${sets.join(" ")}`,
    cliOutput([...folders, "run", "--scenario", fileModelFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(fileModelText, overridesToml(sets), packs),
    () => wasm.run_loaded(fileModelText, overridesToml(sets)),
  );
}

// Age-group model: UN replay of all groups 1950-2100 and the page's "what if" runs from 2024.
const agesFile = path.join(root, "scenarios/population_ages.toml");
const agesText = readFileSync(agesFile, "utf8");
const ageFactors = (b, d, m) => [
  `modules.population_ages.birth_rate_factor=${b}`,
  `modules.population_ages.death_rate_factor=${d}`,
  `modules.population_ages.migration_factor=${m}`,
];
for (const sets of [
  [],
  ["start_year=2024", "years=77", ...ageFactors(0.8, 1, 1)],
  ["start_year=2024", "years=77", ...ageFactors(1.35, 0.55, 0)],
  ["start_year=1990", "years=20", ...ageFactors(0.5, 1.5, 2)],
]) {
  expectSameBoth(
    `age-group model ${sets.join(" ")}`,
    cliOutput([...folders, "run", "--scenario", agesFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(agesText, overridesToml(sets), packs),
    () => wasm.run_loaded(agesText, overridesToml(sets)),
  );
}

// Backtest of the age-group model from 1990, as the page runs it (docs/backtest.md).
const backtestFile = path.join(root, "scenarios/population_backtest.toml");
const backtestText = readFileSync(backtestFile, "utf8");
for (const sets of [
  [],
  ["modules.population_ages.calibration_years=5"],
  ["modules.population_ages.calibration_years=20"],
  ["modules.population_ages.calibration_years=10", ...ageFactors(0.9, 1.1, 0)],
  ['modules.population_ages.mortality="fixed"', 'modules.population_ages.migration="rate"', 'modules.population_ages.fertility="fixed"'],
  ['modules.population_ages.mortality="trend"', "start_year=2001", "years=23"],
  ['modules.population_ages.fertility="fixed"', "start_year=1981", "years=43"],
]) {
  expectSameBoth(
    `backtest ${sets.join(" ")}`,
    cliOutput([...folders, "backtest", "--scenario", backtestFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.backtest(backtestText, overridesToml(sets), packs),
    () => wasm.backtest_loaded(backtestText, overridesToml(sets)),
  );
}

// Tables and map sums the page reads with the loaded packs equal the ones from packs as text.
for (const [label, withText, loaded] of [
  ["countries", () => wasm.data_table(packs, "countries", "regions.csv"), () => wasm.data_table_loaded("countries", "regions.csv")],
  ["historical states", () => wasm.historical_states(packs), () => wasm.historical_states_loaded()],
  [
    "historical sums 1995",
    () => wasm.historical_sums(packs, 1995, '["RUS","UKR","DEU"]', "[3,2,1]"),
    () => wasm.historical_sums_loaded(1995, '["RUS","UKR","DEU"]', "[3,2,1]"),
  ],
  [
    "borders sums 1980",
    () => wasm.borders_sums(packs, 1980, '["RUS","UKR","DEU"]', "[3,2,1]"),
    () => wasm.borders_sums_loaded(1980, '["RUS","UKR","DEU"]', "[3,2,1]"),
  ],
]) {
  expectSame(`${label} (loaded packs)`, withText(), loaded());
}

// Cereals as a model file with FAOSTAT data (docs/food.md): backtest and forecast.
const cerealsFile = path.join(root, "scenarios/food_cereals_backtest.toml");
const cerealsText = readFileSync(cerealsFile, "utf8");
for (const sets of [[], ["start_year=2001", "years=23"], ["start_year=1981", "years=43"]]) {
  expectSameBoth(
    `cereal backtest ${sets.join(" ")}`,
    cliOutput([...folders, "backtest", "--scenario", cerealsFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.backtest(cerealsText, overridesToml(sets), packs),
    () => wasm.backtest_loaded(cerealsText, overridesToml(sets)),
  );
}
// The web page also runs the backtest scenario as a plain run (model line of a country) and changes the
// calibration years of the three learned elements (web/food.js, foodSets).
const learnedYears = (k) =>
  ["area", "yield_start", "yield_gain"].map((e) => `modules.stock_flow.cereals.learned.${e}.years=${k}`);
for (const sets of [[], ["start_year=1981", "years=43", ...learnedYears(20)], ["start_year=2001", "years=23", ...learnedYears(5)]]) {
  if (sets.length) {
    expectSameBoth(
      `cereal backtest ${sets.join(" ")}`,
      cliOutput([...folders, "backtest", "--scenario", cerealsFile, "--format", "json", ...setArgs(sets)]),
      () => wasm.backtest(cerealsText, overridesToml(sets), packs),
      () => wasm.backtest_loaded(cerealsText, overridesToml(sets)),
    );
  }
  expectSameBoth(
    `cereal backtest scenario as a run ${sets.join(" ")}`,
    cliOutput([...folders, "run", "--scenario", cerealsFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(cerealsText, overridesToml(sets), packs),
    () => wasm.run_loaded(cerealsText, overridesToml(sets)),
  );
}
// A model changed on the web page ("The model as a file") is a scenario text like any other: the page
// runs it, the terminal runs the downloaded file. Example: the area on its trend line.
const editedText = cerealsText.replace('method = "mean"', 'method = "trend_end"');
if (editedText === cerealsText) throw new Error("check.mjs: the cereal model changed; adjust the edited example");
mkdirSync(path.join(root, "target"), { recursive: true });
const editedFile = path.join(root, "target", "check_my_cereals_backtest.toml");
writeFileSync(editedFile, editedText);
expectSameBoth(
  "cereal backtest with a changed model",
  cliOutput([...folders, "backtest", "--scenario", editedFile, "--format", "json"]),
  () => wasm.backtest(editedText, "", packs),
  () => wasm.backtest_loaded(editedText, ""),
);
const forecastFile = path.join(root, "scenarios/food_cereals.toml");
const forecastText = readFileSync(forecastFile, "utf8");
expectSameBoth(
  "cereal forecast to 2050",
  cliOutput([...folders, "run", "--scenario", forecastFile, "--format", "json"]),
  () => wasm.run_with_data(forecastText, "", packs),
  () => wasm.run_loaded(forecastText, ""),
);
// Cereals per person with the engine's population model (docs/food_population.md), as the page runs it.
const foodPopFile = path.join(root, "scenarios/food_population.toml");
const foodPopText = readFileSync(foodPopFile, "utf8");
for (const sets of [[], ["modules.population_ages.birth_rate_factor=0.8", "modules.population_ages.migration_factor=0"]]) {
  expectSameBoth(
    `cereals per person with the population model ${sets.join(" ") || "(factors 1)"}`,
    cliOutput([...folders, "run", "--scenario", foodPopFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(foodPopText, overridesToml(sets), packs),
    () => wasm.run_loaded(foodPopText, overridesToml(sets)),
  );
}
// Food balance: supply, use and food energy per person (docs/food_balance.md), also without trade.
const balanceFile = path.join(root, "scenarios/food_balance.toml");
const balanceText = readFileSync(balanceFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.trade_factor.value=0", "modules.population_ages.birth_rate_factor=1.2"],
  ["modules.stock_flow.cereals.constants.need.value=2500"],
]) {
  expectSameBoth(
    `food balance ${sets.join(" ") || "(factors 1)"}`,
    cliOutput([...folders, "run", "--scenario", balanceFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(balanceText, overridesToml(sets), packs),
    () => wasm.run_loaded(balanceText, overridesToml(sets)),
  );
}

// Food balance with a world market (docs/food_market.md): sums over all countries with total(...).
const marketFile = path.join(root, "scenarios/food_market.toml");
const marketText = readFileSync(marketFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.harvest_factor.value=0.9", "modules.stock_flow.cereals.constants.rest_of_world_factor.value=0"],
  ["modules.population_ages.birth_rate_factor=1.2", "modules.stock_flow.cereals.constants.need.value=1800"],
]) {
  expectSameBoth(
    `food market ${sets.join(" ") || "(factors 1)"}`,
    cliOutput([...folders, "run", "--scenario", marketFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(marketText, overridesToml(sets), packs),
    () => wasm.run_loaded(marketText, overridesToml(sets)),
  );
}
// A world price of cereals (docs/food_prices.md): elasticities from income, with a second source for gaps.
const pricesFile = path.join(root, "scenarios/food_prices.toml");
const pricesText = readFileSync(pricesFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.harvest_factor.value=0.9"],
  ["modules.stock_flow.cereals.constants.harvest_factor.value=0.8", "modules.stock_flow.cereals.constants.price_response.value=0.5"],
]) {
  expectSameBoth(
    `food prices ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", pricesFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(pricesText, overridesToml(sets), packs),
    () => wasm.run_loaded(pricesText, overridesToml(sets)),
  );
}
// Climate in the world market (docs/food_climate_market.md): heat losses on a warming path, with the price.
const climateMarketFile = path.join(root, "scenarios/food_climate_market.toml");
const climateMarketText = readFileSync(climateMarketFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.warming_2050.value=3", "modules.stock_flow.cereals.constants.shock_factor.value=0.8"],
  ["modules.stock_flow.cereals.constants.heat_scale.value=0.5", "modules.stock_flow.cereals.constants.harvest_factor.value=0.9"],
]) {
  expectSameBoth(
    `climate market ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", climateMarketFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(climateMarketText, overridesToml(sets), packs),
    () => wasm.run_loaded(climateMarketText, overridesToml(sets)),
  );
}
// The assumptions of a scenario that reads data (assumptions_loaded, used by the WebMCP tools, docs/webmcp.md).
for (const sets of [[], ["modules.stock_flow.cereals.constants.warming_2050.value=3"]]) {
  expectSame(
    `climate market assumptions ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "assumptions", "--scenario", climateMarketFile, "--format", "json", ...setArgs(sets)]),
    wasm.assumptions_loaded(climateMarketText, overridesToml(sets)),
  );
}
// Grain stocks as a buffer (docs/grain_stocks.md): a bad year with and without stocks.
const stocksFile = path.join(root, "scenarios/food_stocks.toml");
const stocksText = readFileSync(stocksFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.shock_factor.value=0.8", "modules.stock_flow.cereals.constants.floor_share.value=0.2"],
  ["modules.stock_flow.cereals.constants.shock_factor.value=0.9", "modules.stock_flow.cereals.constants.target_factor.value=2"],
]) {
  expectSameBoth(
    `grain stocks ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", stocksFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(stocksText, overridesToml(sets), packs),
    () => wasm.run_loaded(stocksText, overridesToml(sets)),
  );
}

// CO2 with the Kaya identity, the warming and the CO2 in the air from it (docs/climate_co2.md): forecast with "what if" factors, and the backtests.
const co2File = path.join(root, "scenarios/climate_co2.toml");
const co2Text = readFileSync(co2File, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.co2.constants.intensity_extra.value=-0.03"],
  ["modules.stock_flow.co2.constants.growth_factor.value=0.5", "start_year=2020", "years=31"],
  ["modules.population_ages.birth_rate_factor=0.8", "modules.stock_flow.co2.constants.intensity_extra.value=-0.01"],
  ["modules.stock_flow.co2.constants.tcre.value=0.00063", "modules.stock_flow.co2.constants.land_use_change.value=-0.2"],
  ["modules.stock_flow.co2.constants.sink_rate.value=0.018", "modules.stock_flow.co2.constants.intensity_extra.value=-0.08"],
  ["modules.stock_flow.co2.constants.sink_weakening.value=0.25", "modules.stock_flow.co2.constants.warming_sinks.value=1.0"],
  ["modules.stock_flow.co2.constants.ch4_change.value=-0.1", "modules.stock_flow.co2.constants.n2o_change.value=0.05", "modules.stock_flow.co2.constants.gwp_ch4.value=29.8"],
  ["modules.stock_flow.co2.constants.so2_change.value=-0.08", "modules.stock_flow.co2.constants.aerosol_erf.value=-2.0", "modules.stock_flow.co2.constants.fgases_change.value=-0.05"],
]) {
  expectSameBoth(
    `co2 forecast ${sets.join(" ") || "(factors as learned)"}`,
    cliOutput([...folders, "run", "--scenario", co2File, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(co2Text, overridesToml(sets), packs),
    () => wasm.run_loaded(co2Text, overridesToml(sets)),
  );
}
// CO2 with the Kaya identity including energy (docs/climate_co2.md, "With energy"): forecast and backtest.
const energyFile = path.join(root, "scenarios/climate_energy.toml");
const energyText = readFileSync(energyFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.co2.constants.carbon_extra.value=-0.03", "modules.stock_flow.co2.constants.efficiency_extra.value=-0.02"],
]) {
  expectSameBoth(
    `co2 with energy ${sets.join(" ") || "(factors as learned)"}`,
    cliOutput([...folders, "run", "--scenario", energyFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(energyText, overridesToml(sets), packs),
    () => wasm.run_loaded(energyText, overridesToml(sets)),
  );
}
const energyBacktestFile = path.join(root, "scenarios/climate_energy_backtest.toml");
const energyBacktestText = readFileSync(energyBacktestFile, "utf8");
expectSameBoth(
  "co2 with energy backtest",
  cliOutput([...folders, "backtest", "--scenario", energyBacktestFile, "--format", "json"]),
  () => wasm.backtest(energyBacktestText, "", packs),
  () => wasm.backtest_loaded(energyBacktestText, ""),
);

// Climate and harvest coupled (docs/climate_harvest.md): warming lowers the cereal yield.
const climateHarvestFile = path.join(root, "scenarios/food_climate.toml");
const climateHarvestText = readFileSync(climateHarvestFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.heat_scale.value=1.5", "modules.stock_flow.cereals.constants.maize_loss.value=0.1", "modules.stock_flow.co2.constants.tcre.value=0.00063"],
]) {
  expectSameBoth(
    `climate and harvest ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", climateHarvestFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(climateHarvestText, overridesToml(sets), packs),
    () => wasm.run_loaded(climateHarvestText, overridesToml(sets)),
  );
}
// Climate and water coupled (docs/climate_water.md): warming changes the renewable water, the water stress
// and the chance of a drought year.
const climateWaterFile = path.join(root, "scenarios/water_climate.toml");
const climateWaterText = readFileSync(climateWaterFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.freshwater.constants.runoff_elasticity.value=3", "modules.stock_flow.freshwater.constants.runoff_heat.value=-0.06", "modules.stock_flow.co2.constants.so2_change.value=-0.1"],
  ["modules.stock_flow.freshwater.constants.drought_threshold.value=-1.5", "modules.stock_flow.freshwater.constants.spei_spread.value=1.2"],
  ["modules.stock_flow.freshwater.constants.water_saving.value=-0.003", "modules.population_ages.birth_rate_factor=1.2", "modules.stock_flow.co2.constants.growth_factor.value=1.5"],
  ["modules.stock_flow.freshwater.constants.withdrawal_growth.value=0"],
]) {
  expectSameBoth(
    `climate and water ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", climateWaterFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(climateWaterText, overridesToml(sets), packs),
    () => wasm.run_loaded(climateWaterText, overridesToml(sets)),
  );
}
// Education and population (docs/education.md): the schooling of young women changes the births.
const educationFile = path.join(root, "scenarios/education_population.toml");
const educationText = readFileSync(educationFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.education.constants.education_path.value=1"],
  ["modules.stock_flow.education.constants.education_path.value=-0.5", "modules.stock_flow.education.constants.causal_share.value=1", "modules.population_ages.death_rate_factor=0.9"],
]) {
  expectSameBoth(
    `education ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", educationFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(educationText, overridesToml(sets), packs),
    () => wasm.run_loaded(educationText, overridesToml(sets)),
  );
}
// Meat and feed (docs/livestock.md): income raises meat per person, the feed competes with food.
const livestockFile = path.join(root, "scenarios/food_livestock.toml");
const livestockText = readFileSync(livestockFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.livestock.constants.diet_change.value=-0.02"],
  ["modules.stock_flow.livestock.constants.growth_factor.value=1.5", "modules.population_ages.birth_rate_factor=0.8", "modules.stock_flow.cereals.constants.trade_factor.value=0.5"],
]) {
  expectSameBoth(
    `meat and feed ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", livestockFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(livestockText, overridesToml(sets), packs),
    () => wasm.run_loaded(livestockText, overridesToml(sets)),
  );
}
// Economy (docs/economy.md): GDP from capital, workers, skills and productivity; and its backtest.
const economyFile = path.join(root, "scenarios/economy_growth.toml");
const economyText = readFileSync(economyFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.economy.constants.investment_factor.value=1.2", "modules.stock_flow.economy.constants.tfp_extra.value=0.005"],
  ["modules.stock_flow.economy.constants.skill_factor.value=0", "modules.population_ages.birth_rate_factor=0.8"],
]) {
  expectSameBoth(
    `economy ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", economyFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(economyText, overridesToml(sets), packs),
    () => wasm.run_loaded(economyText, overridesToml(sets)),
  );
}
// Research and productivity (docs/research.md): extra R&D raises productivity at home and elsewhere.
const researchFile = path.join(root, "scenarios/economy_research.toml");
const researchText = readFileSync(researchFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.economy.constants.rd_factor.value=1.5"],
  ["modules.stock_flow.economy.constants.rd_factor.value=0.5", "modules.stock_flow.economy.constants.spill_return.value=0", "modules.stock_flow.economy.constants.investment_factor.value=1.1"],
]) {
  expectSameBoth(
    `research ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", researchFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(researchText, overridesToml(sets), packs),
    () => wasm.run_loaded(researchText, overridesToml(sets)),
  );
}
// Health (docs/health.md): child mortality and life expectancy with income and sanitation.
const healthFile = path.join(root, "scenarios/health_economy.toml");
const healthText = readFileSync(healthFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.health.constants.sanitation_factor.value=3", "modules.stock_flow.economy.constants.tfp_extra.value=0.005"],
  ["modules.stock_flow.health.constants.sanitation_factor.value=0", "modules.population_ages.birth_rate_factor=0.8"],
]) {
  expectSameBoth(
    `health ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", healthFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(healthText, overridesToml(sets), packs),
    () => wasm.run_loaded(healthText, overridesToml(sets)),
  );
}
// Poverty (docs/poverty.md): incomes, extreme poverty and the affordability of a healthy diet.
const povertyFile = path.join(root, "scenarios/poverty_economy.toml");
const povertyText = readFileSync(povertyFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.poverty.constants.spread_factor.value=0.9", "modules.stock_flow.economy.constants.tfp_extra.value=0.005"],
  ["modules.stock_flow.poverty.constants.food_price_factor.value=1.3", "modules.population_ages.birth_rate_factor=0.8"],
]) {
  expectSameBoth(
    `poverty ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", povertyFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(povertyText, overridesToml(sets), packs),
    () => wasm.run_loaded(povertyText, overridesToml(sets)),
  );
}
// Conflicts and displacement (docs/conflict.md): refugees and asylum-seekers by country.
const conflictFile = path.join(root, "scenarios/conflict_displacement.toml");
const conflictText = readFileSync(conflictFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.conflict.constants.war_factor.value=0", "modules.stock_flow.conflict.constants.return_factor.value=2"],
  ["modules.stock_flow.conflict.constants.other_factor.value=2.5", "modules.population_ages.birth_rate_factor=0.8"],
]) {
  expectSameBoth(
    `conflict ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", conflictFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(conflictText, overridesToml(sets), packs),
    () => wasm.run_loaded(conflictText, overridesToml(sets)),
  );
}
const economyBacktestFile = path.join(root, "scenarios/economy_backtest.toml");
const economyBacktestText = readFileSync(economyBacktestFile, "utf8");
expectSameBoth(
  "economy backtest",
  cliOutput([...folders, "backtest", "--scenario", economyBacktestFile, "--format", "json"]),
  () => wasm.backtest(economyBacktestText, "", packs),
  () => wasm.backtest_loaded(economyBacktestText, ""),
);
// Urbanization (docs/urban.md): urban share with the urban-rural growth difference, and its backtest.
const urbanFile = path.join(root, "scenarios/urban_population.toml");
const urbanText = readFileSync(urbanFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.urban.constants.speed_factor.value=2", "modules.population_ages.birth_rate_factor=0.8"],
]) {
  expectSameBoth(
    `urban ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", urbanFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(urbanText, overridesToml(sets), packs),
    () => wasm.run_loaded(urbanText, overridesToml(sets)),
  );
}
const urbanBacktestFile = path.join(root, "scenarios/urban_backtest.toml");
const urbanBacktestText = readFileSync(urbanBacktestFile, "utf8");
expectSameBoth(
  "urban backtest",
  cliOutput([...folders, "backtest", "--scenario", urbanBacktestFile, "--format", "json"]),
  () => wasm.backtest(urbanBacktestText, "", packs),
  () => wasm.backtest_loaded(urbanBacktestText, ""),
);
// Public finances (docs/finance.md): public debt with the growth model, and its backtest.
const financeFile = path.join(root, "scenarios/finance_debt.toml");
const financeText = readFileSync(financeFile, "utf8");
for (const sets of [
  [],
  [
    "modules.stock_flow.finance.constants.primary_extra.value=0.01",
    "modules.stock_flow.finance.constants.rate_extra.value=0.005",
    "modules.stock_flow.finance.constants.reaction.value=0.04",
    "modules.stock_flow.economy.constants.tfp_extra.value=-0.005",
  ],
]) {
  expectSameBoth(
    `finance ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", financeFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(financeText, overridesToml(sets), packs),
    () => wasm.run_loaded(financeText, overridesToml(sets)),
  );
}
const financeBacktestFile = path.join(root, "scenarios/finance_backtest.toml");
const financeBacktestText = readFileSync(financeBacktestFile, "utf8");
expectSameBoth(
  "finance backtest",
  cliOutput([...folders, "backtest", "--scenario", financeBacktestFile, "--format", "json"]),
  () => wasm.backtest(financeBacktestText, "", packs),
  () => wasm.backtest_loaded(financeBacktestText, ""),
);
// Forests and biodiversity (docs/forest.md): forest area and species at risk, and the backtest.
const forestFile = path.join(root, "scenarios/forest_species.toml");
const forestText = readFileSync(forestFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.forest.constants.change_factor.value=-0.5", "modules.stock_flow.forest.constants.planting.value=0.003"],
]) {
  expectSameBoth(
    `forest ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", forestFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(forestText, overridesToml(sets), packs),
    () => wasm.run_loaded(forestText, overridesToml(sets)),
  );
}
const forestBacktestFile = path.join(root, "scenarios/forest_backtest.toml");
const forestBacktestText = readFileSync(forestBacktestFile, "utf8");
expectSameBoth(
  "forest backtest",
  cliOutput([...folders, "backtest", "--scenario", forestBacktestFile, "--format", "json"]),
  () => wasm.backtest(forestBacktestText, "", packs),
  () => wasm.backtest_loaded(forestBacktestText, ""),
);
// Fisheries and aquaculture (docs/fishery.md): wild catch, aquaculture and fish per person, and the backtest.
const fishFile = path.join(root, "scenarios/fish_production.toml");
const fishText = readFileSync(fishFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.fish.constants.catch_factor.value=0.7", "modules.stock_flow.fish.constants.farm_factor.value=-0.5"],
]) {
  expectSameBoth(
    `fish ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", fishFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(fishText, overridesToml(sets), packs),
    () => wasm.run_loaded(fishText, overridesToml(sets)),
  );
}
const fishBacktestFile = path.join(root, "scenarios/fish_backtest.toml");
const fishBacktestText = readFileSync(fishBacktestFile, "utf8");
expectSameBoth(
  "fish backtest",
  cliOutput([...folders, "backtest", "--scenario", fishBacktestFile, "--format", "json"]),
  () => wasm.backtest(fishBacktestText, "", packs),
  () => wasm.backtest_loaded(fishBacktestText, ""),
);
// Natural disasters (docs/disasters.md): expected displacements with people, protection and warming, and the
// backtest.
const disasterFile = path.join(root, "scenarios/disaster_climate.toml");
const disasterText = readFileSync(disasterFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.disaster.constants.protection.value=0.4", "modules.stock_flow.disaster.constants.weather_per_kelvin.value=0.2"],
]) {
  expectSameBoth(
    `disaster ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", disasterFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(disasterText, overridesToml(sets), packs),
    () => wasm.run_loaded(disasterText, overridesToml(sets)),
  );
}
const disasterBacktestFile = path.join(root, "scenarios/disaster_backtest.toml");
const disasterBacktestText = readFileSync(disasterBacktestFile, "utf8");
expectSameBoth(
  "disaster backtest",
  cliOutput([...folders, "backtest", "--scenario", disasterBacktestFile, "--format", "json"]),
  () => wasm.backtest(disasterBacktestText, "", packs),
  () => wasm.backtest_loaded(disasterBacktestText, ""),
);
// Governance (docs/governance.md): rule of law and, as a view, the chance of a war year.
const governanceFile = path.join(root, "scenarios/governance_war.toml");
const governanceText = readFileSync(governanceFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.governance.constants.reform.value=-0.6", "modules.stock_flow.governance.constants.link.value=0.5"],
]) {
  expectSameBoth(
    `governance ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", governanceFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(governanceText, overridesToml(sets), packs),
    () => wasm.run_loaded(governanceText, overridesToml(sets)),
  );
}
// Governance and conflicts (docs/governance.md): the chance of a war year changes flight and battle deaths.
const governanceConflictFile = path.join(root, "scenarios/governance_conflict.toml");
const governanceConflictText = readFileSync(governanceConflictFile, "utf8");
for (const sets of [[], ["modules.stock_flow.governance.constants.reform.value=0.5"]]) {
  expectSameBoth(
    `governance and conflicts ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", governanceConflictFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(governanceConflictText, overridesToml(sets), packs),
    () => wasm.run_loaded(governanceConflictText, overridesToml(sets)),
  );
}
// Sea level (docs/sea_level.md): global mean sea level from the warming, people near sea level.
const seaFile = path.join(root, "scenarios/climate_sea_level.toml");
const seaText = readFileSync(seaFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.sea.constants.ice_extra.value=0.007", "modules.stock_flow.co2.constants.intensity_extra.value=-0.04"],
]) {
  expectSameBoth(
    `sea level ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", seaFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(seaText, overridesToml(sets), packs),
    () => wasm.run_loaded(seaText, overridesToml(sets)),
  );
}
// Climate, water and harvest coupled (docs/climate_water_harvest.md): heat, missing irrigation water and droughts.
const climateFullFile = path.join(root, "scenarios/food_water_climate.toml");
const climateFullText = readFileSync(climateFullFile, "utf8");
for (const sets of [
  [],
  ["modules.stock_flow.cereals.constants.ky.value=1.25", "modules.stock_flow.cereals.constants.drought_loss.value=0.15", "modules.stock_flow.freshwater.constants.runoff_elasticity.value=3", "modules.stock_flow.co2.constants.so2_change.value=-0.1"],
]) {
  expectSameBoth(
    `climate, water and harvest ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", climateFullFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(climateFullText, overridesToml(sets), packs),
    () => wasm.run_loaded(climateFullText, overridesToml(sets)),
  );
}
// GDP of the growth model coupled to CO2, meat and water (docs/climate_economy.md, docs/livestock_economy.md,
// docs/water_economy.md); child mortality coupled to the deaths of the population (docs/health_population.md); education coupled to
// births and skills (docs/education_economy.md); forest area coupled to the CO2 from land use (docs/forest_climate.md); climate damage to GDP (docs/climate_damage.md); meat to the methane of livestock (docs/livestock_climate.md); education to child mortality
// (docs/education_health.md); public debt with climate damage (docs/finance_climate.md); refugees and
// population (docs/conflict_population.md); towns and household water (docs/urban_water.md);
// inequality and health (docs/poverty_health.md);
// research and CO2 per dollar (docs/research_efficiency.md); sea level
// and disasters (docs/disaster_sea.md).
for (const [label, file, sets] of [
  ["economy and climate", "scenarios/climate_economy.toml", []],
  ["economy and climate", "scenarios/climate_economy.toml", ["modules.stock_flow.economy.constants.tfp_extra.value=0.005", "modules.stock_flow.co2.constants.intensity_extra.value=-0.03"]],
  ["economy and meat", "scenarios/food_livestock_economy.toml", []],
  ["economy and meat", "scenarios/food_livestock_economy.toml", ["modules.stock_flow.economy.constants.tfp_extra.value=-0.005", "modules.stock_flow.livestock.constants.diet_change.value=-0.02"]],
  ["economy, climate and water", "scenarios/water_economy.toml", []],
  ["economy, climate and water", "scenarios/water_economy.toml", ["modules.stock_flow.economy.constants.investment_factor.value=1.2", "modules.population_ages.birth_rate_factor=0.8"]],
  ["health and population", "scenarios/health_population.toml", []],
  ["health and population", "scenarios/health_population.toml", ["modules.stock_flow.health.constants.sanitation_factor.value=3", "modules.stock_flow.economy.constants.tfp_extra.value=-0.005"]],
  ["education and economy", "scenarios/education_economy.toml", []],
  ["education and economy", "scenarios/education_economy.toml", ["modules.stock_flow.education.constants.education_path.value=1"]],
  ["education and economy", "scenarios/education_economy.toml", ["modules.stock_flow.education.constants.education_path.value=-0.5", "modules.stock_flow.education.constants.causal_share.value=0"]],
  ["forests and climate", "scenarios/forest_climate.toml", []],
  ["climate damage", "scenarios/climate_damage.toml", []],
  ["meat and climate", "scenarios/livestock_climate.toml", []],
  ["debt and climate damage", "scenarios/finance_climate.toml", []],
  ["world model", "scenarios/world_model.toml", []],
  ["world model", "scenarios/world_model.toml", ["modules.stock_flow.education.constants.education_path.value=0.5", "modules.stock_flow.co2.constants.intensity_extra.value=-0.03", "modules.stock_flow.poverty.constants.spread_factor.value=0.9", "modules.population_ages.birth_rate_factor=0.9"]],
  ["refugees and population", "scenarios/conflict_population.toml", []],
  ["towns and household water", "scenarios/urban_water.toml", []],
  ["inequality and health", "scenarios/poverty_health.toml", []],
  ["research and CO2", "scenarios/climate_research.toml", []],
  ["sea level and disasters", "scenarios/disaster_sea.toml", []],
  ["sea level and disasters", "scenarios/disaster_sea.toml", ["modules.stock_flow.sea.constants.ice_extra.value=0.005", "modules.stock_flow.disaster.constants.flood_doubling.value=0.3"]],
  ["research and CO2", "scenarios/climate_research.toml", ["modules.stock_flow.economy.constants.rd_factor.value=1.5", "modules.stock_flow.co2.constants.efficiency_share.value=0.5"]],
  ["inequality and health", "scenarios/poverty_health.toml", ["modules.stock_flow.poverty.constants.spread_factor.value=0.8"]],
  ["towns and household water", "scenarios/urban_water.toml", ["modules.stock_flow.urban.constants.speed_factor.value=2", "modules.stock_flow.freshwater.constants.urban_water_ratio.value=3"]],
  ["refugees and population", "scenarios/conflict_population.toml", ["modules.stock_flow.conflict.constants.war_factor.value=0", "modules.stock_flow.conflict.constants.return_factor.value=2"]],
  ["debt and climate damage", "scenarios/finance_climate.toml", ["modules.stock_flow.economy.constants.damage_coefficient.value=0.007438", "modules.stock_flow.finance.constants.reaction.value=0"]],
  ["education and health", "scenarios/education_health.toml", ["modules.stock_flow.education.constants.education_path.value=1"]],
  ["education and health", "scenarios/education_health.toml", ["modules.stock_flow.education.constants.education_path.value=-1", "modules.stock_flow.education.constants.causal_share.value=1"]],
  ["meat and climate", "scenarios/livestock_climate.toml", ["modules.stock_flow.livestock.constants.diet_change.value=-0.02", "modules.stock_flow.co2.constants.ch4_change.value=-0.03"]],
  ["climate damage", "scenarios/climate_damage.toml", ["modules.stock_flow.economy.constants.damage_coefficient.value=0.007438", "modules.stock_flow.co2.constants.intensity_extra.value=-0.03"]],
  ["forests and climate", "scenarios/forest_climate.toml", ["modules.stock_flow.forest.constants.change_factor.value=0", "modules.stock_flow.forest.constants.planting.value=0.002"]],
]) {
  const full = path.join(root, file);
  const text = readFileSync(full, "utf8");
  expectSameBoth(
    `${label} ${sets.join(" ") || "(file values)"}`,
    cliOutput([...folders, "run", "--scenario", full, "--format", "json", ...setArgs(sets)]),
    () => wasm.run_with_data(text, overridesToml(sets), packs),
    () => wasm.run_loaded(text, overridesToml(sets)),
  );
}
const co2BacktestFile = path.join(root, "scenarios/climate_co2_backtest.toml");
const co2BacktestText = readFileSync(co2BacktestFile, "utf8");
for (const sets of [[], ["start_year=2010", "years=15"]]) {
  expectSameBoth(
    `co2 backtest ${sets.join(" ")}`,
    cliOutput([...folders, "backtest", "--scenario", co2BacktestFile, "--format", "json", ...setArgs(sets)]),
    () => wasm.backtest(co2BacktestText, overridesToml(sets), packs),
    () => wasm.backtest_loaded(co2BacktestText, overridesToml(sets)),
  );
}

// Water with real data (docs/water_sectors.md): the values of a country, and the water model run with
// them as the web page does it (mean, spread, groups and the table `sectors` as `--set` entries).
for (const region of ["EGY", "DEU", "IND", "SAU"]) {
  const native = cliOutput([...folders, "water-sectors", "--region", region]);
  expectSameBoth(
    `water sectors ${region}`,
    native,
    () => wasm.water_sectors(packs, region, 2022),
    () => wasm.water_sectors_loaded(region, 2022),
  );
  const s = JSON.parse(native);
  const sets = [
    `modules.water_allocation.params.mean=${s.mean}`,
    `modules.water_allocation.params.spread=${s.spread}`,
    `modules.water_allocation.groups=[${s.groups.map((g) => `{name=${JSON.stringify(g.name)},pop=${g.pop},need=${g.need}}`).join(",")}]`,
    `modules.water_allocation.sectors={region=${JSON.stringify(s.sectors.region)},year=${s.sectors.year},mean=${s.sectors.mean},source=${JSON.stringify(s.sectors.source)}}`,
  ];
  expectSame(
    `water ${region}: run`,
    cliOutput(["run", "--scenario", scenarioFile, "--format", "json", ...setArgs(sets)]),
    wasm.run(scenarioText, overridesToml(sets)),
  );
  expectSame(
    `water ${region}: compare`,
    cliOutput(["compare", "--scenario", scenarioFile, "--runs", "100", "--format", "json", ...setArgs(sets)]),
    wasm.compare_water(scenarioText, overridesToml(sets), 100),
  );
  expectSame(
    `water ${region}: assumptions`,
    cliOutput(["assumptions", "--scenario", scenarioFile, "--format", "json", ...setArgs(sets)]),
    wasm.assumptions(scenarioText, overridesToml(sets)),
  );
  expectSame(
    `water ${region}: sweep mean`,
    cliOutput([
      "sweep", "--scenario", scenarioFile, "--param", "mean", "--metric", "peace", "--steps", "5",
      "--runs", "30", "--format", "json", ...setArgs(sets),
    ]),
    wasm.sweep_water(scenarioText, overridesToml(sets), "mean", 5, 30, "peace", 0.1),
  );
  // Water and harvest as the web page runs it (docs/web.md): the harvest scenario with the country's
  // water values, seed and rule written out, and the country as the only region.
  if (["EGY", "IND"].includes(region)) {
    const harvestSets = [
      ...sets,
      "seed=7",
      `modules.water_allocation.rule="veto"`,
      `regions.ids=[${JSON.stringify(region)}]`,
    ];
    const harvestPath = path.join(root, "scenarios/water_harvest_egypt.toml");
    expectSame(
      `water and harvest ${region}: page settings`,
      cliOutput([...folders, "run", "--scenario", harvestPath, "--format", "json", ...setArgs(harvestSets)]),
      wasm.run_loaded(readFileSync(harvestPath, "utf8"), overridesToml(harvestSets)),
    );
  }
}
const egyptFile = path.join(root, "scenarios/water_sectors_egypt.toml");
expectSame(
  "water: Egypt scenario file, compare",
  cliOutput(["compare", "--scenario", egyptFile, "--runs", "100", "--format", "json"]),
  wasm.compare_water(readFileSync(egyptFile, "utf8"), "", 100),
);

// Water and harvest coupled (docs/water_harvest.md): the cereal model reads the water of the group
// "Agriculture"; the run under two rules.
const harvestFile = path.join(root, "scenarios/water_harvest_egypt.toml");
const harvestText = readFileSync(harvestFile, "utf8");
for (const rule of ["council", "lottery"]) {
  const ruleToml = `[modules.water_allocation]
rule = "${rule}"`;
  expectSameBoth(
    `water and harvest: Egypt, ${rule}`,
    cliOutput([...folders, "run", "--scenario", harvestFile, "--rule", rule, "--format", "json"]),
    () => wasm.run_with_data(harvestText, ruleToml, packs),
    () => wasm.run_loaded(harvestText, ruleToml),
  );
}

// The missions of the web page (docs/missions.md): with no measure no mission is solved, its example reaches all goals.
{
  const page = ["coupled", "world", "missions"].map((name) => readFileSync(path.join(root, `web/${name}.js`), "utf8")).join("\n");
  // Only constants and functions without the page are used; `use strict` and the page's helpers are not needed for them.
  const { MISSIONS, MISSION_POINTS, MISSION_YEAR, missionCost, missionSettings, goalReached, worldNumbers, WORLD_KEYS } = new Function(
    `${page}\nreturn { MISSIONS, MISSION_POINTS, MISSION_YEAR, missionCost, missionSettings, goalReached, worldNumbers, WORLD_KEYS };`,
  )();
  const text = readFileSync(path.join(root, "scenarios/world_model.toml"), "utf8");
  for (const mission of MISSIONS) {
    for (const [levels, wanted] of [[mission.example.map(() => 0), false], [mission.example, true]]) {
      const sets = Object.entries(missionSettings(levels)).map(([id, v]) => {
        const k = WORLD_KEYS.find((x) => x.id === id);
        const x = v / (k.scale || 1);
        return `modules.${k.key}.value=${Number.isInteger(x) ? x.toFixed(1) : x}`;
      });
      const run = JSON.parse(wasm.run_loaded(text, overridesToml(sets)));
      const numbers = worldNumbers(run, MISSION_YEAR);
      const solved = mission.goals.every((goal) => goalReached(goal, numbers)) && missionCost(levels) <= MISSION_POINTS;
      checks++;
      if (solved !== wanted) {
        failures++;
        console.error(`MISSION ${mission.id}, levels ${levels}: solved ${solved}, expected ${wanted}: ${JSON.stringify(numbers)}`);
      }
    }
  }
}

// 6. Errors arrive as JavaScript exceptions, not as crashes.
for (const bad of ['[modules.water_allocation]\nrule = "nonsense"', "this is not toml", "typo = 1"]) {
  checks++;
  try {
    wasm.run(scenarioText, bad);
    failures++;
    console.error(`NO ERROR for overrides ${JSON.stringify(bad)}`);
  } catch (e) {
    if (!(e instanceof Error) || !e.message) {
      failures++;
      console.error(`UNEXPECTED error value for ${JSON.stringify(bad)}: ${e}`);
    }
  }
}

console.log(`wasm ${wasm.version()}: ${checks} checks, ${failures} differences`);
process.exit(failures === 0 ? 0 : 1);
