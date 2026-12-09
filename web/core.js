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
