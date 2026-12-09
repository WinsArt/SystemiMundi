// SystemiMundi web page: shared helpers (engine calls, texts, numbers, storage).
//
// All calculations happen in the WebAssembly engine (crates/wasm), the same code as the terminal
// tool. The scripts only build scenario changes ("overrides"), call the engine and draw.
//
// Provided by the build (web/build.mjs):
//   wasm_bindgen  – the engine (functions run, assumptions, compare_water, sweep_water, version, ...)
//   BUILD, WASM_SOURCE, PACK_SOURCES, TOPIC_PACKS – where engine and packs come from (topics.js)
//   SCENARIO      – text of scenarios/water_reference.toml
//   REFERENCE     – compare500 from reference/referenz.json (for the self-test)
// From i18n.js:
//   I18N          – all texts (currently English only)
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, topics, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// The element with this id. Typed as `any`: the page uses inputs, selects, buttons and SVG elements by id,
// and every id is in index.html (checked when the page runs). The type check is about the engine JSON.
/** @type {(id: string) => any} */
const $ = (id) => document.getElementById(id);

// ---- Language -----------------------------------------------------------------------------

// The page language. Only "en" exists at the moment (see i18n.js).
const lang = "en";

// Text for `key` in the current language, with {placeholders} filled from `vars`.
// Texts missing in another language fall back to English, so nothing ever shows up empty.
/**
 * @param {string} key
 * @param {Record<string, string | number>} [vars]
 * @returns {string}
 */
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
/** @type {(x: number, digits?: number) => string} */
const fmt = (x, digits = 0) =>
  x.toLocaleString(t("locale"), { minimumFractionDigits: digits, maximumFractionDigits: digits });

// Texts that are part of index.html.
function applyStaticTexts() {
  document.documentElement.lang = lang;
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-i18n]"))) el.textContent = t(el.dataset.i18n);
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-i18n-html]"))) el.innerHTML = t(el.dataset.i18nHtml);
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-i18n-label]"))) {
    el.setAttribute("aria-label", t(el.dataset.i18nLabel));
    el.title = t(el.dataset.i18nLabel);
  }
  for (const el of /** @type {NodeListOf<HTMLInputElement>} */ (document.querySelectorAll("[data-i18n-placeholder]"))) {
    el.placeholder = t(el.dataset.i18nPlaceholder);
  }
}

// ---- Engine calls -------------------------------------------------------------------------

/** @type {string | null} */
let lastError = null;

/**
 * Calls engine function `fn` with SCENARIO and `args`, parses its JSON and shows an error on the page.
 * @param {"run" | "assumptions" | "compare_water" | "sweep_water"} fn
 * @param {...(string | number)} args
 * @returns {any} the parsed JSON (RunReport, Assumption[], CompareRow[] or SweepResult)
 */
function engine(fn, ...args) {
  try {
    const text = /** @type {(...a: (string | number)[]) => string} */ (wasm_bindgen[fn])(SCENARIO, ...args);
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
/**
 * @param {number} x
 * @returns {string}
 */
function tomlNumber(x) {
  if (!Number.isFinite(x)) throw new Error("number expected");
  return String(x);
}

/**
 * @param {string} s
 * @returns {string}
 */
function tomlString(s) {
  return JSON.stringify(s); // JSON string escapes are valid TOML basic strings for our names
}

// ---- Drawing ------------------------------------------------------------------------------

/**
 * @param {unknown} s
 * @returns {string}
 */
function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
}

// A round step for the axis: 1, 2 or 5 times a power of ten.
/**
 * @param {number} raw
 * @returns {number}
 */
function niceStep(raw) {
  const p = Math.pow(10, Math.floor(Math.log10(raw)));
  return /** @type {number} */ ([1, 2, 5, 10].map((m) => m * p).find((s) => s >= raw));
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

// ---- One country for the whole page ---------------------------------------------------------
// Several parts have their own country choice (with only the countries they have data for). When one of
// them changes, the others follow if they have that country, so a country is chosen once.
const COUNTRY_SELECTS = ["pop-country", "food-country", "balance-country", "climate-country"];
let sharingCountry = false;

/**
 * Sets every other country choice to `id` where it exists and lets it redraw its part.
 * @param {string} id
 */
function shareCountry(id) {
  if (sharingCountry) return;
  sharingCountry = true;
  try {
    for (const sid of COUNTRY_SELECTS) {
      const select = $(sid);
      if (!select || select.value === id || ![...select.options].some((o) => o.value === id)) continue;
      select.value = id;
      select.dispatchEvent(new Event("change"));
    }
  } finally {
    sharingCountry = false;
  }
}

// ---- Template of a part: key figures and a chart for the chosen country ---------------------------
// Every "what if" part shows one variable of the chosen country twice: the run with the default values and
// the run with the sliders (both computed by the engine). The page only draws them (docs/web.md, style B).

/**
 * A number of `kind` as text: "people" in thousand / million / billion, otherwise with `digits` and `unit`.
 * @param {number} x
 * @param {{ people?: boolean, digits?: number, unit?: string, scale?: number }} v
 */
function partNumber(x, v) {
  if (v.people) {
    const a = Math.abs(x);
    if (a >= 1e9) return fmt(x / 1e9, 2) + " " + t("unit_bn");
    if (a >= 1e6) return fmt(x / 1e6, a >= 1e8 ? 0 : 1) + " " + t("unit_m");
    if (a >= 1e4) return fmt(x / 1e3, 0) + " " + t("unit_k");
    return fmt(x);
  }
  return fmt(x * (v.scale || 1), v.digits || 0) + (v.unit || "");
}

/**
 * Key figures and chart of part `prefix` (elements `<prefix>-kpis` and `<prefix>-chart`).
 * @param {string} prefix
 * @param {RunReport | null} base  run with the default values
 * @param {RunReport | null} run   run with the sliders
 * @param {string} id  the chosen country
 * @param {{ variable: string, label: string, people?: boolean, digits?: number, unit?: string, scale?: number, good?: number }} v
 *   good: 1 if more is better (shown green), -1 if less is better, 0 or missing: neither (no colour)
 */
function partView(prefix, base, run, id, v) {
  const kpis = $(prefix + "-kpis"), chart = $(prefix + "-chart");
  const variable = run && run.record.variables.find((x) => x.id === v.variable);
  const i = variable ? variable.labels.indexOf(id) : -1;
  if (!run || !base || i < 0) {
    kpis.innerHTML = "";
    chart.innerHTML = "";
    return;
  }
  const years = run.record.frames.map((f) => f.year);
  const mine = run.record.frames.map((f) => f.values[v.variable][i]);
  const def = base.record.frames.map((f) => f.values[v.variable][i]);
  const last = years.length - 1;
  const same = mine.every((x, k) => x === def[k]);
  const card = (label, value, note, cls = "") =>
    `<div class="kpi"><span>${escapeHtml(label)}</span><b class="${cls}">${escapeHtml(value)}</b><small>${escapeHtml(note)}</small></div>`;
  let yours = card(t("part_yours"), partNumber(mine[last], v), t("part_same"));
  if (!same) {
    const d = mine[last] - def[last];
    const pct = def[last] !== 0 ? ` (${d > 0 ? "+" : ""}${fmt((d / Math.abs(def[last])) * 100, 1)} %)` : "";
    const better = (v.good || 0) * d;
    yours = card(t("part_yours"), partNumber(mine[last], v), (d > 0 ? "+" : "−") + partNumber(Math.abs(d), v) + pct, better > 0 ? "up" : better < 0 ? "down" : "");
  }
  kpis.innerHTML =
    card(String(years[0]), partNumber(def[0], v), v.label) +
    card(String(years[last]), partNumber(def[last], v), t("part_default")) +
    yours;
  lineChart(chart, years, def, same ? null : mine, (x) => partNumber(x, v), v.label);
}

/**
 * A line chart of `def` (topic colour) and, if given, `mine` (orange) with the area between them; a pointer
 * shows the values of a year. Drawing only.
 * @param {HTMLElement} el
 * @param {number[]} years
 * @param {number[]} def
 * @param {number[] | null} mine
 * @param {(x: number) => string} format
 * @param {string} label
 */
function lineChart(el, years, def, mine, format, label) {
  const W = 640, H = 220, left = 56, right = 12, top = 12, bottom = 24;
  const all = mine ? def.concat(mine) : def;
  let lo = Math.min(0, ...all), hi = Math.max(...all);
  if (hi === lo) hi = lo + 1;
  const step = niceStep((hi - lo) / 4);
  lo = Math.floor(lo / step) * step;
  hi = Math.ceil(hi / step) * step;
  const x = (k) => left + (k * (W - left - right)) / Math.max(1, years.length - 1);
  const y = (v) => top + (1 - (v - lo) / (hi - lo)) * (H - top - bottom);
  const pts = (vals) => vals.map((v, k) => `${x(k).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(label)}">`;
  for (let v = lo; v <= hi + step / 2; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${escapeHtml(format(v))}</text>`;
  }
  if (mine) {
    svg += `<polygon fill="var(--g3)" opacity=".22" points="${pts(mine)} ${pts(def).split(" ").reverse().join(" ")}"/>`;
  }
  svg += `<polyline fill="none" stroke="var(--tc)" stroke-width="2.6" points="${pts(def)}"/>`;
  if (mine) svg += `<polyline fill="none" stroke="var(--g3)" stroke-width="2.6" points="${pts(mine)}"/>`;
  svg += `<text x="${left}" y="${H - 6}">${years[0]}</text><text x="${W - right}" y="${H - 6}" text-anchor="end">${years.at(-1)}</text>`;
  svg += `<line class="cur" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  el.innerHTML =
    `<div class="legend"><span><i style="background:var(--tc)"></i>${escapeHtml(t("part_default"))}</span>` +
    (mine ? `<span><i style="background:var(--g3)"></i>${escapeHtml(t("part_yours"))}</span>` : "") +
    `</div>` + svg + `<div class="chart-tip" aria-hidden="true" hidden></div>`;
  const s = /** @type {SVGSVGElement} */ (el.querySelector("svg"));
  const tip = /** @type {HTMLElement} */ (el.querySelector(".chart-tip"));
  const cur = /** @type {SVGLineElement} */ (s.querySelector(".cur"));
  s.addEventListener("pointermove", (e) => {
    const b = s.getBoundingClientRect();
    const px = ((e.clientX - b.left) / b.width) * W;
    const k = Math.max(0, Math.min(years.length - 1, Math.round(((px - left) / (W - left - right)) * (years.length - 1))));
    cur.setAttribute("x1", String(x(k)));
    cur.setAttribute("x2", String(x(k)));
    cur.setAttribute("opacity", "0.4");
    tip.textContent = `${years[k]} · ${format(def[k])}` + (mine ? ` · ${t("part_yours")} ${format(mine[k])}` : "");
    tip.style.left = (x(k) / W) * b.width + "px";
    tip.style.top = (y(mine ? Math.max(def[k], mine[k]) : def[k]) / H) * b.height + s.getBoundingClientRect().top - el.getBoundingClientRect().top + "px";
    tip.hidden = false;
  });
  s.addEventListener("pointerleave", () => {
    tip.hidden = true;
    cur.setAttribute("opacity", "0");
  });
}

/**
 * Key figure cards in element `id` (style B). `good` as in partView: the colour says better or worse.
 * @param {string} id
 * @param {{ label: string, value: string, note: string, good?: number }[]} items
 */
function kpiCards(id, items) {
  $(id).innerHTML = items
    .map((k) => {
      const cls = (k.good || 0) > 0 ? "up" : (k.good || 0) < 0 ? "down" : "";
      return `<div class="kpi"><span>${escapeHtml(k.label)}</span><b class="${cls}">${escapeHtml(k.value)}</b><small>${escapeHtml(k.note)}</small></div>`;
    })
    .join("");
}
