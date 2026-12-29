// SystemiMundi web page: calculations in the background.
//
// Moving a slider runs the engine again, for some models about half a second. Those runs happen in a second
// copy of the same engine in a Web Worker, so the page stays usable meanwhile. Same engine, same scenario
// texts, same packs: the numbers are those the page's own engine would give. Where a browser has no worker
// for the page (or starting it fails), the page's own engine runs instead.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// What the worker does with a message: `init` starts the engine, `packs` adds packs, `run` calls it. Messages
// are handled one after the other, so packs sent before a run are there when it starts.
const WORKER_CODE = `
self.onmessage = (event) => {
  const m = event.data;
  try {
    if (m.type === "init") {
      wasm_bindgen.initSync({ module: m.bytes });
      wasm_bindgen.load_models(m.models);
    } else if (m.type === "packs") {
      wasm_bindgen.add_packs(m.packs);
    } else {
      self.postMessage({ id: m.id, text: wasm_bindgen[m.fn](...m.args) });
    }
  } catch (e) {
    self.postMessage({ id: m.id, error: (e && e.message) || String(e) });
  }
};`;

/** @type {Worker | null} */
let worker = null;
let jobNumber = 0;
/** Jobs the worker has not answered yet. @type {Map<number, { fn: string, args: string[], resolve: (text: string) => void, reject: (e: Error) => void }>} */
const jobs = new Map();

/**
 * Starts the engine of the background with the bytes of the page's engine.
 * @param {Uint8Array} bytes
 */
function startBackground(bytes) {
  try {
    // The engine's glue code is already in the page; the worker gets the same text.
    const code = $("engine-glue").textContent + WORKER_CODE;
    worker = new Worker(URL.createObjectURL(new Blob([code], { type: "text/javascript" })));
    worker.onmessage = (event) => {
      const { id, text, error } = event.data;
      // An error without a job: the engine or a pack could not be loaded there.
      if (id === undefined) return stopBackground();
      const job = jobs.get(id);
      if (!job) return;
      jobs.delete(id);
      if (error === undefined) job.resolve(text);
      else job.reject(new Error(error));
      showBusy();
    };
    worker.onerror = stopBackground;
    worker.postMessage({ type: "init", bytes, models: MODELS });
  } catch (_) {
    stopBackground();
  }
}

/** Without a worker the page's own engine does the open jobs and all later ones. */
function stopBackground() {
  if (worker) worker.terminate();
  worker = null;
  const open = [...jobs.values()];
  jobs.clear();
  for (const job of open) callHere(job.fn, job.args).then(job.resolve, job.reject);
  showBusy();
}

/** @param {string} packs JSON text as for add_packs */
function backgroundPacks(packs) {
  if (worker) worker.postMessage({ type: "packs", packs });
}

/** @param {string} fn @param {string[]} args @returns {Promise<string>} */
async function callHere(fn, args) {
  return wasm_bindgen[fn](...args);
}

/**
 * Calls engine function `fn` in the background.
 * @param {"run_loaded" | "backtest_loaded"} fn
 * @param {...string} args
 * @returns {Promise<any>} the parsed JSON
 */
async function engineLater(fn, ...args) {
  if (!worker) return JSON.parse(await callHere(fn, args));
  const text = await new Promise((resolve, reject) => {
    const id = ++jobNumber;
    jobs.set(id, { fn, args, resolve, reject });
    worker.postMessage({ type: "run", id, fn, args });
    showBusy();
  });
  return JSON.parse(text);
}

/** A thin moving line under the header while the background calculates. */
function showBusy() {
  document.body.classList.toggle("calculating", jobs.size > 0);
}

/** @typedef {{ scenario: string, overrides: string } | null} BackgroundRun */
/** What every part of the page waits for. @type {Map<string, { busy: boolean, next: { runs: BackgroundRun[], done: (reports: (RunReport | null)[]) => void } | null }>} */
const slots = new Map();

/**
 * Runs scenarios for the part `slot` and then calls `done` with their reports (null for a run that is null).
 * While they run, only the newest further request of the same part is kept, so a slider that keeps moving
 * never builds up a queue, and the last request always wins. An error is shown; its reports are all null.
 * @param {string} slot
 * @param {BackgroundRun[]} runs
 * @param {(reports: (RunReport | null)[]) => void} done
 */
async function backgroundRuns(slot, runs, done) {
  if (!slots.has(slot)) slots.set(slot, { busy: false, next: null });
  const state = slots.get(slot);
  state.next = { runs, done };
  if (state.busy) return;
  state.busy = true;
  while (state.next) {
    const now = state.next;
    state.next = null;
    /** @type {(RunReport | null)[]} */
    let reports;
    try {
      reports = await Promise.all(now.runs.map((r) => (r ? engineLater("run_loaded", r.scenario, r.overrides) : null)));
      lastError = null;
      $("error").hidden = true;
    } catch (e) {
      lastError = e && e.message ? e.message : String(e);
      showError();
      reports = now.runs.map(() => null);
    }
    try {
      now.done(reports);
    } catch (e) {
      console.error(e); // a drawing error must not stop later runs of this part
    }
  }
  state.busy = false;
}

/**
 * One run for a part that keeps its report in `store.run`.
 * @param {string} slot
 * @param {{ run: RunReport | null }} store
 * @param {string} scenario
 * @param {string} overrides
 * @param {() => void} draw
 */
function backgroundRun(slot, store, scenario, overrides, draw) {
  backgroundRuns(slot, [{ scenario, overrides }], ([report]) => {
    store.run = report;
    draw();
  });
}
