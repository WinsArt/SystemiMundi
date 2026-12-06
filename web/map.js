// SystemiMundi web page: world map.
//
// Display only; the engine sums the units of each year.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// ---- World map ----------------------------------------------------------------------------
// Outlines from the pack natural_earth_map (display only). From 1990 on, units of the year come from
// the engine (historical_sums): members of a historical state are drawn as one area and coloured by
// the state's total, which the engine sums. Before 1990 the borders of the time come from the pack
// cshapes_2_0 (non-commercial; missing in a commercial build, then the map starts in 1990) and the
// engine sums them the same way (borders_sums). Present-day units outside every record of the year
// keep their present-day outline.

const MAP_BINS = [1e5, 1e6, 1e7, 5e7, 2e8]; // people; class limits of the colour scale
const MAP_OPACITY = [0.12, 0.27, 0.42, 0.58, 0.76, 1];
const MAP_FIRST_OWN = 1990; // first year of historical_states; earlier years use cshapes_2_0
let mapPaths = null; // present-day id -> <path>
let borderPaths = null; // record id of cshapes_2_0 -> <path>, or null without the pack
let mapYear = POP_LAST_ESTIMATE;
let mapUnits = {}; // present-day id or record id -> unit of the shown year

function mapOpacity(value) {
  const k = MAP_BINS.findIndex((limit) => value < limit);
  return MAP_OPACITY[k === -1 ? MAP_BINS.length : k];
}

function buildMap() {
  let table;
  try {
    table = JSON.parse(wasm_bindgen.data_table_loaded("natural_earth_map", "shapes.csv"));
  } catch (e) {
    $("map").textContent = "";
    return;
  }
  let borders = null;
  try {
    borders = JSON.parse(wasm_bindgen.data_table_loaded("cshapes_2_0", "states.csv"));
  } catch (e) {
    borders = null; // e.g. a commercial build without non-commercial packs
  }
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "-1800 -850 3600 1460");
  svg.setAttribute("role", "img");
  svg.classList.add("map");
  // Hatching for states of the time without data of their own.
  svg.innerHTML =
    '<defs><pattern id="map-hatch" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">' +
    '<rect width="12" height="12" class="map-hatch-bg"/><line x1="0" y1="0" x2="0" y2="12" class="map-hatch-line"/>' +
    "</pattern></defs>";
  const group = document.createElementNS(ns, "g");
  svg.appendChild(group);
  const addPath = (parent, id, d) => {
    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", d);
    path.dataset.id = id;
    path.appendChild(document.createElementNS(ns, "title"));
    parent.appendChild(path);
    return path;
  };
  mapPaths = {};
  for (const [id, d] of table.rows) mapPaths[id] = addPath(group, id, d);
  borderPaths = null;
  if (borders) {
    const old = document.createElementNS(ns, "g");
    old.classList.add("map-old");
    svg.appendChild(old);
    const [idCol, pathCol] = [borders.header.indexOf("id"), borders.header.indexOf("path")];
    borderPaths = {};
    for (const row of borders.rows) borderPaths[row[idCol]] = addPath(old, row[idCol], row[pathCol]);
  }
  const highlight = document.createElementNS(ns, "path");
  highlight.classList.add("map-selected");
  svg.appendChild(highlight);
  $("map").innerHTML = "";
  $("map").appendChild(svg);

  const names = (ids) => ids.map((m) => population.names[m] || m).join(", ");
  const showInfo = (id) => {
    const unit = mapUnits[id];
    if (!unit) return;
    let text;
    if (unit.value === null) text = t("map_info_none", { name: unit.name, year: mapYear });
    else if (unit.members.length > 1 || unit.record)
      text = t("map_info_state", { name: unit.name, year: mapYear, value: fmt(unit.value), members: names(unit.members) });
    else text = t("map_info", { name: population.names[id] || id, year: mapYear, value: fmt(unit.value) });
    if (unit.note && (unit.record || unit.members.length > 1)) text += " " + unit.note;
    $("map-info").textContent = text;
  };
  // A click chooses the present-day country: the clicked one, or the first member of a record.
  const countryOf = (id) => (mapPaths[id] ? id : mapUnits[id] && mapUnits[id].members[0]);
  svg.addEventListener("pointermove", (e) => {
    const target = /** @type {HTMLElement} */ (e.target);
    const id = target.dataset && target.dataset.id;
    if (id) showInfo(id);
  });
  svg.addEventListener("click", (e) => {
    const target = /** @type {HTMLElement} */ (e.target);
    const id = target.dataset && target.dataset.id;
    const country = id && countryOf(id);
    if (!country) return;
    $("pop-country").value = country;
    remember("country", country);
    drawPopulation();
    showInfo(id);
  });

  const slider = $("map-year");
  slider.min = borderPaths ? 1950 : MAP_FIRST_OWN;
  mapYear = Math.max(mapYear, Number(slider.min));
  slider.value = mapYear;
  slider.addEventListener("input", () => setPopYear(Number(slider.value)));

  const limits = [0, ...MAP_BINS];
  $("map-legend").innerHTML =
    MAP_OPACITY.map((o, k) => {
      const text = k < MAP_BINS.length ? `${fmt(limits[k])}–${fmt(MAP_BINS[k])}` : `> ${fmt(MAP_BINS[k - 1])}`;
      return `<span><i style="background:var(--accent);opacity:${o}"></i>${escapeHtml(text)}</span>`;
    }).join("") +
    (borderPaths ? `<span><i class="map-nodata-key"></i>${escapeHtml(t("map_nodata"))}</span>` : "") +
    `<span><i style="border:2px solid var(--fg);background:none"></i>${escapeHtml(t("map_selected"))}</span>`;
  $("map-credit").textContent = t("map_credit") + (borderPaths ? " " + t("map_credit_cshapes") : "");
  drawMap();
}

function drawMap() {
  if (!mapPaths || !population) return;
  $("map-year-out").textContent = mapYear;
  const frame = population.report.record.frames.find((f) => f.year === mapYear);
  const values = frame.values["population.total"];
  const old = mapYear < MAP_FIRST_OWN && borderPaths;
  let units;
  try {
    units = JSON.parse(
      wasm_bindgen[old ? "borders_sums_loaded" : "historical_sums_loaded"](
        mapYear,
        JSON.stringify(population.labels),
        JSON.stringify(values),
      ),
    );
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return;
  }
  mapUnits = {};
  for (const unit of units) {
    for (const m of unit.members) mapUnits[m] = unit;
    if (unit.record) mapUnits[unit.id] = unit;
  }
  const label = (unit, name) =>
    unit.value === null
      ? `${name} (${mapYear}): ${t("map_nodata")}`
      : `${name} (${mapYear}): ${fmt(unit.value)} ${t("map_legend_people")}`;

  // Present-day outlines: hidden before 1990 where a record of the time covers them.
  const group = Object.values(mapPaths)[0].parentNode;
  const merged = [];
  for (const [id, path] of Object.entries(mapPaths)) {
    const unit = mapUnits[id];
    const hidden = old && unit && unit.record;
    path.style.display = hidden ? "none" : "";
    if (hidden) continue;
    const value = unit ? unit.value : 0;
    path.setAttribute("fill-opacity", mapOpacity(value));
    // Members of a historical state: no inner borders (drawn first, outlined by their neighbours).
    const isState = unit && unit.members.length > 1;
    path.classList.toggle("map-merged", isState);
    if (isState) merged.push(path);
    path.firstChild.textContent = label(unit || { value }, isState ? unit.name : population.names[id] || id);
  }
  for (const path of merged.reverse()) group.insertBefore(path, group.firstChild);

  // Outlines of the time (before 1990 only).
  if (borderPaths) {
    for (const [id, path] of Object.entries(borderPaths)) {
      const unit = old ? mapUnits[id] : null;
      path.style.display = unit ? "" : "none";
      if (!unit) continue;
      path.classList.toggle("map-nodata", unit.value === null);
      path.setAttribute("fill-opacity", unit.value === null ? 1 : mapOpacity(unit.value));
      path.firstChild.textContent = label(unit, unit.name);
    }
  }

  const svg = $("map").firstChild;
  svg.setAttribute("aria-label", t("map_label", { year: mapYear }));
  const chosen = mapPaths[$("pop-country").value];
  svg.querySelector(".map-selected").setAttribute("d", chosen ? chosen.getAttribute("d") : "");
  if (!chosen) $("map-info").textContent = t("map_no_data", { name: population.names[$("pop-country").value] });
}
