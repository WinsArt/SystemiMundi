// SystemiMundi web page: start.
//
// Shows the start page or the topic of the address, starts the engine (topics.js) and wires the
// buttons of the water topic. Runs last.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, topics, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

function start() {
  // Tools for AI agents in the browser, only where the browser has WebMCP (webmcp.js); first, so they are there
  // even if a later step of the start fails.
  startWebMcp();
  applyStaticTexts();
  buildLook();
  watchHeaderHeight();
  const view = recall("view") === "expert" ? "expert" : "basic";
  for (const r of /** @type {NodeListOf<HTMLInputElement>} */ (document.querySelectorAll("input[name=view]"))) {
    r.checked = r.value === view;
    r.addEventListener("change", () => {
      setView(r.value);
      remember("view", r.value);
    });
  }
  setView(view);
  $("lever-reset").addEventListener("click", resetLevers);

  // The commercial build says what its data may be used for (docs/data.md, licence profiles).
  $("data-notice").hidden = PROFILE !== "commercial";
  // The web site offers the offline file (the file itself does not need to).
  if (BUILD === "site") {
    $("offline-link").href = OFFLINE_FILE;
    $("offline-link").textContent = t("home_offline", { mb: OFFLINE_MB });
    $("offline-link").hidden = false;
  }

  // The engine starts at once, so it is mostly ready when the first topic is opened.
  engineReady = startEngine();
  engineReady.catch((e) => {
    lastError = e && e.message ? e.message : String(e);
    showError();
  });
  window.addEventListener("hashchange", showTopic);
  // A click on the topic already in the address (e.g. after a failed load) tries again.
  for (const a of /** @type {NodeListOf<HTMLAnchorElement>} */ (document.querySelectorAll('a[href^="#/"]'))) {
    a.addEventListener("click", () => {
      if (a.getAttribute("href") === location.hash) showTopic();
    });
  }
  showTopic();
}

// The topic "Sharing water" (topics.js): the teaching model with invented or real groups.
function openWater() {
  assumptionList = engine("assumptions", "");
  defaults = readDefaults();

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
}

start();
