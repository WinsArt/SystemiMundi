// SystemiMundi web page: water allocation teaching model.
//
// All calculations happen in the WebAssembly engine (crates/wasm), the same code as the terminal
// tool. This file only builds the scenario changes ("overrides"), calls the engine and draws.
//
// Provided by the build (web/build.mjs):
//   wasm_bindgen  – the engine (functions run, assumptions, compare_water, sweep_water, version)
//   WASM_BASE64   – the engine binary
//   SCENARIO      – text of scenarios/water_reference.toml
//   REFERENCE     – compare500 from reference/referenz.json (for the self-test)
// From i18n.js:
//   I18N          – all texts (currently English only)
"use strict";

const MODULE = "water_allocation";
const SCENARIO_FILE = "scenarios/water_reference.toml";

// Parameters shown in the beginner view; all others only in the expert view.
const BASIC_PARAMS = ["mean", "drought"];
// Parameters the engine expects as whole numbers.
const INTEGER_PARAMS = ["split_years"];
// Step size for parameters whose range is too small for steps of 1.
const PARAM_STEP = { drought_factor: 0.05 };
const RULE_KEYS = ["majority", "veto", "lottery", "council"];
const METRICS = [
  { key: "peace", title: "metric_peace", better: "better_high" },
  { key: "worst", title: "metric_worst", better: "better_high" },
  { key: "lost", title: "metric_lost", better: "better_low" },
];
// Sensitivity section: steps across the range and tie margin (percentage points), as in the CLI.
const SWEEP_STEPS = 21;
const SWEEP_TIE = 0.1;
// Largest seed the engine accepts, and the upper end for "Random weather" (short numbers are
// easier to note down and type in again).
const SEED_MAX = 4294967295;
const WEATHER_RANDOM_MAX = 9999;
const RUN_LIMITS = {
  years: { min: 5, max: 100, step: 1 },
  runs: { min: 50, max: 2000, step: 50 },
};

const $ = (id) => document.getElementById(id);

// ---- Language -----------------------------------------------------------------------------

// The page language. Only "en" exists at the moment (see i18n.js).
const lang = "en";

// Text for `key` in the current language, with {placeholders} filled from `vars`.
// Texts missing in another language fall back to English, so nothing ever shows up empty.
function t(key, vars = {}) {
  let text = I18N[lang][key];
  if (text === undefined) {
    text = I18N.en[key];
  }
  if (text === undefined) return key;
  return text.replace(/\{(\w+)\}/g, (m, name) => (name in vars ? vars[name] : m));
}

// Nested tables (rule, group, param) with the same fallback.
function tTable(table, key) {
  const own = I18N[lang][table] && I18N[lang][table][key];
  return own !== undefined ? own : I18N.en[table][key];
}

const ruleName = (key) => tTable("rule", key).name;
const groupName = (name) => tTable("group", name) || name;
const fmt = (x, digits = 0) =>
  x.toLocaleString(t("locale"), { minimumFractionDigits: digits, maximumFractionDigits: digits });

// Texts that are part of index.html.
function applyStaticTexts() {
  document.documentElement.lang = lang;
  document.title = t("page_title");
  for (const el of document.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
  for (const el of document.querySelectorAll("[data-i18n-html]")) el.innerHTML = t(el.dataset.i18nHtml);
  for (const el of document.querySelectorAll("[data-i18n-label]")) {
    el.setAttribute("aria-label", t(el.dataset.i18nLabel));
    el.title = t(el.dataset.i18nLabel);
  }
  $("version").textContent = t("engine", { version: wasm_bindgen.version() });
}

// ---- State --------------------------------------------------------------------------------
// Only values that differ from the scenario file are kept. They become TOML overrides.

let defaults; // { seed, years, rule, params: {key: value}, groups: [{name, pop, need}] }
let assumptionList; // from the engine: [{id, value, unit, range, source, description}]
const state = { seed: null, years: null, rule: null, params: {}, groups: null, runs: 500 };
// Groups and water of a real country (engine: `water_sectors`), or null for the invented example.
let place = null;
const PLACE_PACK = "wdi_water_sectors_2026";
const PLACE_YEAR = 2022;
let lastReport = null;

const current = {
  seed: () => (state.seed !== null ? state.seed : defaults.seed),
  years: () => (state.years !== null ? state.years : defaults.years),
  rule: () => (state.rule !== null ? state.rule : defaults.rule),
  groups: () => (state.groups !== null ? state.groups : defaults.groups),
  param: (key) => (key in state.params ? state.params[key] : defaults.params[key]),
};

// ---- Engine calls -------------------------------------------------------------------------

let lastError = null;

function engine(fn, ...args) {
  try {
    const text = wasm_bindgen[fn](SCENARIO, ...args);
    lastError = null;
    $("error").hidden = true;
    return JSON.parse(text);
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    throw e;
  }
}

function showError() {
  if (lastError === null) return;
  // Engine messages are technical and in English in both languages.
  $("error").textContent = t("engine_error", { message: lastError });
  $("error").hidden = false;
}

// A number as TOML: integers without decimal point, everything else in JavaScript's shortest
// round-trip form, which TOML reads back to the same f64.
function tomlNumber(x) {
  if (!Number.isFinite(x)) throw new Error("number expected");
  return String(x);
}

function tomlString(s) {
  return JSON.stringify(s); // JSON string escapes are valid TOML basic strings for our names
}

// TOML text with every changed value, same shape as the scenario file.
function overridesToml() {
  let top = "";
  if (state.seed !== null) top += `seed = ${state.seed}\n`;
  if (state.years !== null) top += `years = ${state.years}\n`;
  let module = "";
  if (state.rule !== null) module += `rule = ${tomlString(state.rule)}\n`;
  // A real country: its groups, mean and spread always (they differ from the scenario file).
  if (state.groups !== null || place) {
    const items = current.groups().map(
      (g) => `{ name = ${tomlString(g.name)}, pop = ${tomlNumber(g.pop)}, need = ${tomlNumber(g.need)} }`,
    );
    module += `groups = [${items.join(", ")}]\n`;
  }
  let params = "";
  for (const [k, v] of Object.entries(changedParams())) params += `${k} = ${tomlNumber(v)}\n`;
  let text = top;
  if (module) text += `[modules.${MODULE}]\n${module}`;
  if (params) text += `[modules.${MODULE}.params]\n${params}`;
  if (place) {
    const s = place.sectors;
    text +=
      `[modules.${MODULE}.sectors]\nregion = ${tomlString(s.region)}\nyear = ${s.year}\n` +
      `mean = ${tomlNumber(s.mean)}\nsource = ${tomlString(s.source)}\n`;
  }
  return text;
}

// Parameters that differ from the scenario file: the changed ones, and mean and spread of a real country.
function changedParams() {
  const out = {};
  if (place) for (const k of ["mean", "spread"]) out[k] = current.param(k);
  return Object.assign(out, state.params);
}

// The same changes as `--set` arguments for the terminal.
function terminalCommand() {
  const sets = [];
  if (state.seed !== null) sets.push(`seed=${state.seed}`);
  if (state.years !== null) sets.push(`years=${state.years}`);
  if (state.rule !== null) sets.push(`modules.${MODULE}.rule=${state.rule}`);
  for (const [k, v] of Object.entries(changedParams())) sets.push(`modules.${MODULE}.params.${k}=${tomlNumber(v)}`);
  if (state.groups !== null || place) {
    const items = current.groups().map((g) => `{name=${tomlString(g.name)},pop=${g.pop},need=${g.need}}`);
    sets.push(`modules.${MODULE}.groups=[${items.join(",")}]`);
  }
  if (place) {
    const s = place.sectors;
    sets.push(
      `modules.${MODULE}.sectors={region=${tomlString(s.region)},year=${s.year},mean=${s.mean},source=${tomlString(s.source)}}`,
    );
  }
  const quote = (s) => (/^[\w.=-]+$/.test(s) ? s : `'${s.replace(/'/g, "'\\''")}'`);
  // One line: works in PowerShell and in bash (single quotes protect the group list in both).
  return ["systemimundi run --scenario " + SCENARIO_FILE, ...sets.map((s) => "--set " + quote(s))].join(" ");
}

// ---- Building the controls ----------------------------------------------------------------

function readDefaults() {
  const report = engine("run", "years = 1");
  const params = {};
  const groups = [];
  for (const a of assumptionList) {
    const parts = a.id.split(".");
    if (parts[1] === "group") {
      let g = groups.find((x) => x.name === parts[2]);
      if (!g) groups.push((g = { name: parts[2], pop: 0, need: 0 }));
      g[parts[3]] = a.value;
    } else {
      params[parts[1]] = a.value;
    }
  }
  // seed and years come from the scenario file itself
  const years = Number((SCENARIO.match(/^years\s*=\s*(\d+)/m) || [])[1]);
  return { seed: report.seed, years, rule: report.summary[MODULE].rule, params, groups };
}

function sliderControl(container, { id, name, unit, min, max, step, value, meta, onChange }) {
  const div = document.createElement("div");
  div.className = "ctl";
  div.innerHTML = `
    <div class="top"><label for="r_${id}"></label>
      <span><input type="number" id="n_${id}" min="${min}" max="${max}" step="${step}"> <span class="unit"></span></span></div>
    <input type="range" id="r_${id}" min="${min}" max="${max}" step="${step}">
    ${meta ? `<div class="meta"></div>` : ""}`;
  // Texts via textContent: names and sources never become markup.
  div.querySelector("label").textContent = name;
  div.querySelector(".unit").textContent = unit;
  div.querySelector("input[type=number]").setAttribute("aria-label", `${name} ${t("number_suffix")}`);
  if (meta) div.querySelector(".meta").textContent = meta;
  container.appendChild(div);
  const range = div.querySelector("input[type=range]");
  const number = div.querySelector("input[type=number]");
  const set = (v) => {
    range.value = v;
    number.value = v;
  };
  set(value);
  range.addEventListener("input", () => {
    number.value = range.value;
    onChange(Number(range.value));
  });
  number.addEventListener("change", () => {
    const v = Number(number.value);
    if (number.value === "" || !Number.isFinite(v)) return set(range.value);
    range.value = v;
    onChange(v);
  });
  return { div, set };
}

const controls = {}; // param key -> {div, set}

function buildControls() {
  const box = $("controls");
  box.innerHTML = "";
  for (const a of assumptionList) {
    const key = a.id.split(".")[1];
    if (key === "group") continue;
    // Unknown parameters (new in the engine) fall back to the engine's English description.
    const text = tTable("param", key) || { name: a.description, unit: a.unit };
    const [min, max] = a.range || [0, Math.max(1, a.value * 2)];
    const step = PARAM_STEP[key] || (Number.isInteger(a.value) && max - min >= 5 ? 1 : (max - min) / 100);
    const digits = Number.isInteger(a.value) ? 0 : 2;
    const c = sliderControl(box, {
      id: key,
      name: text.name,
      unit: text.unit,
      min,
      max,
      step,
      value: current.param(key),
      meta: t("default_range_source", { value: fmt(a.value, digits), min: fmt(min), max: fmt(max), source: a.source }),
      onChange: (v) => {
        if (INTEGER_PARAMS.includes(key) && !Number.isInteger(v)) {
          v = Math.round(v); // the engine expects a whole number here
          c.set(v);
        }
        if (v === defaults.params[key]) delete state.params[key];
        else state.params[key] = v;
        c.div.classList.toggle("changed", key in state.params);
        schedule();
      },
    });
    c.div.classList.toggle("changed", key in state.params);
    if (!BASIC_PARAMS.includes(key)) c.div.classList.add("expert-only");
    controls[key] = c;
  }

  const runBox = $("run-controls");
  runBox.innerHTML = "";
  controls.years = sliderControl(runBox, {
    id: "years",
    ...tTable("param", "years"),
    ...RUN_LIMITS.years,
    value: current.years(),
    onChange: (v) => {
      state.years = v === defaults.years ? null : v;
      schedule();
    },
  });
  controls.runs = sliderControl(runBox, {
    id: "runs",
    ...tTable("param", "runs"),
    ...RUN_LIMITS.runs,
    value: state.runs,
    onChange: (v) => {
      state.runs = v;
      schedule();
    },
  });
  // The weather run number (seed) is chosen in section 3, next to the run it changes.
  $("weather-no").value = current.seed();

  buildGroups();
}

function buildGroups() {
  const groups = current.groups();
  const table = $("groups");
  table.innerHTML = `<tr><th>${t("th_group")}</th><th>${t("th_share")}</th><th>${t("th_demand")}</th></tr>`;
  groups.forEach((g, i) => {
    const row = table.insertRow();
    row.insertCell().textContent = groupName(g.name);
    for (const [k, max, label] of [
      ["pop", 100, "group_share"],
      ["need", 200, "group_demand"],
    ]) {
      const input = document.createElement("input");
      Object.assign(input, { type: "number", min: k === "need" ? 1 : 0, max, step: 1, value: g[k] });
      input.setAttribute("aria-label", t(label, { group: groupName(g.name) }));
      input.addEventListener("change", () => {
        const v = Number(input.value);
        if (input.value === "" || !Number.isFinite(v)) return buildGroups();
        const next = current.groups().map((x) => ({ ...x }));
        next[i][k] = v;
        const same = next.every((x, j) => x.pop === defaults.groups[j].pop && x.need === defaults.groups[j].need);
        state.groups = same ? null : next;
        schedule();
      });
      row.insertCell().appendChild(input);
    }
  });
}

function buildRules() {
  const box = $("rules");
  box.innerHTML = "";
  for (const key of RULE_KEYS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "rule";
    b.setAttribute("role", "radio");
    b.dataset.rule = key;
    const name = document.createElement("b");
    name.textContent = ruleName(key);
    const text = document.createElement("span");
    text.textContent = tTable("rule", key).text;
    b.append(name, text);
    b.addEventListener("click", () => chooseRule(key));
    // Radio group keyboard pattern: one Tab stop, arrow keys move and choose.
    b.addEventListener("keydown", (e) => {
      const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      if (!step) return;
      e.preventDefault();
      const next = RULE_KEYS[(RULE_KEYS.indexOf(key) + step + RULE_KEYS.length) % RULE_KEYS.length];
      chooseRule(next);
      box.querySelector(`[data-rule="${next}"]`).focus();
    });
    box.appendChild(b);
  }
}

function chooseRule(key) {
  state.rule = key === defaults.rule ? null : key;
  drawRules(); // at once, so focus and checked state move together
  schedule();
}

// ---- Drawing ------------------------------------------------------------------------------

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
}

function drawRules() {
  for (const b of $("rules").querySelectorAll("button")) {
    const checked = b.dataset.rule === current.rule();
    b.setAttribute("aria-checked", checked);
    b.tabIndex = checked ? 0 : -1;
  }
}

function drawRun(report) {
  const frames = report.record.frames;
  const satVar = report.record.variables.find((v) => v.id === "water.satisfaction");
  const names = satVar.labels.map(groupName);
  const summary = report.summary[MODULE];
  const splitAt = current.param("split_at");
  const W = 640, H = 250, left = 34, right = 10, top = 10, bottom = 26;
  const x = (j) => left + (frames.length === 1 ? 0 : (j * (W - left - right)) / (frames.length - 1));
  const y = (v) => top + ((100 - v) * (H - top - bottom)) / 100;

  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("chart_label", { years: frames.length }))}">`;
  frames.forEach((f, j) => {
    if (f.values["water.blocked"][0] === 1) {
      const title = escapeHtml(t("year", { year: f.year }) + ": " + t("chart_blocked"));
      svg += `<rect x="${x(j) - 3}" y="${top}" width="6" height="${H - top - bottom}" fill="var(--bad)" opacity=".15"><title>${title}</title></rect>`;
    }
  });
  for (const v of [0, 25, 50, 75, 100]) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${v}</text>`;
  }
  svg += `<line x1="${left}" x2="${W - right}" y1="${y(splitAt)}" y2="${y(splitAt)}" stroke="var(--mut)" stroke-dasharray="6 4"/>`;
  names.forEach((_, i) => {
    const pts = frames.map((f, j) => `${x(j).toFixed(1)},${y(f.values["water.satisfaction"][i]).toFixed(1)}`);
    svg += `<polyline fill="none" stroke="var(--g${(i % 4) + 1})" stroke-width="2.2" stroke-linejoin="round" points="${pts.join(" ")}"/>`;
  });
  svg += `<text x="${left}" y="${H - 8}">${escapeHtml(t("year", { year: frames[0].year }))}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${escapeHtml(t("year", { year: frames[frames.length - 1].year }))}</text>`;
  svg += `<line id="cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("chart").innerHTML = svg;

  $("legend").innerHTML =
    names.map((n, i) => `<span><i style="background:var(--g${(i % 4) + 1})"></i>${escapeHtml(n)}</span>`).join("") +
    `<span><i style="border-top:2px dashed var(--mut);height:0"></i>${escapeHtml(t("chart_threshold"))}</span>` +
    `<span><i style="background:var(--bad);opacity:.3;height:10px"></i>${escapeHtml(t("chart_blocked"))}</span>`;

  const el = $("chart").firstChild;
  const showYear = (e) => {
    const b = el.getBoundingClientRect();
    const px = ((e.clientX - b.left) / b.width) * W;
    const j = Math.max(0, Math.min(frames.length - 1, Math.round(((px - left) / (W - left - right)) * (frames.length - 1))));
    const f = frames[j];
    const c = el.querySelector("#cursor");
    c.setAttribute("x1", x(j));
    c.setAttribute("x2", x(j));
    c.setAttribute("opacity", 0.5);
    $("year-info").textContent = t("year_info", {
      year: f.year,
      water: fmt(f.values["water.supply"][0]),
      blocked: f.values["water.blocked"][0] === 1 ? t("year_blocked") : "",
      values: names.map((n, i) => `${n} ${fmt(f.values["water.satisfaction"][i])}`).join(", "),
    });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("year-info").textContent = t("year_hint");

  const split = names
    .map((n, i) => (summary.split[i] !== null ? t("verdict_from", { group: n, year: frames[summary.split[i] - 1].year }) : null))
    .filter(Boolean);
  $("verdict").textContent = split.length ? t("verdict_split", { groups: split.join(", ") }) : t("verdict_none");
  $("weather-no").value = current.seed();
  drawWeather(frames, { W, left, right });

  const head =
    `<tr><th>${t("th_year")}</th><th>${t("th_water")}</th>` +
    names.map((n) => `<th>${escapeHtml(n)}</th>`).join("") +
    `<th>${t("th_blocked")}</th></tr>`;
  const rows = frames.map(
    (f) =>
      `<tr><td>${f.year}</td><td>${fmt(f.values["water.supply"][0])}</td>` +
      f.values["water.satisfaction"].map((v) => `<td>${fmt(v)}</td>`).join("") +
      `<td>${f.values["water.blocked"][0] === 1 ? t("yes") : ""}</td></tr>`,
  );
  $("table").innerHTML = `<table>${head}${rows.join("")}</table>`;
}

// Describes the weather of the shown run: the water of each year (as computed by the engine,
// variable water.supply) against the total demand of the groups. Display only; nothing here feeds
// back into a result.
function drawWeather(frames, { W, left, right }) {
  const water = frames.map((f) => f.values["water.supply"][0]);
  const need = current.groups().reduce((s, g) => s + g.need, 0);
  const short = water.filter((w) => w < need);
  let lowest = 0;
  water.forEach((w, j) => {
    if (w < water[lowest]) lowest = j;
  });
  const average = water.reduce((s, w) => s + w, 0) / water.length;
  $("weather-text").textContent = t("weather_text", {
    min: fmt(Math.min(...water)),
    max: fmt(Math.max(...water)),
    average: fmt(average),
    share: need > 0 ? fmt((100 * average) / need) : "–",
    need: fmt(need),
    short: short.length,
    years: frames.length,
    lowest: frames[lowest].year,
  }) + " " + t("weather_same");

  // Bar strip with the same x positions as the satisfaction chart above.
  const H = 90, top = 6, bottom = 18;
  const span = (W - left - right) / frames.length;
  const cx = (j) => left + (frames.length === 1 ? 0 : (j * (W - left - right)) / (frames.length - 1));
  const highest = Math.max(need, ...water) * 1.05 || 1;
  const y = (v) => top + ((highest - v) * (H - top - bottom)) / highest;
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("water_chart_label", { years: frames.length }))}">`;
  const bw = Math.max(1, Math.min(14, span * 0.7));
  water.forEach((w, j) => {
    const isShort = w < need;
    const title = escapeHtml(t("year_water", { year: frames[j].year, water: fmt(w) }) + (isShort ? " – " + t("water_short") : ""));
    svg +=
      `<rect x="${(cx(j) - bw / 2).toFixed(1)}" y="${y(w).toFixed(1)}" width="${bw.toFixed(1)}" height="${(y(0) - y(w)).toFixed(1)}" ` +
      `fill="var(${isShort ? "--g3" : "--accent"})" opacity="${isShort ? 0.9 : 0.45}"><title>${title}</title></rect>`;
  });
  svg += `<line x1="${left}" x2="${W - right}" y1="${y(0)}" y2="${y(0)}" stroke="var(--line)"/>`;
  svg += `<line x1="${left}" x2="${W - right}" y1="${y(need).toFixed(1)}" y2="${y(need).toFixed(1)}" stroke="var(--fg)" stroke-dasharray="6 4" opacity=".6"/>`;
  svg += `<text x="${left - 6}" y="${(y(need) + 4).toFixed(1)}" text-anchor="end">${fmt(need)}</text>`;
  svg += `<text x="${left - 6}" y="${y(0) + 4}" text-anchor="end">0</text></svg>`;
  $("water-chart").innerHTML = svg;
  $("water-legend").innerHTML =
    `<span><b>${escapeHtml(t("water_caption"))}</b></span>` +
    `<span><i style="background:var(--accent);opacity:.45;height:10px"></i>${escapeHtml(t("water_enough"))}</span>` +
    `<span><i style="background:var(--g3);height:10px"></i>${escapeHtml(t("water_short"))}</span>` +
    `<span><i style="border-top:2px dashed var(--fg);height:0;opacity:.6"></i>${escapeHtml(t("water_need"))}</span>`;
}

function drawCompare(rows) {
  $("compare-hint").innerHTML = t("hint_compare_html", { runs: fmt(state.runs) });
  $("bars").innerHTML = METRICS.map(
    (m) =>
      `<div class="metric"><h3>${t(m.title)} <span class="hint">(${t(m.better)})</span></h3>` +
      rows
        .map((r) => {
          const v = r[m.key];
          const sel = r.rule === current.rule() ? " sel" : "";
          return `<div class="bar${sel}"><span>${escapeHtml(ruleName(r.rule))}</span><div class="track" role="presentation"><div class="fill" style="width:${Math.max(0, Math.min(100, v))}%"></div></div><span class="num">${fmt(v)} %</span></div>`;
        })
        .join("") +
      "</div>",
  ).join("");
}

// ---- Sensitivity --------------------------------------------------------------------------

let sweepResult = null;

function paramLabel(key) {
  const text = tTable("param", key);
  return text ? text : { name: key, unit: "" };
}

function buildSweepControls() {
  const params = $("sens-param");
  const keep = params.value;
  params.innerHTML = "";
  for (const a of assumptionList) {
    const key = a.id.split(".")[1];
    if (key === "group" || !a.range) continue;
    const o = document.createElement("option");
    o.value = key;
    o.textContent = paramLabel(key).name;
    params.appendChild(o);
  }
  params.value = keep || "mean";
  const metrics = $("sens-metric");
  const keepMetric = metrics.value;
  metrics.innerHTML = "";
  for (const m of METRICS) {
    const o = document.createElement("option");
    o.value = m.key;
    o.textContent = `${t(m.title)} (${t(m.better)})`;
    metrics.appendChild(o);
  }
  metrics.value = keepMetric || "peace";
}

function sweepCommand() {
  const base = terminalCommand().replace(/^systemimundi run/, "systemimundi sweep");
  return `${base} --param ${$("sens-param").value} --metric ${$("sens-metric").value} --steps ${SWEEP_STEPS} --runs ${state.runs} --tie ${SWEEP_TIE}`;
}

function runSweep() {
  $("sens-status").textContent = t("sens_running");
  setTimeout(() => {
    try {
      sweepResult = engine("sweep_water", overridesToml(), $("sens-param").value, SWEEP_STEPS, state.runs, $("sens-metric").value, SWEEP_TIE);
      drawSweep();
    } catch (e) {
      console.error(e);
      $("sens-status").textContent = "";
    }
  }, 20);
}

// Called whenever assumptions change: an old result no longer matches the settings.
function markSweepStale() {
  $("sens-command").textContent = sweepCommand();
  if (sweepResult) $("sens-status").textContent = t("sens_stale");
}

function rankingText(ranking) {
  return ranking.map((place) => place.map(ruleName).join(" = ")).join(" > ");
}

function drawSweep() {
  const r = sweepResult;
  const metric = METRICS.find((m) => m.key === r.metric);
  const label = paramLabel(r.param);
  const digits = Number.isInteger(r.range[0]) && Number.isInteger(r.range[1]) && r.range[1] - r.range[0] >= 5 ? 0 : 2;
  const num = (x) => fmt(x, Number.isInteger(x) ? 0 : digits);
  $("sens-status").textContent = t("sens_note", { steps: r.points.length, runs: fmt(r.runs), tie: fmt(r.tie, 1) });

  // Chart: key figure (y, percent) over the parameter value (x), one line per rule.
  const W = 640, H = 260, left = 40, right = 12, top = 10, bottom = 30;
  const [lo, hi] = r.range;
  const values = r.points.flatMap((p) => p.rows.map((row) => row[r.metric]));
  const yMax = Math.max(10, Math.ceil(Math.max(...values) / 10) * 10);
  const x = (v) => left + ((v - lo) * (W - left - right)) / (hi - lo);
  const y = (v) => top + ((yMax - v) * (H - top - bottom)) / yMax;
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("sens_axis", { metric: t(metric.title), param: label.name }))}">`;
  for (let v = 0; v <= yMax; v += yMax / 4) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`;
  }
  // Current value of the parameter.
  if (r.current >= lo && r.current <= hi) {
    svg += `<line x1="${x(r.current)}" x2="${x(r.current)}" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" stroke-dasharray="4 4" opacity=".6"><title>${escapeHtml(t("sens_current_line"))}</title></line>`;
  }
  RULE_KEYS.forEach((rule, i) => {
    const pts = r.points.map((p) => {
      const row = p.rows.find((rw) => rw.rule === rule);
      return `${x(p.value).toFixed(1)},${y(row[r.metric]).toFixed(1)}`;
    });
    svg += `<polyline fill="none" stroke="var(--g${i + 1})" stroke-width="2.2" stroke-linejoin="round" points="${pts.join(" ")}"/>`;
  });
  svg += `<text x="${left}" y="${H - 8}">${escapeHtml(num(lo))}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${escapeHtml(num(hi) + " " + label.unit)}</text>`;
  svg += `<text x="${(left + W - right) / 2}" y="${H - 8}" text-anchor="middle">${escapeHtml(label.name)}</text></svg>`;
  $("sens-chart").innerHTML = svg;
  $("sens-legend").innerHTML =
    RULE_KEYS.map((rule, i) => `<span><i style="background:var(--g${i + 1})"></i>${escapeHtml(ruleName(rule))}</span>`).join("") +
    `<span><i style="border-top:2px dashed var(--fg);height:0;opacity:.6"></i>${escapeHtml(t("sens_current_line"))}</span>`;

  // Text: ranking now, then every real reversal.
  const lines = [t("sens_ranking_now", { value: num(r.current), unit: label.unit, ranking: rankingText(r.ranking_at_current) })];
  const reversals = r.flips.filter((f) => f.overtakes.length > 0);
  for (const f of reversals) {
    for (const [a, b] of f.overtakes) {
      lines.push(t("sens_overtake", { a: ruleName(a), b: ruleName(b), from: num(f.between[0]), to: num(f.between[1]), unit: label.unit }));
    }
  }
  if (reversals.length === 0) lines.push(t("sens_none"));
  if (r.flips.length > reversals.length) lines.push(t("sens_ties"));
  $("sens-text").innerHTML = lines.map((l) => `<p>${escapeHtml(l)}</p>`).join("");

  const head = `<tr><th>${escapeHtml(label.name)}</th>` + RULE_KEYS.map((k) => `<th>${escapeHtml(ruleName(k))}</th>`).join("") + "</tr>";
  const rows = r.points.map(
    (p) =>
      `<tr><td>${num(p.value)}</td>` +
      RULE_KEYS.map((k) => `<td>${fmt(p.rows.find((rw) => rw.rule === k)[r.metric], 1)}</td>`).join("") +
      "</tr>",
  );
  $("sens-tablebox").innerHTML = `<table>${head}${rows.join("")}</table>`;
  $("sens-command").textContent = sweepCommand();
}

// ---- Update cycle -------------------------------------------------------------------------

let pending = false;
function schedule() {
  if (pending) return;
  pending = true;
  requestAnimationFrame(() => {
    pending = false;
    update();
  });
}

function update() {
  const overrides = overridesToml();
  try {
    lastReport = engine("run", overrides);
    drawRules();
    drawRun(lastReport);
    drawCompare(engine("compare_water", overrides, state.runs));
    drawHarvest();
    $("command").textContent = terminalCommand();
    markSweepStale();
  } catch (e) {
    console.error(e);
  }
}

// Chooses weather run number `v` (the seed). Invalid input falls back to the current number.
function setWeather(v) {
  if (!Number.isInteger(v) || v < 0 || v > SEED_MAX) v = current.seed();
  state.seed = v === defaults.seed ? null : v;
  $("weather-no").value = v;
  schedule();
}

// ---- Whose water? A real country ----------------------------------------------------------
// The engine reads groups and water of a country from the pack (`water_sectors`, same JSON as
// `systemimundi water-sectors`); the page puts them over the scenario like any other change. Without
// the pack (commercial build) the choice stays hidden.

function buildPlaces() {
  let table;
  try {
    table = JSON.parse(wasm_bindgen.data_table_loaded(PLACE_PACK, "regions.csv"));
  } catch (_) {
    return; // pack not built in
  }
  const [ci, ni] = ["id", "name"].map((c) => table.header.indexOf(c));
  const rows = [...table.rows].sort((a, b) => a[ni].localeCompare(b[ni], t("locale")));
  const select = $("place-select");
  select.innerHTML =
    `<option value="">${escapeHtml(t("place_invented"))}</option>` +
    rows.map((r) => `<option value="${escapeHtml(r[ci])}">${escapeHtml(r[ni])}</option>`).join("");
  select.addEventListener("change", () => setPlace(select.value));
  $("place").hidden = false;
}

function setPlace(id) {
  try {
    place = id ? JSON.parse(wasm_bindgen.water_sectors_loaded(id, PLACE_YEAR)) : null;
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    place = null;
    $("place-select").value = "";
  }
  if (place) place.name = $("place-select").selectedOptions[0].textContent;
  // The country's values become the starting values; changes made for another country are dropped.
  state.groups = null;
  delete state.params.mean;
  delete state.params.spread;
  // Starting values and ranges: the scenario file with the country's values from the engine.
  assumptionList = engine("assumptions", place ? place.overrides : "");
  defaults = readDefaults();
  buildControls();
  buildSweepControls();
  drawPlace();
  update();
}

function drawPlace() {
  if (!place) {
    $("place-text").textContent = "";
    $("place-reported").textContent = "";
    $("place-old").textContent = "";
    $("place-source").textContent = "";
    return;
  }
  const pct = (x) => fmt(x, 1) + " %";
  const [agri, ind, dom] = place.withdrawal_percent;
  const [jobsAgri, jobsInd, jobsSrv] = place.employment_percent;
  // In a drought year the water is drought_factor × mean (docs/formulas/water.md).
  const verdict =
    place.mean < 100 ? "place_short" : place.mean * defaults.params.drought_factor < 100 ? "place_tight" : "place_enough";
  $("place-text").textContent = t("place_text", {
    name: place.name,
    year: place.year,
    agri: pct(agri),
    ind: pct(ind),
    dom: pct(dom),
    jobsAgri: pct(jobsAgri),
    jobsInd: pct(jobsInd),
    jobsSrv: pct(jobsSrv),
    stress: pct(place.water_stress_percent),
    mean: fmt(place.mean, 0),
    verdict: t(verdict),
  });
  // When the values were last reported: a value "of 2022" may be repeated from an older report.
  const since = (year, earlier) => (earlier ? t("place_or_earlier", { year }) : String(year));
  $("place-reported").textContent = t("place_reported", {
    withdrawal: since(place.withdrawal_since, place.withdrawal_since_or_earlier),
    stress: since(place.water_stress_since, place.water_stress_since_or_earlier),
  });
  // Values last reported old_after_years or more before the year shown are flagged by the engine
  // (withdrawal_old, water_stress_old; docs/water_sectors.md).
  const old = [];
  if (place.withdrawal_old)
    old.push(t("place_old_withdrawal", { since: since(place.withdrawal_since, place.withdrawal_since_or_earlier) }));
  if (place.water_stress_old)
    old.push(t("place_old_stress", { since: since(place.water_stress_since, place.water_stress_since_or_earlier) }));
  $("place-old").textContent = old.length
    ? t("place_old", { years: place.old_after_years, year: place.year, items: old.join("; ") })
    : "";
  $("place-source").textContent = t("place_source", { source: place.sectors.source });
}

// ---- Water and harvest (docs/water_harvest.md) ---------------------------------------------
// For a real country with cereal and irrigation data, the cereal model runs together with the water
// model: scenarios/water_harvest_egypt.toml with the page's water settings and the country as region.
// The chart follows every change at once; the comparison of the rules (HARVEST_RUNS runs each) is
// calculated a moment after the last change.

const HARVEST_PACK = "fao_land_use_2026";
const HARVEST_RUNS = 100;
const HARVEST_WAIT_MS = 300;
let harvestRegions = null; // ids with irrigation data; null without the pack (commercial build)
let harvestTimer = null;

function loadHarvest() {
  try {
    const table = JSON.parse(wasm_bindgen.data_table_loaded(HARVEST_PACK, "regions.csv"));
    const ci = table.header.indexOf("id");
    harvestRegions = new Set(table.rows.map((r) => r[ci]));
  } catch (_) {
    harvestRegions = null; // pack not built in: no section
  }
}

// Calls `fn` with the page's water settings and `seed` and `rule` always written out: the harvest
// scenario has its own seed and rule, which the water page's defaults must not fall back to.
function withSeedAndRule(seed, rule, fn) {
  const saved = [state.seed, state.rule];
  [state.seed, state.rule] = [seed, rule];
  try {
    return fn();
  } finally {
    [state.seed, state.rule] = saved;
  }
}

// The page's water settings (as for the water run) with `seed` and `rule`, and the country as the
// scenario's only region.
function harvestOverrides(seed, rule) {
  return withSeedAndRule(seed, rule, overridesToml) + `[regions]\nids = [${tomlString(place.region)}]\n`;
}

function harvestRun(seed, rule) {
  return JSON.parse(wasm_bindgen.run_loaded(HARVEST_SCENARIO, harvestOverrides(seed, rule)));
}

function drawHarvest() {
  clearTimeout(harvestTimer);
  const shown = Boolean(place && harvestRegions && harvestRegions.has(place.region));
  $("harvest").hidden = !shown;
  if (!shown) return;
  const id = place.region;
  let run;
  try {
    run = harvestRun(current.seed(), current.rule());
  } catch (e) {
    $("harvest-text").textContent = t("engine_error", { message: e && e.message ? e.message : String(e) });
    return;
  }
  const harvest = seriesOf(run, "cereals.production", id);
  const trend = seriesOf(run, "cereals.production_trend", id);
  const water = Object.fromEntries(run.record.frames.map((f) => [f.year, f.values["water.supply_ratio"][0]]));
  const years = Object.keys(harvest).map(Number);
  const [first, last] = [years[0], years[years.length - 1]];
  // Sums left to right in year order, like num::sum.
  const total = (s) => years.map((y) => s[y]).reduce((a, b) => a + b);
  let worstYear = first;
  for (const y of years) if (harvest[y] / trend[y] < harvest[worstYear] / trend[worstYear]) worstYear = y;
  const pct = (x) => fmt(100 * x, 0) + " %";
  $("harvest-text").textContent = t("harvest_text", {
    name: place.name,
    irrigated: pct(run.record.frames[0].values["cereals.irrigated"][0]),
    rule: ruleName(current.rule()),
    seed: current.seed(),
    first,
    last,
    share: pct(total(harvest) / total(trend)),
    worstYear,
    worst: pct(harvest[worstYear] / trend[worstYear]),
  });

  // Chart: harvest of this run and the trend.
  const lines = [
    { key: "harvest_this", color: "var(--g2)", values: harvest },
    { key: "harvest_trend", color: "var(--g3)", dash: "6 4", values: trend },
  ];
  const max = Math.max(...lines.flatMap((l) => Object.values(l.values)));
  const [div, unit] = max >= 1e6 ? [1e6, t("food_mt")] : [1e3, t("food_kt")];
  const step = niceStep(max / div / 4 || 1);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 220, left = 46, right = 10, top = 22, bottom = 26;
  const x = (year) => left + ((year - first) * (W - left - right)) / (last - first);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("harvest_chart_label", { name: place.name, first, last }))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  for (const l of lines) {
    const pts = years.map((year) => `${x(year).toFixed(1)},${y(l.values[year]).toFixed(1)}`).join(" ");
    svg += `<polyline fill="none" stroke="${l.color}" stroke-width="2.4"${l.dash ? ` stroke-dasharray="${l.dash}"` : ""} points="${pts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${first}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${last}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(unit)}</text>`;
  svg += `<line id="harvest-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("harvest-chart").innerHTML = svg;
  $("harvest-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");
  const el = $("harvest-chart").firstChild;
  const showYear = (e) => {
    const box = el.getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * W;
    const year = Math.max(first, Math.min(last, Math.round(first + ((px - left) / (W - left - right)) * (last - first))));
    const c = el.querySelector("#harvest-cursor");
    c.setAttribute("x1", x(year));
    c.setAttribute("x2", x(year));
    c.setAttribute("opacity", 0.5);
    $("harvest-info").textContent = t("harvest_info", {
      year,
      harvest: tonnes(harvest[year]),
      trend: tonnes(trend[year]),
      share: pct(harvest[year] / trend[year]),
      water: pct(water[year]),
    });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("harvest-info").textContent = t("harvest_hint");

  // The same run in the terminal: the scenario file with the page's changes as `--set` entries.
  $("harvest-command").textContent =
    withSeedAndRule(current.seed(), current.rule(), terminalCommand).replace(/^systemimundi run --scenario \S+/, "systemimundi --data data run --scenario scenarios/water_harvest_egypt.toml") +
    ` --set 'regions.ids=["${id}"]'`;

  // Every rule over the same weather runs 1..HARVEST_RUNS, a moment after the last change.
  $("harvest-rules-h").textContent = t("harvest_rules_h", { runs: HARVEST_RUNS });
  $("harvest-rules").textContent = t("harvest_running");
  harvestTimer = setTimeout(() => drawHarvestRules(id), HARVEST_WAIT_MS);
}

function drawHarvestRules(id) {
  const rows = [];
  try {
    for (const rule of RULE_KEYS) {
      let harvest = 0, trend = 0, worst = Infinity;
      for (let seed = 1; seed <= HARVEST_RUNS; seed++) {
        const run = harvestRun(seed, rule);
        for (const f of run.record.frames) {
          const [h, tr] = [f.values["cereals.production"][0], f.values["cereals.production_trend"][0]];
          harvest += h;
          trend += tr;
          worst = Math.min(worst, h / tr);
        }
      }
      rows.push({ rule, share: harvest / trend, worst });
    }
  } catch (e) {
    $("harvest-rules").textContent = t("engine_error", { message: e && e.message ? e.message : String(e) });
    return;
  }
  if (!place || place.region !== id) return; // another country was chosen meanwhile
  const pct = (x) => fmt(100 * x, 0) + " %";
  const best = Math.max(...rows.map((r) => r.share));
  const head = `<tr><th>${t("harvest_th_rule")}</th><th>${t("harvest_th_share")}</th><th>${t("harvest_th_worst")}</th></tr>`;
  const body = rows.map(
    (r) =>
      `<tr${r.rule === current.rule() ? ' class="current"' : ""}><td>${escapeHtml(ruleName(r.rule))}</td>` +
      `<td>${r.share === best ? "<b>" : ""}${pct(r.share)}${r.share === best ? "</b>" : ""}</td><td>${pct(r.worst)}</td></tr>`,
  );
  $("harvest-rules").innerHTML = `<table>${head}${body.join("")}</table>`;
}

function reset() {
  state.seed = state.years = state.rule = state.groups = null;
  state.params = {};
  state.runs = 500;
  buildControls();
  update();
}

// ---- Self-test ----------------------------------------------------------------------------

function selfTest() {
  const out = $("selftest-result");
  out.className = "";
  out.textContent = t("selftest_running");
  setTimeout(() => {
    // Reference: scenario file unchanged, 500 runs (same as reference/referenz.json).
    const rows = JSON.parse(wasm_bindgen.compare_water(SCENARIO, "", 500));
    let total = 0, same = 0;
    REFERENCE.forEach((expected, i) => {
      for (const key of ["peace", "worst", "lost"]) {
        total++;
        if (Object.is(expected[key], rows[i][key])) same++;
      }
    });
    out.className = same === total ? "pass" : "fail";
    out.textContent = t(same === total ? "selftest_pass" : "selftest_fail", { same, total });
  }, 20);
}

// ---- Settings remembered in the browser (view) --------------------------------------------
// Something is written ONLY when the user actively changes a setting (never on page load).

function remember(key, value) {
  try {
    localStorage.setItem("systemimundi." + key, value);
  } catch (_) {
    /* storage may be unavailable (private mode, file://); the choice then resets on reload */
  }
}

function recall(key) {
  try {
    return localStorage.getItem("systemimundi." + key);
  } catch (_) {
    return null;
  }
}

function setView(view) {
  document.body.dataset.view = view;
}

// Draws everything that depends on the language (static texts, controls, results).
function render() {
  applyStaticTexts();
  buildRules();
  buildControls();
  buildSweepControls();
  showError();
  $("selftest-result").textContent = "";
  update();
}

// ---- Population (data packs) --------------------------------------------------------------
// The engine runs scenarios/population_un_wpp.toml with the packs built into the page (PACKS),
// exactly as `systemimundi run` does with data/ (checked byte for byte by crates/wasm/check.mjs).
// Everything below only displays the engine's numbers.

const POP_OVERRIDES = "start_year = 1950\nyears = 151";
const POP_LAST_ESTIMATE = 2023; // value for 2023 = 1 Jan 2024, the last UN estimate
let population = null; // { report, labels, names: {id: name}, notes: {id: note}, states }

// What if: the age-group model (scenarios/population_ages.toml) from 2024 to 2100 with the factors
// chosen on the page. All factors 1 = exactly the UN projection of every age group.
const MODEL_ID = "population_ages";
const MODEL_TOTAL = "population_ages.total";
const AGE_GROUPS = [
  { key: "0_14", name: "age_0_14", color: "var(--g2)" },
  { key: "15_49", name: "age_15_49", color: "var(--g1)" },
  { key: "50_64", name: "age_50_64", color: "var(--g4)" },
  { key: "65_plus", name: "age_65_plus", color: "var(--g3)" },
];
const ageVar = (key) => `population_ages.age_${key}`;
const POP_FACTORS = [
  { key: "birth_rate_factor", name: "pop_factor_birth", min: 0.5, max: 1.5 },
  { key: "death_rate_factor", name: "pop_factor_death", min: 0.5, max: 1.5 },
  { key: "migration_factor", name: "pop_factor_migration", min: 0, max: 2 },
];
const popFactors = { birth_rate_factor: 1, death_rate_factor: 1, migration_factor: 1 };
const popControls = {};
let popModel = null; // report of the latest model run (also with all factors 1, for the world total)

function popModelOverrides() {
  let text = `start_year = ${POP_LAST_ESTIMATE + 1}
years = ${2100 - POP_LAST_ESTIMATE}
[modules.${MODEL_ID}]
`;
  for (const f of POP_FACTORS) text += `${f.key} = ${tomlNumber(popFactors[f.key])}
`;
  return text;
}

function popFactorsAreOne() {
  return POP_FACTORS.every((f) => popFactors[f.key] === 1);
}

let popPending = false;
function schedulePopModel() {
  if (popPending) return;
  popPending = true;
  requestAnimationFrame(() => {
    popPending = false;
    runPopModel();
  });
}

function runPopModel() {
  try {
    popModel = JSON.parse(wasm_bindgen.run_loaded(POPULATION_AGES, popModelOverrides()));
    lastError = null;
    $("error").hidden = true;
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    popModel = null;
  }
  drawPopulation();
}

function buildPopControls() {
  const box = $("pop-whatif");
  box.innerHTML = "";
  for (const f of POP_FACTORS) {
    popControls[f.key] = sliderControl(box, {
      id: "pop_" + f.key,
      name: t(f.name),
      unit: t("pop_factor_unit"),
      min: f.min,
      max: f.max,
      step: 0.05,
      value: popFactors[f.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < f.min || v > f.max) return popControls[f.key].set(popFactors[f.key]);
        popFactors[f.key] = v;
        schedulePopModel();
      },
    });
  }
  $("pop-reset").addEventListener("click", () => {
    for (const f of POP_FACTORS) {
      popFactors[f.key] = 1;
      popControls[f.key].set(1);
    }
    runPopModel();
  });
}

function loadPopulation() {
  try {
    const report = JSON.parse(wasm_bindgen.run_loaded(POPULATION_SCENARIO, POP_OVERRIDES));
    const table = JSON.parse(wasm_bindgen.data_table_loaded("countries", "regions.csv"));
    const states = JSON.parse(wasm_bindgen.historical_states_loaded());
    const col = (name) => table.header.indexOf(name);
    const names = {}, notes = {};
    for (const row of table.rows) {
      names[row[col("id")]] = row[col("name")];
      notes[row[col("id")]] = row[col("note")];
    }
    const labels = report.record.variables.find((v) => v.id === "population.total").labels;
    // Age groups 1950-2100 as in the UN data (age-group model with all factors 1).
    const ages = JSON.parse(wasm_bindgen.run_loaded(POPULATION_AGES, POP_OVERRIDES));
    population = { report, labels, names, notes, states, ages };
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    $("population").hidden = true;
    return;
  }
  const select = $("pop-country");
  const ids = [...population.labels].sort((a, b) => population.names[a].localeCompare(population.names[b], t("locale")));
  select.innerHTML = ids.map((id) => `<option value="${id}">${escapeHtml(population.names[id])}</option>`).join("");
  const saved = recall("country");
  select.value = saved && population.labels.includes(saved) ? saved : "DEU";
  select.addEventListener("change", () => {
    remember("country", select.value);
    drawPopulation();
  });
  buildPopControls();
  $("hist-year").addEventListener("input", (e) => setPopYear(Number(e.target.value)));
  $("bt-run").addEventListener("click", runBacktest);
  runPopModel();
}

// A round step for the axis: 1, 2 or 5 times a power of ten.
function niceStep(raw) {
  const p = Math.pow(10, Math.floor(Math.log10(raw)));
  return [1, 2, 5, 10].map((m) => m * p).find((s) => s >= raw);
}

function drawPopulation() {
  if (!population) return;
  const id = $("pop-country").value;
  const name = population.names[id];
  const i = population.labels.indexOf(id);
  const frames = population.report.record.frames;
  const values = frames.map((f) => f.values["population.total"][i]);
  const years = frames.map((f) => f.year);
  const kind = (year) => (year <= POP_LAST_ESTIMATE ? t("pop_estimate") : t("pop_projection"));

  // Axis in millions or thousands, whichever fits the country.
  const showModel = popModel && !popFactorsAreOne();
  const modelMax = showModel
    ? Math.max(
        ...popModel.record.frames.map(
          (f) => f.values[MODEL_TOTAL][popModel.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id)],
        ),
      )
    : 0;
  const max = Math.max(...values, modelMax);
  const [div, unit] = max >= 1e6 ? [1e6, t("pop_unit_millions")] : [1e3, t("pop_unit_thousands")];
  const step = niceStep(max / div / 4 || 1);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 240, left = 46, right = 10, top = 10, bottom = 26;
  const x = (j) => left + (j * (W - left - right)) / (frames.length - 1);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);

  const jNow = years.indexOf(POP_LAST_ESTIMATE);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("pop_chart_label", { name }))}">`;
  svg += `<rect x="${x(jNow)}" y="${top}" width="${x(frames.length - 1) - x(jNow)}" height="${H - top - bottom}" fill="var(--line)" opacity=".45"/>`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  const pts = (from, to) =>
    values.slice(from, to + 1).map((v, k) => `${x(from + k).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
  svg += `<polyline fill="none" stroke="var(--g1)" stroke-width="2.4" points="${pts(0, jNow)}"/>`;
  svg += `<polyline fill="none" stroke="var(--g1)" stroke-width="2.4" stroke-dasharray="6 4" points="${pts(jNow, frames.length - 1)}"/>`;
  // Model with the chosen factors: starts at the last UN estimate, one value per later year.
  let modelValues = null;
  if (showModel) {
    const mi = popModel.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id);
    modelValues = [values[jNow], ...popModel.record.frames.map((f) => f.values[MODEL_TOTAL][mi])];
    const mPts = modelValues.map((v, k) => `${x(jNow + k).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
    svg += `<polyline fill="none" stroke="var(--g3)" stroke-width="2.4" points="${mPts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${years[0]}</text>`;
  svg += `<text x="${x(jNow)}" y="${H - 8}" text-anchor="middle">${POP_LAST_ESTIMATE}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${years[years.length - 1]}</text>`;
  svg += `<text x="${left + 4}" y="${top + 14}">${escapeHtml(unit)}</text>`;
  svg += `<line id="pop-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("pop-chart").innerHTML = svg;
  $("pop-legend").innerHTML =
    `<span><i style="background:var(--g1)"></i>${escapeHtml(t("pop_estimate"))}</span>` +
    `<span><i style="border-top:2px dashed var(--g1);height:0"></i>${escapeHtml(t("pop_projection"))}</span>` +
    (showModel ? `<span><i style="background:var(--g3)"></i>${escapeHtml(t("pop_model"))}</span>` : "");

  const el = $("pop-chart").firstChild;
  const showYear = (e) => {
    const b = el.getBoundingClientRect();
    const px = ((e.clientX - b.left) / b.width) * W;
    const j = Math.max(0, Math.min(frames.length - 1, Math.round(((px - left) / (W - left - right)) * (frames.length - 1))));
    const c = el.querySelector("#pop-cursor");
    c.setAttribute("x1", x(j));
    c.setAttribute("x2", x(j));
    c.setAttribute("opacity", 0.5);
    let info = t("pop_info", { year: years[j], value: fmt(values[j]), kind: kind(years[j]) });
    if (modelValues && j > jNow) info += " · " + t("pop_model") + ": " + fmt(modelValues[j - jNow]);
    $("pop-info").textContent = info;
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("pop-info").textContent = t("pop_hint");

  // World totals come from the model's summary (computed by the engine).
  if (!popModel) {
    $("pop-world").textContent = "";
  } else if (showModel) {
    const s = popModel.summary[MODEL_ID];
    const diff = ((s.world_end / s.world_end_un - 1) * 100).toFixed(1);
    $("pop-world").textContent =
      t("pop_world", { model: fmt(s.world_end), un: fmt(s.world_end_un), diff: (diff > 0 ? "+" : "") + diff + " %" }) +
      " " + t("pop_country_model", { name, value: fmt(modelValues.at(-1)) });
  } else {
    $("pop-world").textContent = t("pop_world_same", { un: fmt(popModel.summary[MODEL_ID].world_end_un) });
  }
  $("pop-command").textContent = showModel
    ? "systemimundi run --scenario scenarios/population_ages.toml --set start_year=2024 --set years=77 " +
      POP_FACTORS.map((f) => `--set modules.${MODEL_ID}.${f.key}=${tomlNumber(popFactors[f.key])}`).join(" ") +
      " --format csv"
    : "systemimundi run --scenario scenarios/population_un_wpp.toml --set start_year=1950 --set years=151 --format csv";

  $("pop-text").textContent = t("pop_text", {
    name,
    start: fmt(values[0]),
    now: fmt(values[jNow]),
    end: fmt(values[values.length - 1]),
  });

  drawAges(id, name, showModel);
  drawHistory(id, name);
  drawBacktest(id);

  // Historical states this unit belonged to (end-of-year rule, table from 1990).
  const first = population.states.first_year;
  const items = population.states.state
    .filter((s) => s.members.includes(id) && s.to >= first)
    .map((s) => {
      const from = Math.max(s.from, first);
      const span = from === s.to ? String(from) : `${from}–${s.to}`;
      const others = s.members.filter((m) => m !== id).map((m) => population.names[m] || m);
      let text = t("pop_history_item", { years: span, state: s.name }) + " " + t("pop_history_parts", { members: others.join(", ") });
      if (s.note) text += " " + s.note;
      return `<li>${escapeHtml(text)}</li>`;
    });
  let history = items.length ? `<ul>${items.join("")}</ul>` : `<p>${escapeHtml(t("pop_history_none"))}</p>`;
  if (population.notes[id]) history += `<p class="hint">${escapeHtml(t("pop_un_note", { note: population.notes[id] }))}</p>`;
  history += `<p class="hint">${escapeHtml(t("pop_history_checked"))}</p>`;
  $("pop-history").innerHTML = history;

  const rows = frames.map((f, j) => `<tr><td>${f.year}</td><td>${fmt(values[j])}</td><td>${escapeHtml(kind(f.year))}</td></tr>`);
  $("pop-table").innerHTML =
    `<table><tr><th>${t("pop_th_year")}</th><th>${t("pop_th_value")}</th><th></th></tr>${rows.join("")}</table>`;

  // Attribution of every pack the run used (licence requirement), without repeating equal texts.
  const sources = [...new Set(population.report.data.map((d) => `${d.attribution} (${d.license})`))];
  $("pop-source").textContent =
    t("pop_source", { sources: sources.join(" ") }) + " " + t("pop_source_states");
  drawMap();
}

// ---- Age groups ---------------------------------------------------------------------------
// Stacked areas of the four age groups of one country, 1950-2100: UN numbers (age-group model with all
// factors 1); from 2024 the model with the chosen factors when they differ from 1.

function drawAges(id, name, showModel) {
  const ages = population.ages;
  const frames = ages.record.frames;
  const years = frames.map((f) => f.year);
  const i = ages.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id);
  const mi = showModel ? popModel.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id) : -1;
  // groups[k][j]: people of group k in year j (UN up to 2023, then UN or model).
  const groups = AGE_GROUPS.map((g) =>
    frames.map((f) => {
      if (showModel && f.year > POP_LAST_ESTIMATE) {
        const m = popModel.record.frames.find((mf) => mf.year === f.year);
        return m.values[ageVar(g.key)][mi];
      }
      return f.values[ageVar(g.key)][i];
    }),
  );
  const totals = years.map((_, j) => groups.reduce((s, g) => s + g[j], 0));
  const max = Math.max(...totals) || 1;
  const [div, unit] = max >= 1e6 ? [1e6, t("pop_unit_millions")] : [1e3, t("pop_unit_thousands")];
  const step = niceStep(max / div / 4 || 1);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 220, left = 46, right = 10, top = 10, bottom = 26;
  const x = (j) => left + (j * (W - left - right)) / (frames.length - 1);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);
  const jNow = years.indexOf(POP_LAST_ESTIMATE);

  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("ages_chart_label", { name }))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  // Stacked areas, youngest group at the bottom.
  const below = years.map(() => 0);
  AGE_GROUPS.forEach((g, k) => {
    const upper = below.map((b, j) => b + groups[k][j]);
    const pts = upper.map((v, j) => `${x(j).toFixed(1)},${y(v).toFixed(1)}`);
    const back = below.map((v, j) => `${x(j).toFixed(1)},${y(v).toFixed(1)}`).reverse();
    svg += `<polygon fill="${g.color}" opacity=".8" points="${[...pts, ...back].join(" ")}"/>`;
    upper.forEach((v, j) => (below[j] = v));
  });
  svg += `<line x1="${x(jNow)}" x2="${x(jNow)}" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" stroke-dasharray="3 3" opacity=".6"/>`;
  svg += `<text x="${left}" y="${H - 8}">${years[0]}</text>`;
  svg += `<text x="${x(jNow)}" y="${H - 8}" text-anchor="middle">${POP_LAST_ESTIMATE}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${years[years.length - 1]}</text>`;
  svg += `<text x="${left + 4}" y="${top + 14}">${escapeHtml(unit)}</text>`;
  svg += `<line id="age-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("age-chart").innerHTML = svg;
  $("age-legend").innerHTML = AGE_GROUPS.map(
    (g) => `<span><i style="background:${g.color}"></i>${escapeHtml(t(g.name))}</span>`,
  ).join("");

  // Shares and the ratio of 65+ to working age (15-64) for one year.
  const describe = (j) => {
    const total = totals[j];
    if (!total) return t("ages_none", { year: years[j] });
    const share = (k) => ((groups[k][j] / total) * 100).toFixed(1).replace(".0", "") + " %";
    const working = groups[1][j] + groups[2][j];
    const ratio = working ? Math.round((groups[3][j] / working) * 100) : 0;
    return t("ages_info", {
      year: years[j],
      a: share(0),
      b: share(1),
      c: share(2),
      d: share(3),
      ratio,
    }) + (showModel && years[j] > POP_LAST_ESTIMATE ? " (" + t("pop_model") + ")" : "");
  };
  const el = $("age-chart").firstChild;
  const showYear = (e) => {
    const b = el.getBoundingClientRect();
    const px = ((e.clientX - b.left) / b.width) * W;
    const j = Math.max(0, Math.min(frames.length - 1, Math.round(((px - left) / (W - left - right)) * (frames.length - 1))));
    const c = el.querySelector("#age-cursor");
    c.setAttribute("x1", x(j));
    c.setAttribute("x2", x(j));
    c.setAttribute("opacity", 0.5);
    $("age-info").textContent = describe(j);
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("age-info").textContent = describe(jNow) + " " + describe(frames.length - 1);
}

// ---- Backtest -----------------------------------------------------------------------------
// The engine runs scenarios/population_backtest.toml and compares it with the UN estimates
// (`backtest`, same JSON as `systemimundi backtest --format json`); the page only shows the result.

let backtestReport = null;

// The choices of the page as [key, TOML value] of [modules.population_ages].
function backtestSettings() {
  return [
    ["calibration_years", String(Number($("bt-years").value))],
    ["mortality", tomlString($("bt-mortality").checked ? "transition" : "fixed")],
    ["migration", tomlString($("bt-migration").checked ? "people" : "rate")],
    ["fertility", tomlString($("bt-fertility").checked ? "transition" : "fixed")],
  ];
}

function backtestOverrides() {
  return `[modules.${MODEL_ID}]\n` + backtestSettings().map(([k, v]) => `${k} = ${v}`).join("\n") + "\n";
}

function runBacktest() {
  $("bt-summary").textContent = t("bt_running");
  // Let the browser show the text before the computation blocks it for a moment.
  setTimeout(() => {
    try {
      backtestReport = JSON.parse(wasm_bindgen.backtest_loaded(POPULATION_BACKTEST, backtestOverrides()));
    } catch (e) {
      lastError = e && e.message ? e.message : String(e);
      showError();
      backtestReport = null;
    }
    drawBacktest($("pop-country").value);
  }, 20);
}

function drawBacktest(id) {
  const b = backtestReport && backtestReport.backtest;
  if (!b) return;
  const pct = (x) => (x > 0 ? "+" : "") + fmt(x, 1) + " %";
  const end = b.total[b.total.length - 1];
  $("bt-summary").textContent = t("bt_summary", {
    sim: fmt(end.simulated),
    obs: fmt(end.observed),
    err: pct(end.error_percent),
    naive: pct(end.naive_error_percent),
    n: b.regions_compared,
    median: fmt(b.median_abs_error_percent, 1) + " %",
    naiveMedian: fmt(b.naive_median_abs_error_percent, 1) + " %",
    within5: b.within_5_percent,
    within10: b.within_10_percent,
    better: b.better_than_naive,
  });
  const name = population.names[id];
  const r = b.regions.find((x) => x.region === id);
  $("bt-country").textContent = r
    ? t("bt_country", {
        name,
        sim: fmt(r.simulated),
        obs: fmt(r.observed),
        err: pct(r.error_percent),
        naive: pct(r.naive_error_percent),
      })
    : t("bt_country_none", { name });
  $("bt-command").textContent =
    "systemimundi backtest --scenario scenarios/population_backtest.toml " +
    backtestSettings().map(([k, v]) => `--set 'modules.${MODEL_ID}.${k}=${v}'`).join(" ");

  // World chart: start value (end of 1990) and every simulated year, in billions.
  const start = b.start_total; // end of 1990 = the naive forecast
  const years = [b.first_year - 1, ...b.total.map((y) => y.year)];
  const lines = [
    { key: "bt_observed", color: "var(--g1)", values: [start, ...b.total.map((y) => y.observed)] },
    { key: "bt_model", color: "var(--g3)", values: [start, ...b.total.map((y) => y.simulated)] },
    { key: "bt_naive", color: "var(--mut)", dash: "6 4", values: years.map(() => start) },
  ];
  const max = Math.max(...lines.flatMap((l) => l.values));
  const div = 1e9;
  const step = niceStep(max / div / 4);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 220, left = 46, right = 10, top = 22, bottom = 26;
  const x = (k) => left + (k * (W - left - right)) / (years.length - 1);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("bt_chart_label"))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  for (const l of lines) {
    const pts = l.values.map((v, k) => `${x(k).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
    svg += `<polyline fill="none" stroke="${l.color}" stroke-width="2.4"${l.dash ? ` stroke-dasharray="${l.dash}"` : ""} points="${pts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${years[0]}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${years[years.length - 1]}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(t("bt_billions"))}</text></svg>`;
  $("bt-chart").innerHTML = svg;
  $("bt-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");
}

// ---- History: the year in numbers ---------------------------------------------------------
// Historical mode: the rates of one country and year as the UN data gives them (age-group model with all
// factors 1; the engine computes the rates, see docs/formulas/population_ages.md). Read only.

const HIST_RATES = [
  { id: "population_ages.birth_rate", name: "hist_birth_rate", unit: "hist_unit", min: 0, max: 60, color: "var(--g1)" },
  { id: "population_ages.death_rate", name: "hist_death_rate", unit: "hist_unit", min: 0, max: 40, color: "var(--g3)" },
  { id: "population_ages.migration_rate", name: "hist_migration_rate", unit: "hist_unit", min: -30, max: 30, color: "var(--g2)" },
  { id: "population_ages.births_per_15_49", name: "hist_births_15_49", unit: "hist_unit_15_49", min: 0, max: 250, color: null },
];
let histYear = POP_LAST_ESTIMATE; // year of the history section and the map

// One year for the history section and the map. The map starts later without the pack cshapes_2_0.
function setPopYear(year) {
  histYear = year;
  const slider = $("map-year");
  mapYear = Math.max(year, Number(slider.min) || 1950);
  slider.value = mapYear;
  drawHistory($("pop-country").value, population.names[$("pop-country").value]);
  drawMap();
}

function drawHistory(id, name) {
  const ages = population.ages;
  const frames = ages.record.frames;
  const years = frames.map((f) => f.year);
  const i = ages.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id);
  const series = HIST_RATES.map((r) => frames.map((f) => f.values[r.id][i]));
  const j = Math.max(0, years.indexOf(histYear));
  const kind = histYear <= POP_LAST_ESTIMATE ? t("pop_estimate") : t("pop_projection");
  $("hist-year").value = histYear;
  $("hist-year-out").textContent = histYear;
  $("hist-title").textContent = t("hist_title", { name, year: histYear, kind });

  // Read-only sliders: the bar shows the value within a fixed scale, the number is exact (1 decimal).
  $("hist-values").innerHTML = HIST_RATES.map((r, k) => {
    const v = series[k][j];
    return `<div class="ctl"><div class="top"><label for="h_${k}">${escapeHtml(t(r.name))}</label>` +
      `<span><span class="value">${fmt(v, 1)}</span> ${escapeHtml(t(r.unit))}</span></div>` +
      `<input type="range" id="h_${k}" min="${r.min}" max="${r.max}" step="any" value="${v}" disabled ` +
      `aria-valuetext="${escapeHtml(fmt(v, 1) + " " + t(r.unit))}"></div>`;
  }).join("") +
    `<p class="hint">${escapeHtml(t("hist_growth", {
      natural: fmt(series[0][j] - series[1][j], 1),
      total: fmt(series[0][j] - series[1][j] + series[2][j], 1),
    }))}</p>`;

  // Chart of births, deaths and net migration per 1000 people, 1950-2100.
  const shown = HIST_RATES.filter((r) => r.color);
  const all = shown.flatMap((_, k) => series[k]);
  const lo = Math.min(0, ...all), hi = Math.max(1, ...all);
  const step = niceStep((hi - lo) / 4);
  const yLo = Math.floor(lo / step) * step, yHi = Math.ceil(hi / step) * step;
  const W = 640, H = 210, left = 46, right = 10, top = 22, bottom = 26;
  const x = (k) => left + (k * (W - left - right)) / (frames.length - 1);
  const y = (v) => top + (1 - (v - yLo) / (yHi - yLo)) * (H - top - bottom);
  const jNow = years.indexOf(POP_LAST_ESTIMATE);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("hist_chart_label", { name }))}">`;
  svg += `<rect x="${x(jNow)}" y="${top}" width="${x(frames.length - 1) - x(jNow)}" height="${H - top - bottom}" fill="var(--line)" opacity=".45"/>`;
  for (let v = yLo; v <= yHi + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"${v === 0 ? ' stroke-width="2"' : ""}/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`;
  }
  shown.forEach((r, k) => {
    const pts = series[k].map((v, n) => `${x(n).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
    svg += `<polyline fill="none" stroke="${r.color}" stroke-width="2" points="${pts}"/>`;
  });
  svg += `<line x1="${x(j)}" x2="${x(j)}" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity=".7"/>`;
  svg += `<text x="${left}" y="${H - 8}">${years[0]}</text>`;
  svg += `<text x="${x(jNow)}" y="${H - 8}" text-anchor="middle">${POP_LAST_ESTIMATE}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${years[years.length - 1]}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(t("hist_unit"))}</text></svg>`;
  $("hist-chart").innerHTML = svg;
  $("hist-legend").innerHTML = shown
    .map((r) => `<span><i style="background:${r.color}"></i>${escapeHtml(t(r.name))}</span>`)
    .join("");
  $("hist-info").textContent = t("hist_hint");

  const el = $("hist-chart").firstChild;
  const yearAt = (e) => {
    const b = el.getBoundingClientRect();
    const px = ((e.clientX - b.left) / b.width) * W;
    return Math.max(0, Math.min(frames.length - 1, Math.round(((px - left) / (W - left - right)) * (frames.length - 1))));
  };
  // Pointing shows the values of a year; a click or tap chooses it.
  el.addEventListener("pointermove", (e) => {
    const k = yearAt(e);
    $("hist-info").textContent = t("hist_info", {
      year: years[k],
      b: fmt(series[0][k], 1),
      d: fmt(series[1][k], 1),
      m: fmt(series[2][k], 1),
    });
  });
  el.addEventListener("pointerdown", (e) => setPopYear(years[yearAt(e)]));
}

// ---- World map ----------------------------------------------------------------------------
// Outlines from the pack natural_earth_map (display only). From 1990 on, units of the year come from
// the engine (historical_sums): members of a historical state are drawn as one area and coloured by
// the state's total, which the engine sums. Before 1990 the borders of the time come from the pack
// cshapes_2_0 (non-commercial; missing in a commercial build, then the map starts in 1990) and the
// engine sums them the same way (borders_sums). Present-day units outside every record of the year
// keep their present-day outline.

const MAP_BINS = [1e5, 1e6, 1e7, 5e7, 2e8]; // people; class limits of the colour scale
const MAP_OPACITY = [0.12, 0.27, 0.42, 0.58, 0.76, 1];
const MAP_FIRST_OWN = 1990; // first year of historical_states; earlier years use cshapes_2_0
let mapPaths = null; // present-day id -> <path>
let borderPaths = null; // record id of cshapes_2_0 -> <path>, or null without the pack
let mapYear = POP_LAST_ESTIMATE;
let mapUnits = {}; // present-day id or record id -> unit of the shown year

function mapOpacity(value) {
  const k = MAP_BINS.findIndex((limit) => value < limit);
  return MAP_OPACITY[k === -1 ? MAP_BINS.length : k];
}

function buildMap() {
  let table;
  try {
    table = JSON.parse(wasm_bindgen.data_table_loaded("natural_earth_map", "shapes.csv"));
  } catch (e) {
    $("map").textContent = "";
    return;
  }
  let borders = null;
  try {
    borders = JSON.parse(wasm_bindgen.data_table_loaded("cshapes_2_0", "states.csv"));
  } catch (e) {
    borders = null; // e.g. a commercial build without non-commercial packs
  }
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "-1800 -850 3600 1460");
  svg.setAttribute("role", "img");
  svg.classList.add("map");
  // Hatching for states of the time without data of their own.
  svg.innerHTML =
    '<defs><pattern id="map-hatch" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">' +
    '<rect width="12" height="12" class="map-hatch-bg"/><line x1="0" y1="0" x2="0" y2="12" class="map-hatch-line"/>' +
    "</pattern></defs>";
  const group = document.createElementNS(ns, "g");
  svg.appendChild(group);
  const addPath = (parent, id, d) => {
    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", d);
    path.dataset.id = id;
    path.appendChild(document.createElementNS(ns, "title"));
    parent.appendChild(path);
    return path;
  };
  mapPaths = {};
  for (const [id, d] of table.rows) mapPaths[id] = addPath(group, id, d);
  borderPaths = null;
  if (borders) {
    const old = document.createElementNS(ns, "g");
    old.classList.add("map-old");
    svg.appendChild(old);
    const [idCol, pathCol] = [borders.header.indexOf("id"), borders.header.indexOf("path")];
    borderPaths = {};
    for (const row of borders.rows) borderPaths[row[idCol]] = addPath(old, row[idCol], row[pathCol]);
  }
  const highlight = document.createElementNS(ns, "path");
  highlight.classList.add("map-selected");
  svg.appendChild(highlight);
  $("map").innerHTML = "";
  $("map").appendChild(svg);

  const names = (ids) => ids.map((m) => population.names[m] || m).join(", ");
  const showInfo = (id) => {
    const unit = mapUnits[id];
    if (!unit) return;
    let text;
    if (unit.value === null) text = t("map_info_none", { name: unit.name, year: mapYear });
    else if (unit.members.length > 1 || unit.record)
      text = t("map_info_state", { name: unit.name, year: mapYear, value: fmt(unit.value), members: names(unit.members) });
    else text = t("map_info", { name: population.names[id] || id, year: mapYear, value: fmt(unit.value) });
    if (unit.note && (unit.record || unit.members.length > 1)) text += " " + unit.note;
    $("map-info").textContent = text;
  };
  // A click chooses the present-day country: the clicked one, or the first member of a record.
  const countryOf = (id) => (mapPaths[id] ? id : mapUnits[id] && mapUnits[id].members[0]);
  svg.addEventListener("pointermove", (e) => {
    const id = e.target.dataset && e.target.dataset.id;
    if (id) showInfo(id);
  });
  svg.addEventListener("click", (e) => {
    const id = e.target.dataset && e.target.dataset.id;
    const country = id && countryOf(id);
    if (!country) return;
    $("pop-country").value = country;
    remember("country", country);
    drawPopulation();
    showInfo(id);
  });

  const slider = $("map-year");
  slider.min = borderPaths ? 1950 : MAP_FIRST_OWN;
  mapYear = Math.max(mapYear, Number(slider.min));
  slider.value = mapYear;
  slider.addEventListener("input", () => setPopYear(Number(slider.value)));

  const limits = [0, ...MAP_BINS];
  $("map-legend").innerHTML =
    MAP_OPACITY.map((o, k) => {
      const text = k < MAP_BINS.length ? `${fmt(limits[k])}–${fmt(MAP_BINS[k])}` : `> ${fmt(MAP_BINS[k - 1])}`;
      return `<span><i style="background:var(--accent);opacity:${o}"></i>${escapeHtml(text)}</span>`;
    }).join("") +
    (borderPaths ? `<span><i class="map-nodata-key"></i>${escapeHtml(t("map_nodata"))}</span>` : "") +
    `<span><i style="border:2px solid var(--fg);background:none"></i>${escapeHtml(t("map_selected"))}</span>`;
  $("map-credit").textContent = t("map_credit") + (borderPaths ? " " + t("map_credit_cshapes") : "");
  drawMap();
}

function drawMap() {
  if (!mapPaths || !population) return;
  $("map-year-out").textContent = mapYear;
  const frame = population.report.record.frames.find((f) => f.year === mapYear);
  const values = frame.values["population.total"];
  const old = mapYear < MAP_FIRST_OWN && borderPaths;
  let units;
  try {
    units = JSON.parse(
      wasm_bindgen[old ? "borders_sums_loaded" : "historical_sums_loaded"](
        mapYear,
        JSON.stringify(population.labels),
        JSON.stringify(values),
      ),
    );
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return;
  }
  mapUnits = {};
  for (const unit of units) {
    for (const m of unit.members) mapUnits[m] = unit;
    if (unit.record) mapUnits[unit.id] = unit;
  }
  const label = (unit, name) =>
    unit.value === null
      ? `${name} (${mapYear}): ${t("map_nodata")}`
      : `${name} (${mapYear}): ${fmt(unit.value)} ${t("map_legend_people")}`;

  // Present-day outlines: hidden before 1990 where a record of the time covers them.
  const group = Object.values(mapPaths)[0].parentNode;
  const merged = [];
  for (const [id, path] of Object.entries(mapPaths)) {
    const unit = mapUnits[id];
    const hidden = old && unit && unit.record;
    path.style.display = hidden ? "none" : "";
    if (hidden) continue;
    const value = unit ? unit.value : 0;
    path.setAttribute("fill-opacity", mapOpacity(value));
    // Members of a historical state: no inner borders (drawn first, outlined by their neighbours).
    const isState = unit && unit.members.length > 1;
    path.classList.toggle("map-merged", isState);
    if (isState) merged.push(path);
    path.firstChild.textContent = label(unit || { value }, isState ? unit.name : population.names[id] || id);
  }
  for (const path of merged.reverse()) group.insertBefore(path, group.firstChild);

  // Outlines of the time (before 1990 only).
  if (borderPaths) {
    for (const [id, path] of Object.entries(borderPaths)) {
      const unit = old ? mapUnits[id] : null;
      path.style.display = unit ? "" : "none";
      if (!unit) continue;
      path.classList.toggle("map-nodata", unit.value === null);
      path.setAttribute("fill-opacity", unit.value === null ? 1 : mapOpacity(unit.value));
      path.firstChild.textContent = label(unit, unit.name);
    }
  }

  const svg = $("map").firstChild;
  svg.setAttribute("aria-label", t("map_label", { year: mapYear }));
  const chosen = mapPaths[$("pop-country").value];
  svg.querySelector(".map-selected").setAttribute("d", chosen ? chosen.getAttribute("d") : "");
  if (!chosen) $("map-info").textContent = t("map_no_data", { name: population.names[$("pop-country").value] });
}

// ---- Start --------------------------------------------------------------------------------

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

function tonnes(x) {
  return Math.abs(x) >= 1e6 ? t("food_tonnes_m", { v: fmt(x / 1e6, 1) }) : t("food_tonnes_k", { v: fmt(x / 1e3, 0) });
}

// Values of one variable and region per year from a run report: {year: value}.
function seriesOf(report, variable, id) {
  const i = report.record.variables.find((v) => v.id === variable).labels.indexOf(id);
  const out = {};
  for (const f of report.record.frames) out[f.year] = f.values[variable][i];
  return out;
}

// Sum over the countries, left to right in the order of the report (the engine's num::sum adds the same way).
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

function start() {
  const bytes = Uint8Array.from(atob(WASM_BASE64), (c) => c.charCodeAt(0));
  wasm_bindgen.initSync({ module: bytes });
  // The engine keeps the built-in packs from here on; every calculation uses them without copying
  // and reading the 6 MB of texts again. An error shows up at the first calculation.
  try {
    wasm_bindgen.load_packs(PACKS);
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
  }

  assumptionList = engine("assumptions", "");
  defaults = readDefaults();

  const view = recall("view") === "expert" ? "expert" : "basic";
  for (const r of document.querySelectorAll("input[name=view]")) {
    r.checked = r.value === view;
    r.addEventListener("change", () => {
      setView(r.value);
      remember("view", r.value);
    });
  }
  setView(view);

  $("weather-prev").addEventListener("click", () => setWeather(current.seed() - 1));
  $("weather-next").addEventListener("click", () => setWeather(current.seed() + 1));
  // Picking a random run number is a page convenience, not part of the model: the chosen number
  // is shown, and the run itself stays fully reproducible with it.
  $("weather-random").addEventListener("click", () => setWeather(1 + Math.floor(Math.random() * WEATHER_RANDOM_MAX)));
  $("weather-no").addEventListener("change", (e) => setWeather(Number(e.target.value)));
  $("reset").addEventListener("click", reset);
  $("selftest").addEventListener("click", selfTest);
  $("sens-run").addEventListener("click", runSweep);
  $("sens-param").addEventListener("change", () => (sweepResult ? runSweep() : markSweepStale()));
  $("sens-metric").addEventListener("change", () => (sweepResult ? runSweep() : markSweepStale()));
  $("copy").addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(terminalCommand());
      $("copy").textContent = t("copied");
    } catch (_) {
      $("copy").textContent = t("copy_failed");
    }
    setTimeout(() => ($("copy").textContent = t("copy")), 2000);
  });
  $("download").addEventListener("click", () => {
    if (!lastReport) return;
    // Same bytes as `systemimundi run --format json --out file.json` (pretty-printed by the engine).
    const text = wasm_bindgen.run(SCENARIO, overridesToml());
    const a = document.createElement("a");
    a.href = "data:application/json;charset=utf-8," + encodeURIComponent(text);
    a.download = `water-${current.rule()}-seed-${current.seed()}.json`;
    a.click();
  });

  render();
  loadHarvest();
  buildPlaces();
  loadPopulation();
  buildMap();
  loadFood();
}

start();
