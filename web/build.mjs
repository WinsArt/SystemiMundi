// Builds the web page as ONE self-contained HTML file: target/web/systemimundi-water.html
//
// Everything is inside the file (engine, scenarios, data packs, styles, script). It opens with a double click,
// needs no server and no internet, and can be copied to a USB stick for school computers.
//
// Usage (from the project folder):
//   node web/build.mjs                       all packs (profile open) -> systemimundi-water.html
//   node web/build.mjs --profile commercial  only packs with commercial = true
//                                            -> systemimundi-water-commercial.html
// Requires: Rust target wasm32-unknown-unknown and wasm-bindgen-cli in the version from
// Cargo.lock (see docs/web.md).

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { readModels, readPacks } from "./packs.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const web = path.join(root, "web");
const pkg = path.join(root, "target", "web-pkg");
const outDir = path.join(root, "target", "web");
const args = process.argv.slice(2);
const profile = args[0] === "--profile" ? args[1] : args.length ? null : "open";
if (profile !== "open" && profile !== "commercial") {
  throw new Error(`usage: node web/build.mjs [--profile open|commercial], got: ${args.join(" ")}`);
}
const outFile = path.join(outDir, profile === "open" ? "systemimundi-water.html" : "systemimundi-water-commercial.html");

function run(cmd, args) {
  console.log("> " + [cmd, ...args].join(" "));
  execFileSync(cmd, args, { cwd: root, stdio: "inherit" });
}

// 1. Engine: Rust -> WebAssembly -> JavaScript glue ("no-modules" = plain script, works from file://)
run("cargo", ["build", "-p", "systemimundi-wasm", "--target", "wasm32-unknown-unknown", "--release"]);
const wasmFile = path.join(root, "target", "wasm32-unknown-unknown", "release", "systemimundi_wasm.wasm");
run("wasm-bindgen", ["--target", "no-modules", "--no-typescript", "--out-dir", pkg, wasmFile]);

// 2. Data the page needs
const read = (...p) => readFileSync(path.join(...p), "utf8");
const scenario = read(root, "scenarios", "water_reference.toml");
const reference = JSON.parse(read(root, "reference", "referenz.json")).compare500;
const populationScenario = read(root, "scenarios", "population_un_wpp.toml");
const populationModel = read(root, "scenarios", "population_model.toml");
const populationAges = read(root, "scenarios", "population_ages.toml");
const populationBacktest = read(root, "scenarios", "population_backtest.toml");
const foodBacktest = read(root, "scenarios", "food_cereals_backtest.toml");
// The forecast to 2050 with the engine's population model: with all factors 1 bit-identical to
// scenarios/food_cereals.toml (modules/stock_flow/tests/food_population.rs), and the factors can change.
const foodForecast = read(root, "scenarios", "food_population.toml");
const harvestScenario = read(root, "scenarios", "water_harvest_egypt.toml");
// Is there enough to eat? The cereal forecast put into the food balance (docs/food_balance.md).
const balanceScenario = read(root, "scenarios", "food_balance.toml");
// The same with a world market instead of fixed trade (docs/food_market.md).
const marketScenario = read(root, "scenarios", "food_market.toml");
// The same with grain stocks as a buffer (docs/grain_stocks.md).
const stocksScenario = read(root, "scenarios", "food_stocks.toml");
// Climate: CO2 by country with the Kaya identity (docs/climate_co2.md).
const climateScenario = read(root, "scenarios", "climate_co2.toml");
// Climate and harvest: the warming lowers the cereal yield (docs/climate_harvest.md).
const climateHarvestScenario = read(root, "scenarios", "food_climate.toml");
// Climate and water: the warming changes the renewable water and the water stress (docs/climate_water.md).
const climateWaterScenario = read(root, "scenarios", "water_climate.toml");
// Climate, water and harvest: heat, missing irrigation water and droughts lower the cereal yield
// (docs/climate_water_harvest.md).
const climateFullScenario = read(root, "scenarios", "food_water_climate.toml");
// Climate with energy: CO2 per dollar split into energy per dollar and CO2 per energy (docs/climate_co2.md).
const climateEnergyScenario = read(root, "scenarios", "climate_energy.toml");
// Education and population: the schooling of young women changes the births (docs/education.md).
const educationScenario = read(root, "scenarios", "education_population.toml");
// Meat and feed: income raises meat per person, the feed competes with food (docs/livestock.md).
const livestockScenario = read(root, "scenarios", "food_livestock.toml");
// Economy: GDP from capital, workers, skills and productivity (docs/economy.md), with research
// (docs/research.md); with the R&D of 2014-2023 it gives economy_growth.toml bit for bit.
const economyScenario = read(root, "scenarios", "economy_research.toml");
// Health: child mortality and life expectancy with income and sanitation (docs/health.md).
const healthScenario = read(root, "scenarios", "health_economy.toml");
// Poverty: incomes, extreme poverty and the affordability of a healthy diet (docs/poverty.md).
const povertyScenario = read(root, "scenarios", "poverty_economy.toml");
// Conflicts and displacement: refugees and asylum-seekers by country (docs/conflict.md).
const conflictScenario = read(root, "scenarios", "conflict_displacement.toml");
// Urbanization: urban share with the urban-rural growth difference (docs/urban.md).
const urbanScenario = read(root, "scenarios", "urban_population.toml");
// Public finances: public debt with the growth model (docs/finance.md).
const financeScenario = read(root, "scenarios", "finance_debt.toml");
// Sea level: global mean sea level from the warming, people near sea level (docs/sea_level.md).
const seaScenario = read(root, "scenarios", "climate_sea_level.toml");
// Forests and biodiversity: forest area and species at risk (docs/forest.md).
const forestScenario = read(root, "scenarios", "forest_species.toml");
// Fisheries and aquaculture: wild catch, farmed fish and fish per person (docs/fishery.md).
const fishScenario = read(root, "scenarios", "fish_production.toml");
// Natural disasters: expected displacements with people, protection and warming (docs/disasters.md).
const disasterScenario = read(root, "scenarios", "disaster_climate.toml");
// Governance: rule of law, the chance of a war year and with it refugees and battle deaths (docs/governance.md).
const governanceScenario = read(root, "scenarios", "governance_conflict.toml");
// All packs of data/, read like the command line reads them. Only packs whose licence allows
// redistribution belong in data/ (docs/data.md); their attribution is shown on the page.
// A commercial build leaves out every pack with `commercial = false` (NC licences, docs/data.md rule 5).
const allPacks = readPacks(path.join(root, "data"));
const packFolders = {};
for (const [id, files] of Object.entries(allPacks)) {
  const commercial = /^commercial\s*=\s*(true|false)\s*$/m.exec(files["pack.toml"] || "");
  if (!commercial) throw new Error(`data/${id}/pack.toml: no line 'commercial = true|false'`);
  if (profile === "commercial" && commercial[1] !== "true") {
    console.log(`left out (not for commercial use): ${id}`);
    continue;
  }
  packFolders[id] = files;
}
const packs = JSON.stringify(packFolders);
// The model files scenarios include (models/, docs/model_files.md), read like the command line reads them.
const models = JSON.stringify(readModels(path.join(root, "models")));
const wasmBase64 = readFileSync(path.join(pkg, "systemimundi_wasm_bg.wasm")).toString("base64");
const data =
  `const SCENARIO = ${JSON.stringify(scenario)};\n` +
  `const REFERENCE = ${JSON.stringify(reference)};\n` +
  `const POPULATION_SCENARIO = ${JSON.stringify(populationScenario)};\n` +
  `const POPULATION_MODEL = ${JSON.stringify(populationModel)};\n` +
  `const POPULATION_AGES = ${JSON.stringify(populationAges)};\n` +
  `const POPULATION_BACKTEST = ${JSON.stringify(populationBacktest)};\n` +
  `const FOOD_BACKTEST = ${JSON.stringify(foodBacktest)};\n` +
  `const FOOD_FORECAST = ${JSON.stringify(foodForecast)};\n` +
  `const HARVEST_SCENARIO = ${JSON.stringify(harvestScenario)};\n` +
  `const BALANCE_SCENARIO = ${JSON.stringify(balanceScenario)};\n` +
  `const MARKET_SCENARIO = ${JSON.stringify(marketScenario)};\n` +
  `const STOCKS_SCENARIO = ${JSON.stringify(stocksScenario)};\n` +
  `const CLIMATE_SCENARIO = ${JSON.stringify(climateScenario)};\n` +
  `const CLIMATE_HARVEST_SCENARIO = ${JSON.stringify(climateHarvestScenario)};\n` +
  `const CLIMATE_WATER_SCENARIO = ${JSON.stringify(climateWaterScenario)};\n` +
  `const CLIMATE_FULL_SCENARIO = ${JSON.stringify(climateFullScenario)};\n` +
  `const CLIMATE_ENERGY_SCENARIO = ${JSON.stringify(climateEnergyScenario)};\n` +
  `const EDUCATION_SCENARIO = ${JSON.stringify(educationScenario)};\n` +
  `const LIVESTOCK_SCENARIO = ${JSON.stringify(livestockScenario)};\n` +
  `const ECONOMY_SCENARIO = ${JSON.stringify(economyScenario)};\n` +
  `const HEALTH_SCENARIO = ${JSON.stringify(healthScenario)};\n` +
  `const POVERTY_SCENARIO = ${JSON.stringify(povertyScenario)};\n` +
  `const CONFLICT_SCENARIO = ${JSON.stringify(conflictScenario)};\n` +
  `const URBAN_SCENARIO = ${JSON.stringify(urbanScenario)};\n` +
  `const FINANCE_SCENARIO = ${JSON.stringify(financeScenario)};\n` +
  `const SEA_SCENARIO = ${JSON.stringify(seaScenario)};\n` +
  `const FOREST_SCENARIO = ${JSON.stringify(forestScenario)};\n` +
  `const FISH_SCENARIO = ${JSON.stringify(fishScenario)};\n` +
  `const DISASTER_SCENARIO = ${JSON.stringify(disasterScenario)};\n` +
  `const GOVERNANCE_SCENARIO = ${JSON.stringify(governanceScenario)};\n` +
  `const PROFILE = ${JSON.stringify(profile)};\n` +
  `const PACKS =${JSON.stringify(packs)};\n` +
  `const MODELS = ${JSON.stringify(models)};\n` +
  `const WASM_BASE64 = "${wasmBase64}";\n`;

// 3. Put everything into index.html. "</script" inside a script would end it early.
const script = (code) => `<script>\n${code.replace(/<\/script/gi, "<\\/script")}\n</script>`;
const replacements = [
  ['<link rel="stylesheet" href="style.css">', `<style>\n${read(web, "style.css")}</style>`],
  ['<script src="pkg/systemimundi_wasm.js"></script>', script(read(pkg, "systemimundi_wasm.js"))],
  ['<script src="data.js"></script>', script(data)],
  ['<script src="i18n.js"></script>', script(read(web, "i18n.js"))],
];
// The page scripts (web/*.js), each as its own inline <script>, in this fixed order. They are plain
// scripts sharing one global scope (no import/export: a page opened from file:// cannot load modules).
const PAGE_SCRIPTS = ["core", "water", "place", "harvest", "population", "map", "food", "balance", "climate", "main"];
for (const name of PAGE_SCRIPTS) {
  replacements.push([`<script src="${name}.js"></script>`, script(read(web, `${name}.js`))]);
}
let html = read(web, "index.html");
for (const [from, to] of replacements) {
  if (!html.includes(from)) throw new Error(`web/index.html: placeholder not found: ${from}`);
  html = html.replace(from, () => to);
}

mkdirSync(outDir, { recursive: true });
writeFileSync(outFile, html);
console.log(`\nwritten: ${path.relative(root, outFile)} (${Math.round(html.length / 1024)} KB)`);
