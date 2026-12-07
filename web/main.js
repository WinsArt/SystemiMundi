// SystemiMundi web page: start.
//
// Starts the engine and wires the buttons. Runs last.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

function start() {
  const bytes = Uint8Array.from(atob(WASM_BASE64), (c) => c.charCodeAt(0));
  wasm_bindgen.initSync({ module: bytes });
  // The engine keeps the built-in packs from here on; every calculation uses them without copying
  // and reading the 6 MB of texts again. An error shows up at the first calculation.
  // The same for the model files that scenarios include (models/, docs/model_files.md).
  try {
    wasm_bindgen.load_packs(PACKS);
    wasm_bindgen.load_models(MODELS);
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
  }

  assumptionList = engine("assumptions", "");
  defaults = readDefaults();

  const view = recall("view") === "expert" ? "expert" : "basic";
  for (const r of /** @type {NodeListOf<HTMLInputElement>} */ (document.querySelectorAll("input[name=view]"))) {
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

  // The commercial build says what its data may be used for (docs/data.md, licence profiles).
  $("data-notice").hidden = PROFILE !== "commercial";

  render();
  loadHarvest();
  buildPlaces();
  loadPopulation();
  buildMap();
  loadFood();
  loadBalance();
  loadMeat();
  if (balance) drawMeat($("balance-country").value);
  loadClimate();
}

start();
