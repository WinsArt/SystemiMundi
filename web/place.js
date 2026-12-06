// SystemiMundi web page: "Whose water?" (a real country's water sectors).
//
// Display only; the engine computes every number.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// ---- Whose water? A real country ----------------------------------------------------------
// The engine reads groups and water of a country from the pack (`water_sectors`, same JSON as
// `systemimundi water-sectors`); the page puts them over the scenario like any other change. Without
// the pack (commercial build) the choice stays hidden.

function buildPlaces() {
  let table;
  try {
    table = JSON.parse(wasm_bindgen.data_table_loaded(PLACE_PACK, "regions.csv"));
  } catch (_) {
    return; // pack not built in
  }
  const [ci, ni] = ["id", "name"].map((c) => table.header.indexOf(c));
  const rows = [...table.rows].sort((a, b) => a[ni].localeCompare(b[ni], t("locale")));
  const select = $("place-select");
  select.innerHTML =
    `<option value="">${escapeHtml(t("place_invented"))}</option>` +
    rows.map((r) => `<option value="${escapeHtml(r[ci])}">${escapeHtml(r[ni])}</option>`).join("");
  select.addEventListener("change", () => setPlace(select.value));
  $("place").hidden = false;
}

function setPlace(id) {
  try {
    place = id ? JSON.parse(wasm_bindgen.water_sectors_loaded(id, PLACE_YEAR)) : null;
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    place = null;
    $("place-select").value = "";
  }
  if (place) place.name = $("place-select").selectedOptions[0].textContent;
  // The country's values become the starting values; changes made for another country are dropped.
  state.groups = null;
  delete state.params.mean;
  delete state.params.spread;
  // Starting values and ranges: the scenario file with the country's values from the engine.
  assumptionList = engine("assumptions", place ? place.overrides : "");
  defaults = readDefaults();
  buildControls();
  buildSweepControls();
  drawPlace();
  update();
}

function drawPlace() {
  if (!place) {
    $("place-text").textContent = "";
    $("place-reported").textContent = "";
    $("place-old").textContent = "";
    $("place-source").textContent = "";
    return;
  }
  const pct = (x) => fmt(x, 1) + " %";
  const [agri, ind, dom] = place.withdrawal_percent;
  const [jobsAgri, jobsInd, jobsSrv] = place.employment_percent;
  // In a drought year the water is drought_factor × mean (docs/formulas/water.md).
  const verdict =
    place.mean < 100 ? "place_short" : place.mean * defaults.params.drought_factor < 100 ? "place_tight" : "place_enough";
  $("place-text").textContent = t("place_text", {
    name: place.name,
    year: place.year,
    agri: pct(agri),
    ind: pct(ind),
    dom: pct(dom),
    jobsAgri: pct(jobsAgri),
    jobsInd: pct(jobsInd),
    jobsSrv: pct(jobsSrv),
    stress: pct(place.water_stress_percent),
    mean: fmt(place.mean, 0),
    verdict: t(verdict),
  });
  // When the values were last reported: a value "of 2022" may be repeated from an older report.
  const since = (year, earlier) => (earlier ? t("place_or_earlier", { year }) : String(year));
  $("place-reported").textContent = t("place_reported", {
    withdrawal: since(place.withdrawal_since, place.withdrawal_since_or_earlier),
    stress: since(place.water_stress_since, place.water_stress_since_or_earlier),
  });
  // Values last reported old_after_years or more before the year shown are flagged by the engine
  // (withdrawal_old, water_stress_old; docs/water_sectors.md).
  const old = [];
  if (place.withdrawal_old)
    old.push(t("place_old_withdrawal", { since: since(place.withdrawal_since, place.withdrawal_since_or_earlier) }));
  if (place.water_stress_old)
    old.push(t("place_old_stress", { since: since(place.water_stress_since, place.water_stress_since_or_earlier) }));
  $("place-old").textContent = old.length
    ? t("place_old", { years: place.old_after_years, year: place.year, items: old.join("; ") })
    : "";
  $("place-source").textContent = t("place_source", { source: place.sectors.source });
}
