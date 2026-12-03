// SystemiMundi web page: water allocation teaching model.
//
// All calculations happen in the WebAssembly engine (crates/wasm), the same code as the terminal
// tool. This file only builds the scenario changes ("overrides"), calls the engine and draws.
//
// Provided by the build (web/build.mjs):
//   wasm_bindgen  – the engine (functions run, assumptions, compare_water, version)
//   WASM_BASE64   – the engine binary
//   SCENARIO      – text of scenarios/water_reference.toml
//   REFERENCE     – compare500 from reference/referenz.json (for the self-test)
"use strict";

const MODULE = "water_allocation";
const SCENARIO_FILE = "scenarios/water_reference.toml";

// German texts for the assumptions. Ids come from the engine; unknown ids fall back to the
// engine's English description, so a new parameter never disappears from the page.
const PARAM_TEXT = {
  mean: { name: "Wasser im Mittel", unit: "Einheiten/Jahr", basic: true },
  spread: { name: "Schwankung (±)", unit: "Einheiten" },
  drought: { name: "Wahrscheinlichkeit eines Dürrejahrs", unit: "%", basic: true },
  drought_factor: { name: "Wasser im Dürrejahr", unit: "× normal", step: 0.05 },
  veto_at: { name: "Vetoschwelle", unit: "% des Bedarfs" },
  veto_loss: { name: "Verlust bei Blockade", unit: "% des Wassers" },
  base: { name: "Nutzerrat: Anteil nach Köpfen", unit: "%" },
  council_loss: { name: "Aufwand des Nutzerrats", unit: "% des Wassers" },
  voice: { name: "Mitsprachebonus", unit: "Punkte" },
  start_satisfaction: { name: "Zufriedenheit zu Beginn", unit: "Punkte" },
  split_at: { name: "Abspaltungsschwelle", unit: "Punkte" },
  split_years: { name: "Unzufriedene Jahre bis zum Abspaltungswunsch", unit: "Jahre", integer: true },
};

const RULES = [
  { key: "majority", name: "Mehrheit", text: "Die Mehrheit wird zuerst bedient." },
  { key: "veto", name: "Veto", text: "Alle bekommen anteilig; wer zu wenig bekommt, blockiert." },
  { key: "lottery", name: "Los", text: "Jedes Jahr entscheidet das Los die Reihenfolge." },
  { key: "council", name: "Nutzerrat", text: "Ein Teil nach Köpfen, der Rest nach Bedarf." },
];

const METRICS = [
  { key: "peace", title: "Verläufe ohne Abspaltungswunsch", better: "höher ist besser" },
  { key: "worst", title: "Versorgung der am schlechtesten gestellten Gruppe", better: "höher ist besser" },
  { key: "lost", title: "Verlorenes nutzbares Wasser", better: "niedriger ist besser" },
];

const RUN_LIMITS = {
  years: { name: "Dauer", unit: "Jahre", min: 5, max: 100, step: 1 },
  runs: { name: "Wetterverläufe im Vergleich", unit: "", min: 50, max: 2000, step: 50 },
};

const $ = (id) => document.getElementById(id);
const fmt = (x, digits = 0) =>
  x.toLocaleString("de-DE", { minimumFractionDigits: digits, maximumFractionDigits: digits });

// ---- State --------------------------------------------------------------------------------
// Only values that differ from the scenario file are kept. They become TOML overrides.

let defaults; // { seed, years, rule, params: {key: value}, groups: [{name, pop, need}] }
let assumptionList; // from the engine: [{id, value, unit, range, source, description}]
const state = { seed: null, years: null, rule: null, params: {}, groups: null, runs: 500 };
let lastReport = null;

// ---- Engine calls -------------------------------------------------------------------------

function engine(fn, ...args) {
  try {
    const text = wasm_bindgen[fn](SCENARIO, ...args);
    $("error").hidden = true;
    return JSON.parse(text);
  } catch (e) {
    $("error").textContent = "Die Engine meldet einen Fehler: " + (e && e.message ? e.message : e);
    $("error").hidden = false;
    throw e;
  }
}

// A number as TOML: integers without decimal point, everything else in JavaScript's shortest
// round-trip form, which TOML reads back to the same f64.
function tomlNumber(x) {
  if (!Number.isFinite(x)) throw new Error("Zahl erwartet");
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
  if (state.groups !== null) {
    const items = state.groups.map(
      (g) => `{ name = ${tomlString(g.name)}, pop = ${tomlNumber(g.pop)}, need = ${tomlNumber(g.need)} }`,
    );
    module += `groups = [${items.join(", ")}]\n`;
  }
  let params = "";
  for (const [k, v] of Object.entries(state.params)) params += `${k} = ${tomlNumber(v)}\n`;
  let text = top;
  if (module) text += `[modules.${MODULE}]\n${module}`;
  if (params) text += `[modules.${MODULE}.params]\n${params}`;
  return text;
}

// The same changes as `--set` arguments for the terminal.
function terminalCommand() {
  const sets = [];
  if (state.seed !== null) sets.push(`seed=${state.seed}`);
  if (state.years !== null) sets.push(`years=${state.years}`);
  if (state.rule !== null) sets.push(`modules.${MODULE}.rule=${state.rule}`);
  for (const [k, v] of Object.entries(state.params)) sets.push(`modules.${MODULE}.params.${k}=${tomlNumber(v)}`);
  if (state.groups !== null) {
    const items = state.groups.map((g) => `{name=${tomlString(g.name)},pop=${g.pop},need=${g.need}}`);
    sets.push(`modules.${MODULE}.groups=[${items.join(",")}]`);
  }
  const quote = (s) => (/^[\w.=-]+$/.test(s) ? s : `'${s.replace(/'/g, "'\\''")}'`);
  // One line: works in PowerShell and in bash (single quotes protect the group list in both).
  return ["systemimundi run --scenario " + SCENARIO_FILE, ...sets.map((s) => "--set " + quote(s))].join(" ");
}

const current = {
  seed: () => (state.seed !== null ? state.seed : defaults.seed),
  years: () => (state.years !== null ? state.years : defaults.years),
  rule: () => (state.rule !== null ? state.rule : defaults.rule),
  groups: () => (state.groups !== null ? state.groups : defaults.groups),
};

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
    <div class="top"><label for="r_${id}">${name}</label>
      <span><input type="number" id="n_${id}" aria-label="${name} (Zahl)" min="${min}" max="${max}" step="${step}"> ${unit}</span></div>
    <input type="range" id="r_${id}" min="${min}" max="${max}" step="${step}">
    ${meta ? `<div class="meta">${meta}</div>` : ""}`;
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
    const text = PARAM_TEXT[key] || { name: a.description, unit: a.unit };
    const [min, max] = a.range || [0, Math.max(1, a.value * 2)];
    const step = text.step || (Number.isInteger(a.value) && max - min >= 5 ? 1 : (max - min) / 100);
    const c = sliderControl(box, {
      id: key,
      name: text.name,
      unit: text.unit,
      min,
      max,
      step,
      value: a.value,
      meta: `Standard ${fmt(a.value, Number.isInteger(a.value) ? 0 : 2)} · Bereich ${fmt(min)}–${fmt(max)} · Quelle: ${a.source}`,
      onChange: (v) => {
        if (text.integer && !Number.isInteger(v)) {
          v = Math.round(v); // the engine expects a whole number here
          c.set(v);
        }
        if (v === defaults.params[key]) delete state.params[key];
        else state.params[key] = v;
        c.div.classList.toggle("changed", key in state.params);
        schedule();
      },
    });
    if (!text.basic) c.div.classList.add("expert-only");
    controls[key] = c;
  }

  const runBox = $("run-controls");
  runBox.innerHTML = "";
  controls.years = sliderControl(runBox, {
    id: "years",
    ...RUN_LIMITS.years,
    value: current.years(),
    onChange: (v) => {
      state.years = v === defaults.years ? null : v;
      schedule();
    },
  });
  controls.runs = sliderControl(runBox, {
    id: "runs",
    ...RUN_LIMITS.runs,
    value: state.runs,
    onChange: (v) => {
      state.runs = v;
      schedule();
    },
  });
  const seedDiv = document.createElement("div");
  seedDiv.className = "ctl";
  seedDiv.innerHTML = `<div class="top"><label for="seed">Startwert (Wetterverlauf Nr.)</label>
    <input type="number" id="seed" min="0" max="4294967295" step="1"></div>
    <div class="meta">Gleicher Startwert und gleiche Annahmen ergeben immer dasselbe Ergebnis.</div>`;
  runBox.appendChild(seedDiv);
  $("seed").addEventListener("change", (e) => {
    const v = Number(e.target.value);
    if (!Number.isInteger(v) || v < 0 || v > 4294967295) return (e.target.value = current.seed());
    state.seed = v === defaults.seed ? null : v;
    schedule();
  });

  buildGroups();
}

function buildGroups() {
  const groups = current.groups();
  const head = "<tr><th>Gruppe</th><th>Anteil (%)</th><th>Bedarf</th></tr>";
  $("groups").innerHTML =
    head +
    groups
      .map(
        (g, i) => `<tr><td>${g.name}</td>
        <td><input type="number" data-i="${i}" data-k="pop" min="0" max="100" step="1" value="${g.pop}" aria-label="${g.name}: Anteil in Prozent"></td>
        <td><input type="number" data-i="${i}" data-k="need" min="1" max="200" step="1" value="${g.need}" aria-label="${g.name}: Bedarf"></td></tr>`,
      )
      .join("");
  for (const input of $("groups").querySelectorAll("input")) {
    input.addEventListener("change", () => {
      const v = Number(input.value);
      const next = current.groups().map((g) => ({ ...g }));
      if (input.value === "" || !Number.isFinite(v)) return buildGroups();
      next[input.dataset.i][input.dataset.k] = v;
      const same = next.every((g, i) => g.pop === defaults.groups[i].pop && g.need === defaults.groups[i].need);
      state.groups = same ? null : next;
      schedule();
    });
  }
}

function buildRules() {
  $("rules").innerHTML = RULES.map(
    (r) => `<button type="button" class="rule" role="radio" data-rule="${r.key}"><b>${r.name}</b><span>${r.text}</span></button>`,
  ).join("");
  for (const b of $("rules").querySelectorAll("button")) {
    b.addEventListener("click", () => {
      state.rule = b.dataset.rule === defaults.rule ? null : b.dataset.rule;
      schedule();
    });
  }
}

// ---- Drawing ------------------------------------------------------------------------------

function drawRules() {
  for (const b of $("rules").querySelectorAll("button")) {
    const on = b.dataset.rule === current.rule();
    b.setAttribute("aria-checked", on);
  }
}

function drawRun(report) {
  const frames = report.record.frames;
  const satVar = report.record.variables.find((v) => v.id === "water.satisfaction");
  const names = satVar.labels;
  const summary = report.summary[MODULE];
  const splitAt = state.params.split_at ?? defaults.params.split_at;
  const W = 640, H = 250, left = 34, right = 10, top = 10, bottom = 26;
  const x = (j) => left + (frames.length === 1 ? 0 : (j * (W - left - right)) / (frames.length - 1));
  const y = (v) => top + ((100 - v) * (H - top - bottom)) / 100;

  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Zufriedenheit der Gruppen über ${frames.length} Jahre (Tabelle darunter)">`;
  // Drought or blocked years as light bands would need the weather; blocked years are marked.
  frames.forEach((f, j) => {
    if (f.values["water.blocked"][0] === 1) {
      svg += `<rect x="${x(j) - 3}" y="${top}" width="6" height="${H - top - bottom}" fill="var(--bad)" opacity=".15"><title>Jahr ${f.year}: Blockade</title></rect>`;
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
  svg += `<text x="${left}" y="${H - 8}">Jahr ${frames[0].year}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">Jahr ${frames[frames.length - 1].year}</text>`;
  svg += `<line id="cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("chart").innerHTML = svg;

  $("legend").innerHTML =
    names.map((n, i) => `<span><i style="background:var(--g${(i % 4) + 1})"></i>${n}</span>`).join("") +
    `<span><i style="border-top:2px dashed var(--mut);height:0"></i>Abspaltungsschwelle</span>` +
    `<span><i style="background:var(--bad);opacity:.3;height:10px"></i>Blockade</span>`;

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
    $("year-info").textContent =
      `Jahr ${f.year}: Wasser ${fmt(f.values["water.supply"][0])}` +
      (f.values["water.blocked"][0] === 1 ? ", Blockade" : "") +
      " · Zufriedenheit " +
      names.map((n, i) => `${n} ${fmt(f.values["water.satisfaction"][i])}`).join(", ");
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("year-info").textContent = "Zeige oder tippe auf die Grafik für die Werte eines Jahres.";

  const split = names
    .map((n, i) => (summary.split[i] !== null ? `${n} (ab Jahr ${frames[summary.split[i] - 1].year})` : null))
    .filter(Boolean);
  $("verdict").textContent = split.length ? "Abspaltungswunsch: " + split.join(", ") + "." : "Alle Gruppen bleiben.";
  $("seed-label").textContent = current.seed();

  const head = "<tr><th>Jahr</th><th>Wasser</th>" + names.map((n) => `<th>${n}</th>`).join("") + "<th>Blockade</th></tr>";
  const rows = frames.map(
    (f) =>
      `<tr><td>${f.year}</td><td>${fmt(f.values["water.supply"][0])}</td>` +
      f.values["water.satisfaction"].map((v) => `<td>${fmt(v)}</td>`).join("") +
      `<td>${f.values["water.blocked"][0] === 1 ? "ja" : ""}</td></tr>`,
  );
  $("table").innerHTML = `<table><caption class="hint">Zufriedenheit in Punkten (0–100)</caption>${head}${rows.join("")}</table>`;
}

function drawCompare(rows) {
  $("runs-label").textContent = fmt(state.runs);
  $("bars").innerHTML = METRICS.map(
    (m) =>
      `<div class="metric"><h3>${m.title} <span class="hint">(${m.better})</span></h3>` +
      rows
        .map((r) => {
          const v = r[m.key];
          const sel = r.rule === current.rule() ? " sel" : "";
          return `<div class="bar${sel}"><span>${r.name}</span><div class="track" role="presentation"><div class="fill" style="width:${Math.max(0, Math.min(100, v))}%"></div></div><span class="num">${fmt(v)} %</span></div>`;
        })
        .join("") +
      "</div>",
  ).join("");
}

function drawExpert() {
  $("command").textContent = terminalCommand();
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
    drawExpert();
  } catch (e) {
    console.error(e);
  }
}

function reset() {
  state.seed = state.years = state.rule = state.groups = null;
  state.params = {};
  state.runs = 500;
  for (const [key, c] of Object.entries(controls)) {
    if (key in defaults.params) {
      c.set(defaults.params[key]);
      c.div.classList.remove("changed");
    }
  }
  controls.years.set(defaults.years);
  controls.runs.set(state.runs);
  $("seed").value = defaults.seed;
  buildGroups();
  update();
}

// ---- Self-test ----------------------------------------------------------------------------

function selfTest() {
  const out = $("selftest-result");
  out.textContent = "Rechne …";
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
    out.textContent =
      same === total
        ? `Bestanden: ${same} von ${total} Werten bitgleich mit dem Referenzmodell.`
        : `Abweichung: nur ${same} von ${total} Werten stimmen. Bitte melden (Browser und Version angeben).`;
  }, 20);
}

// ---- Start --------------------------------------------------------------------------------

function setView(view) {
  document.body.dataset.view = view;
  try {
    localStorage.setItem("systemimundi.view", view);
  } catch (_) {
    /* storage may be unavailable (private mode, file://); the view then resets on reload */
  }
}

function start() {
  const bytes = Uint8Array.from(atob(WASM_BASE64), (c) => c.charCodeAt(0));
  wasm_bindgen.initSync({ module: bytes });
  $("version").textContent = "Engine " + wasm_bindgen.version();

  assumptionList = engine("assumptions", "");
  defaults = readDefaults();
  buildRules();
  buildControls();
  $("seed").value = defaults.seed;

  let view = "basic";
  try {
    view = localStorage.getItem("systemimundi.view") || "basic";
  } catch (_) {
    /* see setView */
  }
  for (const r of document.querySelectorAll("input[name=view]")) {
    r.checked = r.value === view;
    r.addEventListener("change", () => setView(r.value));
  }
  setView(view);

  $("weather").addEventListener("click", () => {
    const next = current.seed() + 1;
    state.seed = next === defaults.seed ? null : next;
    $("seed").value = next;
    schedule();
  });
  $("reset").addEventListener("click", reset);
  $("selftest").addEventListener("click", selfTest);
  $("copy").addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(terminalCommand());
      $("copy").textContent = "Kopiert";
    } catch (_) {
      $("copy").textContent = "Kopieren nicht möglich – bitte markieren";
    }
    setTimeout(() => ($("copy").textContent = "Befehl kopieren"), 2000);
  });
  $("download").addEventListener("click", () => {
    if (!lastReport) return;
    // Same bytes as `systemimundi run --format json --out file.json` (pretty-printed by the engine).
    const text = wasm_bindgen.run(SCENARIO, overridesToml());
    const a = document.createElement("a");
    a.href = "data:application/json;charset=utf-8," + encodeURIComponent(text);
    a.download = `wasser-${current.rule()}-startwert-${current.seed()}.json`;
    a.click();
  });
  update();
}

start();
