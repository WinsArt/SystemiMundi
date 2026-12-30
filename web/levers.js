// SystemiMundi web page: settings shared by several topics.
//
// The same assumption (for example the births) has a slider in several parts, because several models use it.
// Moving one of them moves the others: in the open topic at once, in the other topics when they are opened.
// The engine is not involved: every part still runs its own scenario with the value of its slider.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

/**
 * A shared setting. `sliders`: id of the slider (sliderControl) -> its topic. `factors`: the setting's value for
 * one unit of the slider, only where that is not 1 (a share shown in percent in one part and as a factor in
 * another). A slider with a smaller range than the setting stops at its end and leaves the setting alone.
 * @typedef {{ name: string, unit: string, value: number, sliders: Record<string, string>, factors?: Record<string, number> }} Lever
 */
/** @type {Record<string, Lever>} */
const LEVERS = {
  births: {
    name: "pop_factor_birth", unit: "pop_factor_unit", value: 1,
    sliders: { world_births: "world", pop_birth_rate_factor: "population", food_birth_rate_factor: "food", balance_births: "food", climate_births: "climate" },
  },
  deaths: { name: "pop_factor_death", unit: "pop_factor_unit", value: 1, sliders: { pop_death_rate_factor: "population", food_death_rate_factor: "food" } },
  migration: { name: "pop_factor_migration", unit: "pop_factor_unit", value: 1, sliders: { pop_migration_factor: "population", food_migration_factor: "food" } },
  schooling: {
    name: "cp_edu_path", unit: "cp_edu_path_unit", value: 0,
    sliders: { world_schooling: "world", edu_education_path: "population", cp_eduhealth_education_constants_education_path: "population" },
  },
  sanitation: {
    name: "health_sanitation", unit: "eco_skills_unit", value: 1,
    sliders: { world_sanitation: "world", health_health_constants_sanitation_factor: "economy" },
  },
  towns: {
    name: "cp_urban_speed", unit: "cp_times_then", value: 1,
    sliders: { urban_urban_constants_speed_factor: "population", cp_urbanwater_urban_constants_speed_factor: "population" },
  },
  productivity: {
    name: "eco_tfp", unit: "eco_tfp_unit", value: 0,
    sliders: { world_productivity: "world",
      eco_tfp_extra: "economy", health_economy_constants_tfp_extra: "economy",
      poverty_economy_constants_tfp_extra: "economy", finance_economy_constants_tfp_extra: "economy",
    },
  },
  research: {
    name: "cp_research_rd", unit: "cp_times_then", value: 1,
    sliders: { eco_rd_factor: "economy", cp_research_economy_constants_rd_factor: "climate" },
  },
  growth: {
    name: "climate_growth", unit: "climate_growth_unit", value: 1,
    sliders: { climate_growth: "climate", cp_meat_livestock_constants_growth_factor: "climate", meat_growth_factor: "food" },
  },
  intensity: {
    name: "climate_intensity", unit: "climate_intensity_unit", value: 0,
    sliders: { world_intensity: "world", climate_intensity: "climate", sea_co2_constants_intensity_extra: "climate", cp_damage_co2_constants_intensity_extra: "economy" },
  },
  damage: {
    name: "cp_damage_view", unit: "cp_damage_views", value: 1,
    sliders: { world_damage: "world", cp_damage_economy_constants_damage_coefficient: "economy", cp_finance_economy_constants_damage_coefficient: "economy" },
  },
  diet: { name: "meat_diet", unit: "meat_diet_unit", value: 0, sliders: { meat_diet_change: "food", cp_meat_livestock_constants_diet_change: "climate" } },
  forest: {
    name: "cp_forest_change", unit: "cp_times_trend", value: 1,
    sliders: { forest_forest_constants_change_factor: "climate", cp_forest_forest_constants_change_factor: "climate" },
  },
  planting: {
    name: "cp_forest_planting", unit: "cp_percent_year", value: 0,
    sliders: { forest_forest_constants_planting: "climate", cp_forest_forest_constants_planting: "climate" },
  },
  inequality: {
    name: "cp_spread", unit: "cp_times_2023", value: 1,
    sliders: { world_inequality: "world", poverty_poverty_constants_spread_factor: "economy", cp_povhealth_poverty_constants_spread_factor: "economy" },
  },
  harvest: { name: "balance_harvest", unit: "balance_harvest_unit", value: 1, sliders: { world_harvest: "world", balance_harvest: "food" } },
  heat: { name: "climate_heat", unit: "climate_heat_unit", value: 100, sliders: { world_heat: "world", climate_heat: "climate", balance_heat: "food" }, factors: { balance_heat: 100 } },
};

/** The value of every shared setting now. @type {Record<string, number>} */
const leverValues = Object.fromEntries(Object.entries(LEVERS).map(([key, lever]) => [key, lever.value]));
/** Slider id -> its setting. @type {Record<string, string>} */
const leverOf = {};
for (const [key, lever] of Object.entries(LEVERS)) for (const id of Object.keys(lever.sliders)) leverOf[id] = key;

/** The shared sliders made so far. @type {Record<string, { min: number, max: number, get: () => number, apply: (v: number) => void }>} */
const leverSliders = {};
// True while the page moves sliders to their setting: those moves must not change the setting back.
let settling = false;

// Values are compared and shown without the last digits of a floating-point product (1.05 x 100).
const leverRound = (/** @type {number} */ x) => Math.round(x * 1e6) / 1e6;
const leverFactor = (/** @type {string} */ id) => (LEVERS[leverOf[id]].factors || {})[id] || 1;

/**
 * Called by sliderControl for every new slider; a shared one gets a sign that says where else it counts.
 * @param {string} id
 * @param {HTMLElement} div
 * @param {{ min: number, max: number, get: () => number, apply: (v: number) => void }} slider
 */
function addLeverSlider(id, div, slider) {
  const key = leverOf[id];
  if (!key) return;
  leverSliders[id] = slider;
  const topics = [...new Set(Object.values(LEVERS[key].sliders))].map((topic) => t("topic_" + topic)).join(", ");
  const sign = document.createElement("span");
  sign.className = "shared";
  sign.textContent = t("lever_sign");
  sign.title = t("lever_title", { topics });
  div.querySelector("label").append(" ", sign);
}

/**
 * Slider `id` was set to `v` (by hand, by a reset button or from a link): the setting and its other sliders follow.
 * @param {string} id
 * @param {number} v
 */
function leverMoved(id, v) {
  const key = leverOf[id];
  if (!key || settling || !Number.isFinite(v)) return;
  const slider = leverSliders[id];
  if (!slider || v < slider.min || v > slider.max) return;
  const value = leverRound(v * leverFactor(id));
  if (leverValues[key] === value) return;
  leverValues[key] = value;
  settleLevers(shownTopic, key);
  drawLevers();
}

/**
 * Moves the sliders of `topic` to their settings (all, or only those of setting `only`).
 * @param {string} topic
 * @param {string} [only]
 */
function settleLevers(topic, only) {
  settling = true;
  try {
    for (const [id, slider] of Object.entries(leverSliders)) {
      const key = leverOf[id];
      if (LEVERS[key].sliders[id] !== topic || (only && key !== only)) continue;
      const v = Math.min(slider.max, Math.max(slider.min, leverRound(leverValues[key] / leverFactor(id))));
      if (slider.get() !== v) slider.apply(v);
    }
  } finally {
    settling = false;
  }
}

/** The settings that differ from their default, above the topics, with a button that takes them all back. */
function drawLevers() {
  const changed = Object.keys(LEVERS).filter((key) => leverValues[key] !== LEVERS[key].value);
  $("lever-bar").hidden = changed.length === 0;
  $("lever-list").innerHTML = changed
    .map((key) => {
      const v = leverValues[key];
      const value = `${v.toLocaleString(t("locale"), { maximumFractionDigits: 2 })} ${t(LEVERS[key].unit)}`;
      return `<li><b>${escapeHtml(t(LEVERS[key].name))}</b> ${escapeHtml(value)}</li>`;
    })
    .join("");
}

function resetLevers() {
  for (const key of Object.keys(LEVERS)) leverValues[key] = LEVERS[key].value;
  settleLevers(shownTopic);
  drawLevers();
}
