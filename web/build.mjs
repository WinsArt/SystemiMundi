// Builds the web page twice from the same sources (docs/web.md):
//
// 1. The offline file target/web/systemimundi.html: everything inside ONE file (engine, scenarios, data
//    packs, styles, scripts). It opens with a double click, needs no server and no internet, and can be
//    copied to a USB stick for school computers.
// 2. The web site target/web/site/: index.html with the scripts, scenarios and model files; the engine
//    (engine.wasm) and every data pack (packs/<id>.json) as files of their own, fetched from the same site
//    only when a topic that needs them is opened. The site also offers the offline file for download.
//
// Both run the same scripts: a topic loads its packs and runs its models only when it is opened
// (web/topics.js); only where the packs come from differs (built in, or fetched from the site).
//
// Usage (from the project folder):
//   node web/build.mjs                       all packs (profile open) -> systemimundi.html and site/
//   node web/build.mjs --profile commercial  only packs with commercial = true
//                                            -> systemimundi-commercial.html and site-commercial/
// Requires: Rust target wasm32-unknown-unknown and wasm-bindgen-cli in the version from
// Cargo.lock (see docs/web.md).

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";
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
const suffix = profile === "open" ? "" : "-commercial";
const outFile = path.join(outDir, `systemimundi${suffix}.html`);
const siteDir = path.join(outDir, `site${suffix}`);

function run(cmd, args) {
  console.log("> " + [cmd, ...args].join(" "));
  execFileSync(cmd, args, { cwd: root, stdio: "inherit" });
}

// 1. Engine: Rust -> WebAssembly -> JavaScript glue ("no-modules" = plain script, works from file://)
run("cargo", ["build", "-p", "systemimundi-wasm", "--target", "wasm32-unknown-unknown", "--release"]);
const wasmFile = path.join(root, "target", "wasm32-unknown-unknown", "release", "systemimundi_wasm.wasm");
run("wasm-bindgen", ["--target", "no-modules", "--no-typescript", "--out-dir", pkg, wasmFile]);
// The same engine for Node: it computes the world numbers of the start page while building (step 2).
const nodePkg = path.join(root, "target", "web-node");
run("wasm-bindgen", ["--target", "nodejs", "--no-typescript", "--out-dir", nodePkg, wasmFile]);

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
// The world market with a world price (docs/food_prices.md).
const pricesScenario = read(root, "scenarios", "food_prices.toml");
// Climate in the world market (docs/food_climate_market.md).
const climateMarketScenario = read(root, "scenarios", "food_climate_market.toml");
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
const conflictScenario = read(root, "scenarios", "conflict_population.toml");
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
// Natural disasters: expected displacements with people, protection, warming and sea level (docs/disasters.md,
// docs/disaster_sea.md).
const disasterScenario = read(root, "scenarios", "disaster_sea.toml");
// Governance: rule of law, the chance of a war year and with it refugees and battle deaths (docs/governance.md).
const governanceScenario = read(root, "scenarios", "governance_conflict.toml");
// Coupled models, one "What if?" part each (web/coupled.js; docs of every scenario in docs/).
const COUPLED_FILES = {
  population: ["education_health", "urban_water"],
  climate: ["forest_climate", "livestock_climate", "climate_research"],
  economy: ["climate_damage", "finance_climate", "poverty_health"],
};
// The scenarios the globe shows (WORLD_LAYERS in web/world.js, docs/globe.md).
const WORLD_FILES = ["world_model", "climate_economy", "population_ages", "conflict_population", "food_market", "water_climate", "health_economy", "poverty_economy", "finance_debt", "forest_species"];
const coupledScenarios = Object.fromEntries(
  [...Object.values(COUPLED_FILES).flat(), ...WORLD_FILES].map((name) => [name, read(root, "scenarios", `${name}.toml`)]),
);
const coupledOf = (topic) => (COUPLED_FILES[topic] || []).map((name) => coupledScenarios[name]);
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
// The model files scenarios include (models/, docs/model_files.md), read like the command line reads them.
const modelTexts = readModels(path.join(root, "models"));
const models = JSON.stringify(modelTexts);
const wasmBytes = readFileSync(path.join(pkg, "systemimundi_wasm_bg.wasm"));

// The packs of every topic (web/topics.js): the packs its scenarios name (also through the model files
// they include) and the packs its scripts read directly. Found from the texts, so a new scenario needs
// no list here, only its place in TOPIC_SCENARIOS. Packs left out of this build are left out here too.
// The globe shows only scenarios all of whose packs are in this build (world.js leaves out the others).
const worldFiles = WORLD_FILES.filter((name) => packsIn(coupledScenarios[name]).every((id) => id in packFolders));
for (const name of WORLD_FILES) if (!worldFiles.includes(name)) delete coupledScenarios[name];
const TOPIC_SCENARIOS = {
  home: [],
  world: worldFiles.map((name) => coupledScenarios[name]),
  water: [harvestScenario],
  population: [populationModel, populationAges, populationBacktest, educationScenario, urbanScenario, ...coupledOf("population")],
  food: [foodBacktest, foodForecast, balanceScenario, marketScenario, stocksScenario, pricesScenario, climateMarketScenario, livestockScenario],
  climate: [
    climateScenario, climateHarvestScenario, climateWaterScenario, climateFullScenario, climateEnergyScenario,
    seaScenario, forestScenario, fishScenario, disasterScenario, ...coupledOf("climate"),
  ],
  economy: [economyScenario, healthScenario, povertyScenario, financeScenario, ...coupledOf("economy")],
  conflict: [conflictScenario, governanceScenario],
};
// Packs the scripts read themselves (data_table_loaded, water_sectors_loaded, historical_*_loaded).
const TOPIC_SCRIPT_PACKS = {
  world: ["natural_earth_map"],
  water: ["wdi_water_sectors_2026", "fao_land_use_2026"],
  population: ["natural_earth_map", "cshapes_2_0"],
  food: ["fao_cereals_2025"],
  climate: ["gcb_co2_2026", "wdi_gdp_2026"],
};
// Every topic with countries needs the country list and the UN population (loadCountries in population.js).
const COUNTRY_PACKS = ["countries", "historical_states", ...packsIn(populationScenario)];

/** Pack ids named in `text` and in the model files it names, recursively. */
function packsIn(text, seen = new Set()) {
  const found = new Set();
  for (const [, word] of text.matchAll(/"([A-Za-z0-9_]+)"/g)) {
    if (word in allPacks) found.add(word);
    else if (word in modelTexts && !seen.has(word)) {
      seen.add(word);
      for (const id of packsIn(modelTexts[word], seen)) found.add(id);
    }
  }
  return [...found];
}
const topicPacks = {};
for (const [topic, scenarios] of Object.entries(TOPIC_SCENARIOS)) {
  const ids = new Set([...(TOPIC_SCRIPT_PACKS[topic] || []), ...scenarios.flatMap((s) => packsIn(s))]);
  if (topic !== "home" && topic !== "water") COUNTRY_PACKS.forEach((id) => ids.add(id));
  topicPacks[topic] = [...ids].filter((id) => id in packFolders).sort();
}
for (const id of Object.keys(packFolders)) {
  if (!Object.values(topicPacks).some((ids) => ids.includes(id))) console.log(`note: pack ${id} is used by no topic`);
}

// World numbers of the start page: computed by the engine (the same as in the topics) with the packs of
// this build. A number whose packs this build leaves out is missing; the page shows the others.
const engine = createRequire(import.meta.url)(path.join(nodePkg, "systemimundi_wasm.js"));
engine.load_models(models);
engine.load_packs(JSON.stringify(packFolders));
const runOrNull = (scenario, overrides = "") => {
  try {
    return JSON.parse(engine.run_loaded(scenario, overrides));
  } catch (_) {
    return null;
  }
};
const frames = (r) => r.record.frames;
const total = (values) => values.reduce((a, b) => a + b, 0); // display only: people of all countries
const world = {};
const people = runOrNull(populationAges, "start_year = 2024\nyears = 77");
if (people) {
  const s = people.summary.population_ages;
  world.people = { year: 2024, value: s.world_start, endYear: frames(people).at(-1).year, end: s.world_end_un };
}
const co2 = runOrNull(climateScenario);
if (co2) {
  const [first, last] = [frames(co2)[0], frames(co2).at(-1)];
  world.co2 = { year: first.year, value: first.values["co2.world_co2"][0], endYear: last.year, warming: last.values["co2.warming"][0] };
}
const sea = runOrNull(seaScenario);
if (sea) {
  const last = frames(sea).at(-1);
  world.sea = { year: frames(sea)[0].year - 1, value: last.values["sea.sea_rise"][0], endYear: last.year };
}
const displaced = runOrNull(conflictScenario);
if (displaced) {
  const [first, last] = [frames(displaced)[0], frames(displaced).at(-1)];
  world.displaced = {
    year: first.year,
    value: total(first.values["conflict.displaced_abroad"]),
    endYear: last.year,
    end: total(last.values["conflict.displaced_abroad"]),
  };
}
console.log("world numbers:", JSON.stringify(world));

// The 3D globe: web/globe/globe.mjs and the parts of three.js it uses, as one plain script (needs `npm ci` in web/).
// It is not one of the page scripts: the page loads it when the topic "World" is opened.
const esbuild = await import("esbuild").catch(() => {
  throw new Error("web/node_modules is missing: run `npm ci` in web/ first (docs/web.md)");
});
const threeLicense = read(web, "node_modules", "three", "LICENSE").replace(/\*\//g, "");
const globeScript = (
  await esbuild.build({
    entryPoints: [path.join(web, "globe", "globe.mjs")],
    bundle: true,
    minify: true,
    write: false,
    format: "iife",
    globalName: "SystemiGlobe",
    target: "es2020",
    loader: { ".glb": "binary" },
    banner: { js: `/* Contains three.js.\n${threeLicense}*/` },
  })
).outputFiles[0].text;

// Texts shared by both builds; `extra` says where the engine and the packs come from.
const data = (extra) =>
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
  `const PRICES_SCENARIO = ${JSON.stringify(pricesScenario)};\n` +
  `const CLIMATE_MARKET_SCENARIO = ${JSON.stringify(climateMarketScenario)};\n` +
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
  `const COUPLED_SCENARIOS = ${JSON.stringify(coupledScenarios)};\n` +
  `const PROFILE = ${JSON.stringify(profile)};\n` +
  `const MODELS = ${JSON.stringify(models)};\n` +
  `const TOPIC_PACKS = ${JSON.stringify(topicPacks)};\n` +
  `const WORLD = ${JSON.stringify(world)};\n` +
  extra;

// 3. Put everything into index.html. "</script" inside a script would end it early.
const script = (code) => `<script>\n${code.replace(/<\/script/gi, "<\\/script")}\n</script>`;
// The page scripts (web/*.js), each as its own inline <script>, in this fixed order. They are plain
// scripts sharing one global scope (no import/export: a page opened from file:// cannot load modules).
const PAGE_SCRIPTS = ["core", "background", "levers", "water", "place", "harvest", "population", "map", "food", "balance", "climate", "coupled", "world", "missions", "webmcp", "topics", "main"];

// The English texts (web/i18n.js), read here to put them into the HTML.
const TEXTS = vm.runInNewContext(read(web, "i18n.js") + "\n;I18N", {}).en;
const escapeHtml = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/**
 * index.html with the texts of the elements marked data-i18n / data-i18n-html put in. The page sets them
 * again when it starts (applyStaticTexts in core.js); written into the HTML they are readable before that,
 * and by search engines and tools that do not run scripts. Texts with {placeholders} stay to the scripts.
 */
function withTexts(html) {
  for (const [attr, isHtml] of [["data-i18n", false], ["data-i18n-html", true]]) {
    const element = new RegExp(`(<([a-z][a-z0-9]*)\\b[^>]*\\s${attr}="([^"]+)"[^>]*>)(</\\2>)`, "g");
    html = html.replace(element, (all, open, tag, key, close) => {
      const text = TEXTS[key];
      if (typeof text !== "string" || text.includes("{")) return all;
      return open + (isHtml ? text : escapeHtml(text)) + close;
    });
  }
  return html;
}

/** `html` with `from` replaced by `to`; `from` must be there exactly once. */
function replaceOnce(html, from, to) {
  const count = html.split(from).length - 1;
  if (count !== 1) throw new Error(`web/index.html: expected once, found ${count} times: ${from}`);
  return html.replace(from, () => to);
}

/** index.html with styles and scripts put in; `dataCode` is the text of data.js, `head` the title and meta tags. */
function page(dataCode, csp, head) {
  const replacements = [
    ["<title>SystemiMundi</title>", head],
    ['<link rel="stylesheet" href="style.css">', `<style>\n${read(web, "style.css")}</style>`],
    ['<script src="pkg/systemimundi_wasm.js"></script>', script(read(pkg, "systemimundi_wasm.js")).replace("<script>", '<script id="engine-glue">')],
    ['<script src="data.js"></script>', script(dataCode)],
    ['<script src="i18n.js"></script>', script(read(web, "i18n.js"))],
    ["default-src 'none';", csp],
  ];
  for (const name of PAGE_SCRIPTS) {
    replacements.push([`<script src="${name}.js"></script>`, script(read(web, `${name}.js`))]);
  }
  let html = withTexts(read(web, "index.html"));
  for (const [from, to] of replacements) {
    if (!html.includes(from)) throw new Error(`web/index.html: placeholder not found: ${from}`);
    html = html.replace(from, () => to);
  }
  return html;
}
const kb = (n) => `${Math.round(n / 1024)} KB`;
mkdirSync(outDir, { recursive: true });

// The offline file: engine and packs built in (each pack as the JSON text of its files).
const packTexts = Object.fromEntries(Object.entries(packFolders).map(([id, files]) => [id, JSON.stringify(files)]));
const offline = page(
  data(
    `const BUILD = "offline";\n` +
      `const PACK_SOURCES = ${JSON.stringify(packTexts)};\n` +
      `const GLOBE_SOURCE = ${JSON.stringify(globeScript)};\n` +
      `const WASM_SOURCE = "${wasmBytes.toString("base64")}";\n`,
  ),
  "default-src 'none';",
  `<title>${escapeHtml(TEXTS.page_title)}</title>\n<meta name="description" content="${escapeHtml(TEXTS.meta_home)}">`,
);
writeFileSync(outFile, offline);
console.log(`\nwritten: ${path.relative(root, outFile)} (${kb(offline.length)})`);

// The web site: engine and packs as files of the same site; the file names carry a hash of the content,
// so a browser never mixes an old cached pack with a new page. 'self' only: still nothing from other sites.
rmSync(siteDir, { recursive: true, force: true });
mkdirSync(path.join(siteDir, "packs"), { recursive: true });
const hash = (text) => createHash("sha256").update(text).digest("hex").slice(0, 12);
const packUrls = {};
for (const [id, text] of Object.entries(packTexts)) {
  packUrls[id] = `packs/${id}.${hash(text)}.json`;
  writeFileSync(path.join(siteDir, packUrls[id]), text);
}
const wasmUrl = `engine.${hash(wasmBytes)}.wasm`;
writeFileSync(path.join(siteDir, wasmUrl), wasmBytes);
const globeUrl = `globe.${hash(globeScript)}.js`;
writeFileSync(path.join(siteDir, globeUrl), globeScript);
const siteData = data(
  `const BUILD = "site";\n` +
    `const PACK_SOURCES = ${JSON.stringify(packUrls)};\n` +
    `const GLOBE_SOURCE = ${JSON.stringify(globeUrl)};\n` +
    `const WASM_SOURCE = ${JSON.stringify(wasmUrl)};\n` +
    `const OFFLINE_FILE = ${JSON.stringify(path.basename(outFile))};\n` +
    `const OFFLINE_MB = ${Math.round(offline.length / 1e6)};\n`,
);
const siteCsp = "default-src 'none'; connect-src 'self';";

// Found by search engines (docs/web.md): the topics of the page are addresses like #/food, which search
// engines see as one page. So the site has one page per topic as well (food/index.html, ...): the same page
// with its own title, description and canonical address, and that topic shown. A small script at the top
// turns its address into the start page's (food/ -> #/food) before anything is fetched, so the engine and
// the packs come from the same place, links and the back button work as on the start page, and the page is
// the same for everyone who opens it from a search. sitemap.xml lists all pages, robots.txt points to it.
const SITE_URL = "https://systemimundi.wins.software/";
const SITE_TOPICS = ["world", "water", "population", "food", "climate", "economy", "conflict"];

/** The title and meta tags of the page of `topic` ("home" = the start page). */
function siteHead(topic) {
  const title = topic === "home" ? TEXTS.page_title : `${TEXTS["topic_" + topic]} – SystemiMundi`;
  const url = topic === "home" ? SITE_URL : `${SITE_URL}${topic}/`;
  const description = TEXTS["meta_" + topic];
  const tags = [
    `<title>${escapeHtml(title)}</title>`,
    `<meta name="description" content="${escapeHtml(description)}">`,
    `<link rel="canonical" href="${url}">`,
    `<meta property="og:type" content="website">`,
    `<meta property="og:site_name" content="SystemiMundi">`,
    `<meta property="og:title" content="${escapeHtml(title)}">`,
    `<meta property="og:description" content="${escapeHtml(description)}">`,
    `<meta property="og:url" content="${url}">`,
    `<meta property="og:locale" content="en_GB">`,
    `<meta name="twitter:card" content="summary">`,
  ];
  if (topic === "home") {
    // What the site is, for search engines (schema.org). A data block: browsers do not run it.
    const about = {
      "@context": "https://schema.org",
      "@type": "WebApplication",
      name: "SystemiMundi",
      url: SITE_URL,
      description,
      applicationCategory: "EducationalApplication",
      operatingSystem: "Any (web browser)",
      isAccessibleForFree: true,
      inLanguage: "en",
      license: "https://www.apache.org/licenses/LICENSE-2.0",
      codeRepository: "https://github.com/WinsArt/SystemiMundi",
    };
    tags.push(`<script type="application/ld+json">${JSON.stringify(about)}</script>`);
  } else {
    tags.unshift(
      "<script>\n" +
        `// The page of one topic for search engines (web/build.mjs): its address becomes #/${topic} of the start page.\n` +
        `history.replaceState(null, "", "../" + (location.hash.startsWith("#/") ? location.hash : "#/${topic}"));\n` +
        "</script>",
    );
  }
  return tags.join("\n");
}

const site = page(siteData, siteCsp, siteHead("home"));
writeFileSync(path.join(siteDir, "index.html"), site);
for (const topic of SITE_TOPICS) {
  let html = page(siteData, siteCsp, siteHead(topic));
  // The topic is shown from the start (the scripts would show it too, after the address changed).
  html = replaceOnce(html, '<div class="topic" id="topic-home">', '<div class="topic" id="topic-home" hidden>');
  html = replaceOnce(html, `<div class="topic" id="topic-${topic}" hidden>`, `<div class="topic" id="topic-${topic}">`);
  mkdirSync(path.join(siteDir, topic), { recursive: true });
  writeFileSync(path.join(siteDir, topic, "index.html"), html);
}
const sitemap =
  `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n` +
  ["", ...SITE_TOPICS.map((t) => t + "/")].map((p) => `  <url><loc>${SITE_URL}${p}</loc></url>\n`).join("") +
  `</urlset>\n`;
writeFileSync(path.join(siteDir, "sitemap.xml"), sitemap);
writeFileSync(path.join(siteDir, "robots.txt"), `User-agent: *\nAllow: /\n\nSitemap: ${SITE_URL}sitemap.xml\n`);
writeFileSync(path.join(siteDir, path.basename(outFile)), offline);
console.log(
  `written: ${path.relative(root, siteDir)}/ (index.html ${kb(site.length)}, ${wasmUrl} ${kb(wasmBytes.length)}, ${globeUrl} ${kb(globeScript.length)}, ` +
    `${Object.keys(packUrls).length} packs, ${path.basename(outFile)})`,
);
