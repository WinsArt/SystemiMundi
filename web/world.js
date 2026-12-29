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
 * @typedef {{ id: string, topic: string, scenario: string, variable: string, scale?: number, digits?: number, unit?: string, people?: boolean, good: number, limits: number[] }} WorldLayer
 */
/** @type {WorldLayer[]} */
const WORLD_LAYERS = [
  { id: "co2", topic: "climate", scenario: "climate_economy", variable: "co2.co2_per_person", digits: 2, unit: " t", good: -1, limits: [0.5, 1.5, 3, 6, 12] },
  { id: "gdp", topic: "economy", scenario: "climate_economy", variable: "co2.gdp_per_person", digits: 0, unit: " $", good: 1, limits: [3000, 7500, 15000, 30000, 60000] },
  { id: "people", topic: "population", scenario: "population_ages", variable: "population_ages.total", people: true, good: 0, limits: [1e6, 5e6, 2e7, 6e7, 2e8] },
  { id: "food", topic: "food", scenario: "food_market", variable: "cereals.need_covered", scale: 100, digits: 0, unit: " %", good: 1, limits: [100, 115, 130, 145, 160] },
  { id: "water", topic: "water", scenario: "water_climate", variable: "freshwater.water_stress", digits: 0, unit: " %", good: -1, limits: [5, 10, 25, 50, 100] },
  { id: "children", topic: "economy", scenario: "health_economy", variable: "health.child_mortality", digits: 1, unit: " ‰", good: -1, limits: [5, 10, 20, 40, 70] },
  { id: "poverty", topic: "economy", scenario: "poverty_economy", variable: "poverty.poverty_share", scale: 100, digits: 1, unit: " %", good: -1, limits: [1, 3, 10, 25, 50] },
  { id: "debt", topic: "economy", scenario: "finance_debt", variable: "finance.debt_percent", digits: 0, unit: " %", good: -1, limits: [30, 60, 90, 120, 180] },
  { id: "forest", topic: "climate", scenario: "forest_species", variable: "forest.forest_share", digits: 0, unit: " %", good: 1, limits: [5, 15, 30, 45, 60] },
  { id: "refugees", topic: "conflict", scenario: "conflict_population", variable: "conflict.displaced_share", scale: 100, digits: 2, unit: " %", good: -1, limits: [0.05, 0.2, 1, 3, 10] },
];
// Six classes from dark to bright in the colour of the topic, on the dark sea. Grey: no data.
const WORLD_NONE = "#4a5358";
/** @type {Record<string, string>} */
const WORLD_BRIGHT = { water: "#7cc0ff", population: "#cdb4ff", food: "#ffd76a", climate: "#ff9a5c", economy: "#6df0b0", conflict: "#ff8fa8" };
/** @type {Record<string, string>} */
const WORLD_DARK = { water: "#17405f", population: "#3b2a63", food: "#574012", climate: "#5c2713", economy: "#12492f", conflict: "#5d1a2b" };

/** @type {{ layer: WorldLayer, year: number, runs: Record<string, RunReport>, globe: any, playing: number, failed: string }} */
const world = { layer: WORLD_LAYERS[0], year: 2025, runs: {}, globe: null, playing: 0, failed: "" };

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

/** The values of the layer in `year` as shown: country id -> value. @param {WorldLayer} layer @param {number} year */
function worldValues(layer, year) {
  const run = world.runs[layer.scenario];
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
  $("world-year").addEventListener("input", (e) => {
    stopWorld();
    setWorldYear(Number(e.target.value));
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
        tip.textContent = `${population.names[id] || id}: ${value === undefined ? t("world_none") : worldNumber(world.layer, value)}`;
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
  if (world.runs[layer.scenario]) return showWorldRun();
  const scenario = COUPLED_SCENARIOS[layer.scenario];
  backgroundRuns("world", [{ scenario, overrides: "" }], ([report]) => {
    if (report) world.runs[layer.scenario] = report;
    if (world.layer === layer) showWorldRun();
  });
}

/** The years of the run of the layer; the shown year stays if the run has it. */
function showWorldRun() {
  const run = world.runs[world.layer.scenario];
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

function drawWorld() {
  const layer = world.layer;
  const run = world.runs[layer.scenario];
  if (!run) return;
  const values = worldValues(layer, world.year);
  const ramp = worldRamp(layer);
  if (world.globe) {
    world.globe.setValues(
      new Map([...values].map(([id, x]) => [id, { colour: ramp[worldClass(layer, x)], height: worldHeight(layer, x) }])),
      WORLD_NONE,
    );
  }
  // Legend
  const limit = (/** @type {number} */ k) => worldNumber({ ...layer, digits: Number.isInteger(layer.limits[k]) ? 0 : layer.digits }, layer.limits[k]);
  $("world-legend").innerHTML =
    ramp
      .map((colour, k) => {
        const text = k === 0 ? `< ${limit(0)}` : k === ramp.length - 1 ? `≥ ${limit(k - 1)}` : `${limit(k - 1)} – ${limit(k)}`;
        return `<span><i style="background:${colour}"></i>${escapeHtml(text)}</span>`;
      })
      .join("") + `<span><i style="background:${WORLD_NONE}"></i>${escapeHtml(t("world_none"))}</span>`;
  $("world-what").textContent = t("world_what_" + layer.id);

  // The chosen country
  const id = $("pop-country").value;
  const name = population.names[id] || id;
  const own = values.get(id);
  const years = run.record.frames.map((f) => f.year);
  const series = own === undefined ? [] : years.map((y) => worldValues(layer, y).get(id));
  $("world-country").textContent = name;
  $("world-country-value").textContent = own === undefined ? t("world_no_country") : `${worldNumber(layer, own)} · ${world.year}`;
  if (own === undefined) $("world-chart").innerHTML = "";
  else lineChart($("world-chart"), years, series, null, (x) => worldNumber(layer, x), t("world_layer_" + layer.id));

  // The highest and the lowest countries, as buttons: the globe without a mouse.
  const sorted = [...values].sort((a, b) => b[1] - a[1]);
  const row = (/** @type {[string, number]} */ [cid, x]) =>
    `<li><button type="button" data-id="${cid}"><i style="background:${ramp[worldClass(layer, x)]}"></i>${escapeHtml(population.names[cid] || cid)}` +
    `<b>${escapeHtml(worldNumber(layer, x))}</b></button></li>`;
  $("world-top").innerHTML = sorted.slice(0, 5).map(row).join("");
  $("world-bottom").innerHTML = sorted.slice(-5).reverse().map(row).join("");
  for (const b of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#world-top button, #world-bottom button"))) {
    b.addEventListener("click", () => {
      $("pop-country").value = b.dataset.id;
      $("pop-country").dispatchEvent(new Event("change"));
    });
  }
  $("world-source").textContent = t("food_source", { sources: [...new Set(run.data.map((d) => `${d.attribution} (${d.license})`))].join(" ") });
  $("world-command").textContent = `systemimundi --data data run --scenario scenarios/${layer.scenario}.toml --format csv`;
}
