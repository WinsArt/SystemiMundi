// ---- Coupled models: one "What if?" part per coupled scenario ----------------------------------------
// Each part runs one scenario of scenarios/ (COUPLED_SCENARIOS, put in by build.mjs) with its sliders, shows the
// chosen country in key figures and a chart (partView, core.js) and a line about all countries. The parts are made
// here from the list below; a part runs the engine only when it first comes into view, so opening a topic stays
// quick. All of them use World Bank, FAO, UNHCR or IMF packs of profile `open`: not in the commercial build.
// Docs: docs/web.md, and the doc named in every part.

/**
 * A slider of a part. `values`: the slider gives the position 0, 1, 2 ... in this list (a choice of views);
 * otherwise the value of the model is the slider value / `scale` (default 1).
 * @typedef {{ key: string, name: string, unit: string, min: number, max: number, step: number, value: number,
 *   scale?: number, values?: number[] }} CoupledKey
 */

/**
 * A coupled part. `world`: the line about all countries, from the run with the sliders and the run with the file
 * values (null if the country line is enough).
 * @typedef {{ id: string, topic: string, file: string, keys: CoupledKey[],
 *   view: { variable: string, label: string, people?: boolean, digits?: number, unit?: string, scale?: number, good?: number },
 *   world: (run: RunReport, base: RunReport) => string }} CoupledPart
 */

/** Sum over all countries of variable `v` in the last year. */
const coupledLast = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
  r.record.frames[r.record.frames.length - 1].values[v].reduce((x, y) => x + y, 0);
/** Sum over all countries and years of variable `v`. */
const coupledAll = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
  r.record.frames.reduce((s, f) => s + f.values[v].reduce((x, y) => x + y, 0), 0);
/** The warming of the last year (one value for the world). */
const coupledWarming = (/** @type {RunReport} */ r) => r.record.frames[r.record.frames.length - 1].values["co2.warming"][0];
/** The last year and the number of countries. */
const coupledYear = (/** @type {RunReport} */ r) => r.record.frames[r.record.frames.length - 1].year;
const coupledCount = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
  r.record.variables.find((x) => x.id === v).labels.length;
/** "+1.2" / "−1.2" / "±0.0" for a difference shown with `digits`. */
function coupledDiff(/** @type {number} */ d, digits = 1) {
  const rounded = fmt(Math.abs(d), digits);
  return (rounded === fmt(0, digits) ? "±" : d > 0 ? "+" : "−") + rounded;
}
/** Debt of all countries together as a share of their GDP, in %. */
function coupledDebt(/** @type {RunReport} */ r) {
  const v = r.record.frames[r.record.frames.length - 1].values;
  let debt = 0, gdp = 0;
  v["economy.gdp"].forEach((g, k) => {
    debt += g * v["finance.debt_share"][k];
    gdp += g;
  });
  return (100 * debt) / gdp;
}

// The damage of the warming as a view (docs/climate_damage.md): none, DICE-2023 (file value), Howard and Sterner.
const DAMAGE_VIEWS = [0, 0.003467, 0.007438];

/** @type {CoupledPart[]} */
const COUPLED_PARTS = [
  {
    id: "forest",
    topic: "climate",
    file: "forest_climate",
    keys: [
      { key: "forest.constants.change_factor", name: "cp_forest_change", unit: "cp_times_trend", min: -1, max: 2, step: 0.1, value: 1 },
      { key: "forest.constants.planting", name: "cp_forest_planting", unit: "cp_percent_year", min: 0, max: 1, step: 0.05, value: 0, scale: 100 },
    ],
    view: { variable: "forest.forest_share", label: "cp_forest_var", digits: 1, unit: " %", good: 1 },
    world: (run, base) => {
      const lu = coupledLast(run, "co2.land_use") / 1e9;
      return t("cp_forest_world", {
        n: coupledCount(run, "forest.forest_share"),
        year: coupledYear(run),
        lu: fmt(lu, 2),
        diff: coupledDiff(lu - coupledLast(base, "co2.land_use") / 1e9, 2),
        warming: fmt(coupledWarming(run), 3),
      });
    },
  },
  {
    id: "meat",
    topic: "climate",
    file: "livestock_climate",
    keys: [
      { key: "livestock.constants.diet_change", name: "cp_meat_diet", unit: "cp_percent_year", min: -5, max: 2, step: 0.5, value: 0, scale: 100 },
      { key: "livestock.constants.growth_factor", name: "cp_meat_growth", unit: "cp_times_trend", min: 0, max: 2, step: 0.1, value: 1 },
    ],
    view: { variable: "livestock.meat_per_person", label: "cp_meat_var", digits: 1, unit: " kg", good: 0 },
    world: (run, base) => {
      const ch4 = coupledLast(run, "livestock.livestock_ch4") / 1e6;
      return t("cp_meat_world", {
        n: coupledCount(run, "livestock.meat_per_person"),
        year: coupledYear(run),
        ch4: fmt(ch4, 1),
        diff: coupledDiff(ch4 - coupledLast(base, "livestock.livestock_ch4") / 1e6),
        warming: fmt(coupledWarming(run), 3),
      });
    },
  },
  {
    id: "research",
    topic: "climate",
    file: "climate_research",
    keys: [
      { key: "economy.constants.rd_factor", name: "cp_research_rd", unit: "cp_times_then", min: 0.5, max: 3, step: 0.1, value: 1 },
      { key: "co2.constants.efficiency_share", name: "cp_research_share", unit: "cp_share", min: 0, max: 1, step: 0.1, value: 1 },
    ],
    view: { variable: "co2.co2", label: "cp_research_var", digits: 1, unit: " Mt", scale: 1e-6, good: -1 },
    world: (run, base) => {
      const co2 = coupledLast(run, "co2.co2") / 1e9;
      return t("cp_research_world", {
        n: coupledCount(run, "co2.co2"),
        year: coupledYear(run),
        gdp: fmt(coupledLast(run, "economy.gdp") / 1e12, 0),
        co2: fmt(co2, 1),
        diff: coupledDiff(co2 - coupledLast(base, "co2.co2") / 1e9),
        warming: fmt(coupledWarming(run), 3),
      });
    },
  },
  {
    id: "damage",
    topic: "economy",
    file: "climate_damage",
    keys: [
      { key: "economy.constants.damage_coefficient", name: "cp_damage_view", unit: "cp_damage_views", min: 0, max: 2, step: 1, value: 1, values: DAMAGE_VIEWS },
      { key: "co2.constants.intensity_extra", name: "cp_intensity", unit: "cp_percent_year", min: -5, max: 0, step: 0.5, value: 0, scale: 100 },
    ],
    view: { variable: "economy.gdp_per_person", label: "cp_gdp_pp_var", digits: 0, unit: " $", good: 1 },
    world: (run, base) => {
      const gdp = coupledLast(run, "economy.gdp") / 1e12;
      return t("cp_damage_world", {
        n: coupledCount(run, "economy.gdp"),
        year: coupledYear(run),
        gdp: fmt(gdp, 1),
        diff: coupledDiff(gdp - coupledLast(base, "economy.gdp") / 1e12),
        warming: fmt(coupledWarming(run), 3),
      });
    },
  },
  {
    id: "finance",
    topic: "economy",
    file: "finance_climate",
    keys: [
      { key: "economy.constants.damage_coefficient", name: "cp_damage_view", unit: "cp_damage_views", min: 0, max: 2, step: 1, value: 1, values: DAMAGE_VIEWS },
      { key: "finance.constants.reaction", name: "cp_finance_reaction", unit: "cp_finance_reaction_unit", min: 0, max: 5, step: 0.5, value: 1, scale: 100 },
    ],
    view: { variable: "finance.debt_percent", label: "cp_finance_var", digits: 0, unit: " %", good: -1 },
    world: (run, base) => {
      const debt = coupledDebt(run);
      return t("cp_finance_world", {
        n: coupledCount(run, "finance.debt_percent"),
        year: coupledYear(run),
        debt: fmt(debt, 1),
        diff: coupledDiff(debt - coupledDebt(base)),
        warming: fmt(coupledWarming(run), 3),
      });
    },
  },
  {
    id: "povhealth",
    topic: "economy",
    file: "poverty_health",
    keys: [{ key: "poverty.constants.spread_factor", name: "cp_spread", unit: "cp_times_2023", min: 0.7, max: 1.3, step: 0.05, value: 1 }],
    view: { variable: "health.child_mortality", label: "cp_child_var", digits: 1, unit: " ‰", good: -1 },
    world: (run, base) => {
      const deaths = coupledAll(run, "health.child_deaths") / 1e6;
      return t("cp_povhealth_world", {
        n: coupledCount(run, "health.child_mortality"),
        year: coupledYear(run),
        deaths: fmt(deaths, 1),
        diff: coupledDiff(deaths - coupledAll(base, "health.child_deaths") / 1e6),
        poor: fmt(coupledLast(run, "poverty.poor_people") / 1e6, 0),
      });
    },
  },
  {
    id: "eduhealth",
    topic: "population",
    file: "education_health",
    keys: [{ key: "education.constants.education_path", name: "cp_edu_path", unit: "cp_edu_path_unit", min: -1, max: 1, step: 0.1, value: 0 }],
    view: { variable: "health.child_mortality", label: "cp_child_var", digits: 1, unit: " ‰", good: -1 },
    world: (run, base) => {
      const deaths = coupledAll(run, "health.child_deaths") / 1e6;
      return t("cp_eduhealth_world", {
        n: coupledCount(run, "health.child_mortality"),
        year: coupledYear(run),
        deaths: fmt(deaths, 1),
        diff: coupledDiff(deaths - coupledAll(base, "health.child_deaths") / 1e6),
      });
    },
  },
  {
    id: "urbanwater",
    topic: "population",
    file: "urban_water",
    keys: [
      { key: "freshwater.constants.urban_water_ratio", name: "cp_urban_ratio", unit: "cp_times", min: 1, max: 4, step: 0.25, value: 2 },
      { key: "urban.constants.speed_factor", name: "cp_urban_speed", unit: "cp_times_then", min: 0, max: 3, step: 0.1, value: 1 },
    ],
    view: { variable: "freshwater.domestic_scale", label: "cp_urbanwater_var", digits: 0, unit: " %", scale: 100, good: -1 },
    world: (run) => {
      const stress = run.record.frames[run.record.frames.length - 1].values["freshwater.water_stress"];
      return t("cp_urbanwater_world", {
        n: stress.length,
        year: coupledYear(run),
        high: stress.filter((x) => x >= 75).length,
      });
    },
  },
];

/** Values of the sliders, per part and key. @type {Record<string, Record<string, number>>} */
const coupledValues = {};
/** Runs per part: with the file values and with the sliders. @type {Record<string, { base: RunReport | null, run: RunReport | null }>} */
const coupledRuns = {};
/** The parts that have come into view (and so have run). @type {Set<string>} */
const coupledSeen = new Set();

/** The value the model gets for slider `k` at position `v`. */
function coupledModelValue(/** @type {CoupledKey} */ k, /** @type {number} */ v) {
  return k.values ? k.values[Math.round(v)] : v / (k.scale || 1);
}

/** @param {CoupledPart} p */
function coupledSets(p) {
  return p.keys.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(coupledModelValue(k, coupledValues[p.id][k.key]))}`);
}

/** Overrides of the sliders that differ from the file values (none: the scenario as it is). @param {CoupledPart} p */
function coupledOverrides(p) {
  return p.keys
    .filter((k) => coupledValues[p.id][k.key] !== k.value)
    .map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(coupledModelValue(k, coupledValues[p.id][k.key]))}\n`)
    .join("");
}

/** The markup of a part, made once; its texts come from i18n.js (data-i18n, so a change of language reaches them). */
function coupledMarkup(/** @type {CoupledPart} */ p) {
  const div = document.createElement("div");
  const pre = "cp-" + p.id;
  div.id = pre;
  div.hidden = true;
  div.innerHTML = `
      <h3 data-i18n="h_cp_${p.id}"></h3>
      <div class="play">
        <div class="controls"><div id="${pre}-controls"></div></div>
        <div>
          <div class="kpis" id="${pre}-kpis"></div>
          <div class="chart" id="${pre}-chart"></div>
        </div>
      </div>
      <p id="${pre}-text" class="say" aria-live="polite"></p>
      <details class="how"><summary data-i18n="how_calculated"></summary><p class="hint" data-i18n="hint_cp_${p.id}"></p></details>
      <div class="expert-only">
        <pre id="${pre}-command" class="command"></pre>
      </div>`;
  for (const el of /** @type {NodeListOf<HTMLElement>} */ (div.querySelectorAll("[data-i18n]"))) el.textContent = t(el.dataset.i18n);
  return div;
}

/** Runs part `p` in the background with its sliders (with the file values when none differs), then draws it. */
function coupledRun(/** @type {CoupledPart} */ p) {
  const runs = coupledRuns[p.id];
  const scenario = COUPLED_SCENARIOS[p.file];
  const overrides = coupledOverrides(p);
  backgroundRuns(
    "coupled-" + p.id,
    [runs.base ? null : { scenario, overrides: "" }, overrides ? { scenario, overrides } : null],
    ([base, run]) => {
      runs.base ||= base;
      runs.run = overrides ? run : runs.base;
      coupledDrawAll();
    },
  );
}

/** The chosen country, as the other parts read it. */
function coupledDrawAll() {
  if (population) drawCoupled($("pop-country").value, population.names[$("pop-country").value]);
}

/**
 * Makes the coupled parts of topic `topic` (in the section `coupled-<topic>`), each with its sliders. The engine runs
 * a part when it first comes into view. Commercial build: no part (the packs are of profile `open`).
 * @param {string} topic
 */
function loadCoupled(topic) {
  const section = $("coupled-" + topic);
  if (!section || PROFILE === "commercial" || section.dataset.made) return;
  section.dataset.made = "1";
  const observer = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      observer.unobserve(e.target);
      const p = COUPLED_PARTS.find((x) => "cp-" + x.id === e.target.id);
      coupledSeen.add(p.id);
      coupledRun(p);
    }
  });
  for (const p of COUPLED_PARTS.filter((x) => x.topic === topic)) {
    coupledValues[p.id] = Object.fromEntries(p.keys.map((k) => [k.key, k.value]));
    coupledRuns[p.id] = { base: null, run: null };
    const div = coupledMarkup(p);
    section.append(div);
    div.hidden = false;
    let pending = false;
    for (const k of p.keys) {
      const control = sliderControl($("cp-" + p.id + "-controls"), {
        id: "cp_" + p.id + "_" + k.key.replace(/\./g, "_"),
        name: t(k.name),
        unit: t(k.unit),
        min: k.min,
        max: k.max,
        step: k.step,
        value: k.value,
        meta: null,
        onChange: (v) => {
          if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(coupledValues[p.id][k.key]);
          coupledValues[p.id][k.key] = v;
          if (pending || !coupledSeen.has(p.id)) return; // not in view yet: it runs with this value then
          pending = true;
          requestAnimationFrame(() => {
            pending = false;
            coupledRun(p);
          });
        },
      });
    }
    observer.observe(div);
  }
  section.hidden = false;
}

/**
 * Draws every coupled part that has run, for the chosen country.
 * @param {string} id
 * @param {string} name
 */
function drawCoupled(id, name) {
  for (const p of COUPLED_PARTS) {
    const runs = coupledRuns[p.id];
    if (!runs || !runs.base) continue;
    const pre = "cp-" + p.id;
    $(pre + "-command").textContent =
      `systemimundi --data data run --scenario scenarios/${p.file}.toml --format csv` + coupledSets(p).map((s) => ` --set ${s}`).join("");
    partView(pre, runs.base, runs.run, id, { ...p.view, label: t(p.view.label) });
    if (!runs.run) {
      $(pre + "-text").textContent = "";
      continue;
    }
    const labels = runs.run.record.variables.find((v) => v.id === p.view.variable).labels;
    const country = labels.includes(id) ? "" : t("cp_not_in", { name }) + " ";
    $(pre + "-text").textContent = country + p.world(runs.run, runs.base);
  }
}
