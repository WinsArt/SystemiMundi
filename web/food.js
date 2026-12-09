// SystemiMundi web page: food: cereals and the model editor.
//
// Display only; the engine runs the model file.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// ---- Food: cereals ------------------------------------------------------------------------
// Cereals as a model file (scenarios/food_cereals_backtest.toml and food_population.toml, docs/food.md).
// The engine runs the backtest (numbers of the summary), the same scenario as a run (the model line of the
// chosen country) and the forecast to 2050; the page only draws. Without the FAO pack (commercial build)
// the section stays hidden.

const FOOD_PACK = "fao_cereals_2025";
const FOOD_MODEL = "cereals";
const FOOD_LEARNED = ["area", "yield_start", "yield_gain"]; // learned elements; all use the same years
const FOOD_LAST_DATA = 2023; // last year the backtest compares with
let food = null; // { names: {id: name}, ids, observed: {id: {year: tonnes}}, forecast, backtest, run }

// The model part of the backtest scenario (everything from its first table on) and the part before it.
const foodModelStart = () => FOOD_BACKTEST.indexOf(`[modules.stock_flow.${FOOD_MODEL}]`);
const foodModelText = () => FOOD_BACKTEST.slice(foodModelStart()).trim() + "\n";

// The model text in the editor differs from the scenario file.
function foodEdited() {
  return $("food-model").value !== foodModelText();
}

// The backtest scenario with the model of the editor: the scenario's first part as in the file,
// the model as typed. The engine checks it like any scenario file.
function foodScenario() {
  return FOOD_BACKTEST.slice(0, foodModelStart()) + $("food-model").value;
}

// Settings of the page as `--set` entries; defaults of the scenario file are left out.
function foodSets() {
  const startYear = Number($("food-start").value);
  const k = Number($("food-years").value);
  const sets = [];
  if (startYear !== 1991) sets.push(`start_year=${startYear}`, `years=${FOOD_LAST_DATA - startYear + 1}`);
  // With an edited model the learned years are part of its text (the choice is switched off).
  if (k !== 10 && !foodEdited()) for (const e of FOOD_LEARNED) sets.push(`modules.stock_flow.${FOOD_MODEL}.learned.${e}.years=${k}`);
  return sets;
}

// The same entries as an override text: `key = value` lines, grouped by table (as crates/wasm/check.mjs).
function foodOverrides() {
  const tables = new Map();
  for (const s of foodSets()) {
    const [key, value] = s.split("=");
    const parts = key.split(".");
    const table = parts.slice(0, -1).join(".");
    if (!tables.has(table)) tables.set(table, []);
    tables.get(table).push(`${parts.at(-1)} = ${value}`);
  }
  let text = (tables.get("") || []).join("\n") + "\n";
  for (const [table, lines] of tables) if (table) text += `[${table}]\n${lines.join("\n")}\n`;
  return text;
}

/**
 * @param {number} x
 * @returns {string}
 */
function tonnes(x) {
  return Math.abs(x) >= 1e6 ? t("food_tonnes_m", { v: fmt(x / 1e6, 1) }) : t("food_tonnes_k", { v: fmt(x / 1e3, 0) });
}

// Values of one variable and region per year from a run report: {year: value}.
/**
 * @param {RunReport} report
 * @param {string} variable
 * @param {string} id
 * @returns {Record<number, number>}
 */
function seriesOf(report, variable, id) {
  const i = report.record.variables.find((v) => v.id === variable).labels.indexOf(id);
  /** @type {Record<number, number>} */
  const out = {};
  for (const f of report.record.frames) out[f.year] = f.values[variable][i];
  return out;
}

// Sum over the countries, left to right in the order of the report (the engine's num::sum adds the same way).
/**
 * @param {RunReport} report
 * @param {string} variable
 * @param {number} year
 * @returns {number}
 */
function worldOf(report, variable, year) {
  const f = report.record.frames.find((x) => x.year === year);
  return f.values[variable].reduce((a, b) => a + b);
}

function loadFood() {
  let table, regions;
  try {
    regions = JSON.parse(wasm_bindgen.data_table_loaded(FOOD_PACK, "regions.csv"));
    table = JSON.parse(wasm_bindgen.data_table_loaded(FOOD_PACK, "cereals.csv"));
  } catch (_) {
    return; // pack not built in (commercial build): no section
  }
  try {
    const names = {};
    for (const row of regions.rows) names[row[regions.header.indexOf("id")]] = row[regions.header.indexOf("name")];
    const observed = {};
    const [ci, yi, pi] = ["region", "year", "production"].map((c) => table.header.indexOf(c));
    for (const row of table.rows) {
      if (!(row[ci] in names) || row[pi] === "") continue;
      (observed[row[ci]] ||= {})[Number(row[yi])] = Number(row[pi]);
    }
    const forecast = JSON.parse(wasm_bindgen.run_loaded(FOOD_FORECAST, ""));
    const ids = Object.keys(names).sort((a, b) => names[a].localeCompare(names[b], t("locale")));
    food = { names, ids, observed, forecast, whatif: null, backtest: null, run: null };
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return;
  }
  const select = $("food-country");
  select.innerHTML = food.ids.map((id) => `<option value="${id}">${escapeHtml(food.names[id])}</option>`).join("");
  const saved = recall("food-country");
  select.value = saved && food.ids.includes(saved) ? saved : "IND";
  select.addEventListener("change", () => {
    remember("food-country", select.value);
    shareCountry(select.value);
    drawFood();
  });
  $("food-start").addEventListener("change", runFood);
  $("food-years").addEventListener("change", runFood);
  // The model as written in the scenario file; it can be changed and run again.
  $("food-model").value = foodModelText();
  $("food-model-run").addEventListener("click", runFood);
  $("food-model-reset").addEventListener("click", () => {
    $("food-model").value = foodModelText();
    runFood();
  });
  $("food-model-download").addEventListener("click", () => {
    // The whole scenario file as the page runs it, to run it in the terminal as well.
    const a = document.createElement("a");
    a.href = "data:text/plain;charset=utf-8," + encodeURIComponent(foodScenario());
    a.download = foodEdited() ? "my_cereals_backtest.toml" : "food_cereals_backtest.toml";
    a.click();
  });
  buildFoodWhatif();
  $("food").hidden = false;
  runFood();
}

function runFood() {
  const edited = foodEdited();
  $("food-years").disabled = edited;
  $("food-summary").textContent = t("food_running");
  setTimeout(() => {
    try {
      const backtest = JSON.parse(wasm_bindgen.backtest_loaded(foodScenario(), foodOverrides()));
      const run = JSON.parse(wasm_bindgen.run_loaded(foodScenario(), foodOverrides()));
      food.backtest = backtest;
      food.run = run;
      food.edited = edited;
      $("food-model-status").className = "";
      $("food-model-status").textContent = t(edited ? "food_model_ok_edited" : "food_model_ok");
    } catch (e) {
      // A mistake in the typed model is shown at the model; the results of the last model that ran stay.
      let message = e && e.message ? e.message : String(e);
      if (!/[.!?]$/.test(message)) message += ".";
      if (!edited) {
        lastError = message;
        showError();
        food.backtest = food.run = null;
      }
      $("food-model-status").className = "error";
      $("food-model-status").textContent = t("food_model_error", { message });
    }
    drawFood();
  }, 20);
}

function drawFood() {
  if (!food || !food.backtest || !food.run) return;
  const id = $("food-country").value;
  const name = food.names[id];
  const b = food.backtest.backtest;
  const pct = (x) => (x > 0 ? "+" : "") + fmt(x, 1) + " %";
  const end = b.total[b.total.length - 1];
  $("food-summary").textContent = t("food_summary", {
    n: b.regions_compared,
    sim: tonnes(end.simulated),
    obs: tonnes(end.observed),
    err: pct(end.error_percent),
    naive: pct(end.naive_error_percent),
    median: fmt(b.median_abs_error_percent, 1) + " %",
    naiveMedian: fmt(b.naive_median_abs_error_percent, 1) + " %",
    better: b.better_than_naive,
  });
  kpiCards("food-kpis", [
    { label: t("kpi_food_world", { year: end.year }), value: tonnes(end.simulated), note: t("kpi_food_data", { value: tonnes(end.observed) }) },
    { label: t("kpi_food_error"), value: fmt(b.median_abs_error_percent, 1) + " %", note: t("kpi_food_naive", { value: fmt(b.naive_median_abs_error_percent, 1) + " %" }), good: Math.sign(b.naive_median_abs_error_percent - b.median_abs_error_percent) },
    { label: t("kpi_food_better"), value: `${b.better_than_naive} / ${b.regions_compared}`, note: t("kpi_food_better_note") },
  ]);
  const r = b.regions.find((x) => x.region === id);
  $("food-country-text").textContent = r
    ? t("food_country", { name, sim: tonnes(r.simulated), obs: tonnes(r.observed), err: pct(r.error_percent), naive: pct(r.naive_error_percent) })
    : t("food_country_none", { name });

  // Chart 1961-2050: FAO data, model of the backtest, naive forecast, trends to 2050.
  const obs = food.observed[id] || {};
  const model = seriesOf(food.run, `${FOOD_MODEL}.production`, id);
  const trend = seriesOf(food.forecast, `${FOOD_MODEL}.production`, id);
  const first = b.first_year;
  const k = Number($("food-years").value);
  const naiveValue = obs[first - 1];
  const lastYear = Math.max(...Object.keys(trend).map(Number));
  const firstYear = Math.min(...Object.keys(obs).map(Number));
  const lines = [
    { key: "food_observed", color: "var(--g1)", values: obs },
    { key: "food_model", color: "var(--g3)", values: model },
    { key: "food_naive", color: "var(--mut)", dash: "6 4", values: Object.fromEntries(Object.keys(model).map((y) => [y, naiveValue])) },
    { key: "food_trend", color: "var(--g3)", dash: "2 3", values: trend },
  ];
  const max = Math.max(...lines.flatMap((l) => Object.values(l.values)));
  const [div, unit] = max >= 1e6 ? [1e6, t("food_mt")] : [1e3, t("food_kt")];
  const step = niceStep(max / div / 4 || 1);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 240, left = 46, right = 10, top = 22, bottom = 26;
  const x = (year) => left + ((year - firstYear) * (W - left - right)) / (lastYear - firstYear);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("food_chart_label", { name }))}">`;
  // Shaded: the years the model learns from.
  svg += `<rect x="${x(first - k)}" y="${top}" width="${x(first - 1) - x(first - k)}" height="${H - top - bottom}" fill="var(--line)" opacity=".6"/>`;
  svg += `<text x="${(x(first - k) + x(first - 1)) / 2}" y="${top + 12}" text-anchor="middle">${escapeHtml(t("food_learned"))}</text>`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  for (const l of lines) {
    const pts = Object.keys(l.values)
      .map(Number)
      .sort((a, c) => a - c)
      .map((year) => `${x(year).toFixed(1)},${y(l.values[year]).toFixed(1)}`)
      .join(" ");
    svg += `<polyline fill="none" stroke="${l.color}" stroke-width="2.4"${l.dash ? ` stroke-dasharray="${l.dash}"` : ""} points="${pts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${firstYear}</text>`;
  svg += `<text x="${x(first)}" y="${H - 8}" text-anchor="middle">${first}</text>`;
  svg += `<text x="${x(FOOD_LAST_DATA)}" y="${H - 8}" text-anchor="middle">${FOOD_LAST_DATA}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${lastYear}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(unit)}</text>`;
  svg += `<line id="food-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("food-chart").innerHTML = svg;
  $("food-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");

  const el = $("food-chart").firstChild;
  const showYear = (e) => {
    const box = el.getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * W;
    const year = Math.max(firstYear, Math.min(lastYear, Math.round(firstYear + ((px - left) / (W - left - right)) * (lastYear - firstYear))));
    const c = el.querySelector("#food-cursor");
    c.setAttribute("x1", x(year));
    c.setAttribute("x2", x(year));
    c.setAttribute("opacity", 0.5);
    const parts = lines.filter((l) => year in l.values).map((l) => `${t(l.key)} ${tonnes(l.values[year])}`);
    $("food-info").textContent = t("food_info", { year, parts: parts.join(" · ") });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("food-info").textContent = t("food_hint");

  // Forecast to 2050 (fixed scenario: trends of 2014-2023).
  const f = food.forecast;
  const years = f.record.frames.map((fr) => fr.year);
  const [y0, y1] = [years[0], years[years.length - 1]];
  const perPerson = seriesOf(f, `${FOOD_MODEL}.per_person`, id);
  $("food-forecast").textContent = t("food_forecast", {
    name,
    first: tonnes(trend[y0]),
    last: tonnes(trend[y1]),
    ppFirst: fmt(perPerson[y0]),
    ppLast: fmt(perPerson[y1]),
    n: food.ids.length,
    worldFirst: tonnes(worldOf(f, `${FOOD_MODEL}.production`, y0)),
    worldLast: tonnes(worldOf(f, `${FOOD_MODEL}.production`, y1)),
  });

  if (food.edited) $("food-summary").textContent = t("food_edited_note") + " " + $("food-summary").textContent;
  drawFoodCommand();
  drawFoodWhatif();
  const sources = [...new Set([...food.backtest.data, ...f.data].map((d) => `${d.attribution} (${d.license})`))];
  $("food-source").textContent = t("food_source", { sources: sources.join(" ") });
}

// The same calculations in the terminal: the backtest with the page's settings, and the forecast with
// the population factors.
function drawFoodCommand() {
  if (!food || !food.backtest) return;
  const factors = foodFactorsAreOne()
    ? ""
    : POP_FACTORS.map((f) => ` --set modules.population_ages.${f.key}=${tomlNumber(foodFactors[f.key])}`).join("");
  $("food-command").textContent =
    "systemimundi --data data backtest --scenario " +
    (food.edited ? "my_cereals_backtest.toml" : "scenarios/food_cereals_backtest.toml") +
    foodSets().map((s) => ` --set '${s}'`).join("") +
    "\nsystemimundi --data data run --scenario scenarios/food_population.toml --format csv" +
    factors;
}

// ---- Food: what if fewer or more people share the harvest? (docs/food_population.md) ------
// The forecast scenario couples the cereal model with the age-group population model. With all
// factors 1 the population is the UN projection (food.forecast); with other factors the engine runs
// the same scenario again (food.whatif) and the page compares the two.

const foodFactors = { birth_rate_factor: 1, death_rate_factor: 1, migration_factor: 1 };
const foodControls = {};
let foodWhatifPending = false;

function foodFactorsAreOne() {
  return POP_FACTORS.every((f) => foodFactors[f.key] === 1);
}

function foodWhatifOverrides() {
  let text = "[modules.population_ages]\n";
  for (const f of POP_FACTORS) text += `${f.key} = ${tomlNumber(foodFactors[f.key])}\n`;
  return text;
}

function buildFoodWhatif() {
  const box = $("food-whatif");
  box.innerHTML = "";
  for (const f of POP_FACTORS) {
    foodControls[f.key] = sliderControl(box, {
      id: "food_" + f.key,
      name: t(f.name),
      unit: t("pop_factor_unit"),
      min: f.min,
      max: f.max,
      step: 0.05,
      value: foodFactors[f.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < f.min || v > f.max) return foodControls[f.key].set(foodFactors[f.key]);
        foodFactors[f.key] = v;
        scheduleFoodWhatif();
      },
    });
  }
  $("food-whatif-reset").addEventListener("click", () => {
    for (const f of POP_FACTORS) {
      foodFactors[f.key] = 1;
      foodControls[f.key].set(1);
    }
    runFoodWhatif();
  });
}

function scheduleFoodWhatif() {
  if (foodWhatifPending) return;
  foodWhatifPending = true;
  requestAnimationFrame(() => {
    foodWhatifPending = false;
    runFoodWhatif();
  });
}

function runFoodWhatif() {
  if (!food) return;
  try {
    food.whatif = foodFactorsAreOne() ? null : JSON.parse(wasm_bindgen.run_loaded(FOOD_FORECAST, foodWhatifOverrides()));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    food.whatif = null;
  }
  drawFoodWhatif();
  drawFoodCommand();
}

function drawFoodWhatif() {
  if (!food || !food.forecast) return;
  if (!food.whatif) {
    $("food-whatif-text").textContent = t("food_whatif_same");
    $("food-whatif-kpis").innerHTML = "";
    return;
  }
  const id = $("food-country").value;
  const [base, w] = [food.forecast, food.whatif];
  const year = base.record.frames[base.record.frames.length - 1].year;
  const at = (report, variable) => seriesOf(report, variable, id)[year];
  // World per person: all countries' cereals over all countries' people (sums left to right).
  const worldPp = (report) =>
    (worldOf(report, `${FOOD_MODEL}.production`, year) * 1000) / worldOf(report, "population_ages.total", year);
  const people = (x) => fmt(x / 1e6, 1) + " " + t("pop_unit_millions");
  const pp = at(w, `${FOOD_MODEL}.per_person`), unPp = at(base, `${FOOD_MODEL}.per_person`);
  kpiCards("food-whatif-kpis", [
    { label: food.names[id], value: fmt(pp) + " kg", note: t("kpi_default", { value: fmt(unPp) + " kg" }), good: Math.sign(pp - unPp) },
    { label: t("kpi_food_world_pp", { year }), value: fmt(worldPp(w)) + " kg", note: t("kpi_default", { value: fmt(worldPp(base)) + " kg" }), good: Math.sign(worldPp(w) - worldPp(base)) },
  ]);
  $("food-whatif-text").textContent = t("food_whatif", {
    name: food.names[id],
    people: people(at(w, "population_ages.total")),
    unPeople: people(at(base, "population_ages.total")),
    pp: fmt(at(w, `${FOOD_MODEL}.per_person`)),
    unPp: fmt(at(base, `${FOOD_MODEL}.per_person`)),
    n: food.ids.length,
    worldPp: fmt(worldPp(w)),
    unWorldPp: fmt(worldPp(base)),
  });
}
