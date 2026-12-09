// SystemiMundi web page: climate: how much CO2 does every country emit? (docs/climate_co2.md)
//
// Display only; the engine runs scenarios/climate_co2.toml (CLIMATE_SCENARIO) with the model file
// models/co2_kaya.toml: CO2 = people x GDP per person x CO2 per dollar of GDP (people of the engine's
// age-group model, as the UN projection when all its factors are 1), and models/co2_warming.toml:
// warming from the CO2 of the whole world summed up since the end of 2024. With the model "with energy"
// it runs scenarios/climate_energy.toml (CLIMATE_ENERGY_SCENARIO, models/co2_kaya_energy.toml) instead:
// CO2 per dollar split into energy per dollar and CO2 per unit of energy.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main).
// Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// The engine runs the scenario once with its own values (climate.base) and again whenever a slider
// differs from them (climate.whatif). The page draws the Global Carbon Budget's CO2 of 1990-2025 from
// the pack and the model's values of 2025-2050. Without the GDP pack (commercial build) the section
// stays hidden.

const CLIMATE_PACK = "gcb_co2_2026";
const CLIMATE_MODEL = "co2";
// The two models the page can run: CO2 per dollar (three factors) or with energy (four factors).
const CLIMATE_MODELS = {
  kaya: { file: "scenarios/climate_co2.toml", scenario: () => CLIMATE_SCENARIO },
  energy: { file: "scenarios/climate_energy.toml", scenario: () => CLIMATE_ENERGY_SCENARIO },
};
const CLIMATE_HARVEST_FILE = "scenarios/food_climate.toml";
const CLIMATE_WATER_FILE = "scenarios/water_climate.toml";
const CLIMATE_FULL_FILE = "scenarios/food_water_climate.toml";
const CLIMATE_FIRST_OBSERVED = 1990;
// The sliders: where the value sits in the scenario (table and field), its range and step. `scale` turns the slider value
// into the value of the file (the extra change is shown in % per year, the file has a share per year).
// `models`: only in these models (otherwise in both); `harvestOnly`: only in the harvest scenario; `waterOnly`:
// only in the water scenario.
const CLIMATE_SETTINGS = [
  { key: "growth", name: "climate_growth", unit: "climate_growth_unit", table: "modules.stock_flow.co2.constants.growth_factor", field: "value", value: 1, min: 0, max: 2, step: 0.05, scale: 1 },
  { key: "intensity", name: "climate_intensity", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.intensity_extra", field: "value", value: 0, min: -10, max: 5, step: 0.5, scale: 100, models: ["kaya"] },
  // With energy: extra change of energy per dollar (efficiency) and of CO2 per energy (cleaner energy), % per year.
  { key: "efficiency", name: "climate_efficiency", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.efficiency_extra", field: "value", value: 0, min: -10, max: 5, step: 0.5, scale: 100, models: ["energy"] },
  { key: "carbon", name: "climate_carbon", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.carbon_extra", field: "value", value: 0, min: -20, max: 5, step: 0.5, scale: 100, models: ["energy"] },
  // CO2 from land-use change of every country: extra change in % per year (the file has a share per year).
  { key: "land", name: "climate_land", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.land_use_change", field: "value", value: 0, min: -20, max: 5, step: 0.5, scale: 100 },
  // Methane of every country (models/co2_gases.toml): extra change in % per year (the file has a share per year).
  { key: "methane", name: "climate_methane", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.ch4_change", field: "value", value: 0, min: -10, max: 5, step: 0.5, scale: 100 },
  // SO2 of every country (models/co2_aerosols.toml): extra change in % per year (the file has a share per year).
  // Less SO2 means cleaner air and fewer particles that reflect sunlight: more warming.
  { key: "so2", name: "climate_so2", unit: "climate_intensity_unit", table: "modules.stock_flow.co2.constants.so2_change", field: "value", value: 0, min: -20, max: 5, step: 0.5, scale: 100 },
  // Births of the engine's age-group model as a multiple of the UN projection (people of every country).
  { key: "births", name: "pop_factor_birth", unit: "pop_factor_unit", table: "modules.population_ages", field: "birth_rate_factor", value: 1, min: 0.5, max: 1.5, step: 0.05, scale: 1 },
  // Warming per 1000 Gt CO2 (TCRE) in degrees; the file has degrees per Gt. The IPCC's likely range.
  { key: "tcre", name: "climate_tcre", unit: "climate_tcre_unit", table: "modules.stock_flow.co2.constants.tcre", field: "value", value: 0.45, min: 0.27, max: 0.63, step: 0.01, scale: 1000 },
  // Share of the sinks' strength of 2014-2023 lost per degree of warming, in % (the file has a share per degree).
  { key: "sinks", name: "climate_sinks", unit: "climate_sinks_unit", table: "modules.stock_flow.co2.constants.sink_weakening", field: "value", value: 14, min: 0, max: 25, step: 1, scale: 100 },
  // Share of the yield losses per degree (Zhao et al. 2017, per crop) that is not made up, in % (the file has
  // a share). Only in the harvest scenario.
  { key: "heat", name: "climate_heat", unit: "climate_heat_unit", table: "modules.stock_flow.cereals.constants.heat_scale", field: "value", value: 100, min: 0, max: 150, step: 10, scale: 100, harvestOnly: true },
  // How strongly the runoff follows the precipitation (runoff change / precipitation change, 1-3). Only in the
  // water scenario.
  // Change of the water needed per dollar and per person each year, in % (the file has a share per year). Only in
  // the water scenarios.
  { key: "saving", name: "climate_saving", unit: "climate_intensity_unit", table: "modules.stock_flow.freshwater.constants.water_saving", field: "value", value: -1, min: -3, max: 0, step: 0.1, scale: 100, waterOnly: true },
  { key: "runoff", name: "climate_runoff", unit: "climate_runoff_unit", table: "modules.stock_flow.freshwater.constants.runoff_elasticity", field: "value", value: 2, min: 1, max: 3, step: 0.1, scale: 1, waterOnly: true },
];
const climateValues = Object.fromEntries(CLIMATE_SETTINGS.map((s) => [s.key, s.value]));
const climateControls = {};
let climatePending = false;
/** @type {{ model: string, bases: Record<string, RunReport>, names: Record<string, string>, ids: string[], observed: Record<string, Record<number, number>>, people: Record<string, Record<number, number>>, base: RunReport, whatif: RunReport | null, harvestBase: RunReport, harvestWhatif: RunReport | null, waterBase: RunReport, waterWhatif: RunReport | null, fullBase: RunReport, fullWhatif: RunReport | null, warmingStart: number, ppmStart: number } | null} */
let climate = null;

// Does slider `s` belong to the run `target`: "harvest" (scenarios/food_climate.toml, three factors),
// "water" (scenarios/water_climate.toml, three factors), "full" (scenarios/food_water_climate.toml: the sliders of
// both) or a model key of CLIMATE_MODELS?
const climateUses = (s, target) =>
  target === "full"
    ? climateUses(s, "harvest") || climateUses(s, "water")
    : target === "harvest"
    ? s.harvestOnly || (!s.waterOnly && (!s.models || s.models.includes("kaya")))
    : target === "water"
      ? s.waterOnly || (!s.harvestOnly && (!s.models || s.models.includes("kaya")))
      : !s.harvestOnly && !s.waterOnly && (!s.models || s.models.includes(target));
// True when no slider of the run `target` differs from the file.
const climateDefault = (target) => CLIMATE_SETTINGS.every((s) => !climateUses(s, target) || climateValues[s.key] === s.value);
// The value of the file for a slider (e.g. -3 % per year -> -0.03).
const climateFileValue = (s) => (s.scale === 1 ? climateValues[s.key] : climateValues[s.key] / s.scale);

// Changed sliders as an override text, one table each (only values that differ from the file).
// `target`: "harvest" or a model key (climateUses).
function climateOverrides(target) {
  let text = "";
  for (const s of CLIMATE_SETTINGS) {
    if (!climateUses(s, target)) continue;
    if (climateValues[s.key] !== s.value) text += `[${s.table}]\n${s.field} = ${tomlNumber(climateFileValue(s))}\n`;
  }
  return text;
}

// The same as `--set` entries for the terminal.
function climateSets(target) {
  return CLIMATE_SETTINGS.filter((s) => climateValues[s.key] !== s.value && climateUses(s, target)).map(
    (s) => `${s.table}.${s.field}=${tomlNumber(climateFileValue(s))}`,
  );
}

/**
 * A CSV file of a pack as {region: {year: value}} for the regions in `names`.
 * @param {string} pack
 * @param {string} file
 * @param {string} column
 * @param {Record<string, string>} names
 */
function climateTable(pack, file, column, names) {
  const table = JSON.parse(wasm_bindgen.data_table_loaded(pack, file));
  const [ci, yi, vi] = ["region", "year", column].map((c) => table.header.indexOf(c));
  /** @type {Record<string, Record<number, number>>} */
  const out = {};
  for (const row of table.rows) {
    const year = Number(row[yi]);
    if (!(row[ci] in names) || row[vi] === "" || year < CLIMATE_FIRST_OBSERVED) continue;
    (out[row[ci]] ||= {})[year] = Number(row[vi]);
  }
  return out;
}

function loadClimate() {
  let regions;
  try {
    regions = JSON.parse(wasm_bindgen.data_table_loaded(CLIMATE_PACK, "regions.csv"));
    wasm_bindgen.data_table_loaded("wdi_gdp_2026", "gdp.csv");
  } catch (_) {
    return; // packs not built in (commercial build): no section
  }
  try {
    /** @type {Record<string, string>} */
    const names = {};
    for (const row of regions.rows) names[row[regions.header.indexOf("id")]] = row[regions.header.indexOf("name")];
    const observed = climateTable(CLIMATE_PACK, "co2.csv", "co2", names);
    const people = climateTable("un_wpp_2024_population", "population.csv", "value", names);
    const base = JSON.parse(wasm_bindgen.run_loaded(CLIMATE_SCENARIO, ""));
    const harvestBase = JSON.parse(wasm_bindgen.run_loaded(CLIMATE_HARVEST_SCENARIO, ""));
    const waterBase = JSON.parse(wasm_bindgen.run_loaded(CLIMATE_WATER_SCENARIO, ""));
    const fullBase = JSON.parse(wasm_bindgen.run_loaded(CLIMATE_FULL_SCENARIO, ""));
    const ids = Object.keys(names).sort((a, b) => names[a].localeCompare(names[b], t("locale")));
    // Warming and CO2 in the air in 2024, as written in the model files (for the text only).
    const warmingStart = Number(/^warming_start = \{ value = ([0-9.]+)/m.exec(JSON.parse(MODELS).co2_warming)[1]);
    const ppmStart = Number(/^ppm_start = \{ value = ([0-9.]+)/m.exec(JSON.parse(MODELS).co2_air)[1]);
    climate = {
      model: "kaya",
      bases: { kaya: base },
      names,
      ids,
      observed,
      people,
      base,
      whatif: null,
      harvestBase,
      harvestWhatif: null,
      waterBase,
      waterWhatif: null,
      fullBase,
      fullWhatif: null,
      warmingStart,
      ppmStart,
    };
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return;
  }
  const select = $("climate-country");
  select.innerHTML = climate.ids.map((id) => `<option value="${id}">${escapeHtml(climate.names[id])}</option>`).join("");
  const saved = recall("climate-country");
  select.value = saved && climate.ids.includes(saved) ? saved : "DEU";
  select.addEventListener("change", () => {
    remember("climate-country", select.value);
    shareCountry(select.value);
    drawClimate();
  });
  const view = $("climate-view");
  view.value = recall("climate-view") === "person" ? "person" : "total";
  view.addEventListener("change", () => {
    remember("climate-view", view.value);
    drawClimate();
  });
  const modelSelect = $("climate-model");
  modelSelect.value = recall("climate-model") === "energy" ? "energy" : "kaya";
  modelSelect.addEventListener("change", () => {
    remember("climate-model", modelSelect.value);
    setClimateModel(modelSelect.value);
  });
  const box = $("climate-controls");
  for (const s of CLIMATE_SETTINGS) {
    climateControls[s.key] = sliderControl(box, {
      id: "climate_" + s.key,
      name: t(s.name),
      unit: t(s.unit),
      min: s.min,
      max: s.max,
      step: s.step,
      value: s.value,
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < s.min || v > s.max) return climateControls[s.key].set(climateValues[s.key]);
        climateValues[s.key] = v;
        scheduleClimate();
      },
    });
  }
  $("climate-reset").addEventListener("click", () => {
    for (const s of CLIMATE_SETTINGS) {
      climateValues[s.key] = s.value;
      climateControls[s.key].set(s.value);
    }
    runClimate();
  });
  $("climate").hidden = false;
  if (modelSelect.value === "kaya") showClimateControls();
  else setClimateModel(modelSelect.value);
  drawClimate();
}

// Shows the sliders of the chosen model (and the harvest slider with the three-factor model only).
function showClimateControls() {
  for (const s of CLIMATE_SETTINGS) {
    climateControls[s.key].div.hidden = s.harvestOnly || s.waterOnly ? climate.model !== "kaya" : !climateUses(s, climate.model);
  }
}

// Switches between the three-factor model and the model with energy; the base run of a model is made
// once, when it is first chosen.
function setClimateModel(model) {
  if (!climate) return;
  climate.model = model;
  try {
    climate.bases[model] ||= JSON.parse(wasm_bindgen.run_loaded(CLIMATE_MODELS[model].scenario(), ""));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    climate.model = "kaya";
    /** @type {HTMLSelectElement} */ ($("climate-model")).value = "kaya";
  }
  climate.base = climate.bases[climate.model];
  showClimateControls();
  runClimate();
}

function scheduleClimate() {
  if (climatePending) return;
  climatePending = true;
  requestAnimationFrame(() => {
    climatePending = false;
    runClimate();
  });
}

function runClimate() {
  if (!climate) return;
  try {
    const m = climate.model;
    climate.whatif = climateDefault(m) ? null : JSON.parse(wasm_bindgen.run_loaded(CLIMATE_MODELS[m].scenario(), climateOverrides(m)));
    // The harvest scenario has the three-factor model; it runs only when that model is shown.
    climate.harvestWhatif =
      m !== "kaya" || climateDefault("harvest")
        ? null
        : JSON.parse(wasm_bindgen.run_loaded(CLIMATE_HARVEST_SCENARIO, climateOverrides("harvest")));
    // The water scenario has the three-factor model too.
    climate.waterWhatif =
      m !== "kaya" || climateDefault("water")
        ? null
        : JSON.parse(wasm_bindgen.run_loaded(CLIMATE_WATER_SCENARIO, climateOverrides("water")));
    // Harvest with water and droughts: three-factor model too.
    climate.fullWhatif =
      m !== "kaya" || climateDefault("full")
        ? null
        : JSON.parse(wasm_bindgen.run_loaded(CLIMATE_FULL_SCENARIO, climateOverrides("full")));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    climate.whatif = null;
    climate.harvestWhatif = null;
    climate.waterWhatif = null;
    climate.fullWhatif = null;
  }
  drawClimate();
}

/**
 * CO2 of all countries of a run in `year`, tonnes.
 * @param {RunReport} report
 * @param {number} year
 */
function climateWorld(report, year) {
  return report.record.frames.find((f) => f.year === year).values[`${CLIMATE_MODEL}.co2`].reduce((a, b) => a + b);
}

function drawClimate() {
  if (!climate) return;
  const id = $("climate-country").value;
  const name = climate.names[id];
  const perPerson = $("climate-view").value === "person";
  const base = climate.base;
  const run = climate.whatif || base;
  const years = base.record.frames.map((f) => f.year);
  const [y0, y1] = [years[0], years[years.length - 1]];
  const at = (report, variable, year) => seriesOf(report, `${CLIMATE_MODEL}.${variable}`, id)[year];
  const mt = (x) => fmt(x / 1e6);
  const gt = (x) => fmt(x / 1e9, 1);
  const energy = climate.model === "energy";
  // The countries of the run (the model with energy has two fewer: no energy series).
  const labels = run.record.variables.find((v) => v.id === `${CLIMATE_MODEL}.co2`).labels;
  const inRun = labels.includes(id);

  // Country: CO2 and the Kaya factors in the first and last year.
  let countryText = !inRun
    ? t("climate_no_energy", { name })
    : t("climate_country", {
    name,
    y0,
    y1,
    c0: mt(at(run, "co2", y0)),
    c1: mt(at(run, "co2", y1)),
    p0: fmt(at(run, "co2_per_person", y0), 1),
    p1: fmt(at(run, "co2_per_person", y1), 1),
    g0: fmt(at(run, "gdp_per_person", y0)),
    g1: fmt(at(run, "gdp_per_person", y1)),
    i0: fmt(at(run, "intensity", y0) * 1e6),
    i1: fmt(at(run, "intensity", y1) * 1e6),
  });
  if (inRun && energy) {
    countryText +=
      " " +
      t("climate_country_energy", {
        e0: fmt(at(run, "energy_per_person", y0)),
        e1: fmt(at(run, "energy_per_person", y1)),
        m0: fmt(at(run, "energy_intensity", y0), 2),
        m1: fmt(at(run, "energy_intensity", y1), 2),
        k0: fmt(at(run, "carbon_intensity", y0), 1),
        k1: fmt(at(run, "carbon_intensity", y1), 1),
      });
  }
  if (inRun) {
    countryText +=
      " " +
      t("climate_country_land", { y0, y1, l0: fmt(at(run, "land_use", y0) / 1e6, 1), l1: fmt(at(run, "land_use", y1) / 1e6, 1) });
  }
  $("climate-country-text").textContent = countryText;

  // All countries: the model's sum (left to right in the order of the run) and the Budget's last year.
  const lastObserved = Math.max(...Object.keys(climate.observed[climate.ids[0]] || {}).map(Number));
  const observedWorld = labels.reduce((a, r) => a + (climate.observed[r]?.[lastObserved] || 0), 0);
  let world = t("climate_world", {
    n: labels.length,
    y0,
    y1,
    w0: gt(climateWorld(run, y0)),
    w1: gt(climateWorld(run, y1)),
    yo: lastObserved,
    wo: gt(observedWorld),
  });
  if (climate.whatif) world += " " + t("climate_world_file", { y1, w: gt(climateWorld(base, y1)) });
  if (energy) {
    const energyWorld = (report, year) =>
      report.record.frames.find((f) => f.year === year).values[`${CLIMATE_MODEL}.energy`].reduce((a, b) => a + b);
    world += " " + t("climate_world_energy", { y0, y1, e0: fmt(energyWorld(run, y0)), e1: fmt(energyWorld(run, y1)) });
  }
  const landWorld = (year) =>
    run.record.frames.find((f) => f.year === year).values[`${CLIMATE_MODEL}.land_use`].reduce((a, b) => a + b);
  world += " " + t("climate_world_land", { y0, y1, l0: gt(landWorld(y0)), l1: gt(landWorld(y1)) });
  $("climate-world").textContent = world;

  // Warming: the whole world (the same value in every country of the run).
  const first = (report, variable, year) =>
    report.record.frames.find((f) => f.year === year).values[`${CLIMATE_MODEL}.${variable}`][0];
  const summed = run.record.frames.map((f) => f.values[`${CLIMATE_MODEL}.world_co2`][0]).reduce((a, b) => a + b);
  let warming = t("climate_warming", {
    y0,
    y1,
    e0: gt(first(run, "world_co2", y0)),
    e1: gt(first(run, "world_co2", y1)),
    sum: fmt(summed / 1e9),
    w1: fmt(first(run, "warming", y1), 2),
    ws: fmt(climate.warmingStart, 2),
    p1: fmt(first(run, "concentration", y1)),
    yp: y0 - 1,
    pp: fmt(climate.ppmStart, 1),
  });
  // Share of the year's CO2 that stays in the air; below 0 the air loses CO2.
  const share = first(run, "airborne_share", y1);
  const ppm = run.record.frames.map((f) => f.values[`${CLIMATE_MODEL}.concentration`][0]);
  const peak = Math.max(...ppm);
  warming +=
    " " +
    (share >= 0
      ? t("climate_air_share", { y0, y1, share: fmt(100 * share), share0: fmt(100 * first(run, "airborne_share", y0)) })
      : t("climate_air_falls", { y1, peak: fmt(peak), yk: years[ppm.indexOf(peak)] }));
  // Methane, nitrous oxide and F-gases (models/co2_gases.toml): the warming they add since 2024 and the world's methane.
  const methane = (y) => run.record.frames.find((f) => f.year === y).values[`${CLIMATE_MODEL}.ch4`].reduce((a, b) => a + b, 0);
  warming +=
    " " +
    t("climate_gases_text", { y0, y1, g: (first(run, "gases_warming", y1) >= 0 ? "+" : "") + fmt(first(run, "gases_warming", y1), 2), m0: fmt(methane(y0) / 1e6), m1: fmt(methane(y1) / 1e6) });
  // Aerosols (models/co2_aerosols.toml): the warming from less SO2 since 2024 and the world's SO2.
  const aerosols = first(run, "aerosol_warming", y1);
  warming +=
    " " +
    t("climate_aerosols_text", { y0, y1, a: (aerosols >= 0 ? "+" : "") + fmt(aerosols, 2), s0: fmt(first(run, "so2_world", y0) / 1e6), s1: fmt(first(run, "so2_world", y1) / 1e6) });
  // The sinks weaken with the warming (models/co2_air.toml): their strength relative to 2014-2023.
  warming += " " + t("climate_sinks_text", { y1, s: fmt(100 * (1 - first(run, "sink_strength", y1))) });
  if (climate.whatif) warming += " " + t("climate_warming_file", { w: fmt(first(base, "warming", y1), 2) });
  $("climate-warming").textContent = warming;

  // Key figures (style B): the world's CO2 at the start and the end, the warming, the chosen country.
  const wRun = first(run, "warming", y1), wBase = first(base, "warming", y1);
  const cRun = first(run, "world_co2", y1), cBase = first(base, "world_co2", y1);
  kpiCards("climate-kpis", [
    { label: String(y0), value: gt(first(run, "world_co2", y0)) + " Gt", note: t("kpi_world_co2") },
    {
      label: String(y1),
      value: gt(cRun) + " Gt",
      note: climate.whatif ? t("kpi_default", { value: gt(cBase) + " Gt" }) : t("kpi_world_co2"),
      good: Math.sign(cBase - cRun),
    },
    {
      label: t("kpi_warming", { year: y1 }),
      value: "+" + fmt(wRun, 2) + " °C",
      note: climate.whatif ? t("kpi_default", { value: "+" + fmt(wBase, 2) + " °C" }) : t("kpi_since_1850"),
      good: Math.sign(wBase - wRun),
    },
    { label: name, value: inRun ? mt(at(run, "co2", y1)) + " Mt" : "–", note: t("kpi_country_co2", { year: y1 }) },
  ]);

  // Harvest: the cereal yield of 158 countries lowered by the warming (scenarios/food_climate.toml, with the
  // three-factor model; hidden with the model with energy).
  $("climate-harvest").hidden = energy;
  $("climate-harvest-command").hidden = energy;
  const h = climate.harvestWhatif || climate.harvestBase;
  const sum = (report, variable) => {
    const values = report.record.frames.find((f) => f.year === y1).values[`cereals.${variable}`];
    return values.reduce((a, b) => a + b);
  };
  const [withHeat, trend] = [sum(h, "production"), sum(h, "production_trend")];
  let harvest = t("climate_harvest", {
    y1,
    n: h.record.frames[0].values["cereals.production"].length,
    p: fmt(withHeat / 1e9, 2),
    t: fmt(trend / 1e9, 2),
    loss: fmt((100 * (trend - withHeat)) / trend, 1),
    w: fmt(first(h, "warming", y1), 2),
  });
  // The chosen country, if it is one of the countries with cereal data: its loss in the last year.
  const harvestIds = h.record.variables.find((v) => v.id === "cereals.heat_factor")?.labels || [];
  const hi = harvestIds.indexOf(id);
  if (hi >= 0) {
    const factor = h.record.frames.find((f) => f.year === y1).values["cereals.heat_factor"][hi];
    harvest += " " + t("climate_harvest_country", { name: climate.names[id], y1, c: fmt(100 * (1 - factor), 1) });
  }
  if (climate.harvestWhatif) {
    const b = climate.harvestBase;
    harvest += " " + t("climate_harvest_file", { p: fmt(sum(b, "production") / 1e9, 2) });
  }
  $("climate-harvest").textContent = harvest;
  $("climate-harvest-command").textContent =
    `systemimundi --data data run --scenario ${CLIMATE_HARVEST_FILE} --format csv` + climateSets("harvest").map((s) => ` --set ${s}`).join("");

  // Water: the renewable water and the water stress of 152 countries changed by the warming
  // (scenarios/water_climate.toml, with the three-factor model; hidden with the model with energy).
  $("climate-water").hidden = energy;
  $("climate-water-command").hidden = energy;
  const wr = climate.waterWhatif || climate.waterBase;
  /**
   * Values of the water model of all countries in `year`.
   * @param {RunReport} report
   * @param {string} variable
   * @param {number} year
   * @returns {number[]}
   */
  const waterAt = (report, variable, year) => report.record.frames.find((f) => f.year === year).values[`freshwater.${variable}`];
  const over = (report, year) => waterAt(report, "water_stress", year).filter((s) => s > 100).length;
  const factors = waterAt(wr, "water_factor", y1);
  let water = t("climate_water", {
    y1,
    y0,
    n: factors.length,
    w: fmt(first(wr, "warming", y1), 2),
    less: factors.filter((f) => f < 1).length,
    grow: waterAt(wr, "withdrawal_factor", y1).filter((f) => f > 1).length,
    o0: over(wr, y0),
    o1: over(wr, y1),
  });
  // The chosen country, if it is one of the countries with water data.
  const waterIds = wr.record.variables.find((v) => v.id === "freshwater.water_factor")?.labels || [];
  const wi = waterIds.indexOf(id);
  if (wi >= 0) {
    const change = 100 * (factors[wi] - 1);
    const use = 100 * (waterAt(wr, "withdrawal_factor", y1)[wi] - 1);
    water +=
      " " +
      t("climate_water_country", {
        name: climate.names[id],
        y1,
        c: (change >= 0 ? "+" : "") + fmt(change, 1),
        u: (use >= 0 ? "+" : "") + fmt(use, 1),
        s0: fmt(waterAt(wr, "water_stress", y0)[wi]),
        s1: fmt(waterAt(wr, "water_stress", y1)[wi]),
      });
  }
  if (climate.waterWhatif) water += " " + t("climate_water_file", { o1: over(climate.waterBase, y1) });
  // Droughts: the chance of a drought year of the same countries (same scenario).
  const d0 = waterAt(wr, "drought_chance", y0);
  const d1 = waterAt(wr, "drought_chance", y1);
  water +=
    " " +
    t("climate_drought", {
      y0,
      y1,
      n: d1.length,
      more: d1.filter((d, i) => d > d0[i]).length,
      d0: d0.filter((d) => d > 1 / 3).length,
      d1: d1.filter((d) => d > 1 / 3).length,
    });
  if (wi >= 0) water += " " + t("climate_drought_country", { name: climate.names[id], y0, y1, p0: fmt(100 * d0[wi]), p1: fmt(100 * d1[wi]) });
  $("climate-water").textContent = water;

  // Harvest with water and droughts: 140 countries (scenarios/food_water_climate.toml); the world loss split
  // into its three causes, each alone on the trend (hidden with the model with energy).
  $("climate-full").hidden = energy;
  $("climate-full-command").hidden = energy;
  const fr = climate.fullWhatif || climate.fullBase;
  const ff = fr.record.frames.find((f) => f.year === y1).values;
  const fsum = (/** @type {number[]} */ v) => v.reduce((a, b) => a + b, 0);
  const fTrend = fsum(ff["cereals.production_trend"]);
  const fAll = fsum(ff["cereals.production"]);
  // The world harvest with one factor only, as a change against the trend in %.
  const alone = (/** @type {string} */ factor) =>
    (100 * (fsum(ff["cereals.production_trend"].map((p, i) => p * ff[`cereals.${factor}`][i])) - fTrend)) / fTrend;
  const signed = (/** @type {number} */ x) => (x > 0 ? "+" : x < 0 ? "−" : "") + fmt(Math.abs(x), 1);
  let full = t("climate_full", {
    y1,
    n: ff["cereals.production"].length,
    p: fmt(fAll / 1e9, 2),
    loss: fmt((100 * (fTrend - fAll)) / fTrend, 1),
    heat: fmt(-alone("heat_factor"), 1),
    drought: fmt(-alone("drought_factor"), 1),
    irrigation: fmt(-alone("irrigation_factor"), 2),
    short: ff["cereals.irrigation_factor"].filter((x) => x < 1).length,
  });
  const fullIds = fr.record.variables.find((v) => v.id === "cereals.yield")?.labels || [];
  const fi = fullIds.indexOf(id);
  if (fi >= 0) {
    full +=
      " " +
      t("climate_full_country", {
        name: climate.names[id],
        heat: signed(-100 * (1 - ff["cereals.heat_factor"][fi])),
        drought: signed(-100 * (1 - ff["cereals.drought_factor"][fi])),
        irrigation: signed(-100 * (1 - ff["cereals.irrigation_factor"][fi])),
      });
  }
  if (climate.fullWhatif) {
    const fb = climate.fullBase.record.frames.find((f) => f.year === y1).values;
    full += " " + t("climate_full_file", { p: fmt(fsum(fb["cereals.production"]) / 1e9, 2) });
  }
  $("climate-full").textContent = full;
  $("climate-full-command").textContent =
    `systemimundi --data data run --scenario ${CLIMATE_FULL_FILE} --format csv` + climateSets("full").map((s) => ` --set ${s}`).join("");
  $("climate-water-command").textContent =
    `systemimundi --data data run --scenario ${CLIMATE_WATER_FILE} --format csv` + climateSets("water").map((s) => ` --set ${s}`).join("");

  // Chart 1990-2050: the Global Carbon Budget, the model with the scenario's values, with the sliders.
  const people = climate.people[id] || {};
  /** @type {Record<number, number>} */
  const obs = {};
  for (const [year, v] of Object.entries(climate.observed[id] || {})) {
    if (!perPerson) obs[year] = v / 1e6;
    else if (people[year]) obs[year] = v / people[year];
  }
  const model = (report) => {
    if (!inRun) return {};
    const values = seriesOf(report, `${CLIMATE_MODEL}.${perPerson ? "co2_per_person" : "co2"}`, id);
    if (!perPerson) for (const year of Object.keys(values)) values[year] = values[year] / 1e6;
    return values;
  };
  const lines = [
    { key: "climate_observed", color: "var(--g1)", dash: "", values: obs },
    { key: "climate_model", color: "var(--g3)", dash: climate.whatif ? "6 4" : "", values: model(base) },
  ];
  if (climate.whatif) lines.push({ key: "climate_whatif", color: "var(--g2)", dash: "", values: model(climate.whatif) });
  const unit = t(perPerson ? "climate_unit_person" : "climate_unit_total");
  const digits = perPerson ? 1 : 0;
  const firstYear = Math.min(...Object.keys(obs).map(Number), y0);
  const max = Math.max(...lines.flatMap((l) => Object.values(l.values)));
  const step = niceStep(max / 4 || 1);
  const top_ = Math.ceil(max / step) * step || step;
  const W = 640, H = 240, left = 52, right = 10, top = 22, bottom = 26;
  const x = (year) => left + ((year - firstYear) * (W - left - right)) / (y1 - firstYear);
  const y = (v) => top + (1 - v / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("climate_chart_label", { name, unit }))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  for (const l of lines) {
    const pts = Object.keys(l.values)
      .map(Number)
      .sort((a, c) => a - c)
      .map((year) => `${x(year).toFixed(1)},${y(l.values[year]).toFixed(1)}`)
      .join(" ");
    svg += `<polyline fill="none" stroke="${l.color}" stroke-width="2.4"${l.dash ? ` stroke-dasharray="${l.dash}"` : ""} points="${pts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${firstYear}</text>`;
  svg += `<text x="${x(y0)}" y="${H - 8}" text-anchor="middle">${y0}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${y1}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(unit)}</text>`;
  svg += `<line id="climate-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("climate-chart").innerHTML = svg;
  $("climate-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");

  const el = $("climate-chart").firstChild;
  const showYear = (e) => {
    const box = el.getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * W;
    const year = Math.max(firstYear, Math.min(y1, Math.round(firstYear + ((px - left) / (W - left - right)) * (y1 - firstYear))));
    const c = el.querySelector("#climate-cursor");
    c.setAttribute("x1", x(year));
    c.setAttribute("x2", x(year));
    c.setAttribute("opacity", 0.5);
    const parts = lines.filter((l) => year in l.values).map((l) => `${t(l.key)} ${fmt(l.values[year], digits)} ${unit}`);
    $("climate-info").textContent = t("food_info", { year, parts: parts.join(" · ") });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("climate-info").textContent = t("food_hint");

  $("climate-command").textContent =
    `systemimundi --data data run --scenario ${CLIMATE_MODELS[climate.model].file} --format csv` +
    climateSets(climate.model).map((s) => ` --set ${s}`).join("");
  const sources = [...new Set(base.data.map((d) => `${d.attribution} (${d.license})`))];
  $("climate-source").textContent = t("food_source", { sources: sources.join(" ") });
}
