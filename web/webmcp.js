// SystemiMundi web page: tools for AI agents in the browser (WebMCP, docs/webmcp.md).
//
// WebMCP is a draft of the W3C Web Machine Learning Community Group: a page tells the AI assistant of the
// browser which tools it offers (name, description, JSON schema of the input), so the assistant calls them
// instead of moving sliders on screenshots. Only browsers that have the API (document.modelContext; early
// Chrome versions: navigator.modelContext) see the tools; for everyone else this script does nothing.
//
// The tools call only what the sliders use as well: the engine functions run_loaded and assumptions_loaded
// with the scenario texts of the page and changed assumptions as overrides. So a tool gives the same numbers
// as the page and as the terminal (`systemimundi run --scenario ... --set ...`); every result says the
// terminal command. Nothing is sent anywhere: the tools run in the page, like the sliders.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the page in
// the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

/**
 * The scenarios the tools offer: file name in scenarios/ -> topic and the text built into the page.
 * The coupled scenarios (COUPLED_SCENARIOS) are added from the parts of coupled.js.
 * @returns {Record<string, { topic: string, text: string }>}
 */
function webmcpScenarios() {
  /** @type {Record<string, { topic: string, text: string }>} */
  const list = {
    water_reference: { topic: "water", text: SCENARIO },
    water_harvest_egypt: { topic: "water", text: HARVEST_SCENARIO },
    population_model: { topic: "population", text: POPULATION_MODEL },
    population_ages: { topic: "population", text: POPULATION_AGES },
    education_population: { topic: "population", text: EDUCATION_SCENARIO },
    urban_population: { topic: "population", text: URBAN_SCENARIO },
    food_population: { topic: "food", text: FOOD_FORECAST },
    food_balance: { topic: "food", text: BALANCE_SCENARIO },
    food_market: { topic: "food", text: MARKET_SCENARIO },
    food_stocks: { topic: "food", text: STOCKS_SCENARIO },
    food_prices: { topic: "food", text: PRICES_SCENARIO },
    food_climate_market: { topic: "food", text: CLIMATE_MARKET_SCENARIO },
    food_livestock: { topic: "food", text: LIVESTOCK_SCENARIO },
    climate_co2: { topic: "climate", text: CLIMATE_SCENARIO },
    climate_energy: { topic: "climate", text: CLIMATE_ENERGY_SCENARIO },
    food_climate: { topic: "climate", text: CLIMATE_HARVEST_SCENARIO },
    water_climate: { topic: "climate", text: CLIMATE_WATER_SCENARIO },
    food_water_climate: { topic: "climate", text: CLIMATE_FULL_SCENARIO },
    climate_sea_level: { topic: "climate", text: SEA_SCENARIO },
    forest_species: { topic: "climate", text: FOREST_SCENARIO },
    fish_production: { topic: "climate", text: FISH_SCENARIO },
    disaster_sea: { topic: "climate", text: DISASTER_SCENARIO },
    economy_research: { topic: "economy", text: ECONOMY_SCENARIO },
    health_economy: { topic: "economy", text: HEALTH_SCENARIO },
    poverty_economy: { topic: "economy", text: POVERTY_SCENARIO },
    finance_debt: { topic: "economy", text: FINANCE_SCENARIO },
    conflict_population: { topic: "conflict", text: CONFLICT_SCENARIO },
    governance_conflict: { topic: "conflict", text: GOVERNANCE_SCENARIO },
  };
  for (const p of COUPLED_PARTS) {
    if (!list[p.file] && COUPLED_SCENARIOS[p.file]) list[p.file] = { topic: p.topic, text: COUPLED_SCENARIOS[p.file] };
  }
  return list;
}

/** The comment lines at the top of a scenario file: the first is its title, all of them its description. */
function webmcpAbout(/** @type {string} */ text) {
  const lines = [];
  for (const line of text.split("\n")) {
    if (!line.startsWith("#")) break;
    lines.push(line.replace(/^#\s?/, ""));
  }
  const description = lines.join(" ").replace(/\s+/g, " ").trim();
  // The title: the first line up to its colon ("Climate in the world market (docs/...): ...").
  const title = (lines[0] || "").split(/:\s/)[0].trim().replace(/:$/, "");
  return { title, description: description.length > 700 ? description.slice(0, 700) + " …" : description };
}

/**
 * The scenario `id` with the engine and the data packs of its topic loaded.
 * @param {string} id
 */
async function webmcpScenario(id) {
  if (!id) throw new Error('"scenario" is missing, e.g. {"scenario": "food_prices"}; list_scenarios gives the names');
  const scenario = webmcpScenarios()[id];
  if (!scenario) throw new Error(`unknown scenario "${id}"; list_scenarios gives the names`);
  await engineReady;
  await addPacks(TOPIC_PACKS[scenario.topic] || []);
  // The *_loaded functions need a set of packs, even an empty one (the water teaching model reads none).
  if (!packsLoaded.size) wasm_bindgen.add_packs("{}");
  return scenario;
}

/**
 * The `--set` key of assumption `id` ("model.name" or "module.name", as get_assumptions gives it) in `text`.
 * @param {string} id
 * @param {string} text
 */
function webmcpSetKey(id, text) {
  const dot = id.indexOf(".");
  if (dot < 1) throw new Error(`"${id}" is not an assumption name like "cereals.harvest_factor"`);
  const owner = id.slice(0, dot);
  const name = id.slice(dot + 1);
  if (owner === "water_allocation") return `modules.water_allocation.params.${name}`;
  // A module of its own (population, population_ages): its values are fields of its table.
  if (text.includes(`[modules.${owner}]`)) return `modules.${owner}.${name}`;
  // Otherwise a constant of a stock-and-flow model (docs/model_files.md).
  return `modules.stock_flow.${owner}.constants.${name}.value`;
}

/**
 * Overrides (TOML text) and `--set` arguments for the changed assumptions `set` (name -> number).
 * @param {Record<string, number>} set
 * @param {string} text
 */
function webmcpOverrides(set, text) {
  /** @type {Map<string, string[]>} */
  const tables = new Map();
  const args = [];
  for (const [id, value] of Object.entries(set || {})) {
    if (typeof value !== "number" || !Number.isFinite(value)) throw new Error(`"${id}" needs a number, got ${JSON.stringify(value)}`);
    const key = webmcpSetKey(id, text);
    const parts = key.split(".");
    const table = parts.slice(0, -1).join(".");
    if (!tables.has(table)) tables.set(table, []);
    tables.get(table).push(`${parts[parts.length - 1]} = ${tomlNumber(value)}`);
    args.push(`--set ${key}=${tomlNumber(value)}`);
  }
  let toml = "";
  for (const [table, lines] of tables) toml += `[${table}]\n${lines.join("\n")}\n`;
  return { toml, args };
}

/**
 * The assumptions of a scenario with the changes `set`; every changed name must be one of them and take the
 * value asked for (so a wrong name is an error, not a change that silently goes nowhere).
 * @param {string} text
 * @param {Record<string, number>} set
 */
function webmcpAssumptions(text, set) {
  // Names first, against the file values: a wrong name would otherwise give an engine error about the file.
  if (Object.keys(set || {}).length) {
    /** @type {Assumption[]} */
    const known = JSON.parse(wasm_bindgen.assumptions_loaded(text, ""));
    for (const id of Object.keys(set)) {
      if (!known.some((x) => x.id === id)) {
        throw new Error(`"${id}" is not an assumption of this scenario; get_assumptions gives the names`);
      }
    }
  }
  const { toml, args } = webmcpOverrides(set, text);
  /** @type {Assumption[]} */
  const list = JSON.parse(wasm_bindgen.assumptions_loaded(text, toml));
  const notes = [];
  for (const [id, value] of Object.entries(set || {})) {
    const a = list.find((x) => x.id === id);
    if (!a) throw new Error(`"${id}" is not an assumption of this scenario; get_assumptions gives the names`);
    if (a.value !== value) throw new Error(`"${id}" could not be changed (it stays ${a.value})`);
    if (a.range && (value < a.range[0] || value > a.range[1])) {
      notes.push(`${id} = ${value} is outside the documented range ${a.range[0]}–${a.range[1]}`);
    }
  }
  return { list, toml, args, notes };
}

/** A tool result: the JSON text of `value` (the form the WebMCP examples use). */
const webmcpResult = (/** @type {any} */ value) => ({ content: [{ type: "text", text: JSON.stringify(value) }] });

const WEBMCP_TOPICS = ["water", "population", "food", "climate", "economy", "conflict"];

/** @type {WebMcpTool[]} */
const WEBMCP_TOOLS = [
  {
    name: "list_scenarios",
    description:
      "Lists the topics of SystemiMundi (an open simulation of the world with real data) and the scenarios that can " +
      "be run, with title and description. Results are what-if calculations, not forecasts.",
    inputSchema: {
      type: "object",
      properties: { topic: { type: "string", enum: WEBMCP_TOPICS, description: "Only the scenarios of this topic." } },
    },
    annotations: { readOnlyHint: true },
    execute: async (input) => {
      const topic = input && input.topic;
      const topics = WEBMCP_TOPICS.filter((x) => !topic || x === topic).map((x) => ({
        id: x,
        title: t("topic_" + x),
        description: t("meta_" + x),
      }));
      const scenarios = Object.entries(webmcpScenarios())
        .filter(([, s]) => !topic || s.topic === topic)
        .map(([id, s]) => ({ id, topic: s.topic, ...webmcpAbout(s.text) }));
      return webmcpResult({ topics, scenarios });
    },
  },
  {
    name: "get_assumptions",
    description:
      "The assumptions of a scenario: every number of the model with value, unit, documented range and source. " +
      "Their names are what run_scenario takes in `set`.",
    inputSchema: {
      type: "object",
      properties: {
        scenario: { type: "string", description: "Scenario name from list_scenarios, e.g. food_climate_market." },
        search: { type: "string", description: "Only assumptions whose name or description contains this text." },
      },
      required: ["scenario"],
    },
    annotations: { readOnlyHint: true },
    execute: async (input) => {
      const scenario = await webmcpScenario(input.scenario);
      const search = String(input.search || "").toLowerCase();
      const { list } = webmcpAssumptions(scenario.text, {});
      const assumptions = list.filter(
        (a) => !search || a.id.toLowerCase().includes(search) || (a.description || "").toLowerCase().includes(search),
      );
      return webmcpResult({ scenario: input.scenario, assumptions });
    },
  },
  {
    name: "run_scenario",
    description:
      "Runs a scenario with the engine of the page (the same numbers as the terminal tool), optionally with changed " +
      "assumptions. Without `variables` it lists the variables of the run (name, unit, number of regions) and the " +
      "years; with `variables` it gives their values for the chosen regions (ISO3 country codes) and years.",
    inputSchema: {
      type: "object",
      properties: {
        scenario: { type: "string", description: "Scenario name from list_scenarios." },
        set: {
          type: "object",
          description: 'Changed assumptions: name (from get_assumptions) -> number, e.g. {"cereals.warming_2050": 3}.',
          additionalProperties: { type: "number" },
        },
        variables: { type: "array", items: { type: "string" }, description: "Variable names, e.g. cereals.price." },
        regions: { type: "array", items: { type: "string" }, description: "Region codes, e.g. IND, NGA. Default: all." },
        years: { type: "array", items: { type: "integer" }, description: "Years. Default: the first and the last." },
      },
      required: ["scenario"],
    },
    annotations: { readOnlyHint: true },
    execute: async (input) => {
      const scenario = await webmcpScenario(input.scenario);
      const { toml, args, notes } = webmcpAssumptions(scenario.text, input.set || {});
      /** @type {RunReport} */
      const report = JSON.parse(wasm_bindgen.run_loaded(scenario.text, toml));
      const frames = report.record.frames;
      const allYears = frames.map((f) => f.year);
      const years = input.years && input.years.length ? input.years : [allYears[0], allYears[allYears.length - 1]];
      const missingYears = years.filter((y) => !allYears.includes(y));
      if (missingYears.length) throw new Error(`no year ${missingYears.join(", ")}; the run has ${allYears[0]}–${allYears[allYears.length - 1]}`);
      /** @type {any} */
      const result = {
        scenario: input.scenario,
        // The same run in the terminal (from the project folder; --data data where the run reads data packs).
        terminal: `systemimundi ${report.data.length ? "--data data " : ""}run --scenario scenarios/${input.scenario}.toml ${args.join(" ")}`.trim(),
        sources: report.data.map((p) => p.attribution || p.title),
        notes,
      };
      if (!input.variables || !input.variables.length) {
        result.years = [allYears[0], allYears[allYears.length - 1]];
        result.variables = report.record.variables.map((v) => ({
          id: v.id,
          unit: v.unit,
          description: v.description,
          regions: v.labels.length,
        }));
        return webmcpResult(result);
      }
      result.values = {};
      for (const id of input.variables) {
        const v = report.record.variables.find((x) => x.id === id);
        if (!v) throw new Error(`no variable "${id}" in this run; call run_scenario without variables for the list`);
        const wanted = input.regions && input.regions.length ? input.regions : v.labels;
        const unknown = wanted.filter((r) => !v.labels.includes(r));
        if (unknown.length) throw new Error(`"${id}" has no region ${unknown.join(", ")}`);
        /** @type {Record<string, Record<string, number>>} */
        const byYear = {};
        for (const year of years) {
          const values = frames.find((f) => f.year === year).values[id];
          const picked = wanted.map((r) => values[v.labels.indexOf(r)]);
          // A value that is the same for every region (e.g. the world price) once, when no regions were asked for.
          const same = !(input.regions && input.regions.length) && picked.length > 1 && picked.every((x) => x === picked[0]);
          byYear[year] = same ? { all: picked[0] } : Object.fromEntries(wanted.map((r, k) => [r, picked[k]]));
        }
        result.values[id] = { unit: v.unit, description: v.description, years: byYear };
      }
      return webmcpResult(result);
    },
  },
  {
    name: "open_topic",
    description: "Shows a topic of the page to the user, optionally for one country (ISO3 code, e.g. KEN).",
    inputSchema: {
      type: "object",
      properties: {
        topic: { type: "string", enum: ["home", ...WEBMCP_TOPICS] },
        country: { type: "string", description: "ISO3 country code." },
      },
      required: ["topic"],
    },
    execute: async (input) => {
      if (!TOPICS.includes(input.topic)) throw new Error(`unknown topic "${input.topic}"; one of ${TOPICS.join(", ")}`);
      const query = input.country ? "?country=" + encodeURIComponent(input.country) : "";
      location.hash = input.topic === "home" ? "#/" : `#/${input.topic}${query}`;
      return webmcpResult({ shown: location.hash });
    },
  },
];

/**
 * `tool` as the browser gets it: the input may also come as JSON text (early Chrome versions), and an error
 * becomes a result with its reason (a thrown error reaches the assistant only as "OperationError").
 * @param {WebMcpTool} tool
 * @returns {WebMcpTool}
 */
function webmcpSafe(tool) {
  return {
    ...tool,
    execute: async (input) => {
      try {
        const parsed = typeof input === "string" ? (input.trim() ? JSON.parse(input) : {}) : input || {};
        return await tool.execute(parsed);
      } catch (e) {
        const message = e && e.message ? e.message : String(e);
        console.warn(`WebMCP ${tool.name}: ${message}`);
        return { content: [{ type: "text", text: JSON.stringify({ error: message }) }], isError: true };
      }
    },
  };
}

// Registers the tools when the browser has WebMCP; does nothing otherwise. The console says what happened
// (DevTools: Application > WebMCP lists the tools), so a refusal is not silent.
function startWebMcp() {
  const context = document.modelContext || navigator.modelContext;
  if (!context || typeof context.registerTool !== "function") {
    console.info("WebMCP: not offered by this browser (Chrome: chrome://flags/#enable-webmcp-testing); no tools registered.");
    return;
  }
  const where = document.modelContext ? "document.modelContext" : "navigator.modelContext";
  const results = WEBMCP_TOOLS.map((tool) => {
    try {
      return Promise.resolve(context.registerTool(webmcpSafe(tool))).then(
        () => null,
        (e) => `${tool.name}: ${e && e.message ? e.message : e}`,
      );
    } catch (e) {
      return Promise.resolve(`${tool.name}: ${e && e.message ? e.message : e}`);
    }
  });
  Promise.all(results).then((errors) => {
    const failed = errors.filter((e) => e !== null);
    const done = WEBMCP_TOOLS.length - failed.length;
    if (failed.length) console.warn(`WebMCP (${where}): ${done} of ${WEBMCP_TOOLS.length} tools registered; refused:\n${failed.join("\n")}`);
    else console.info(`WebMCP (${where}): ${done} tools registered: ${WEBMCP_TOOLS.map((t) => t.name).join(", ")}.`);
  });
}
