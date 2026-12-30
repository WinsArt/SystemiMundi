// SystemiMundi web page: topics.
//
// The page has a start page and one part per topic (index.html: <div class="topic" id="topic-...">). The
// address says which topic is open (#/food), so the back button and links work. A topic loads its data
// packs and runs its models only when it is opened for the first time; the start page needs neither.
//
// Where the engine and the packs come from depends on the build (web/build.mjs):
//   BUILD = "site"     the web site: engine.<hash>.wasm and packs/<id>.<hash>.json are fetched from the
//                      same site (PACK_SOURCES: pack id -> file, WASM_SOURCE: file).
//   BUILD = "offline"  the single file: everything is built in (PACK_SOURCES: pack id -> JSON text of its
//                      files, WASM_SOURCE: the engine as base64).
// The calculations are the same in both: the engine gets the same pack texts either way.
// TOPIC_PACKS (topic -> pack ids) is worked out by the build from the scenarios of each topic.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

const TOPICS = ["home", "world", "water", "population", "food", "climate", "economy", "conflict"];
// Topics whose parts follow the country choice at the top (the others have a choice of their own).
// The country list the search in the head of a topic drives (the other lists follow, shareCountry).
/** @type {Record<string, string>} */
const COUNTRY_TOPICS = { world: "pop-country", population: "pop-country", economy: "pop-country", conflict: "pop-country", food: "food-country", climate: "climate-country" };
let searchSelect = "pop-country";
const DISCUSSIONS = "https://github.com/WinsArt/SystemiMundi/discussions";

/** @type {Promise<void> | null} */
let engineReady = null;
/** @type {Record<string, Promise<void>>} */
const topicReady = {};
const packsLoaded = new Set();
// Packs are added one batch after the other, so two topics opened quickly never add a pack twice.
/** @type {Promise<void>} */
let packQueue = Promise.resolve();

// Starts the engine: the base64 text of the offline file, or the .wasm file of the site.
async function startEngine() {
  let bytes;
  if (BUILD === "offline") {
    bytes = Uint8Array.from(atob(WASM_SOURCE), (c) => c.charCodeAt(0));
  } else {
    const response = await fetch(WASM_SOURCE);
    if (!response.ok) throw new Error(`${WASM_SOURCE}: HTTP ${response.status}`);
    bytes = new Uint8Array(await response.arrayBuffer());
  }
  wasm_bindgen.initSync({ module: bytes });
  // The model files scenarios include (models/, docs/model_files.md).
  wasm_bindgen.load_models(MODELS);
  startBackground(bytes);
  $("version").textContent = t("engine", { version: wasm_bindgen.version() });
}

/**
 * The JSON text of the files of pack `id`.
 * @param {string} id
 * @returns {Promise<string>}
 */
async function packText(id) {
  if (BUILD === "offline") return PACK_SOURCES[id];
  const response = await fetch(PACK_SOURCES[id]);
  if (!response.ok) throw new Error(`${PACK_SOURCES[id]}: HTTP ${response.status}`);
  return response.text();
}

/**
 * Gives the engine the packs `ids` that it does not have yet (add_packs keeps the ones it has).
 * @param {string[]} ids
 * @returns {Promise<void>}
 */
function addPacks(ids) {
  packQueue = packQueue.then(async () => {
    const missing = ids.filter((id) => !packsLoaded.has(id) && id in PACK_SOURCES);
    if (!missing.length) return;
    const texts = await Promise.all(missing.map(packText));
    // {"id": {files}, ...}: each text already is the JSON of one pack's files.
    const packs = "{" + missing.map((id, k) => JSON.stringify(id) + ":" + texts[k]).join(",") + "}";
    wasm_bindgen.add_packs(packs);
    backgroundPacks(packs);
    missing.forEach((id) => packsLoaded.add(id));
  });
  return packQueue;
}

// What opening a topic does once its packs are there. The functions are in the other page scripts.
/** @type {Record<string, () => void>} */
const TOPIC_OPEN = {
  home: () => {},
  world: () => loadWorld(),
  water: () => openWater(), // main.js comes after this script
  population: () => {
    loadPopulation();
    buildMap();
    loadCoupled("population");
  },
  food: () => {
    loadFood();
    loadBalance();
    loadMeat();
    if (balance) drawMeat($("balance-country").value);
  },
  climate: () => {
    loadClimate();
    loadSea();
    loadForest();
    loadFish();
    loadDisaster();
    loadCoupled("climate");
  },
  economy: () => {
    loadEconomy();
    loadHealth();
    loadPoverty();
    loadFinance();
    loadCoupled("economy");
  },
  conflict: () => {
    loadConflict();
    loadGovernance();
  },
};

// A pause for the browser to draw (the "loading" line) before a long calculation.
const nextFrame = () => new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve, 0)));

/**
 * Loads topic `topic` once: engine, packs, the country list, then its parts.
 * @param {string} topic
 * @returns {Promise<void>}
 */
function openTopic(topic) {
  if (!topicReady[topic]) {
    topicReady[topic] = (async () => {
      if (topic === "home") return;
      await engineReady;
      await addPacks(TOPIC_PACKS[topic] || []);
      await nextFrame();
      if (topic !== "water" && !population) loadCountries();
      TOPIC_OPEN[topic]();
      if (population) {
        // The country chosen last (every choice passes it on to pop-country) also in the new topic.
        shareCountry($("pop-country").value);
        drawPopulation();
      }
      // A section whose parts all have no data in this build (commercial profile) is left out.
      for (const section of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll(`#topic-${topic} section`))) {
        const parts = [...section.children].filter((el) => el.tagName === "DIV" && el.id);
        if (parts.length && parts.every((el) => /** @type {HTMLElement} */ (el).hidden)) section.hidden = true;
      }
    })();
    // Failed: the next visit tries again (e.g. after the network came back).
    topicReady[topic].catch(() => delete topicReady[topic]);
  }
  return topicReady[topic];
}

// The address of a topic: "#/population?country=NGA&births=0.8" -> topic "population" and its settings.
// Settings in the address make links to a scenario possible (the start page's questions, "copy a link").
function addressParts() {
  const [name, query] = (location.hash.startsWith("#/") ? location.hash.slice(2) : "").split("?");
  return { topic: TOPICS.includes(name) ? name : "home", params: new URLSearchParams(query || "") };
}

// Settings a topic takes from the address (the country for every topic with countries).
/** @type {Record<string, (params: URLSearchParams) => void>} */
const TOPIC_PARAMS = {
  population: (params) => {
    /** @type {Record<string, string>} */
    const keys = { births: "birth_rate_factor", deaths: "death_rate_factor", migration: "migration_factor" };
    let changed = false;
    for (const f of POP_FACTORS) {
      const name = Object.keys(keys).find((k) => keys[k] === f.key);
      const v = params.has(name) ? Number(params.get(name)) : 1;
      if (!Number.isFinite(v) || v < f.min || v > f.max || popFactors[f.key] === v) continue;
      popFactors[f.key] = v;
      popControls[f.key].set(v);
      changed = true;
    }
    if (changed) runPopModel();
  },
};

/**
 * The sliders of a topic that links can set: all but the water topic's (its sliders depend on the place and
 * the rule) and the population factors (they have short names, above).
 * @param {string} topic
 */
function sliderParams(topic) {
  if (topic === "water") return [];
  const ranges = /** @type {NodeListOf<HTMLInputElement>} */ (
    $("topic-" + topic).querySelectorAll('input[type=range][id^="r_"][data-default]:not([disabled])')
  );
  return [...ranges].filter((r) => !r.id.startsWith("r_pop_"));
}

/**
 * Sets the sliders of `topic` from the address; a slider the address does not name goes back to its default.
 * @param {URLSearchParams} params
 * @param {string} topic
 */
function applySliders(params, topic) {
  const ranges = sliderParams(topic);
  const named = (/** @type {HTMLInputElement} */ r) => params.has(r.id.slice(2));
  // First the defaults, then the values of the address: a shared setting (levers.js) named for one slider must
  // not be taken back by another slider of the same setting that the address does not name.
  for (const range of [...ranges.filter((r) => !named(r)), ...ranges.filter(named)]) {
    const v = named(range) ? Number(params.get(range.id.slice(2))) : Number(range.dataset.default);
    if (!Number.isFinite(v) || v < Number(range.min) || v > Number(range.max) || Number(range.value) === v) continue;
    range.value = String(v);
    range.dispatchEvent(new Event("input"));
  }
}

/**
 * The address that opens `topic` with the country and the settings shown now.
 * @param {string} topic
 */
function addressOf(topic) {
  const params = new URLSearchParams();
  const select = /** @type {HTMLSelectElement | null} */ (COUNTRY_TOPICS[topic] ? $(COUNTRY_TOPICS[topic]) : null);
  if (select && select.value) params.set("country", select.value);
  if (topic === "population") {
    const names = { birth_rate_factor: "births", death_rate_factor: "deaths", migration_factor: "migration" };
    for (const f of POP_FACTORS) if (popFactors[f.key] !== 1) params.set(names[f.key], String(popFactors[f.key]));
  }
  for (const range of sliderParams(topic)) {
    if (Number(range.value) !== Number(range.dataset.default)) params.set(range.id.slice(2), range.value);
  }
  const query = params.toString();
  return `#/${topic}${query ? "?" + query : ""}`;
}

/** @param {URLSearchParams} params @param {string} topic */
function applyParams(params, topic) {
  settleLevers(topic);
  // An address without settings (the topic links of the header) keeps what was set.
  if (![...params.keys()].length) return;
  const id = params.get("country");
  const select = /** @type {HTMLSelectElement} */ ($(COUNTRY_TOPICS[topic] || "pop-country"));
  if (id && [...select.options].some((o) => o.value === id) && select.value !== id) {
    select.value = id;
    select.dispatchEvent(new Event("change"));
  }
  if (TOPIC_PARAMS[topic]) TOPIC_PARAMS[topic](params);
  applySliders(params, topic);
}

let shownTopic = "";
let shownHash = "";

// Shows the topic of the address and loads it if needed.
async function showTopic() {
  // Other anchors (the skip link "#content", the parts of a topic) are not topics: the shown topic stays.
  if (location.hash && !location.hash.startsWith("#/")) return;
  const { topic, params } = addressParts();
  if (location.hash === shownHash) return;
  shownHash = location.hash;
  if (topic === shownTopic) {
    // The same topic with other settings (e.g. a question of the start page while the topic is open).
    if (topicReady[topic]) topicReady[topic].then(() => applyParams(params, topic));
    return;
  }
  const first = shownTopic === "";
  shownTopic = topic;
  for (const name of TOPICS) $("topic-" + name).hidden = name !== topic;
  for (const a of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#topic-nav a"))) {
    if (a.dataset.topic === topic) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  const title = t("topic_" + topic);
  document.title = topic === "home" ? t("page_title") : `${title} – SystemiMundi`;
  document.documentElement.style.setProperty("--tc", topic === "home" ? "var(--accent)" : `var(--c-${topic})`);
  // Where to talk about this topic: a new discussion on GitHub with the topic as the start of its title.
  const link = $("topic-feedback-link");
  link.href = `${DISCUSSIONS}/new?category=general&title=${encodeURIComponent(t("feedback_title", { topic: title }))}`;
  link.textContent = t("feedback_topic");
  $("topic-feedback-text").textContent = t("feedback_topic_text", { topic: title });
  $("topic-feedback").hidden = topic === "home";
  $("country-bar").hidden = true;
  if (!first) {
    window.scrollTo(0, 0);
    $("content").focus({ preventScroll: true });
  }
  const loading = $("topic-loading");
  $("topic-loading-text").textContent = t("topic_loading");
  loading.querySelector(".skeleton").hidden = false;
  loading.hidden = topic === "home";
  if (topic !== "home") $("topic-" + topic).querySelector(".parts").after(loading);
  try {
    await openTopic(topic);
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    if (shownTopic === topic) {
      $("topic-loading-text").textContent = t("topic_failed", { message: lastError });
      loading.querySelector(".skeleton").hidden = true;
      shownTopic = ""; // a click on the topic tries again
      shownHash = "";
    }
    return;
  }
  if (shownTopic !== topic) return; // another topic was chosen meanwhile
  // A topic all of whose data this build leaves out (profile commercial) says so instead of staying empty.
  const sections = [...document.querySelectorAll(`#topic-${topic} section`)];
  const empty = sections.length > 0 && sections.every((s) => /** @type {HTMLElement} */ (s).hidden);
  $("topic-loading-text").textContent = empty ? t("topic_no_data") : "";
  loading.querySelector(".skeleton").hidden = true;
  loading.hidden = !empty;
  const bar = $("country-bar");
  if (!empty && COUNTRY_TOPICS[topic] && /** @type {HTMLSelectElement} */ ($(COUNTRY_TOPICS[topic])).options.length) {
    searchSelect = COUNTRY_TOPICS[topic];
    const head = $("topic-" + topic).querySelector(".topic-head");
    head.insertBefore(bar, head.querySelector(".share"));
    fillCountrySearch();
    bar.hidden = false;
  }
  if (!empty && topic !== "home") buildParts(topic);
  applyParams(params, topic);
}

// ---- Look of the page: icons, topic heads, parts, country search, settings menu --------------------

// The height of the header as --head-h: the pills of the parts stay right under it. It changes with the
// screen width and the font size (on phones with large text the subtitle takes two lines or more).
function watchHeaderHeight() {
  const header = document.querySelector("header");
  const set = () => document.documentElement.style.setProperty("--head-h", header.offsetHeight + "px");
  new ResizeObserver(set).observe(header);
  set();
}

// Icons of the topics (drawn for this page; stroke only, in the topic's colour).
/** @type {Record<string, string>} */
const ICONS = {
  world: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3.5 3 3.5 15 0 18M12 3c-3.5 3-3.5 15 0 18"/>',
  water: '<path d="M12 3s6 7 6 11a6 6 0 0 1-12 0c0-4 6-11 6-11z"/>',
  population:
    '<circle cx="9" cy="8" r="3"/><circle cx="17" cy="9" r="2.5"/><path d="M3 20c0-3.5 2.7-6 6-6s6 2.5 6 6M14 20c0-2.6 1.5-4.6 3.5-4.6S21 17.4 21 20"/>',
  food:
    '<path d="M12 21V8M12 8c0-3 2-5 4-5 0 3-2 5-4 5zM12 8c0-3-2-5-4-5 0 3 2 5 4 5zM12 13c0-3 2-5 4-5 0 3-2 5-4 5zM12 13c0-3-2-5-4-5 0 3 2 5 4 5z"/>',
  climate: '<path d="M10 14V5a2 2 0 1 1 4 0v9a4 4 0 1 1-4 0z"/><path d="M12 10v6"/>',
  economy: '<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/>',
  conflict: '<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>',
};

function drawIcons() {
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("[data-icon]"))) {
    el.innerHTML =
      `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" ` +
      `stroke-linejoin="round" aria-hidden="true">${ICONS[el.dataset.icon]}</svg>`;
  }
}

// Every topic starts with its icon, name, a line about it and a button for a link to the shown settings.
function buildTopicHeads() {
  for (const topic of TOPICS) {
    if (topic === "home") continue;
    const box = $("topic-" + topic);
    box.style.setProperty("--tc", `var(--c-${topic})`);
    const head = document.createElement("div");
    head.className = "topic-head";
    head.innerHTML =
      `<span class="ic" data-icon="${topic}"></span><div><h1></h1><p></p></div>` +
      `<button type="button" class="btn share"></button>`;
    head.querySelector("h1").textContent = t("topic_" + topic);
    head.querySelector("p").textContent = t(`topic_${topic}_text`);
    const share = head.querySelector("button");
    share.textContent = "🔗 " + t("share");
    share.addEventListener("click", async () => {
      const address = addressOf(topic);
      history.replaceState(null, "", address);
      shownHash = location.hash;
      try {
        await navigator.clipboard.writeText(location.href);
        toast(t("share_done"));
      } catch (_) {
        toast(t("share_failed"));
      }
    });
    const parts = document.createElement("nav");
    parts.className = "parts";
    parts.setAttribute("aria-label", t("parts_label", { topic: t("topic_" + topic) }));
    box.prepend(head, parts);
  }
}

let toastTimer = 0;

/** @param {string} text */
function toast(text) {
  let el = $("toast");
  if (!el) {
    el = document.createElement("div");
    el.id = "toast";
    el.className = "toast";
    el.setAttribute("role", "status");
    document.body.append(el);
  }
  el.textContent = text;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (el.hidden = true), 3000);
}

// A short name for the pills of a part: without "(real data)" and without what follows a colon.
/** @param {string} text */
function shortName(text) {
  let name = text.replace(/\s*\([^)]*\)\s*$/, "").trim();
  const colon = name.indexOf(": ");
  if (colon >= 4) name = name.slice(0, colon);
  return name || text;
}

/** @type {IntersectionObserver | null} */
let partsObserver = null;

// The pills under the topic head: one per visible heading of the topic; the pill of the part in view is marked.
/** @param {string} topic */
function buildParts(topic) {
  const box = $("topic-" + topic);
  const nav = box.querySelector(".parts");
  const heads = [...box.querySelectorAll("section h2, section h3")].filter(
    (h) => /** @type {HTMLElement} */ (h).offsetParent !== null && !h.closest(".controls, .world-side"),
  );
  nav.innerHTML = "";
  heads.forEach((h, k) => {
    if (!h.id) h.id = `part-${topic}-${k}`;
    const a = document.createElement("a");
    a.href = "#" + h.id;
    a.textContent = shortName(h.textContent);
    a.addEventListener("click", (e) => {
      e.preventDefault(); // the address keeps the topic
      h.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
    });
    nav.append(a);
  });
  nav.hidden = heads.length < 2;
  if (partsObserver) partsObserver.disconnect();
  partsObserver = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        for (const a of nav.querySelectorAll("a")) {
          const on = a.getAttribute("href") === "#" + e.target.id;
          a.classList.toggle("on", on);
          if (on) a.scrollIntoView({ block: "nearest", inline: "nearest" });
        }
      }
    },
    { rootMargin: "-20% 0px -70% 0px" },
  );
  heads.forEach((h) => partsObserver.observe(h));
}

// The country search: a text field with the names of the list; choosing a name sets the list (pop-country).
function fillCountrySearch() {
  const select = /** @type {HTMLSelectElement} */ ($(searchSelect));
  const list = $("country-names");
  if (list.dataset.of !== searchSelect) {
    list.dataset.of = searchSelect;
    list.innerHTML = [...select.options].map((o) => `<option value="${escapeHtml(o.textContent)}"></option>`).join("");
  }
  const input = $("country-search");
  input.value = select.selectedOptions[0] ? select.selectedOptions[0].textContent : "";
}

function wireCountrySearch() {
  const input = $("country-search");
  const pick = () => {
    const select = /** @type {HTMLSelectElement} */ ($(searchSelect));
    const name = input.value.trim().toLowerCase();
    const option = [...select.options].find((o) => o.textContent.toLowerCase() === name);
    if (!option) return false;
    if (select.value !== option.value) {
      select.value = option.value;
      select.dispatchEvent(new Event("change"));
    }
    input.setCustomValidity("");
    return true;
  };
  input.addEventListener("input", pick); // choosing from the list gives the full name at once
  input.addEventListener("change", () => {
    if (!pick() && input.value.trim()) {
      input.setCustomValidity(t("country_unknown"));
      input.reportValidity();
    }
  });
  input.addEventListener("focus", () => input.select());
  input.addEventListener("blur", () => {
    input.setCustomValidity("");
    fillCountrySearch();
  });
  // The lists themselves stay (the scripts use them); with the search in the head they are not shown.
  for (const id of new Set(Object.values(COUNTRY_TOPICS).concat("balance-country"))) {
    const select = $(id);
    if (id !== "pop-country") /** @type {HTMLElement} */ (select.closest(".row")).hidden = true;
    select.addEventListener("change", () => {
      if (document.activeElement !== input && id === searchSelect) fillCountrySearch();
    });
  }
}

// Settings menu: view (beginner/expert) and colours (as the system, light, dark), both remembered.
function wireMenu() {
  const button = $("menu-button");
  const menu = $("menu");
  const open = (yes) => {
    menu.hidden = !yes;
    button.setAttribute("aria-expanded", String(yes));
  };
  button.addEventListener("click", () => open(menu.hidden));
  document.addEventListener("click", (e) => {
    if (!menu.hidden && !menu.contains(/** @type {Node} */ (e.target)) && !button.contains(/** @type {Node} */ (e.target))) open(false);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !menu.hidden) {
      open(false);
      button.focus();
    }
  });
  const theme = recall("theme");
  for (const r of /** @type {NodeListOf<HTMLInputElement>} */ (document.querySelectorAll("input[name=theme]"))) {
    r.checked = r.value === (theme === "light" || theme === "dark" ? theme : "system");
    r.addEventListener("change", () => {
      setTheme(r.value);
      remember("theme", r.value);
    });
  }
  setTheme(theme);
}

/** @param {string | null} theme */
function setTheme(theme) {
  if (theme === "light" || theme === "dark") document.documentElement.dataset.theme = theme;
  else delete document.documentElement.dataset.theme;
}

// The world numbers of the start page (WORLD, computed by the engine when the page was built, web/build.mjs).
function drawWorldNumbers() {
  const w = typeof WORLD === "undefined" ? {} : WORLD;
  const card = (topic, label, value, text) =>
    `<div class="wn" style="--tc:var(--c-${topic})"><i>${escapeHtml(label)}</i><b>${escapeHtml(value)}</b><span>${escapeHtml(text)}</span></div>`;
  const bn = (x) => fmt(x / 1e9, 2) + " " + t("unit_bn");
  const m = (x) => fmt(x / 1e6, 1) + " " + t("unit_m");
  let html = "";
  if (w.people) {
    html += card("population", t("world_people"), bn(w.people.value),
      t("world_people_text", { year: w.people.year, end: bn(w.people.end), endYear: w.people.endYear }));
  }
  if (w.co2) {
    html += card("climate", t("world_co2"), fmt(w.co2.value / 1e9, 1),
      t("world_co2_text", { year: w.co2.year, warming: fmt(w.co2.warming, 1), endYear: w.co2.endYear }));
  }
  if (w.sea) html += card("water", t("world_sea"), "+" + fmt(w.sea.value * 100, 0), t("world_sea_text", { year: w.sea.year, endYear: w.sea.endYear }));
  if (w.displaced) {
    html += card("conflict", t("world_displaced"), m(w.displaced.value),
      t("world_displaced_text", { year: w.displaced.year, end: m(w.displaced.end), endYear: w.displaced.endYear }));
  }
  $("world-numbers").innerHTML = html ? html + `<p class="hint">${escapeHtml(t("world_note"))}</p>` : "";
}

function buildLook() {
  for (const a of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#topic-nav a"))) a.title = t("topic_" + a.dataset.topic);
  buildTopicHeads();
  drawIcons();
  wireMenu();
  wireCountrySearch();
  drawWorldNumbers();
}
