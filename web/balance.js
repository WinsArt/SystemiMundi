// SystemiMundi web page: food balance: is there enough to eat? (docs/food_balance.md, docs/food_market.md,
// docs/grain_stocks.md)
//
// Display only; the engine runs scenarios/food_balance.toml (BALANCE_SCENARIO, trade as in 2014-2023),
// scenarios/food_market.toml (MARKET_SCENARIO, a world market) or scenarios/food_stocks.toml
// (STOCKS_SCENARIO, a world market with grain stocks) or scenarios/food_prices.toml (PRICES_SCENARIO, a world
// market with a world price, docs/food_prices.md) or scenarios/food_climate_market.toml (CLIMATE_MARKET_SCENARIO,
// the same with heat losses on a warming path, docs/food_climate_market.md), as chosen on the page.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html (core, water, place, harvest, population, map, food, balance, climate, main).
// Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

// The engine runs each scenario once with its own values (balance.base) and again whenever a slider
// differs from them (balance.whatif). The page draws FAO's food energy of 2010-2024 from the pack and
// the model's values of 2024-2050. Without the FAO pack (commercial build) the section stays hidden.

const BALANCE_PACK = "fao_food_balances_2026";
const BALANCE_MODEL = "cereals";
// The two ways of trade: the scenario text, its file and the legend of its model line.
const BALANCE_MODES = {
  fixed: { scenario: () => BALANCE_SCENARIO, file: "scenarios/food_balance.toml", model: "balance_model" },
  market: { scenario: () => MARKET_SCENARIO, file: "scenarios/food_market.toml", model: "balance_model_market" },
  stocks: { scenario: () => STOCKS_SCENARIO, file: "scenarios/food_stocks.toml", model: "balance_model_stocks" },
  prices: { scenario: () => PRICES_SCENARIO, file: "scenarios/food_prices.toml", model: "balance_model_prices" },
  climate: { scenario: () => CLIMATE_MARKET_SCENARIO, file: "scenarios/food_climate_market.toml", model: "balance_model_climate" },
};
/** @param {string} mode */
const balanceModeOf = (mode) =>
  mode === "market" || mode === "stocks" || mode === "prices" || mode === "climate" ? mode : "fixed";
// The bad year of the shock slider: `shock_after` years after the first simulated year (model file).
const BALANCE_SHOCK_AFTER = 2;
// The sliders: where the value sits in the scenario, its range and step, and in which mode it exists.
// Defaults are those of the files.
const BALANCE_SETTINGS = [
  { key: "trade", modes: ["fixed"], name: "balance_trade", unit: "balance_trade_unit", table: "modules.stock_flow.cereals.constants.trade_factor", field: "value", value: 1, min: 0, max: 2, step: 0.05 },
  { key: "harvest", modes: ["market", "stocks", "prices", "climate"], name: "balance_harvest", unit: "balance_harvest_unit", table: "modules.stock_flow.cereals.constants.harvest_factor", field: "value", value: 1, min: 0.5, max: 1.5, step: 0.05 },
  { key: "shock", modes: ["market", "stocks", "prices"], name: "balance_shock", unit: "balance_harvest_unit", table: "modules.stock_flow.cereals.constants.shock_factor", field: "value", value: 1, min: 0.5, max: 1, step: 0.05 },
  { key: "warming", modes: ["climate"], name: "balance_warming", unit: "balance_warming_unit", table: "modules.stock_flow.cereals.constants.warming_2050", field: "value", value: 2.033, min: 1.36, max: 3.5, step: 0.01 },
  { key: "heat", modes: ["climate"], name: "balance_heat", unit: "balance_heat_unit", table: "modules.stock_flow.cereals.constants.heat_scale", field: "value", value: 1, min: 0, max: 1.5, step: 0.05 },
  { key: "badyear", modes: ["climate"], name: "balance_bad_year", unit: "balance_bad_year_unit", table: "modules.stock_flow.cereals.constants.shock_after", field: "value", value: 2026, min: 2024, max: 2050, step: 1, offset: 2024 },
  { key: "badharvest", modes: ["climate"], name: "balance_bad_harvest", unit: "balance_harvest_unit", table: "modules.stock_flow.cereals.constants.shock_factor", field: "value", value: 1, min: 0.5, max: 1, step: 0.05 },
  { key: "rest", modes: ["market", "stocks", "prices", "climate"], name: "balance_rest", unit: "balance_trade_unit", table: "modules.stock_flow.cereals.constants.rest_of_world_factor", field: "value", value: 1, min: 0, max: 2, step: 0.05 },
  { key: "target", modes: ["stocks"], name: "balance_target", unit: "balance_target_unit", table: "modules.stock_flow.cereals.constants.target_factor", field: "value", value: 1, min: 0, max: 3, step: 0.1 },
  { key: "floor", modes: ["stocks"], name: "balance_floor", unit: "balance_floor_unit", table: "modules.stock_flow.cereals.constants.floor_share", field: "value", value: 0.5, min: 0, max: 1, step: 0.05 },
  { key: "response", modes: ["prices", "climate"], name: "balance_response", unit: "balance_response_unit", table: "modules.stock_flow.cereals.constants.price_response", field: "value", value: 1, min: 0, max: 2, step: 0.1 },
  { key: "births", modes: ["fixed", "market", "stocks", "prices", "climate"], name: "pop_factor_birth", unit: "pop_factor_unit", table: "modules.population_ages", field: "birth_rate_factor", value: 1, min: 0.5, max: 1.5, step: 0.05 },
  { key: "need", modes: ["fixed", "market", "stocks", "prices", "climate"], name: "balance_need", unit: "balance_kcal_unit", table: "modules.stock_flow.cereals.constants.need", field: "value", value: 2100, min: 1800, max: 2500, step: 50 },
];
/** @type {"fixed" | "market" | "stocks" | "prices" | "climate"} */
let balanceMode = "fixed";
const balanceActive = () => BALANCE_SETTINGS.filter((s) => s.modes.includes(balanceMode));
const balanceValues = Object.fromEntries(BALANCE_SETTINGS.map((s) => [s.key, s.value]));
const balanceControls = {};
let balancePending = false;
/** @type {{ names: Record<string, string>, ids: string[], observed: Record<string, Record<number, number>>, base: Record<string, RunReport>, whatif: RunReport | null } | null} */
let balance = null;

// The value the model gets: the slider value, less `offset` (a year shown as a year, given as years after it).
const balanceModelValue = (/** @type {{ key: string, offset?: number }} */ s) => balanceValues[s.key] - (s.offset || 0);
const balanceDefault = () => balanceActive().every((s) => balanceValues[s.key] === s.value);

// Changed sliders as an override text, one table each (only values that differ from the file).
function balanceOverrides() {
  let text = "";
  for (const s of balanceActive()) {
    if (balanceValues[s.key] !== s.value) text += `[${s.table}]\n${s.field} = ${tomlNumber(balanceModelValue(s))}\n`;
  }
  return text;
}

// The same as `--set` entries for the terminal.
function balanceSets() {
  return balanceActive().filter((s) => balanceValues[s.key] !== s.value).map(
    (s) => `${s.table}.${s.field}=${tomlNumber(balanceModelValue(s))}`,
  );
}

function loadBalance() {
  let table, regions;
  try {
    regions = JSON.parse(wasm_bindgen.data_table_loaded(BALANCE_PACK, "regions.csv"));
    table = JSON.parse(wasm_bindgen.data_table_loaded(BALANCE_PACK, "cereals_balance.csv"));
  } catch (_) {
    return; // pack not built in (commercial build): no section
  }
  try {
    /** @type {Record<string, string>} */
    const names = {};
    for (const row of regions.rows) names[row[regions.header.indexOf("id")]] = row[regions.header.indexOf("name")];
    /** @type {Record<string, Record<number, number>>} */
    const observed = {};
    const [ci, yi, ki] = ["region", "year", "all_food_kcal"].map((c) => table.header.indexOf(c));
    for (const row of table.rows) {
      if (!(row[ci] in names) || row[ki] === "") continue;
      (observed[row[ci]] ||= {})[Number(row[yi])] = Number(row[ki]);
    }
    const base = { fixed: JSON.parse(wasm_bindgen.run_loaded(BALANCE_SCENARIO, "")) };
    const ids = Object.keys(names).sort((a, b) => names[a].localeCompare(names[b], t("locale")));
    balance = { names, ids, observed, base, whatif: null };
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    return;
  }
  const select = $("balance-country");
  select.innerHTML = balance.ids.map((id) => `<option value="${id}">${escapeHtml(balance.names[id])}</option>`).join("");
  const saved = recall("balance-country");
  select.value = saved && balance.ids.includes(saved) ? saved : "EGY";
  select.addEventListener("change", () => {
    remember("balance-country", select.value);
    shareCountry(select.value);
    drawBalance();
  });
  const mode = $("balance-mode");
  const savedMode = recall("balance-mode");
  mode.value = balanceModeOf(savedMode);
  mode.addEventListener("change", () => {
    remember("balance-mode", mode.value);
    setBalanceMode(mode.value);
  });
  const box = $("balance-controls");
  for (const s of BALANCE_SETTINGS) {
    balanceControls[s.key] = sliderControl(box, {
      id: "balance_" + s.key,
      name: t(s.name),
      unit: t(s.unit),
      min: s.min,
      max: s.max,
      step: s.step,
      value: s.value,
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < s.min || v > s.max) return balanceControls[s.key].set(balanceValues[s.key]);
        balanceValues[s.key] = v;
        scheduleBalance();
      },
    });
  }
  $("balance-reset").addEventListener("click", () => {
    for (const s of balanceActive()) {
      balanceValues[s.key] = s.value;
      balanceControls[s.key].set(s.value);
    }
    runBalance();
  });
  $("balance").hidden = false;
  setBalanceMode(mode.value);
}

// Shows the sliders of the mode and runs it (its own values once, then with the sliders).
function setBalanceMode(mode) {
  balanceMode = balanceModeOf(mode);
  for (const s of BALANCE_SETTINGS) balanceControls[s.key].div.hidden = !s.modes.includes(balanceMode);
  if (!balance.base[balanceMode]) {
    try {
      balance.base[balanceMode] = JSON.parse(wasm_bindgen.run_loaded(BALANCE_MODES[balanceMode].scenario(), ""));
    } catch (e) {
      lastError = e && e.message ? e.message : String(e);
      showError();
      return;
    }
  }
  runBalance();
}

function scheduleBalance() {
  if (balancePending) return;
  balancePending = true;
  requestAnimationFrame(() => {
    balancePending = false;
    runBalance();
  });
}

function runBalance() {
  if (!balance) return;
  try {
    const scenario = BALANCE_MODES[balanceMode].scenario();
    balance.whatif = balanceDefault() ? null : JSON.parse(wasm_bindgen.run_loaded(scenario, balanceOverrides()));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    balance.whatif = null;
  }
  drawBalance();
}

// Countries below the need in `year` and the people living there.
/**
 * @param {RunReport} report
 * @param {number} year
 * @returns {{ ids: string[], people: number, all: number }}
 */
/** Share of the world cereal harvest lost to the heat in `year`: production against production / heat factor. */
function balanceHeatLoss(/** @type {RunReport} */ report, /** @type {number} */ year) {
  const v = report.record.frames.find((f) => f.year === year).values;
  const made = v[`${BALANCE_MODEL}.production`], heat = v[`${BALANCE_MODEL}.heat_factor`];
  let now = 0, trend = 0;
  made.forEach((x, i) => {
    now += x;
    trend += heat[i] > 0 ? x / heat[i] : 0;
  });
  return trend > 0 ? 1 - now / trend : 0;
}

function balanceBelow(report, year) {
  const f = report.record.frames.find((x) => x.year === year);
  const labels = report.record.variables.find((v) => v.id === `${BALANCE_MODEL}.need_covered`).labels;
  const covered = f.values[`${BALANCE_MODEL}.need_covered`];
  const people = f.values["population_ages.total"];
  const ids = labels.filter((_, i) => covered[i] < 1);
  return {
    ids,
    people: labels.reduce((a, _, i) => a + (covered[i] < 1 ? people[i] : 0), 0),
    all: people.reduce((a, b) => a + b),
  };
}

function drawBalance() {
  if (!balance) return;
  drawMeat($("balance-country").value);
  const id = $("balance-country").value;
  const name = balance.names[id];
  const base = balance.base[balanceMode];
  if (!base) return;
  const run = balance.whatif || base;
  const years = base.record.frames.map((f) => f.year);
  const [y0, y1] = [years[0], years[years.length - 1]];
  const kcal = (report) => seriesOf(report, `${BALANCE_MODEL}.kcal`, id);
  const at = (report, variable, year) => seriesOf(report, `${BALANCE_MODEL}.${variable}`, id)[year];
  const billions = (x) => fmt(x / 1e9, 2);

  // Country: food energy, cereals as food and trade in the first and last year.
  const imports = at(run, "net_imports", y0) / at(run, "supply", y0);
  $("balance-country-text").textContent = t("balance_country", {
    name,
    y0,
    y1,
    k0: fmt(at(run, "kcal", y0)),
    k1: fmt(at(run, "kcal", y1)),
    c1: fmt(at(run, "cereal_kcal", y1)),
    covered: fmt(at(run, "need_covered", y1) * 100),
    trade: imports === 0 ? t("balance_no_trade") : t(imports > 0 ? "balance_imports" : "balance_exports", { share: fmt(Math.abs(imports) * 100) }),
  });

  // All countries: below the need now and in the last year.
  const [b0, b1] = [balanceBelow(run, y0), balanceBelow(run, y1)];
  const bBase = balanceBelow(base, y1);
  const covered = at(run, "need_covered", y1), coveredBase = at(base, "need_covered", y1);
  kpiCards("balance-kpis", [
    { label: name, value: fmt(at(run, "kcal", y1)) + " kcal", note: t("kpi_kcal", { year: y1 }) },
    { label: t("kpi_need"), value: fmt(covered * 100) + " %", note: balance.whatif ? t("kpi_default", { value: fmt(coveredBase * 100) + " %" }) : String(y1), good: Math.sign(covered - coveredBase) },
    { label: t("kpi_below", { year: y1 }), value: billions(b1.people) + " " + t("unit_bn"), note: t("kpi_below_note", { c: b1.ids.length }), good: Math.sign(bBase.people - b1.people) },
  ]);
  let world = t("balance_world", {
    n: balance.ids.length,
    y0,
    y1,
    c0: b0.ids.length,
    p0: billions(b0.people),
    c1: b1.ids.length,
    p1: billions(b1.people),
  });
  if (balance.whatif) {
    const bb = balanceBelow(base, y1);
    world += " " + t("balance_world_file", { c: bb.ids.length, p: billions(bb.people) });
  }
  if (balanceMode !== "fixed") {
    // One number for the world, the same in every country's element.
    const met = (year) => fmt(at(run, "wish_met", year) * 100);
    world += " " + t("balance_market", { y0, y1, m0: met(y0), m1: met(y1) });
    // The bad year: 2026 in the market modes, chosen in the climate mode.
    const climate = balanceMode === "climate";
    if (climate ? balanceValues.badharvest !== 1 : balanceValues.shock !== 1) {
      const ys = climate ? balanceValues.badyear : y0 + BALANCE_SHOCK_AFTER, bs = balanceBelow(run, ys);
      world += " " + t("balance_shock_world", { ys, met: met(ys), c: bs.ids.length, p: billions(bs.people) });
    }
  }
  if (balanceMode === "stocks") {
    const ys = y0 + BALANCE_SHOCK_AFTER;
    const total = (/** @type {string} */ v, /** @type {number} */ year) =>
      run.record.frames.find((f) => f.year === year).values[`${BALANCE_MODEL}.${v}`].reduce((a, b) => a + b, 0);
    const mt = (/** @type {number} */ x) => fmt(x / 1e6, 1);
    $("balance-stocks").textContent = t("balance_stocks", {
      name,
      y0,
      ys,
      s0: mt(at(run, "stocks", y0)),
      share: fmt(at(run, "stock_share", y0) * 100),
      out: mt(at(run, "stock_release", ys)),
      s1: mt(at(run, "stocks", ys)),
      w0: fmt(total("stocks", y0) / 1e6),
      wout: fmt(total("stock_release", ys) / 1e6),
      w1: fmt(total("stocks", y1) / 1e6),
      y1,
    });
  } else if (balanceMode === "prices" || balanceMode === "climate") {
    // The world price (one number for the world) and what the chosen country gives up because of it.
    const price = (/** @type {number} */ year) => fmt(at(run, "world_price", year), 2);
    const peak = run.record.frames.reduce((best, f) => {
      const p = f.values[`${BALANCE_MODEL}.world_price`][0];
      return p > best.p ? { p, year: f.year } : best;
    }, { p: 0, year: y0 });
    const cut = (/** @type {number} */ year) => fmt(at(run, "cut_share", year) * 100, 1);
    $("balance-stocks").textContent = t("balance_prices", {
      y0,
      y1,
      p0: price(y0),
      p1: price(y1),
      peak: fmt(peak.p, 2),
      py: peak.year,
      name,
      e: fmt(at(run, "elasticity", y0), 2),
      cut: cut(peak.year),
    });
    if (balanceMode === "climate") {
      const heat = (/** @type {number} */ year) => fmt((1 - at(run, "heat_factor", year)) * 100, 1);
      $("balance-stocks").textContent += " " + t("balance_climate", {
        y1,
        warming: fmt(at(run, "warming", y1), 2),
        name,
        heat: heat(y1),
        lost: fmt(balanceHeatLoss(run, y1) * 100, 1),
      });
    }
  } else {
    $("balance-stocks").textContent = "";
  }
  $("balance-world").textContent = world;
  $("balance-below").textContent = b1.ids.length
    ? t("balance_below_list", { y1, list: b1.ids.map((x) => balance.names[x]).sort((a, c) => a.localeCompare(c, t("locale"))).join(", ") })
    : t("balance_below_none", { y1 });

  // Chart 2010-2050: FAO, the model with the scenario's values, the model with the sliders, the need.
  const obs = balance.observed[id] || {};
  const lines = [
    { key: "balance_observed", color: "var(--g1)", values: obs },
    { key: BALANCE_MODES[balanceMode].model, color: "var(--g3)", dash: balance.whatif ? "6 4" : "", values: kcal(base) },
  ];
  if (balance.whatif) lines.push({ key: "balance_whatif", color: "var(--g2)", dash: "", values: kcal(balance.whatif) });
  const need = balanceValues.need;
  const firstYear = Math.min(...Object.keys(obs).map(Number), y0);
  const max = Math.max(need, ...lines.flatMap((l) => Object.values(l.values)));
  const step = niceStep(max / 4);
  const top_ = Math.ceil(max / step) * step;
  const W = 640, H = 240, left = 46, right = 10, top = 22, bottom = 26;
  const x = (year) => left + ((year - firstYear) * (W - left - right)) / (y1 - firstYear);
  const y = (v) => top + (1 - v / top_) * (H - top - bottom);
  let svg = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="${escapeHtml(t("balance_chart_label", { name }))}">`;
  for (let v = 0; v <= top_ + 1e-9; v += step) {
    svg += `<line x1="${left}" x2="${W - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    svg += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end">${fmt(v)}</text>`;
  }
  svg += `<line x1="${left}" x2="${W - right}" y1="${y(need)}" y2="${y(need)}" stroke="var(--bad)" stroke-width="1.6" stroke-dasharray="2 3"/>`;
  svg += `<text x="${left + 4}" y="${y(need) - 5}">${escapeHtml(t("balance_need_line", { need: fmt(need) }))}</text>`;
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
  svg += `<text x="${left}" y="${top - 8}">${escapeHtml(t("balance_kcal_unit"))}</text>`;
  svg += `<line id="balance-cursor" y1="${top}" y2="${H - bottom}" stroke="var(--fg)" opacity="0"/></svg>`;
  $("balance-chart").innerHTML = svg;
  $("balance-legend").innerHTML = lines
    .map((l) => `<span><i style="${l.dash ? `border-top:2px dashed ${l.color};height:0` : `background:${l.color}`}"></i>${escapeHtml(t(l.key))}</span>`)
    .join("");

  const el = $("balance-chart").firstChild;
  const showYear = (e) => {
    const box = el.getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * W;
    const year = Math.max(firstYear, Math.min(y1, Math.round(firstYear + ((px - left) / (W - left - right)) * (y1 - firstYear))));
    const c = el.querySelector("#balance-cursor");
    c.setAttribute("x1", x(year));
    c.setAttribute("x2", x(year));
    c.setAttribute("opacity", 0.5);
    const parts = lines.filter((l) => year in l.values).map((l) => `${t(l.key)} ${fmt(l.values[year])} kcal`);
    $("balance-info").textContent = t("food_info", { year, parts: parts.join(" · ") });
  };
  el.addEventListener("pointermove", showYear);
  el.addEventListener("pointerdown", showYear);
  $("balance-info").textContent = t("food_hint");

  $("balance-command").textContent =
    `systemimundi --data data run --scenario ${BALANCE_MODES[balanceMode].file} --format csv` +
    balanceSets().map((s) => ` --set ${s}`).join("");
  const sources = [...new Set(base.data.map((d) => `${d.attribution} (${d.license})`))];
  $("balance-source").textContent = t("food_source", { sources: sources.join(" ") });
}

// ---- Meat and feed (docs/livestock.md) ------------------------------------------------------------
// The engine runs scenarios/food_livestock.toml (LIVESTOCK_SCENARIO, models/livestock_meat.toml) from
// 2024 to 2050: meat per person with the income, the cereals fed to animals with the meat, the rest is
// food. Only in the open build (FAOSTAT and World Bank packs).

const MEAT_FILE = "scenarios/food_livestock.toml";
const MEAT_SETTINGS = [
  { key: "diet_change", name: "meat_diet", unit: "meat_diet_unit", min: -5, max: 2, step: 0.5, value: 0, scale: 100 },
  { key: "growth_factor", name: "meat_growth", unit: "pop_factor_unit", min: 0, max: 2, step: 0.1, value: 1, scale: 1 },
];
const meatValues = { diet_change: 0, growth_factor: 1 };
/** @type {{ base: RunReport | null, run: RunReport | null, balance: RunReport | null }} */
const meat = { base: null, run: null, balance: null };
let meatPending = false;

function meatSets() {
  return MEAT_SETTINGS.map(
    (s) => `modules.stock_flow.livestock.constants.${s.key}.value=${tomlNumber(meatValues[s.key] / s.scale)}`,
  );
}

function meatOverrides() {
  return MEAT_SETTINGS.map(
    (s) => `[modules.stock_flow.livestock.constants.${s.key}]\nvalue = ${tomlNumber(meatValues[s.key] / s.scale)}\n`,
  ).join("");
}

function runMeat() {
  try {
    meat.run = JSON.parse(wasm_bindgen.run_loaded(LIVESTOCK_SCENARIO, meatOverrides()));
  } catch (e) {
    lastError = e && e.message ? e.message : String(e);
    showError();
    meat.run = null;
  }
}

function loadMeat() {
  try {
    meat.base = JSON.parse(wasm_bindgen.run_loaded(LIVESTOCK_SCENARIO, ""));
    meat.balance = JSON.parse(wasm_bindgen.run_loaded(BALANCE_SCENARIO, ""));
  } catch (_) {
    return; // packs not built in (commercial build): no part
  }
  meat.run = meat.base;
  $("meat").hidden = false;
  const box = $("meat-controls");
  for (const s of MEAT_SETTINGS) {
    const control = sliderControl(box, {
      id: "meat_" + s.key,
      name: t(s.name),
      unit: t(s.unit),
      min: s.min,
      max: s.max,
      step: s.step,
      value: meatValues[s.key],
      meta: null,
      onChange: (v) => {
        if (!Number.isFinite(v) || v < s.min || v > s.max) return control.set(meatValues[s.key]);
        meatValues[s.key] = v;
        if (meatPending) return;
        meatPending = true;
        requestAnimationFrame(() => {
          meatPending = false;
          runMeat();
          drawMeat($("balance-country").value);
        });
      },
    });
  }
}

/** @param {string} id */
function drawMeat(id) {
  if (!meat.base || !meat.run || !meat.balance || !balance) return;
  $("meat-command").textContent =
    `systemimundi --data data run --scenario ${MEAT_FILE} --format csv` + meatSets().map((s) => ` --set ${s}`).join("");
  const run = meat.run;
  const last = (/** @type {RunReport} */ r) => r.record.frames[r.record.frames.length - 1].values;
  const first = (/** @type {RunReport} */ r) => r.record.frames[0].values;
  const labels = run.record.variables.find((v) => v.id === "livestock.meat_per_person").labels;
  const end = last(run), start = first(run);
  const year = run.record.frames[run.record.frames.length - 1].year;
  const people = (/** @type {Record<string, number[]>} */ v) => v["population_ages.total"];
  const tonnes = (/** @type {Record<string, number[]>} */ v) =>
    v["livestock.meat_per_person"].reduce((a, m, k) => a + (m * people(v)[k]) / 1000, 0);
  const total = (/** @type {Record<string, number[]>} */ v, /** @type {string} */ k) => v[k].reduce((a, b) => a + b, 0);
  const below = (/** @type {Record<string, number[]>} */ v) => v["cereals.need_covered"].filter((x) => x < 1).length;
  const i = labels.indexOf(id);
  let text = "";
  if (i < 0) {
    text = t("meat_none", { name: balance.names[id] || id });
  } else {
    text = t("meat_country", {
      name: balance.names[id],
      year,
      from: fmt(start["livestock.meat_per_person"][i]),
      to: fmt(end["livestock.meat_per_person"][i]),
      feed: fmt(end["livestock.feed_factor"][i], 2),
      covered: fmt(100 * end["cereals.need_covered"][i]),
    });
  }
  text +=
    " " +
    t("meat_world", {
      year,
      meat: fmt(tonnes(end) / 1e6),
      meatStart: fmt(tonnes(start) / 1e6),
      feed: fmt(total(end, "cereals.feed") / 1e6),
      below: below(end),
      n: labels.length,
      belowBalance: (() => {
        const b = /** @type {RunReport} */ (meat.balance);
        const all = b.record.variables.find((v) => v.id === "cereals.need_covered").labels;
        const covered = last(b)["cereals.need_covered"];
        return labels.filter((r) => covered[all.indexOf(r)] < 1).length;
      })(),
    });
  $("meat-text").textContent = text;
}
