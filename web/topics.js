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

const TOPICS = ["home", "water", "population", "food", "climate", "economy", "conflict"];
// Topics whose parts follow the country choice at the top (the others have a choice of their own).
const COUNTRY_TOPICS = ["population", "economy", "conflict"];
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
    wasm_bindgen.add_packs("{" + missing.map((id, k) => JSON.stringify(id) + ":" + texts[k]).join(",") + "}");
    missing.forEach((id) => packsLoaded.add(id));
  });
  return packQueue;
}

// What opening a topic does once its packs are there. The functions are in the other page scripts.
/** @type {Record<string, () => void>} */
const TOPIC_OPEN = {
  home: () => {},
  water: () => openWater(), // main.js comes after this script
  population: () => {
    loadPopulation();
    buildMap();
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
  },
  economy: () => {
    loadEconomy();
    loadHealth();
    loadPoverty();
    loadFinance();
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

// The topic in the address: "#/food" -> "food"; the start page for anything else.
function topicOfAddress() {
  const name = location.hash.startsWith("#/") ? location.hash.slice(2) : "";
  return TOPICS.includes(name) ? name : "home";
}

let shownTopic = "";

// Shows the topic of the address and loads it if needed.
async function showTopic() {
  // Other anchors (the skip link "#content") are not topics: the shown topic stays.
  if (location.hash && !location.hash.startsWith("#/")) return;
  const topic = topicOfAddress();
  if (topic === shownTopic) return;
  const first = shownTopic === "";
  shownTopic = topic;
  for (const name of TOPICS) $("topic-" + name).hidden = name !== topic;
  for (const a of /** @type {NodeListOf<HTMLElement>} */ (document.querySelectorAll("#topic-nav a"))) {
    if (a.dataset.topic === topic) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  const title = t("topic_" + topic);
  document.title = topic === "home" ? t("page_title") : `${title} – SystemiMundi`;
  // Where to talk about this topic: a new discussion on GitHub with the topic as the start of its title.
  const link = $("topic-feedback-link");
  link.href = `${DISCUSSIONS}/new?category=general&title=${encodeURIComponent(t("feedback_title", { topic: title }))}`;
  link.textContent = t("feedback_topic", { topic: title });
  $("topic-feedback").hidden = topic === "home";
  $("country-bar").hidden = true;
  if (!first) {
    window.scrollTo(0, 0);
    $("content").focus({ preventScroll: true });
  }
  const loading = $("topic-loading");
  loading.textContent = t("topic_loading");
  loading.hidden = topic === "home";
  try {
    await openTopic(topic);
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    if (shownTopic === topic) {
      loading.textContent = t("topic_failed", { message: lastError });
      shownTopic = ""; // a click on the topic tries again
    }
    return;
  }
  if (shownTopic !== topic) return; // another topic was chosen meanwhile
  // A topic all of whose data this build leaves out (profile commercial) says so instead of staying empty.
  const sections = [...document.querySelectorAll(`#topic-${topic} section`)];
  const empty = sections.length > 0 && sections.every((s) => /** @type {HTMLElement} */ (s).hidden);
  loading.textContent = empty ? t("topic_no_data") : "";
  loading.hidden = !empty;
  $("country-bar").hidden = empty || !COUNTRY_TOPICS.includes(topic) || !population;
}
