// SystemiMundi web page: the topic "World": results of the engine on a 3D globe.
//
// Display only; the engine computes every number. The 3D part (web/globe/globe.mjs with three.js) is a script
// of its own that is loaded when the topic is opened first. Without WebGL the globe is left out; the year, the
// numbers of the chosen country and the list of countries work without it.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

/**
 * What the globe can show: one variable of one scenario. `limits`: the class limits of the colours in the unit
 * shown (value x `scale`), the same for all years, so years can be compared. `good`: 1 more is better, -1 less is better.
 * `model`: the small model on the most populous countries (web/globe/models.glb), where one fits the view.
 * `parts`: the parts of the world model whose start values decide the view; a country with an estimated one is marked.
 * @typedef {{ id: string, parts: string[], model?: string, topic: string, scenario: string, variable: string, scale?: number, digits?: number, unit?: string, people?: boolean, good: number, limits: number[] }} WorldLayer
 */
/** @type {WorldLayer[]} */
const WORLD_LAYERS = [
  { id: "co2", parts: ["economy", "co2"], model: "factory", topic: "climate", scenario: "climate_economy", variable: "co2.co2_per_person", digits: 2, unit: " t", good: -1, limits: [0.5, 1.5, 3, 6, 12] },
  { id: "gdp", parts: ["economy"], topic: "economy", scenario: "climate_economy", variable: "co2.gdp_per_person", digits: 0, unit: " $", good: 1, limits: [3000, 7500, 15000, 30000, 60000] },
  { id: "people", parts: [], model: "town", topic: "population", scenario: "population_ages", variable: "population_ages.total", people: true, good: 0, limits: [1e6, 5e6, 2e7, 6e7, 2e8] },
  { id: "food", parts: ["cereals"], model: "wheat", topic: "food", scenario: "food_market", variable: "cereals.need_covered", scale: 100, digits: 0, unit: " %", good: 1, limits: [100, 115, 130, 145, 160] },
  { id: "water", parts: ["freshwater"], model: "water_tower", topic: "water", scenario: "water_climate", variable: "freshwater.water_stress", digits: 0, unit: " %", good: -1, limits: [5, 10, 25, 50, 100] },
  { id: "children", parts: ["health", "economy"], topic: "economy", scenario: "health_economy", variable: "health.child_mortality", digits: 1, unit: " ‰", good: -1, limits: [5, 10, 20, 40, 70] },
  { id: "poverty", parts: ["poverty", "economy"], topic: "economy", scenario: "poverty_economy", variable: "poverty.poverty_share", scale: 100, digits: 1, unit: " %", good: -1, limits: [1, 3, 10, 25, 50] },
  { id: "debt", parts: ["finance", "economy"], topic: "economy", scenario: "finance_debt", variable: "finance.debt_percent", digits: 0, unit: " %", good: -1, limits: [30, 60, 90, 120, 180] },
  { id: "forest", parts: [], model: "trees", topic: "climate", scenario: "forest_species", variable: "forest.forest_share", digits: 0, unit: " %", good: 1, limits: [5, 15, 30, 45, 60] },
  { id: "refugees", parts: [], model: "tent", topic: "conflict", scenario: "conflict_population", variable: "conflict.displaced_share", scale: 100, digits: 2, unit: " %", good: -1, limits: [0.05, 0.2, 1, 3, 10] },
];
// Six classes from dark to bright in the colour of the topic, on the dark sea. Grey: no data.
const WORLD_NONE = "#4a5358";
/** @type {Record<string, string>} */
const WORLD_BRIGHT = { water: "#7cc0ff", population: "#cdb4ff", food: "#ffd76a", climate: "#ff9a5c", economy: "#6df0b0", conflict: "#ff8fa8" };
/** @type {Record<string, string>} */
const WORLD_DARK = { water: "#17405f", population: "#3b2a63", food: "#574012", climate: "#5c2713", economy: "#12492f", conflict: "#5d1a2b" };

/**
 * The settings of the world model (scenarios/world_model.toml). `key`: what the slider sets in the scenario; the model
 * gets the slider's value divided by `scale`, or `values[slider]` for a choice. Shared with the other topics (levers.js).
 * @typedef {{ id: string, key: string, name: string, unit: string, min: number, max: number, step: number, value: number, scale?: number, values?: number[] }} WorldKey
 */
/** @type {WorldKey[]} */
const WORLD_KEYS = [
  { id: "schooling", key: "stock_flow.education.constants.education_path", name: "cp_edu_path", unit: "cp_edu_path_unit", min: -1, max: 1, step: 0.1, value: 0 },
  { id: "sanitation", key: "stock_flow.health.constants.sanitation_factor", name: "health_sanitation", unit: "eco_skills_unit", min: 0, max: 5, step: 0.1, value: 1 },
  { id: "births", key: "population_ages.birth_rate_factor", name: "pop_factor_birth", unit: "pop_factor_unit", min: 0.5, max: 1.5, step: 0.05, value: 1 },
  { id: "productivity", key: "stock_flow.economy.constants.tfp_extra", name: "eco_tfp", unit: "eco_tfp_unit", min: -2, max: 2, step: 0.1, value: 0, scale: 100 },
  { id: "inequality", key: "stock_flow.poverty.constants.spread_factor", name: "cp_spread", unit: "cp_times_2023", min: 0.7, max: 1.3, step: 0.05, value: 1 },
  { id: "intensity", key: "stock_flow.co2.constants.intensity_extra", name: "climate_intensity", unit: "climate_intensity_unit", min: -10, max: 5, step: 0.5, value: 0, scale: 100 },
  { id: "heat", key: "stock_flow.cereals.constants.heat_scale", name: "climate_heat", unit: "climate_heat_unit", min: 0, max: 150, step: 10, value: 100, scale: 100 },
  { id: "harvest", key: "stock_flow.cereals.constants.harvest_factor", name: "balance_harvest", unit: "balance_harvest_unit", min: 0.5, max: 1.5, step: 0.05, value: 1 },
  { id: "hunger", key: "stock_flow.cereals.constants.food_link", name: "world_hunger", unit: "world_hunger_unit", min: 0, max: 2, step: 0.25, value: 0 },
  { id: "damage", key: "stock_flow.economy.constants.damage_coefficient", name: "cp_damage_view", unit: "cp_damage_views", min: 0, max: 2, step: 1, value: 1, values: DAMAGE_VIEWS },
];
/** @type {Record<string, number>} */
const worldSettings = Object.fromEntries(WORLD_KEYS.map((k) => [k.id, k.value]));
// The views the world model has; forest and refugees have only their own model.
const WORLD_COUPLED = ["co2", "gdp", "people", "food", "water", "children", "poverty", "debt"];

/** @type {{ estimates: string[][] | null, places: string[], coupled: boolean, base: RunReport | null, run: RunReport | null, layer: WorldLayer, year: number, runs: Record<string, RunReport>, globe: any, playing: number, failed: string }} */
const world = { estimates: null, places: [], coupled: true, base: null, run: null, layer: WORLD_LAYERS[0], year: 2025, runs: {}, globe: null, playing: 0, failed: "" };

/** The colours of the classes of a layer. @param {WorldLayer} layer */
function worldRamp(layer) {
  const part = (/** @type {string} */ hex, /** @type {number} */ i) => parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16);
  const a = WORLD_DARK[layer.topic], b = WORLD_BRIGHT[layer.topic], n = layer.limits.length;
  return [...Array(n + 1).keys()].map(
    (k) => "#" + [0, 1, 2].map((i) => Math.round(part(a, i) + ((part(b, i) - part(a, i)) * k) / n).toString(16).padStart(2, "0")).join(""),
  );
}

/** @param {WorldLayer} layer @param {number} x */
const worldClass = (layer, x) => layer.limits.filter((limit) => x >= limit).length;
/** @param {WorldLayer} layer @param {number} x the value as shown */
const worldNumber = (layer, x) => partNumber(x, { people: layer.people, digits: layer.digits, unit: layer.unit });

/** Height 0-1 of a value: its place between the class limits, so it rises with the colour, without steps. */
function worldHeight(/** @type {WorldLayer} */ layer, /** @type {number} */ x) {
  const k = worldClass(layer, x), n = layer.limits.length;
  const from = k === 0 ? 0 : layer.limits[k - 1];
  const to = k === n ? layer.limits[n - 1] * 2 : layer.limits[k];
  return Math.min(1, (k + Math.max(0, Math.min(1, (x - from) / (to - from)))) / (n + 1));
}

/** The world model is chosen and has this view. @param {WorldLayer} layer */
const worldIsCoupled = (layer) => world.coupled && WORLD_COUPLED.includes(layer.id);
/** The run a view shows: the world model with the settings, or the scenario of its topic. @param {WorldLayer} layer */
const worldRun = (layer) => (worldIsCoupled(layer) ? world.run : world.runs[layer.scenario]);

/** What the scenario gets for the settings as [key, value] (only those that differ from the file, or `all`). */
function worldSets(all = false) {
  return WORLD_KEYS.filter((k) => all || worldSettings[k.id] !== k.value).map((k) => {
    const v = worldSettings[k.id];
    return /** @type {[string, number]} */ ([k.key, k.values ? k.values[Math.round(v)] : v / (k.scale || 1)]);
  });
}

/** Overrides of the world model as TOML; a constant is a table with a `value`, births is a plain number. */
function worldOverrides() {
  return worldSets()
    .map(([key, v]) => {
      if (key.startsWith("stock_flow.")) return `[modules.${key}]\nvalue = ${tomlNumber(v)}\n`;
      const [module, field] = key.split(".");
      return `[modules.${module}]\n${field} = ${tomlNumber(v)}\n`;
    })
    .join("");
}

/** Runs the world model in the background: once with the file values, and with the settings. */
function runWorldModel() {
  const scenario = COUPLED_SCENARIOS.world_model;
  const overrides = worldOverrides();
  backgroundRuns("world-model", [world.base ? null : { scenario, overrides: "" }, overrides ? { scenario, overrides } : null], ([base, run]) => {
    world.base ||= base;
    world.run = overrides ? run : world.base;
    if (worldIsCoupled(world.layer)) showWorldRun();
    drawMission();
  });
}

/**
 * Start values of the world model that were filled in because the source has a gap (data/world_estimates/values.csv),
 * for one view. `guessed`: not published anywhere, taken from similar countries or set.
 * @param {WorldLayer} layer @returns {Map<string, { name: string, value: string, basis: string, guessed: boolean }[]>}
 */
function worldEstimates(layer) {
  /** @type {Map<string, { name: string, value: string, basis: string, guessed: boolean }[]>} */
  const out = new Map();
  if (!worldIsCoupled(layer)) return out;
  if (!world.estimates) world.estimates = JSON.parse(wasm_bindgen.data_table_loaded("world_estimates", "values.csv")).rows;
  for (const [id, part, name, value, unit, method, basis] of world.estimates) {
    // food_line belongs to the healthy diet, which no view shows.
    if (!layer.parts.includes(part) || name === "food_line") continue;
    if (!out.has(id)) out.set(id, []);
    out.get(id).push({ name, value: unit === "1" ? value : `${value} ${unit}`, basis, guessed: method !== "published" });
  }
  return out;
}

/** The countries that carry a model: the 45 most populous ones, so the models do not cover the globe. */
function worldModelPlaces() {
  if (world.places.length) return world.places;
  const v = population.report.record.variables.find((x) => x.id === "population.total");
  const frame = population.report.record.frames.find((f) => f.year === 2025) || population.report.record.frames.at(-1);
  world.places = frame.values[v.id]
    .map((x, i) => /** @type {[string, number]} */ ([v.labels[i], x]))
    .sort((a, b) => b[1] - a[1])
    .slice(0, 45)
    .map((x) => x[0]);
  return world.places;
}

/** The values of the layer in `year` as shown: country id -> value. @param {WorldLayer} layer @param {number} year */
function worldValues(layer, year, run = worldRun(layer)) {
  /** @type {Map<string, number>} */
  const out = new Map();
  const frame = run && run.record.frames.find((f) => f.year === year);
  if (!frame) return out;
  const labels = run.record.variables.find((v) => v.id === layer.variable).labels;
  frame.values[layer.variable].forEach((x, i) => {
    if (Number.isFinite(x)) out.set(labels[i], x * (layer.scale || 1));
  });
  return out;
}

/** Loads the 3D script: a file of the site, or built into the offline file. */
async function loadGlobeScript() {
  if (typeof SystemiGlobe !== "undefined") return;
  let code = GLOBE_SOURCE;
  if (BUILD === "site") {
    const response = await fetch(GLOBE_SOURCE);
    if (!response.ok) throw new Error(`${GLOBE_SOURCE}: HTTP ${response.status}`);
    code = await response.text();
  }
  const script = document.createElement("script");
  script.textContent = code;
  document.head.append(script);
}

function loadWorld() {
  const box = $("world-layers");
  for (const layer of WORLD_LAYERS) {
    if (!COUPLED_SCENARIOS[layer.scenario]) continue;
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.layer = layer.id;
    button.style.setProperty("--tc", `var(--c-${layer.topic})`);
    button.textContent = t("world_layer_" + layer.id);
    button.addEventListener("click", () => {
      remember("world-layer", layer.id);
      setWorldLayer(layer);
    });
    box.append(button);
  }
  world.coupled = Boolean(COUPLED_SCENARIOS.world_model);
  if (world.coupled) {
    loadWorldSettings();
    loadMissions();
  }
  $("world-year").addEventListener("input", (e) => {
    stopWorld();
    setWorldYear(Number(e.target.value));
  });
  $("world-symbols").checked = recall("world-symbols") !== "0";
  $("world-symbols").addEventListener("change", () => {
    remember("world-symbols", $("world-symbols").checked ? "1" : "0");
    drawWorld();
  });
  $("world-play").addEventListener("click", () => (world.playing ? stopWorld() : playWorld()));
  $("pop-country").addEventListener("change", () => {
    if (world.globe) world.globe.select($("pop-country").value, shownTopic === "world");
    drawWorld();
  });
  startGlobe();
  const layers = WORLD_LAYERS.filter((l) => COUPLED_SCENARIOS[l.scenario]);
  setWorldLayer(layers.find((l) => l.id === recall("world-layer")) || layers[0]);
}

/** The sliders of the world model. @type {Record<string, { set: (v: number) => void }>} */
const worldControls = {};
/** Sets a setting without running the model (the shared sliders of the other topics follow). */
function setWorldSetting(/** @type {string} */ id, /** @type {number} */ v) {
  worldSettings[id] = v;
  worldControls[id].set(v);
}

/** The choice of the model and the sliders of the world model. */
function loadWorldSettings() {
  $("world-models").hidden = false;
  for (const b of /** @type {NodeListOf<HTMLElement>} */ ($("world-models").querySelectorAll("button"))) {
    b.addEventListener("click", () => {
      world.coupled = b.dataset.model === "world";
      setWorldLayer(world.layer);
    });
  }
  let pending = false;
  for (const k of WORLD_KEYS) {
    const control = (worldControls[k.id] = sliderControl($("world-controls"), {
      id: "world_" + k.id,
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: k.value,
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(worldSettings[k.id]);
        worldSettings[k.id] = v;
        missionDisturbed();
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          runWorldModel();
        });
      },
    }));
  }
}

async function startGlobe() {
  const box = $("globe");
  try {
    await loadGlobeScript();
    const table = JSON.parse(wasm_bindgen.data_table_loaded("natural_earth_map", "shapes.csv"));
    world.globe = SystemiGlobe.createGlobe(box, table.rows, {
      calm: matchMedia("(prefers-reduced-motion: reduce)").matches,
      onPick: (id) => {
        if (!population.labels.includes(id)) return;
        $("pop-country").value = id;
        $("pop-country").dispatchEvent(new Event("change"));
      },
      onHover: (id, x, y) => {
        const tip = $("globe-tip");
        tip.hidden = !id;
        if (!id) return;
        const value = worldValues(world.layer, world.year).get(id);
        const guessed = value !== undefined && (worldEstimates(world.layer).get(id) || []).some((e) => e.guessed);
        tip.textContent = `${population.names[id] || id}: ${value === undefined ? t("world_none") : (guessed ? "≈ " : "") + worldNumber(world.layer, value)}`;
        tip.style.left = Math.min(x + 14, box.clientWidth - tip.offsetWidth - 6) + "px";
        tip.style.top = Math.max(6, y - 34) + "px";
      },
    });
  } catch (e) {
    // No WebGL (or the script could not be loaded): everything else of the topic works without the globe.
    console.warn("globe:", e);
    box.hidden = true;
    $("globe-failed").hidden = false;
    return;
  }
  const canvas = world.globe.canvas;
  canvas.tabIndex = 0;
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", t("world_globe_label"));
  canvas.addEventListener("keydown", (/** @type {KeyboardEvent} */ e) => {
    /** @type {Record<string, [number, number, number]>} */
    const moves = { ArrowLeft: [-10, 0, 1], ArrowRight: [10, 0, 1], ArrowUp: [0, 10, 1], ArrowDown: [0, -10, 1], "+": [0, 0, 0.88], "-": [0, 0, 1.14] };
    if (!moves[e.key]) return;
    e.preventDefault();
    world.globe.turn(...moves[e.key]);
  });
  world.globe.select($("pop-country").value, false);
  const active = () => world.globe.setActive(shownTopic === "world" && !document.hidden);
  document.addEventListener("visibilitychange", active);
  new IntersectionObserver((entries) => world.globe.setActive(entries.at(-1).isIntersecting && !document.hidden)).observe(box);
  active();
  drawWorld();
}

/** @param {WorldLayer} layer */
function setWorldLayer(layer) {
  world.layer = layer;
  for (const b of /** @type {NodeListOf<HTMLElement>} */ ($("world-layers").querySelectorAll("button"))) {
    b.setAttribute("aria-pressed", String(b.dataset.layer === layer.id));
  }
  for (const b of /** @type {NodeListOf<HTMLElement>} */ ($("world-models").querySelectorAll("button"))) {
    b.setAttribute("aria-pressed", String((b.dataset.model === "world") === world.coupled));
  }
  if (worldRun(layer)) return showWorldRun();
  if (worldIsCoupled(layer)) return runWorldModel();
  const scenario = COUPLED_SCENARIOS[layer.scenario];
  backgroundRuns("world", [{ scenario, overrides: "" }], ([report]) => {
    if (report) world.runs[layer.scenario] = report;
    if (world.layer === layer) showWorldRun();
  });
}

/** The years of the run of the layer; the shown year stays if the run has it. */
function showWorldRun() {
  const run = worldRun(world.layer);
  if (!run) return drawWorld();
  const years = run.record.frames.map((f) => f.year);
  const slider = $("world-year");
  slider.min = String(years[0]);
  slider.max = String(years.at(-1));
  setWorldYear(Math.min(years.at(-1), Math.max(years[0], world.year)));
}

/** @param {number} year */
function setWorldYear(year) {
  world.year = year;
  $("world-year").value = String(year);
  $("world-year-value").textContent = String(year);
  drawWorld();
}

function playWorld() {
  const slider = $("world-year");
  if (world.year >= Number(slider.max)) setWorldYear(Number(slider.min));
  $("world-play").textContent = "❚❚";
  $("world-play").setAttribute("aria-label", t("world_pause"));
  world.playing = window.setInterval(() => {
    if (shownTopic !== "world" || world.year >= Number(slider.max)) return stopWorld();
    setWorldYear(world.year + 1);
  }, 350);
}

function stopWorld() {
  window.clearInterval(world.playing);
  world.playing = 0;
  $("world-play").textContent = "▶";
  $("world-play").setAttribute("aria-label", t("world_play"));
}

/** How a world number is written. @type {Record<string, (x: number) => string>} */
const WORLD_NUMBER_TEXT = {
  warming: (x) => fmt(x, 2) + " °C",
  people: (x) => partNumber(x, { people: true }),
  gdp: (x) => fmt(x, 0) + " $",
  poor: (x) => partNumber(x, { people: true }),
  children: (x) => fmt(x, 1) + " ‰",
  debt: (x) => fmt(x, 0) + " %",
};
/** Is more of it better (1), worse (-1) or neither; and the smallest change that is shown. @type {Record<string, [number, number]>} */
const WORLD_NUMBER_GOOD = { warming: [-1, 0.005], people: [0, 5e5], gdp: [1, 0.5], poor: [-1, 5e4], children: [-1, 0.05], debt: [-1, 0.5] };

/** The change of every world number: `diff` as text ("" for none), `good` 1 better, -1 worse. */
function worldChanges(/** @type {Record<string, number>} */ now, /** @type {Record<string, number>} */ base) {
  return Object.entries(WORLD_NUMBER_GOOD).map(([id, [good, smallest]]) => {
    const x = now[id] - base[id];
    const diff = Math.abs(x) < smallest ? "" : (x > 0 ? "+" : "−") + WORLD_NUMBER_TEXT[id](Math.abs(x));
    return { id, diff, good: diff ? Math.sign(x) * good : 0, text: `${t("world_kpi_" + id)} ${diff || "±0"}` };
  });
}

/** World numbers of a run of the world model in `year`. @param {RunReport} run @param {number} year */
function worldNumbers(run, year) {
  const v = run.record.frames.find((f) => f.year === year).values;
  const add = (/** @type {number[]} */ xs) => xs.reduce((a, b) => a + b, 0);
  const mean = (/** @type {string} */ x, /** @type {string} */ weight) => add(v[x].map((y, i) => y * v[weight][i])) / add(v[weight]);
  return {
    warming: v["co2.warming"][0],
    people: add(v["population_ages.total"]),
    poor: add(v["poverty.poor_people"]),
    children: mean("health.child_mortality", "population_ages.births"),
    gdp: mean("co2.gdp_per_person", "population_ages.total"),
    debt: mean("finance.debt_percent", "economy.gdp"),
  };
}

/** The cards above the globe: the world model in the shown year, and the change against its file values. */
function drawWorldCards() {
  const coupled = worldIsCoupled(world.layer);
  $("world-kpis").hidden = !coupled;
  $("world-settings").hidden = !world.coupled || mission.open !== null; // a mission has its own controls
  $("world-coupled").textContent = coupled ? t("world_settings_text") : t("world_settings_none");
  if (!coupled || !world.base) return;
  const now = worldNumbers(world.run, world.year), base = worldNumbers(world.base, world.year);
  const changes = worldChanges(now, base);
  kpiCards(
    "world-kpis",
    changes.map((c) => ({
      label: t("world_kpi_" + c.id),
      value: WORLD_NUMBER_TEXT[c.id](now[c.id]),
      note: c.diff ? t("world_kpi_diff", { diff: c.diff }) : t("world_kpi_same"),
      good: c.good,
    })),
  );
}

function drawWorld() {
  const layer = world.layer;
  const run = worldRun(layer);
  drawWorldCards();
  if (!run) return;
  const values = worldValues(layer, world.year);
  const ramp = worldRamp(layer);
  const estimates = worldEstimates(layer);
  const guessed = (/** @type {string} */ id) => (estimates.get(id) || []).some((e) => e.guessed);
  if (world.globe) {
    world.globe.setValues(
      new Map([...values].map(([id, x]) => [id, { colour: ramp[worldClass(layer, x)], height: worldHeight(layer, x), hatched: guessed(id) }])),
      WORLD_NONE,
    );
    world.globe.setModels($("world-symbols").checked ? layer.model || "" : "", worldModelPlaces());
  }
  // Legend
  const limit = (/** @type {number} */ k) => worldNumber({ ...layer, digits: Number.isInteger(layer.limits[k]) ? 0 : layer.digits }, layer.limits[k]);
  $("world-legend").innerHTML =
    ramp
      .map((colour, k) => {
        const text = k === 0 ? `< ${limit(0)}` : k === ramp.length - 1 ? `≥ ${limit(k - 1)}` : `${limit(k - 1)} – ${limit(k)}`;
        return `<span><i style="background:${colour}"></i>${escapeHtml(text)}</span>`;
      })
      .join("") + `<span><i style="background:${WORLD_NONE}"></i>${escapeHtml(t("world_none"))}</span>` +
    ([...values.keys()].some(guessed) ? `<span><i class="hatched"></i>${escapeHtml(t("world_estimated"))}</span>` : "");
  $("world-what").textContent = t("world_what_" + layer.id);

  // The chosen country
  const id = $("pop-country").value;
  const name = population.names[id] || id;
  const own = values.get(id);
  const years = run.record.frames.map((f) => f.year);
  const series = own === undefined ? [] : years.map((y) => worldValues(layer, y).get(id));
  // With settings: the dashed line is the run with the file values.
  const changed = worldIsCoupled(layer) && world.run !== world.base;
  const before = changed && own !== undefined ? years.map((y) => worldValues(layer, y, world.base).get(id)) : null;
  $("world-country").textContent = name;
  $("world-country-value").textContent = own === undefined ? t("world_no_country") : `${guessed(id) ? "≈ " : ""}${worldNumber(layer, own)} · ${world.year}`;
  const filled = own === undefined ? [] : estimates.get(id) || [];
  $("world-filled").hidden = !filled.length;
  $("world-filled-title").textContent = t(guessed(id) ? "world_filled_guessed" : "world_filled_published", { n: filled.length });
  $("world-filled-list").innerHTML = filled
    .map((e) => `<li>${e.guessed ? "≈ " : ""}<code>${escapeHtml(e.name)}</code> ${escapeHtml(e.value)}: ${escapeHtml(e.basis)}</li>`)
    .join("");
  if (own === undefined) $("world-chart").innerHTML = "";
  else lineChart($("world-chart"), years, before || series, before ? series : null, (x) => worldNumber(layer, x), t("world_layer_" + layer.id));

  // The highest and the lowest countries, as buttons: the globe without a mouse.
  const sorted = [...values].sort((a, b) => b[1] - a[1]);
  const row = (/** @type {[string, number]} */ [cid, x]) =>
    `<li><button type="button" data-id="${cid}"><i style="background:${ramp[worldClass(layer, x)]}"></i>${escapeHtml(population.names[cid] || cid)}` +
    `<b>${guessed(cid) ? "≈ " : ""}${escapeHtml(worldNumber(layer, x))}</b></button></li>`;
  $("world-top").innerHTML = sorted.slice(0, 5).map(row).join("");
  $("world-bottom").innerHTML = sorted.slice(-5).reverse().map(row).join("");
  for (const b of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#world-top button, #world-bottom button"))) {
    b.addEventListener("click", () => {
      $("pop-country").value = b.dataset.id;
      $("pop-country").dispatchEvent(new Event("change"));
    });
  }
  $("world-source").textContent = t("food_source", { sources: [...new Set(run.data.map((d) => `${d.attribution} (${d.license})`))].join(" ") });
  const sets = worldIsCoupled(layer)
    ? worldSets().map(([key, v]) => ` --set modules.${key}${key.startsWith("stock_flow.") ? ".value" : ""}=${tomlNumber(v)}`)
    : [];
  const file = worldIsCoupled(layer) ? "world_model" : layer.scenario;
  $("world-command").textContent = `systemimundi --data data run --scenario scenarios/${file}.toml${sets.join("")} --format csv`;
}
