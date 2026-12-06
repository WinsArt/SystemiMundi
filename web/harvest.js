// SystemiMundi web page: water and harvest (cereals together with the water model).
//
// Display only; the engine runs scenarios/water_harvest_egypt.toml.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main). Types: web/types.d.ts,
// checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// ---- Water and harvest (docs/water_harvest.md) ---------------------------------------------
// For a real country with cereal and irrigation data, the cereal model runs together with the water
// model: scenarios/water_harvest_egypt.toml with the page's water settings and the country as region.
// The chart follows every change at once; the comparison of the rules (HARVEST_RUNS runs each) is
// calculated a moment after the last change.

const HARVEST_PACK = "fao_land_use_2026";
const HARVEST_RUNS = 100;
const HARVEST_WAIT_MS = 300;
let harvestRegions = null; // ids with irrigation data; null without the pack (commercial build)
let harvestTimer = null;

function loadHarvest() {
  try {
    const table = JSON.parse(wasm_bindgen.data_table_loaded(HARVEST_PACK, "regions.csv"));
    const ci = table.header.indexOf("id");
    harvestRegions = new Set(table.rows.map((r) => r[ci]));
  } catch (_) {
    harvestRegions = null; // pack not built in: no section
  }
}

// Calls `fn` with the page's water settings and `seed` and `rule` always written out: the harvest
// scenario has its own seed and rule, which the water page's defaults must not fall back to.
/**
 * @param {number} seed
 * @param {string} rule
 * @param {() => string} fn
 * @returns {string}
 */
function withSeedAndRule(seed, rule, fn) {
  /** @type {[number | null, string | null]} */
  const saved = [state.seed, state.rule];
  [state.seed, state.rule] = [seed, rule];
  try {
    return fn();
  } finally {
    [state.seed, state.rule] = saved;
  }
}

// The page's water settings (as for the water run) with `seed` and `rule`, and the country as the
// scenario's only region.
function harvestOverrides(seed, rule) {
  return withSeedAndRule(seed, rule, overridesToml) + `[regions]\nids = [${tomlString(place.region)}]\n`;
}

function harvestRun(seed, rule) {
  return JSON.parse(wasm_bindgen.run_loaded(HARVEST_SCENARIO, harvestOverrides(seed, rule)));
}

function drawHarvest() {
  clearTimeout(harvestTimer);
  const shown = Boolean(place && harvestRegions && harvestRegions.has(place.region));
  $("harvest").hidden = !shown;
  if (!shown) return;
  const id = place.region;
  let run;
  try {
    run = harvestRun(current.seed(), current.rule());
  } catch (e) {
    $("harvest-text").textContent = t("engine_error", { message: e && e.message ? e.message : String(e) });
    return;
  }
  const harvest = seriesOf(run, "cereals.production", id);
  const trend = seriesOf(run, "cereals.production_trend", id);
  const water = Object.fromEntries(run.record.frames.map((f) => [f.year, f.values["water.supply_ratio"][0]]));
  const years = Object.keys(harvest).map(Number);
  const [first, last] = [years[0], years[years.length - 1]];
  // Sums left to right in year order, like num::sum.
  const total = (s) => years.map((y) => s[y]).reduce((a, b) => a + b);
  let worstYear = first;
  for (const y of years) if (harvest[y] / trend[y] < harvest[worstYear] / trend[worstYear]) worstYear = y;
  const pct = (x) => fmt(100 * x, 0) + " %";
  $("harvest-text").textContent = t("harvest_text", {
    name: place.name,
    irrigated: pct(run.record.frames[0].values["cereals.irrigated"][0]),
    rule: ruleName(current.rule()),
    seed: current.seed(),
    first,
    last,
    share: pct(total(harvest) / total(trend)),
    worstYear,
    worst: pct(harvest[worstYear] / trend[worstYear]),
  });

  // Chart: harvest of this run and the trend.
  const lines = [
    { key: "harvest_this", color: "var(--g2)", values: harvest },
    { key: "harvest_trend", color: "var(--g3)", dash: "6 4", values: trend },
  ];
  const max = Math.max(...lines.flatMap((l) => Object.values(l.values)));
  const [div, unit] = max >= 1e6 ? [1e6, t("food_mt")] : [1e3, t("food_kt")];
  const step = niceStep(max / div / 4 || 1);
  const top_ = Math.ceil(max / div / step) * step;
  const W = 640, H = 220, left = 46, right = 10, top = 22, bottom = 26;
  const x = (year) => left + ((year - first) * (W - left - right)) / (last - first);
  const y = (v) => top + (1 - v / div / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("harvest_chart_label", { name: place.name, first, last }))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v * div)}" y2="${y(v * div)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v * div) + 4}" text-anchor="end">${fmt(v, step < 1 ? 1 : 0)}</text>`;
  }
  for (const l of lines) {
    const pts = years.map((year) => `${x(year).toFixed(1)},${y(l.values[year]).toFixed(1)}`).join(" ");
    svg += `<polyline fill="none" stroke="${l.color}" stroke-width="2.4"${l.dash ? ` stroke-dasharray="${l.dash}"` : ""} points="${pts}"/>`;
  }
  svg += `<text x="${left}" y="${H - 8}">${first}</text>`;
  svg += `<text x="${W - right}" y="${H - 8}" text-anchor="end">${last}</text>`;
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(unit)}</text>`;
  svg += `<line id="harvest-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("harvest-chart").innerHTML = svg;
  $("harvest-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");
  const el = $("harvest-chart").firstChild;
  const showYear = (e) => {
    const box = el.getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * W;
    const year = Math.max(first, Math.min(last, Math.round(first + ((px - left) / (W - left - right)) * (last - first))));
    const c = el.querySelector("#harvest-cursor");
    c.setAttribute("x1", x(year));
    c.setAttribute("x2", x(year));
    c.setAttribute("opacity", 0.5);
    $("harvest-info").textContent = t("harvest_info", {
      year,
      harvest: tonnes(harvest[year]),
      trend: tonnes(trend[year]),
      share: pct(harvest[year] / trend[year]),
      water: pct(water[year]),
    });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("harvest-info").textContent = t("harvest_hint");

  // The same run in the terminal: the scenario file with the page's changes as `--set` entries.
  $("harvest-command").textContent =
    withSeedAndRule(current.seed(), current.rule(), terminalCommand).replace(/^systemimundi run --scenario \S+/, "systemimundi --data data run --scenario scenarios/water_harvest_egypt.toml") +
    ` --set 'regions.ids=["${id}"]'`;

  // Every rule over the same weather runs 1..HARVEST_RUNS, a moment after the last change.
  $("harvest-rules-h").textContent = t("harvest_rules_h", { runs: HARVEST_RUNS });
  $("harvest-rules").textContent = t("harvest_running");
  harvestTimer = setTimeout(() => drawHarvestRules(id), HARVEST_WAIT_MS);
}

function drawHarvestRules(id) {
  const rows = [];
  try {
    for (const rule of RULE_KEYS) {
      let harvest = 0, trend = 0, worst = Infinity;
      for (let seed = 1; seed <= HARVEST_RUNS; seed++) {
        const run = harvestRun(seed, rule);
        for (const f of run.record.frames) {
          const [h, tr] = [f.values["cereals.production"][0], f.values["cereals.production_trend"][0]];
          harvest += h;
          trend += tr;
          worst = Math.min(worst, h / tr);
        }
      }
      rows.push({ rule, share: harvest / trend, worst });
    }
  } catch (e) {
    $("harvest-rules").textContent = t("engine_error", { message: e && e.message ? e.message : String(e) });
    return;
  }
  if (!place || place.region !== id) return; // another country was chosen meanwhile
  const pct = (x) => fmt(100 * x, 0) + " %";
  const best = Math.max(...rows.map((r) => r.share));
  const head = `<tr><th>${t("harvest_th_rule")}</th><th>${t("harvest_th_share")}</th><th>${t("harvest_th_worst")}</th></tr>`;
  const body = rows.map(
    (r) =>
      `<tr${r.rule === current.rule() ? ' class="current"' : ""}><td>${escapeHtml(ruleName(r.rule))}</td>` +
      `<td>${r.share === best ? "<b>" : ""}${pct(r.share)}${r.share === best ? "</b>" : ""}</td><td>${pct(r.worst)}</td></tr>`,
  );
  $("harvest-rules").innerHTML = `<table>${head}${body.join("")}</table>`;
}
