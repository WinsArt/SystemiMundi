// SystemiMundi web page: population (data packs, age groups, backtest, history).
//
// Display only; the engine computes every number.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// ---- Population (data packs) --------------------------------------------------------------
// The engine runs scenarios/population_un_wpp.toml with the packs of the topic (topics.js),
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
/** @type {RunReport | null} */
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

// Countries and their UN population: every topic with a country choice needs them (topics.js). Returns false
// when they cannot be loaded.
function loadCountries() {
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
    population = { report, labels, names, notes, states, ages: null };
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return false;
  }
  const select = $("pop-country");
  const ids = [...population.labels].sort((a, b) => population.names[a].localeCompare(population.names[b], t("locale")));
  select.innerHTML = ids.map((id) => `<option value="${id}">${escapeHtml(population.names[id])}</option>`).join("");
  const saved = recall("country");
  select.value = saved && population.labels.includes(saved) ? saved : "DEU";
  select.addEventListener("change", () => {
    remember("country", select.value);
    shareCountry(select.value);
    drawPopulation();
  });
  return true;
}

// The topic "Population" (topics.js): age groups, the population model, history, schooling, towns.
function loadPopulation() {
  try {
    // Age groups 1950-2100 as in the UN data (age-group model with all factors 1).
    population.ages = JSON.parse(wasm_bindgen.run_loaded(POPULATION_AGES, POP_OVERRIDES));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    $("population").hidden = true;
    return;
  }
  buildPopControls();
  $("hist-year").addEventListener("input", (e) => setPopYear(Number(e.target.value)));
  $("bt-run").addEventListener("click", runBacktest);
  buildEducationControls();
  runEducation();
  loadUrban();
  runPopModel();
}

// ---- Education: the schooling of young women changes the births -------------------------------
// The engine runs scenarios/education_population.toml (EDUCATION_SCENARIO, models/education_births.toml)
// from 2025 to 2100: the population model of every country with the births changed by the education path
// (docs/education.md). Path 0 (SSP2) and full effect give exactly the UN projection.

const EDUCATION_FILE = "scenarios/education_population.toml";
const EDUCATION_KEYS = [
  { key: "education_path", name: "edu_path", unit: "edu_path_unit", min: -1, max: 1, step: 0.1, value: 0 },
  { key: "causal_share", name: "edu_causal", unit: "edu_causal_unit", min: 0, max: 1, step: 0.05, value: 0.5 },
];
const eduValues = { education_path: 0, causal_share: 0.5 };
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const education = { base: null, run: null };

function educationSets() {
  return EDUCATION_KEYS.map((k) => `modules.stock_flow.education.constants.${k.key}.value=${tomlNumber(eduValues[k.key])}`);
}

function educationOverrides() {
  return EDUCATION_KEYS.map(
    (k) => `[modules.stock_flow.education.constants.${k.key}]\nvalue = ${tomlNumber(eduValues[k.key])}\n`,
  ).join("");
}

function buildEducationControls() {
  const box = $("edu-controls");
  box.innerHTML = "";
  for (const k of EDUCATION_KEYS) {
    const control = sliderControl(box, {
      id: "edu_" + k.key,
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: eduValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(eduValues[k.key]);
        eduValues[k.key] = v;
        scheduleEducation();
      },
    });
  }
}

let eduPending = false;
function scheduleEducation() {
  if (eduPending) return;
  eduPending = true;
  requestAnimationFrame(() => {
    eduPending = false;
    runEducation();
    if (population) drawEducation($("pop-country").value, population.names[$("pop-country").value]);
  });
}

function runEducation() {
  try {
    if (!education.base) education.base = JSON.parse(wasm_bindgen.run_loaded(EDUCATION_SCENARIO, ""));
    education.run = JSON.parse(wasm_bindgen.run_loaded(EDUCATION_SCENARIO, educationOverrides()));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    education.run = null;
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawEducation(id, name) {
  $("edu-command").textContent =
    `systemimundi --data data run --scenario ${EDUCATION_FILE} --format csv` + educationSets().map((s) => ` --set ${s}`).join("");
  partView("edu", education.base, education.run, id, { variable: "education.women_upper_secondary", label: t("var_education"), digits: 0, unit: " %", good: 1 });
  const run = education.run, base = education.base;
  if (!run || !base) {
    $("edu-text").textContent = "";
    return;
  }
  const labels = run.record.variables.find((v) => v.id === "population_ages.total").labels;
  const at = (/** @type {RunReport} */ r, /** @type {number} */ year) => r.record.frames.find((f) => f.year === year);
  const world = (/** @type {RunReport} */ r) => at(r, 2100).values["population_ages.total"].reduce((a, b) => a + b, 0);
  const pct = (/** @type {number} */ x) => (x > 0 ? "+" : x < 0 ? "−" : "") + fmt(Math.abs(100 * x), 1) + " %";
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("edu_none", { name });
  } else {
    const f50 = at(run, 2050).values, b50 = at(base, 2050).values;
    const people = at(run, 2100).values["population_ages.total"][i];
    const peopleBase = at(base, 2100).values["population_ages.total"][i];
    text = t("edu_country", {
      name,
      upper: fmt(f50["education.women_upper_secondary"][i]),
      upperBase: fmt(b50["education.women_upper_secondary"][i]),
      births: pct(f50["education.birth_change"][i]),
      people: fmt(people),
      diff: pct(people / peopleBase - 1),
    });
  }
  const w = world(run), wb = world(base);
  $("edu-text").textContent = text + " " + t("edu_world", { world: fmt(w), diff: pct(w / wb - 1), base: fmt(wb) });
}

// ---- Economy: GDP from capital, workers, skills and productivity -----------------------------------
// The engine runs scenarios/economy_research.toml (ECONOMY_SCENARIO, models/economy_growth.toml and
// models/research_productivity.toml) from 2024 to 2050: a Solow growth model per country, calibrated with
// the Penn World Table on 2014-2023 (docs/economy.md), with productivity raised by extra R&D
// (docs/research.md). Not in the commercial build (World Bank packs).
const ECONOMY_FILE = "scenarios/economy_research.toml";
const ECONOMY_KEYS = [
  { key: "investment_factor", name: "eco_invest", unit: "eco_invest_unit", min: 0.5, max: 1.5, step: 0.05, value: 1, scale: 1 },
  { key: "tfp_extra", name: "eco_tfp", unit: "eco_tfp_unit", min: -2, max: 2, step: 0.1, value: 0, scale: 100 },
  { key: "skill_factor", name: "eco_skills", unit: "eco_skills_unit", min: 0, max: 2, step: 0.1, value: 1, scale: 1 },
  { key: "rd_factor", name: "eco_research", unit: "eco_research_unit", min: 0, max: 2, step: 0.1, value: 1, scale: 1 },
];
const ecoValues = { investment_factor: 1, tfp_extra: 0, skill_factor: 1, rd_factor: 1 };
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const economy = { base: null, run: null };

function economySets() {
  return ECONOMY_KEYS.map(
    (k) => `modules.stock_flow.economy.constants.${k.key}.value=${tomlNumber(ecoValues[k.key] / k.scale)}`,
  );
}

function economyOverrides() {
  return ECONOMY_KEYS.map(
    (k) => `[modules.stock_flow.economy.constants.${k.key}]\nvalue = ${tomlNumber(ecoValues[k.key] / k.scale)}\n`,
  ).join("");
}

function loadEconomy() {
  try {
    economy.base = JSON.parse(wasm_bindgen.run_loaded(ECONOMY_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  economy.run = economy.base;
  $("economy").hidden = false;
  const box = $("eco-controls");
  let pending = false;
  for (const k of ECONOMY_KEYS) {
    const control = sliderControl(box, {
      id: "eco_" + k.key,
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: ecoValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(ecoValues[k.key]);
        ecoValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          runEconomy();
          if (population) drawEconomy($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

function runEconomy() {
  try {
    economy.run = JSON.parse(wasm_bindgen.run_loaded(ECONOMY_SCENARIO, economyOverrides()));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    economy.run = null;
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawEconomy(id, name) {
  const run = economy.run;
  if (!economy.base) return;
  $("eco-command").textContent =
    `systemimundi --data data run --scenario ${ECONOMY_FILE} --format csv` + economySets().map((s) => ` --set ${s}`).join("");
  partView("eco", economy.base, economy.run, id, { variable: "economy.gdp_per_person", label: t("var_gdp_pp"), digits: 0, good: 1 });
  if (!run) {
    $("eco-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "economy.gdp").labels;
  const yearly = (/** @type {number} */ a, /** @type {number} */ b) => {
    const g = Math.round(1000 * (Math.pow(b / a, 1 / (year - first)) - 1)) / 10; // % with one decimal
    return (g > 0 ? "+" : g < 0 ? "−" : "") + fmt(Math.abs(g), 1) + " %";
  };
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("eco_none", { name });
  } else {
    text = t("eco_country", {
      name,
      first,
      year,
      from: fmt(start["economy.gdp_per_person"][i]),
      to: fmt(end["economy.gdp_per_person"][i]),
      growth: yearly(start["economy.gdp"][i], end["economy.gdp"][i]),
      line: fmt(end["economy.trend_gdp_per_person"][i]),
      capital: fmt(end["economy.capital"][i], 2),
      labour: fmt(end["economy.labour"][i], 2),
      skills: fmt(end["economy.skills"][i], 2),
      tfp: fmt(end["economy.tfp"][i], 2),
      research: fmt(100 * end["economy.rd_share"][i], 2),
    });
  }
  const total = (/** @type {Record<string, number[]>} */ v) => v["economy.gdp"].reduce((a, b) => a + b, 0);
  text +=
    " " +
    t("eco_world", {
      n: labels.length,
      year,
      first,
      from: fmt(total(start) / 1e12),
      to: fmt(total(end) / 1e12),
      growth: yearly(total(start), total(end)),
    });
  $("eco-text").textContent = text;
}

// ---- Health: child mortality and life expectancy with income and sanitation --------------------------
// The engine runs scenarios/health_economy.toml (HEALTH_SCENARIO, models/economy_growth.toml and
// models/health_mortality.toml) from 2024 to 2050 (docs/health.md). Not in the commercial build (World Bank packs).
const HEALTH_FILE = "scenarios/health_economy.toml";
const HEALTH_KEYS = [
  { key: "health.constants.sanitation_factor", name: "health_sanitation", unit: "eco_skills_unit", min: 0, max: 5, step: 0.5, value: 1, scale: 1 },
  { key: "economy.constants.tfp_extra", name: "eco_tfp", unit: "eco_tfp_unit", min: -2, max: 2, step: 0.1, value: 0, scale: 100 },
];
/** @type {Record<string, number>} */
const healthValues = { "health.constants.sanitation_factor": 1, "economy.constants.tfp_extra": 0 };
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const health = { base: null, run: null };

function healthSets() {
  return HEALTH_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(healthValues[k.key] / k.scale)}`);
}

function healthOverrides() {
  return HEALTH_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(healthValues[k.key] / k.scale)}\n`).join(
    "",
  );
}

function loadHealth() {
  try {
    health.base = JSON.parse(wasm_bindgen.run_loaded(HEALTH_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  health.run = health.base;
  $("health").hidden = false;
  const box = $("health-controls");
  let pending = false;
  for (const k of HEALTH_KEYS) {
    const control = sliderControl(box, {
      id: "health_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: healthValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(healthValues[k.key]);
        healthValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            health.run = JSON.parse(wasm_bindgen.run_loaded(HEALTH_SCENARIO, healthOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            health.run = null;
          }
          if (population) drawHealth($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawHealth(id, name) {
  if (!health.base) return;
  $("health-command").textContent =
    `systemimundi --data data run --scenario ${HEALTH_FILE} --format csv` + healthSets().map((s) => ` --set ${s}`).join("");
  partView("health", health.base, health.run, id, { variable: "health.child_mortality", label: t("var_child_mortality"), digits: 1, good: -1 });
  const run = health.run;
  if (!run) {
    $("health-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "health.child_mortality").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("health_none", { name });
  } else {
    text = t("health_country", {
      name,
      first,
      year,
      mFrom: fmt(start["health.child_mortality"][i], 1),
      mTo: fmt(end["health.child_mortality"][i], 1),
      lFrom: fmt(start["health.life_expectancy"][i], 1),
      lTo: fmt(end["health.life_expectancy"][i], 1),
      sFrom: fmt(start["health.sanitation"][i]),
      sTo: fmt(end["health.sanitation"][i]),
    });
  }
  const deaths = (/** @type {RunReport} */ r) =>
    r.record.frames.reduce((a, f) => a + f.values["health.child_deaths"].reduce((x, y) => x + y, 0), 0);
  const d = deaths(run), db = deaths(/** @type {RunReport} */ (health.base));
  const diff = d - db;
  text +=
    " " +
    t("health_world", {
      n: labels.length,
      first,
      year,
      deaths: fmt(d / 1e6, 1),
      diff: (diff > 0 ? "+" : diff < 0 ? "−" : "") + fmt(Math.abs(diff) / 1e6, 1),
    });
  $("health-text").textContent = text;
}

// ---- Poverty: incomes, extreme poverty and the affordability of a healthy diet -----------------------
// The engine runs scenarios/poverty_economy.toml (POVERTY_SCENARIO, models/economy_growth.toml and
// models/poverty_income.toml) from 2024 to 2050 (docs/poverty.md). Not in the commercial build (World Bank packs).
const POVERTY_FILE = "scenarios/poverty_economy.toml";
const POVERTY_KEYS = [
  { key: "poverty.constants.spread_factor", name: "poverty_spread", unit: "poverty_spread_unit", min: 0.7, max: 1.3, step: 0.05, scale: 1 },
  { key: "poverty.constants.food_price_factor", name: "poverty_food", unit: "poverty_food_unit", min: 0.5, max: 2, step: 0.1, scale: 1 },
  { key: "economy.constants.tfp_extra", name: "eco_tfp", unit: "eco_tfp_unit", min: -2, max: 2, step: 0.1, scale: 100 },
];
/** @type {Record<string, number>} */
const povertyValues = {
  "poverty.constants.spread_factor": 1,
  "poverty.constants.food_price_factor": 1,
  "economy.constants.tfp_extra": 0,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const poverty = { base: null, run: null };

function povertySets() {
  return POVERTY_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(povertyValues[k.key] / k.scale)}`);
}

function povertyOverrides() {
  return POVERTY_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(povertyValues[k.key] / k.scale)}\n`).join(
    "",
  );
}

function loadPoverty() {
  try {
    poverty.base = JSON.parse(wasm_bindgen.run_loaded(POVERTY_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  poverty.run = poverty.base;
  $("poverty").hidden = false;
  const box = $("poverty-controls");
  let pending = false;
  for (const k of POVERTY_KEYS) {
    const control = sliderControl(box, {
      id: "poverty_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: povertyValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(povertyValues[k.key]);
        povertyValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            poverty.run = JSON.parse(wasm_bindgen.run_loaded(POVERTY_SCENARIO, povertyOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            poverty.run = null;
          }
          if (population) drawPoverty($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawPoverty(id, name) {
  if (!poverty.base) return;
  $("poverty-command").textContent =
    `systemimundi --data data run --scenario ${POVERTY_FILE} --format csv` + povertySets().map((s) => ` --set ${s}`).join("");
  partView("poverty", poverty.base, poverty.run, id, { variable: "poverty.poor_people", label: t("var_poverty"), people: true, good: -1 });
  const run = poverty.run;
  if (!run) {
    $("poverty-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "poverty.poverty_share").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("poverty_none", { name });
  } else {
    text = t("poverty_country", {
      name,
      first,
      year,
      pFrom: fmt(100 * start["poverty.poverty_share"][i], 1),
      pTo: fmt(100 * end["poverty.poverty_share"][i], 1),
      dFrom: fmt(100 * start["poverty.diet_unaffordable_share"][i], 1),
      dTo: fmt(100 * end["poverty.diet_unaffordable_share"][i], 1),
      iFrom: fmt(start["poverty.mean_income"][i], 1),
      iTo: fmt(end["poverty.mean_income"][i], 1),
      gFrom: fmt(start["poverty.gini"][i], 2),
      gTo: fmt(end["poverty.gini"][i], 2),
    });
  }
  const last = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
    r.record.frames[r.record.frames.length - 1].values[v].reduce((x, y) => x + y, 0);
  const base = /** @type {RunReport} */ (poverty.base);
  const signed = (/** @type {number} */ x) => {
    const rounded = fmt(Math.abs(x) / 1e6);
    return (rounded === fmt(0) ? "" : x > 0 ? "+" : "−") + rounded;
  };
  const poor = last(run, "poverty.poor_people"), diet = last(run, "poverty.diet_unaffordable_people");
  text +=
    " " +
    t("poverty_world", {
      n: labels.length,
      year,
      poor: fmt(poor / 1e6),
      pDiff: signed(poor - last(base, "poverty.poor_people")),
      diet: fmt(diet / 1e6),
      dDiff: signed(diet - last(base, "poverty.diet_unaffordable_people")),
    });
  $("poverty-text").textContent = text;
}

// ---- Public finances: public debt with the growth model ---------------------------------------------
// The engine runs scenarios/finance_debt.toml (FINANCE_SCENARIO, models/economy_growth.toml and
// models/finance_debt.toml) from 2024 to 2050 (docs/finance.md). Not in the commercial build (IMF pack).
const FINANCE_FILE = "scenarios/finance_debt.toml";
const FINANCE_KEYS = [
  { key: "finance.constants.primary_extra", name: "finance_primary", unit: "finance_primary_unit", min: -5, max: 5, step: 0.5, scale: 100 },
  { key: "finance.constants.rate_extra", name: "finance_rate", unit: "finance_rate_unit", min: -3, max: 5, step: 0.5, scale: 100 },
  { key: "finance.constants.reaction", name: "finance_reaction", unit: "finance_reaction_unit", min: 0, max: 10, step: 0.5, scale: 100 },
  { key: "economy.constants.tfp_extra", name: "eco_tfp", unit: "eco_tfp_unit", min: -2, max: 2, step: 0.1, scale: 100 },
];
/** @type {Record<string, number>} */
const financeValues = {
  "finance.constants.primary_extra": 0,
  "finance.constants.rate_extra": 0,
  "finance.constants.reaction": 1,
  "economy.constants.tfp_extra": 0,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const finance = { base: null, run: null };

function financeSets() {
  return FINANCE_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(financeValues[k.key] / k.scale)}`);
}

function financeOverrides() {
  return FINANCE_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(financeValues[k.key] / k.scale)}\n`).join(
    "",
  );
}

function loadFinance() {
  try {
    finance.base = JSON.parse(wasm_bindgen.run_loaded(FINANCE_SCENARIO, ""));
  } catch (_) {
    return; // pack not built in (commercial build): no part
  }
  finance.run = finance.base;
  $("finance").hidden = false;
  const box = $("finance-controls");
  let pending = false;
  for (const k of FINANCE_KEYS) {
    const control = sliderControl(box, {
      id: "finance_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: financeValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(financeValues[k.key]);
        financeValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            finance.run = JSON.parse(wasm_bindgen.run_loaded(FINANCE_SCENARIO, financeOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            finance.run = null;
          }
          if (population) drawFinance($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * Debt of all countries together as a share of their GDP, in %, in the last year of a run.
 * @param {RunReport} r
 */
function financeWorld(r) {
  const end = r.record.frames[r.record.frames.length - 1].values;
  const gdp = end["economy.gdp"], debt = end["finance.debt_share"];
  let owed = 0, total = 0;
  for (let j = 0; j < debt.length; j++) {
    owed += debt[j] * gdp[j];
    total += gdp[j];
  }
  return (100 * owed) / total;
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawFinance(id, name) {
  if (!finance.base) return;
  $("finance-command").textContent =
    `systemimundi --data data run --scenario ${FINANCE_FILE} --format csv` + financeSets().map((s) => ` --set ${s}`).join("");
  partView("finance", finance.base, finance.run, id, { variable: "finance.debt_percent", label: t("var_debt"), digits: 0, unit: " %", good: -1 });
  const run = finance.run;
  if (!run) {
    $("finance-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "finance.debt_share").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("finance_none", { name });
  } else {
    text = t("finance_country", {
      name,
      first,
      year,
      dFrom: fmt(start["finance.debt_percent"][i], 0),
      dTo: fmt(end["finance.debt_percent"][i], 0),
      pFrom: fmt(100 * start["finance.primary_balance"][i], 1),
      steady: fmt(100 * start["finance.steady_balance"][i], 1),
    });
  }
  const debt = financeWorld(run), diff = debt - financeWorld(/** @type {RunReport} */ (finance.base));
  const rounded = fmt(Math.abs(diff), 0);
  text +=
    " " +
    t("finance_world", {
      n: labels.length,
      year,
      debt: fmt(debt, 0),
      diff: (rounded === fmt(0, 0) ? "" : diff > 0 ? "+" : "−") + rounded,
      over: end["finance.debt_percent"].filter((x) => x > 100).length,
    });
  $("finance-text").textContent = text;
}

// ---- Sea level: global mean sea level from the warming, people near sea level -------------------------
// The engine runs scenarios/climate_sea_level.toml (SEA_SCENARIO, the climate model and models/sea_level.toml)
// from 2025 to 2050 (docs/sea_level.md). Not in the commercial build (World Bank packs).
const SEA_FILE = "scenarios/climate_sea_level.toml";
const SEA_KEYS = [
  { key: "sea.constants.ice_extra", name: "sea_ice", unit: "sea_ice_unit", min: 0, max: 20, step: 1, scale: 1000 },
  { key: "co2.constants.intensity_extra", name: "climate_intensity", unit: "climate_intensity_unit", min: -10, max: 5, step: 0.5, scale: 100 },
];
/** @type {Record<string, number>} */
const seaValues = {
  "sea.constants.ice_extra": 0,
  "co2.constants.intensity_extra": 0,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const sea = { base: null, run: null };

function seaSets() {
  return SEA_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(seaValues[k.key] / k.scale)}`);
}

function seaOverrides() {
  return SEA_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(seaValues[k.key] / k.scale)}\n`).join("");
}

function loadSea() {
  try {
    sea.base = JSON.parse(wasm_bindgen.run_loaded(SEA_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  sea.run = sea.base;
  $("sea").hidden = false;
  const box = $("sea-controls");
  let pending = false;
  for (const k of SEA_KEYS) {
    const control = sliderControl(box, {
      id: "sea_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: seaValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(seaValues[k.key]);
        seaValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            sea.run = JSON.parse(wasm_bindgen.run_loaded(SEA_SCENARIO, seaOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            sea.run = null;
          }
          if (population) drawSea($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawSea(id, name) {
  if (!sea.base) return;
  $("sea-command").textContent =
    `systemimundi --data data run --scenario ${SEA_FILE} --format csv` + seaSets().map((s) => ` --set ${s}`).join("");
  partView("sea", sea.base, sea.run, id, { variable: "sea.low_people", label: t("var_low_people"), people: true, good: 0 });
  const run = sea.run;
  if (!run) {
    $("sea-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year;
  const labels = run.record.variables.find((v) => v.id === "sea.low_people").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("sea_none", { name });
  } else {
    const low = end["sea.low_people"][i];
    text = t("sea_country", {
      name,
      year,
      low: fmt(low / 1e6, 1),
      share: fmt((100 * low) / end["population_ages.total"][i], 1),
    });
  }
  text +=
    " " +
    t("sea_world", {
      year,
      rise: fmt(100 * end["sea.sea_rise"][0], 1),
      since: fmt(100 * end["sea.sea_rise_1993"][0], 1),
      rate: fmt(1000 * end["sea.rise_rate"][0], 1),
      warming: fmt(end["co2.warming"][0], 2),
      n: labels.length,
      low: fmt(end["sea.low_people"].reduce((x, y) => x + y, 0) / 1e6, 0),
    });
  $("sea-text").textContent = text;
}

// ---- Forests and biodiversity: forest area and species at risk -----------------------------------------
// The engine runs scenarios/forest_species.toml (FOREST_SCENARIO, models/forest_species.toml) from 2024 to 2050
// (docs/forest.md). Not in the commercial build (FAO values via the World Bank, profile open).
const FOREST_FILE = "scenarios/forest_species.toml";
const FOREST_KEYS = [
  { key: "forest.constants.change_factor", name: "forest_change", unit: "forest_change_unit", min: -1, max: 2, step: 0.1, scale: 1 },
  { key: "forest.constants.planting", name: "forest_planting", unit: "forest_planting_unit", min: 0, max: 1, step: 0.05, scale: 100 },
];
/** @type {Record<string, number>} */
const forestValues = {
  "forest.constants.change_factor": 1,
  "forest.constants.planting": 0,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const forest = { base: null, run: null };

function forestSets() {
  return FOREST_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(forestValues[k.key] / k.scale)}`);
}

function forestOverrides() {
  return FOREST_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(forestValues[k.key] / k.scale)}\n`).join(
    "",
  );
}

function loadForest() {
  try {
    forest.base = JSON.parse(wasm_bindgen.run_loaded(FOREST_SCENARIO, ""));
  } catch (_) {
    return; // pack not built in (commercial build): no part
  }
  forest.run = forest.base;
  $("forest").hidden = false;
  const box = $("forest-controls");
  let pending = false;
  for (const k of FOREST_KEYS) {
    const control = sliderControl(box, {
      id: "forest_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: forestValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(forestValues[k.key]);
        forestValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            forest.run = JSON.parse(wasm_bindgen.run_loaded(FOREST_SCENARIO, forestOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            forest.run = null;
          }
          if (population) drawForest($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawForest(id, name) {
  if (!forest.base) return;
  $("forest-command").textContent =
    `systemimundi --data data run --scenario ${FOREST_FILE} --format csv` + forestSets().map((s) => ` --set ${s}`).join("");
  partView("forest", forest.base, forest.run, id, { variable: "forest.forest_share", label: t("var_forest"), digits: 1, unit: " %", good: 1 });
  const run = forest.run;
  if (!run) {
    $("forest-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "forest.forest").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("forest_none", { name });
  } else {
    text = t("forest_country", {
      name,
      first,
      year,
      sFrom: fmt(start["forest.forest_share"][i], 1),
      sTo: fmt(end["forest.forest_share"][i], 1),
      vs: fmt(100 * end["forest.forest_vs_1993"][i], 0),
      rFrom: fmt(100 * start["forest.species_at_risk"][i], 1),
      rTo: fmt(100 * end["forest.species_at_risk"][i], 1),
    });
  }
  const total = (/** @type {RunReport} */ r) =>
    r.record.frames[r.record.frames.length - 1].values["forest.forest"].reduce((x, y) => x + y, 0) / 1e8;
  const area = total(run), diff = area - total(/** @type {RunReport} */ (forest.base));
  const rounded = fmt(Math.abs(diff), 2);
  text +=
    " " +
    t("forest_world", {
      n: labels.length,
      year,
      area: fmt(area, 2),
      diff: (rounded === fmt(0, 2) ? "±" : diff > 0 ? "+" : "−") + rounded,
      risk: end["forest.species_at_risk"].filter((x) => x > 0.05).length,
    });
  $("forest-text").textContent = text;
}

// ---- Fisheries and aquaculture: wild catch, farmed fish and fish per person -----------------------------
// The engine runs scenarios/fish_production.toml (FISH_SCENARIO, models/fish_production.toml) from 2025 to 2050
// (docs/fishery.md). Not in the commercial build (FAO values via the World Bank, profile open).
const FISH_FILE = "scenarios/fish_production.toml";
const FISH_KEYS = [
  { key: "fish.constants.catch_factor", name: "fish_catch", unit: "fish_catch_unit", min: 0, max: 1.5, step: 0.05 },
  { key: "fish.constants.farm_factor", name: "fish_farm", unit: "fish_farm_unit", min: -1, max: 3, step: 0.1 },
];
/** @type {Record<string, number>} */
const fishValues = {
  "fish.constants.catch_factor": 1,
  "fish.constants.farm_factor": 1,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const fish = { base: null, run: null };

function fishSets() {
  return FISH_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(fishValues[k.key])}`);
}

function fishOverrides() {
  return FISH_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(fishValues[k.key])}\n`).join("");
}

function loadFish() {
  try {
    fish.base = JSON.parse(wasm_bindgen.run_loaded(FISH_SCENARIO, ""));
  } catch (_) {
    return; // pack not built in (commercial build): no part
  }
  fish.run = fish.base;
  $("fish").hidden = false;
  const box = $("fish-controls");
  let pending = false;
  for (const k of FISH_KEYS) {
    const control = sliderControl(box, {
      id: "fish_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: fishValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(fishValues[k.key]);
        fishValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            fish.run = JSON.parse(wasm_bindgen.run_loaded(FISH_SCENARIO, fishOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            fish.run = null;
          }
          if (population) drawFish($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawFish(id, name) {
  if (!fish.base) return;
  $("fish-command").textContent =
    `systemimundi --data data run --scenario ${FISH_FILE} --format csv` + fishSets().map((s) => ` --set ${s}`).join("");
  partView("fish", fish.base, fish.run, id, { variable: "fish.fish_per_person", label: t("var_fish"), digits: 1, good: 0 });
  const run = fish.run;
  if (!run) {
    $("fish-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "fish.fish").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("fish_none", { name });
  } else {
    text = t("fish_country", {
      name,
      first,
      year,
      pFrom: fmt(start["fish.fish_per_person"][i], 1),
      pTo: fmt(end["fish.fish_per_person"][i], 1),
      capture: fmt(end["fish.capture"][i] / 1e3, 1),
      aFrom: fmt(start["fish.aquaculture"][i] / 1e3, 1),
      aTo: fmt(end["fish.aquaculture"][i] / 1e3, 1),
      share: fmt(end["fish.farm_share"][i], 0),
    });
  }
  const sumOf = (/** @type {number[]} */ xs) => xs.reduce((x, y) => x + y, 0);
  const total = (/** @type {RunReport} */ r) => sumOf(r.record.frames[r.record.frames.length - 1].values["fish.fish"]) / 1e6;
  const tonnes = total(run), diff = tonnes - total(/** @type {RunReport} */ (fish.base));
  const rounded = fmt(Math.abs(diff), 1);
  text +=
    " " +
    t("fish_world", {
      n: labels.length,
      year,
      total: fmt(tonnes, 1),
      diff: (rounded === fmt(0, 1) ? "±" : diff > 0 ? "+" : "−") + rounded,
      share: fmt((100 * sumOf(end["fish.aquaculture"])) / 1e6 / tonnes, 0),
      perPerson: fmt((tonnes * 1e9) / sumOf(end["population_ages.total"]), 1),
    });
  $("fish-text").textContent = text;
}

// ---- Natural disasters: expected displacements with people, protection, warming and sea level -------
// The engine runs scenarios/disaster_sea.toml (DISASTER_SCENARIO, models/disaster_displacement.toml,
// models/disaster_climate.toml, models/sea_level.toml and models/disaster_sea.toml) from 2025 to 2050
// (docs/disasters.md, docs/disaster_sea.md). Not in the commercial build (World Bank packs, profile open).
const DISASTER_FILE = "scenarios/disaster_sea.toml";
const DISASTER_KEYS = [
  { key: "disaster.constants.protection", name: "disaster_protection", unit: "disaster_protection_unit", min: 0, max: 90, step: 5, scale: 100 },
  { key: "disaster.constants.weather_per_kelvin", name: "disaster_weather", unit: "disaster_weather_unit", min: 0, max: 30, step: 1, scale: 100 },
  { key: "disaster.constants.flood_doubling", name: "disaster_doubling", unit: "disaster_doubling_unit", min: 5, max: 50, step: 5, scale: 100 },
];
/** @type {Record<string, number>} */
const disasterValues = {
  "disaster.constants.protection": 0,
  "disaster.constants.weather_per_kelvin": 7,
  "disaster.constants.flood_doubling": 15,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const disaster = { base: null, run: null };

function disasterSets() {
  return DISASTER_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(disasterValues[k.key] / k.scale)}`);
}

function disasterOverrides() {
  return DISASTER_KEYS.map(
    (k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(disasterValues[k.key] / k.scale)}\n`,
  ).join("");
}

function loadDisaster() {
  try {
    disaster.base = JSON.parse(wasm_bindgen.run_loaded(DISASTER_SCENARIO, ""));
  } catch (_) {
    return; // pack not built in (commercial build): no part
  }
  disaster.run = disaster.base;
  $("disaster").hidden = false;
  const box = $("disaster-controls");
  let pending = false;
  for (const k of DISASTER_KEYS) {
    const control = sliderControl(box, {
      id: "disaster_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: disasterValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(disasterValues[k.key]);
        disasterValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            disaster.run = JSON.parse(wasm_bindgen.run_loaded(DISASTER_SCENARIO, disasterOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            disaster.run = null;
          }
          if (population) drawDisaster($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawDisaster(id, name) {
  if (!disaster.base) return;
  $("disaster-command").textContent =
    `systemimundi --data data run --scenario ${DISASTER_FILE} --format csv` +
    disasterSets().map((s) => ` --set ${s}`).join("");
  partView("disaster", disaster.base, disaster.run, id, { variable: "disaster.displaced", label: t("var_disaster"), people: true, good: -1 });
  const run = disaster.run;
  if (!run) {
    $("disaster-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "disaster.displaced").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("disaster_none", { name });
  } else {
    text = t("disaster_country", {
      name,
      first,
      year,
      from: fmt(start["disaster.displaced"][i] / 1e3, 1),
      to: fmt(end["disaster.displaced"][i] / 1e3, 1),
      per: fmt(end["disaster.displaced_per_1000"][i], 1),
      extra: fmt(end["disaster.climate_extra"][i] / 1e3, 1),
      sea: fmt(end["disaster.sea_extra"][i] / 1e3, 1),
    });
  }
  const sumOf = (/** @type {number[]} */ xs) => xs.reduce((x, y) => x + y, 0);
  const total = (/** @type {RunReport} */ r) =>
    sumOf(r.record.frames[r.record.frames.length - 1].values["disaster.displaced"]) / 1e6;
  const people = total(run), diff = people - total(/** @type {RunReport} */ (disaster.base));
  const rounded = fmt(Math.abs(diff), 1);
  text +=
    " " +
    t("disaster_world", {
      n: labels.length,
      year,
      total: fmt(people, 1),
      diff: (rounded === fmt(0, 1) ? "±" : diff > 0 ? "+" : "−") + rounded,
      extra: fmt(sumOf(end["disaster.climate_extra"]) / 1e6, 1),
      sea: fmt(sumOf(end["disaster.sea_extra"]) / 1e6, 1),
      rise: fmt(end["sea.sea_rise"][0] * 100, 0),
      warming: fmt(end["co2.warming"][0], 2),
    });
  $("disaster-text").textContent = text;
}

// ---- Governance: rule of law, the chance of a war year and with it refugees and battle deaths ----------
// The engine runs scenarios/governance_conflict.toml (GOVERNANCE_SCENARIO, models/governance_war.toml and
// models/conflict_displacement.toml) from 2025 to 2050 (docs/governance.md). Not in the commercial build (World
// Bank pack, profile open).
const GOVERNANCE_FILE = "scenarios/governance_conflict.toml";
const GOVERNANCE_KEYS = [
  { key: "governance.constants.reform", name: "gov_reform", unit: "gov_reform_unit", min: -1, max: 1, step: 0.1 },
  { key: "governance.constants.link", name: "gov_link", unit: "gov_link_unit", min: 0, max: 1.5, step: 0.1 },
];
/** @type {Record<string, number>} */
const governanceValues = {
  "governance.constants.reform": 0,
  "governance.constants.link": 1,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const governance = { base: null, run: null };

function governanceSets() {
  return GOVERNANCE_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(governanceValues[k.key])}`);
}

function governanceOverrides() {
  return GOVERNANCE_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(governanceValues[k.key])}\n`).join(
    "",
  );
}

function loadGovernance() {
  try {
    governance.base = JSON.parse(wasm_bindgen.run_loaded(GOVERNANCE_SCENARIO, ""));
  } catch (_) {
    return; // pack not built in (commercial build): no part
  }
  governance.run = governance.base;
  $("governance").hidden = false;
  const box = $("governance-controls");
  let pending = false;
  for (const k of GOVERNANCE_KEYS) {
    const control = sliderControl(box, {
      id: "governance_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t(k.unit),
      min: k.min,
      max: k.max,
      step: k.step,
      value: governanceValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(governanceValues[k.key]);
        governanceValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            governance.run = JSON.parse(wasm_bindgen.run_loaded(GOVERNANCE_SCENARIO, governanceOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            governance.run = null;
          }
          if (population) drawGovernance($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawGovernance(id, name) {
  if (!governance.base) return;
  $("governance-command").textContent =
    `systemimundi --data data run --scenario ${GOVERNANCE_FILE} --format csv` +
    governanceSets().map((s) => ` --set ${s}`).join("");
  partView("governance", governance.base, governance.run, id, { variable: "governance.war_risk", label: t("var_war_risk"), scale: 100, digits: 1, unit: " %", good: -1 });
  const run = governance.run;
  if (!run) {
    $("governance-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "governance.rule_of_law").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("gov_none", { name });
  } else {
    text = t("gov_country", {
      name,
      first,
      year,
      sFrom: fmt(start["governance.rule_of_law"][i], 1),
      sTo: fmt(end["governance.rule_of_law"][i], 1),
      rFrom: fmt(100 * start["governance.war_risk"][i], 1),
      rTo: fmt(100 * end["governance.war_risk"][i], 1),
    });
    text +=
      " " +
      t("gov_conflict_country", {
        year,
        abroad: peopleText(end["conflict.displaced_abroad"][i]),
        deaths: fmt(end["conflict.battle_deaths"][i]),
      });
  }
  const sumOf = (/** @type {number[]} */ xs) => xs.reduce((x, y) => x + y, 0);
  const wars = (/** @type {RunReport} */ r) => sumOf(r.record.frames[r.record.frames.length - 1].values["governance.war_risk"]);
  const expected = wars(run), diff = expected - wars(/** @type {RunReport} */ (governance.base));
  const rounded = fmt(Math.abs(diff), 1);
  text +=
    " " +
    t("gov_world", {
      n: labels.length,
      year,
      wars: fmt(expected, 1),
      diff: (rounded === fmt(0, 1) ? "±" : diff > 0 ? "+" : "−") + rounded,
      high: end["governance.war_risk"].filter((x) => x > 0.1).length,
    });
  const last = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
    sumOf(r.record.frames[r.record.frames.length - 1].values[v]);
  const abroad = last(run, "conflict.displaced_abroad");
  const away = abroad - last(/** @type {RunReport} */ (governance.base), "conflict.displaced_abroad");
  const millions = fmt(Math.abs(away) / 1e6, 1);
  text +=
    " " +
    t("gov_conflict_world", {
      abroad: fmt(abroad / 1e6, 1),
      diff: (millions === fmt(0, 1) ? "±" : away > 0 ? "+" : "−") + millions,
      deaths: fmt(last(run, "conflict.battle_deaths") / 1e3),
    });
  $("governance-text").textContent = text;
}

// ---- Urbanization: urban share with the urban-rural growth difference ------------------------------
// The engine runs scenarios/urban_population.toml (URBAN_SCENARIO, models/urban_share.toml) from 2025 to
// 2050 (docs/urban.md). Not in the commercial build (World Bank pack, profile open).
const URBAN_FILE = "scenarios/urban_population.toml";
const URBAN_KEY = "urban.constants.speed_factor";
/** @type {{ base: RunReport | null, run: RunReport | null, speed: number }} */
const urban = { base: null, run: null, speed: 1 };

function loadUrban() {
  try {
    urban.base = JSON.parse(wasm_bindgen.run_loaded(URBAN_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  urban.run = urban.base;
  $("urban").hidden = false;
  let pending = false;
  const control = sliderControl($("urban-controls"), {
    id: "urban_" + URBAN_KEY.replace(/\./g, "_"),
    name: t("urban_speed"),
    unit: t("urban_unit"),
    min: 0,
    max: 3,
    step: 0.1,
    value: urban.speed,
    meta: null,
    onChange: (v) => {
      if (!Number.isFinite(v) || v < 0 || v > 3) return control.set(urban.speed);
      urban.speed = v;
      if (pending) return;
      pending = true;
      requestAnimationFrame(() => {
        pending = false;
        try {
          urban.run = JSON.parse(
            wasm_bindgen.run_loaded(URBAN_SCENARIO, `[modules.stock_flow.${URBAN_KEY}]\nvalue = ${tomlNumber(urban.speed)}\n`),
          );
        } catch (e) {
          lastError = e && e.message ? e.message : String(e);
          showError();
          urban.run = null;
        }
        if (population) drawUrban($("pop-country").value, population.names[$("pop-country").value]);
      });
    },
  });
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawUrban(id, name) {
  if (!urban.base) return;
  $("urban-command").textContent =
    `systemimundi --data data run --scenario ${URBAN_FILE} --format csv --set modules.stock_flow.${URBAN_KEY}.value=${tomlNumber(urban.speed)}`;
  partView("urban", urban.base, urban.run, id, { variable: "urban.urban_percent", label: t("var_urban"), digits: 1, unit: " %", good: 0 });
  const run = urban.run;
  if (!run) {
    $("urban-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "urban.urban_share").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("urban_none", { name });
  } else {
    text = t("urban_country", {
      name,
      first,
      year,
      uFrom: fmt(start["urban.urban_percent"][i], 1),
      uTo: fmt(end["urban.urban_percent"][i], 1),
      urban: fmt(end["urban.urban_people"][i] / 1e6, 1),
      rural: fmt(end["urban.rural_people"][i] / 1e6, 1),
    });
  }
  const all = (/** @type {string} */ v) => end[v].reduce((x, y) => x + y, 0);
  const u = all("urban.urban_people"), r = all("urban.rural_people");
  text +=
    " " +
    t("urban_world", { n: labels.length, year, urban: fmt(u / 1e9, 2), rural: fmt(r / 1e9, 2), share: fmt((100 * u) / (u + r), 1) });
  $("urban-text").textContent = text;
}

// ---- Conflicts and displacement: refugees and asylum-seekers by country ---------------------------
// The engine runs scenarios/conflict_population.toml (CONFLICT_SCENARIO, models/conflict_displacement.toml and
// models/conflict_migration.toml) from 2025 to 2050 (docs/conflict.md, docs/conflict_population.md): flight and
// returns beyond those of 2015-2024 change the people of the countries. Not in the commercial build (UNHCR and UCDP
// pack, profile open).
const CONFLICT_FILE = "scenarios/conflict_population.toml";
const CONFLICT_KEYS = [
  { key: "conflict.constants.war_factor", name: "conflict_war", min: 0, max: 3, step: 0.1 },
  { key: "conflict.constants.other_factor", name: "conflict_other", min: 0, max: 3, step: 0.1 },
  { key: "conflict.constants.return_factor", name: "conflict_return", min: 0, max: 5, step: 0.25 },
];
/** @type {Record<string, number>} */
const conflictValues = {
  "conflict.constants.war_factor": 1,
  "conflict.constants.other_factor": 1,
  "conflict.constants.return_factor": 1,
};
/** @type {{ base: RunReport | null, run: RunReport | null }} */
const conflict = { base: null, run: null };

function conflictSets() {
  return CONFLICT_KEYS.map((k) => `modules.stock_flow.${k.key}.value=${tomlNumber(conflictValues[k.key])}`);
}

function conflictOverrides() {
  return CONFLICT_KEYS.map((k) => `[modules.stock_flow.${k.key}]\nvalue = ${tomlNumber(conflictValues[k.key])}\n`).join("");
}

function loadConflict() {
  try {
    conflict.base = JSON.parse(wasm_bindgen.run_loaded(CONFLICT_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  conflict.run = conflict.base;
  $("conflict").hidden = false;
  const box = $("conflict-controls");
  let pending = false;
  for (const k of CONFLICT_KEYS) {
    const control = sliderControl(box, {
      id: "conflict_" + k.key.replace(/\./g, "_"),
      name: t(k.name),
      unit: t("conflict_unit"),
      min: k.min,
      max: k.max,
      step: k.step,
      value: conflictValues[k.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < k.min || v > k.max) return control.set(conflictValues[k.key]);
        conflictValues[k.key] = v;
        if (pending) return;
        pending = true;
        requestAnimationFrame(() => {
          pending = false;
          try {
            conflict.run = JSON.parse(wasm_bindgen.run_loaded(CONFLICT_SCENARIO, conflictOverrides()));
          } catch (e) {
            lastError = e && e.message ? e.message : String(e);
            showError();
            conflict.run = null;
          }
          if (population) drawConflict($("pop-country").value, population.names[$("pop-country").value]);
        });
      },
    });
  }
}

/**
 * A number of people in millions from one million on, else in thousands.
 * @param {number} x
 */
function peopleText(x) {
  return x >= 1e6 ? t("conflict_million", { n: fmt(x / 1e6, 1) }) : t("conflict_thousand", { n: fmt(x / 1e3) });
}

/**
 * @param {string} id
 * @param {string} name
 */
function drawConflict(id, name) {
  if (!conflict.base) return;
  $("conflict-command").textContent =
    `systemimundi --data data run --scenario ${CONFLICT_FILE} --format csv` + conflictSets().map((s) => ` --set ${s}`).join("");
  partView("conflict", conflict.base, conflict.run, id, { variable: "conflict.displaced_abroad", label: t("var_displaced"), people: true, good: -1 });
  const run = conflict.run;
  if (!run) {
    $("conflict-text").textContent = "";
    return;
  }
  const frames = run.record.frames;
  const start = frames[0].values, end = frames[frames.length - 1].values;
  const year = frames[frames.length - 1].year, first = frames[0].year;
  const labels = run.record.variables.find((v) => v.id === "conflict.displaced_abroad").labels;
  const i = labels.indexOf(id);
  let text = "";
  if (i >= 0) {
    text = t("conflict_country", {
      name,
      first,
      year,
      aFrom: peopleText(start["conflict.displaced_abroad"][i]),
      aTo: peopleText(end["conflict.displaced_abroad"][i]),
      aShare: fmt(100 * end["conflict.displaced_share"][i], 1),
      hFrom: peopleText(start["conflict.hosted"][i]),
      hTo: peopleText(end["conflict.hosted"][i]),
      hShare: fmt(100 * end["conflict.hosted_share"][i], 1),
    });
    if (end["conflict.battle_deaths"][i] >= 1) {
      text += " " + t("conflict_war_country", { deaths: fmt(end["conflict.battle_deaths"][i]) });
    }
    // People of the country: flight and returns beyond those of 2015-2024 move them (conflict_population.toml).
    const people = end["population_ages.total"][i];
    const baseEnd = /** @type {RunReport} */ (conflict.base).record.frames[frames.length - 1].values;
    const moved = people - baseEnd["population_ages.total"][i];
    const movedText = peopleText(Math.abs(moved));
    text +=
      " " +
      t("conflict_people", {
        year,
        people: peopleText(people),
        diff: Math.abs(moved) < 500 ? "±0" : (moved > 0 ? "+" : "−") + movedText,
      });
    text += " ";
  }
  const last = (/** @type {RunReport} */ r, /** @type {string} */ v) =>
    r.record.frames[r.record.frames.length - 1].values[v].reduce((x, y) => x + y, 0);
  const abroad = last(run, "conflict.displaced_abroad");
  const diff = abroad - last(/** @type {RunReport} */ (conflict.base), "conflict.displaced_abroad");
  const rounded = fmt(Math.abs(diff) / 1e6, 1);
  text += t("conflict_world", {
    n: labels.length,
    year,
    abroad: fmt(abroad / 1e6, 1),
    diff: (rounded === fmt(0, 1) ? "" : diff > 0 ? "+" : "−") + rounded,
    deaths: fmt(last(run, "conflict.battle_deaths") / 1e3),
  });
  $("conflict-text").textContent = text;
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
  // Model with the chosen factors: starts at the last UN estimate, one value per later year. The area between
  // it and the UN projection shows the difference.
  let modelValues = null;
  if (showModel) {
    const mi = popModel.record.variables.find((v) => v.id === MODEL_TOTAL).labels.indexOf(id);
    modelValues = [values[jNow], ...popModel.record.frames.map((f) => f.values[MODEL_TOTAL][mi])];
    const mPts = modelValues.map((v, k) => `${x(jNow + k).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
    svg += `<polygon fill="var(--g3)" opacity=".22" points="${mPts} ${pts(jNow, frames.length - 1).split(" ").reverse().join(" ")}"/>`;
    svg += `<polyline fill="none" stroke="var(--g3)" stroke-width="2.6" points="${mPts}"/>`;
  }
  svg += `<polyline fill="none" stroke="var(--tc)" stroke-width="2.6" points="${pts(0, jNow)}"/>`;
  svg += `<polyline fill="none" stroke="var(--tc)" stroke-width="2.6" stroke-dasharray="6 4" points="${pts(jNow, frames.length - 1)}"/>`;
  svg += `<text x="${left}" y="${H - 8}">${years[0]}</text>`;
  svg += `<text x="${x(jNow)}" y="${H - 8}" text-anchor="middle">${POP_LAST_ESTIMATE}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${years[years.length - 1]}</text>`;
  svg += `<text x="${left + 4}" y="${top + 14}">${escapeHtml(unit)}</text>`;
  svg += `<line id="pop-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/>`;
  svg += `<circle id="pop-dot" r="4.5" fill="var(--tc)" opacity="0"/></svg>`;
  $("pop-chart").innerHTML = svg;
  $("pop-legend").innerHTML =
    `<span><i style="background:var(--tc)"></i>${escapeHtml(t("pop_estimate"))}</span>` +
    `<span><i style="border-top:2px dashed var(--tc);height:0"></i>${escapeHtml(t("pop_projection"))}</span>` +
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
    // The same as a label at the point (display only; the line above is the accessible text).
    const dot = el.querySelector("#pop-dot");
    dot.setAttribute("cx", x(j));
    dot.setAttribute("cy", y(values[j]));
    dot.setAttribute("opacity", 1);
    let tip = $("pop-tip");
    if (!tip) {
      tip = document.createElement("div");
      tip.id = "pop-tip";
      tip.className = "chart-tip";
      tip.setAttribute("aria-hidden", "true");
      $("pop-chart").append(tip);
    }
    tip.textContent = `${years[j]} · ${fmt(values[j] / div, 1)} ${unit}` + (modelValues && j > jNow ? ` · ${t("pop_model")} ${fmt(modelValues[j - jNow] / div, 1)}` : "");
    tip.style.left = (x(j) / W) * b.width + "px";
    tip.style.top = (y(values[j]) / H) * b.height + "px";
    tip.hidden = false;
  };
  el.addEventListener("pointerleave", () => {
    el.querySelector("#pop-dot").setAttribute("opacity", 0);
    if ($("pop-tip")) $("pop-tip").hidden = true;
  });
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
      t("pop_world", { model: fmt(s.world_end), un: fmt(s.world_end_un), diff: (Number(diff) > 0 ? "+" : "") + diff + " %" }) +
      " " + t("pop_country_model", { name, value: fmt(/** @type {number[]} */ (modelValues).at(-1)) });
  } else {
    $("pop-world").textContent = t("pop_world_same", { un: fmt(popModel.summary[MODEL_ID].world_end_un) });
  }
  $("pop-command").textContent = showModel
    ? "systemimundi run --scenario scenarios/population_ages.toml --set start_year=2024 --set years=77 " +
      POP_FACTORS.map((f) => `--set modules.${MODEL_ID}.${f.key}=${tomlNumber(popFactors[f.key])}`).join(" ") +
      " --format csv"
    : "systemimundi run --scenario scenarios/population_un_wpp.toml --set start_year=1950 --set years=151 --format csv";

  // Key figures: 1950, the last estimate, the UN projection for 2100 and the model with the chosen factors.
  const last = values.length - 1;
  const big = (v) => `${fmt(v / div, v / div < 10 ? 1 : 0)} ${escapeHtml(unit)}`;
  const kpi = (label, value, note, cls = "") =>
    `<div class="kpi"><span>${escapeHtml(label)}</span><b class="${cls}">${value}</b><small>${escapeHtml(note)}</small></div>`;
  let modelKpi = kpi(t("pop_model"), big(values[last]), t("pop_kpi_same"));
  if (modelValues) {
    const diff = (modelValues.at(-1) / values[last] - 1) * 100;
    modelKpi = kpi(
      t("pop_model"),
      big(modelValues.at(-1)),
      t("pop_kpi_diff", { diff: (diff > 0 ? "+" : "") + fmt(diff, 1) + " %" }),
      "", // more or fewer people is neither better nor worse
    );
  }
  $("pop-kpis").innerHTML =
    kpi(String(years[0]), big(values[0]), t("pop_estimate")) +
    kpi(String(POP_LAST_ESTIMATE), big(values[jNow]), t("pop_kpi_now", { factor: fmt(values[jNow] / values[0], 1) })) +
    kpi(String(years[last]), big(values[last]), t("pop_kpi_un")) +
    modelKpi;

  $("pop-text").textContent = t("pop_text", {
    name,
    start: fmt(values[0]),
    now: fmt(values[jNow]),
    end: fmt(values[values.length - 1]),
  });

  drawAges(id, name, showModel);
  drawEducation(id, name);
  drawEconomy(id, name);
  drawHealth(id, name);
  drawPoverty(id, name);
  drawConflict(id, name);
  drawUrban(id, name);
  drawFinance(id, name);
  drawSea(id, name);
  drawForest(id, name);
  drawFish(id, name);
  drawDisaster(id, name);
  drawGovernance(id, name);
  drawCoupled(id, name);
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
  const used = [
    ...population.report.data,
    ...(education.base ? education.base.data : []),
    ...(economy.base ? economy.base.data : []),
    ...(health.base ? health.base.data : []),
  ];
  const sources = [...new Set(used.map((d) => `${d.attribution} (${d.license})`))];
  $("pop-source").textContent =
    t("pop_source", { sources: sources.join(" ") }) + " " + t("pop_source_states");
  drawMap();
}

// ---- Age groups ---------------------------------------------------------------------------
// Stacked areas of the four age groups of one country, 1950-2100: UN numbers (age-group model with all
// factors 1); from 2024 the model with the chosen factors when they differ from 1.

function drawAges(id, name, showModel) {
  const ages = population.ages;
  if (!ages) return; // the topic "Population" is not open yet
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

/** @type {BacktestReport | null} */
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
  if (!ages) return; // the topic "Population" is not open yet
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
