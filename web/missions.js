// SystemiMundi web page: three missions with the world model (docs/missions.md).
//
// A mission has goals for 2050 and 15 points for five measures. The measures are settings of the world model
// (web/world.js); the engine calculates every number. Points and goals are rules of the game: they are no model
// values and say nothing about real costs. No rounds, no opponents, nothing is saved but which missions were solved.
// crates/wasm/check.mjs runs the example of every mission with the engine, so each one can be solved.
// The page scripts are plain scripts that share one global scope; web/build.mjs puts them into the
// page in the order of index.html. Types: web/types.d.ts, checked by `npm run typecheck` in web/ (docs/web.md).
"use strict";

const MISSION_YEAR = 2050;
const MISSION_POINTS = 15;
const MISSION_LEVELS = 5;

/** A measure: level n sets the setting `key` of the world model to start + n x step. */
/** @type {{ key: string, start: number, step: number }[]} */
const MISSION_MEASURES = [
  { key: "schooling", start: 0, step: 0.2 },
  { key: "sanitation", start: 1, step: 0.8 },
  { key: "productivity", start: 0, step: 0.2 },
  { key: "inequality", start: 1, step: -0.05 },
  { key: "intensity", start: 0, step: -1.5 },
];

/**
 * `goals`: a world number (worldNumbers in world.js) and its limit; `most`: at most that much, else at least.
 * `example`: levels of the measures that reach all goals. `best`: the points of the cheapest plan (all 958 plans
 * within 15 points were run, docs/missions.md); the example is one of the cheapest.
 * @typedef {{ number: "warming" | "poor" | "children" | "gdp", limit: number, most: boolean }} MissionGoal
 * @typedef {{ id: string, goals: MissionGoal[], example: number[], best: number }} Mission
 */
/** @type {Mission[]} */
const MISSIONS = [
  { id: "cool", goals: [{ number: "warming", limit: 1.9, most: true }, { number: "poor", limit: 8.8e8, most: true }], example: [1, 0, 1, 2, 3], best: 11 },
  { id: "child", goals: [{ number: "children", limit: 17, most: true }, { number: "warming", limit: 2, most: true }], example: [2, 2, 2, 0, 1], best: 10 },
  {
    id: "growth",
    goals: [
      { number: "gdp", limit: 37000, most: false },
      { number: "warming", limit: 1.9, most: true },
      { number: "children", limit: 18.5, most: true },
    ],
    example: [0, 1, 3, 0, 3],
    best: 13,
  },
];

/** Level n costs n points on top of the level before: 1, 3, 6, 10, 15 in all. @param {number[]} levels */
const missionCost = (levels) => levels.reduce((sum, n) => sum + (n * (n + 1)) / 2, 0);
/** The settings of the world model for the levels. @param {number[]} levels @returns {Record<string, number>} */
const missionSettings = (levels) =>
  Object.fromEntries(MISSION_MEASURES.map((m, i) => [m.key, Math.round((m.start + levels[i] * m.step) * 1e6) / 1e6]));
/** @param {MissionGoal} goal @param {Record<string, number>} numbers */
const goalReached = (goal, numbers) => (goal.most ? numbers[goal.number] <= goal.limit : numbers[goal.number] >= goal.limit);

// `shown`: the example was shown, so the mission does not count as solved.
/** @type {{ open: Mission | null, levels: number[], shown: boolean }} */
const mission = { open: null, shown: false, levels: MISSION_MEASURES.map(() => 0) };

function loadMissions() {
  const section = $("missions");
  section.hidden = false;
  for (const m of MISSIONS) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "mission-card";
    button.dataset.mission = m.id;
    button.addEventListener("click", () => openMission(m));
    $("mission-cards").append(button);
  }
  MISSION_MEASURES.forEach((m, i) => {
    const row = document.createElement("div");
    row.className = "measure";
    row.innerHTML = `<span class="measure-name"></span><button type="button" data-step="-1">−</button>
      <span class="pips" aria-hidden="true">${"<i></i>".repeat(MISSION_LEVELS)}</span><button type="button" data-step="1">+</button><small></small>`;
    const name = t("mission_measure_" + m.key);
    row.querySelector(".measure-name").textContent = name;
    for (const b of /** @type {NodeListOf<HTMLElement>} */ (row.querySelectorAll("button"))) {
      const step = Number(b.dataset.step);
      b.setAttribute("aria-label", t(step > 0 ? "mission_more" : "mission_less", { name }));
      b.addEventListener("click", () => {
        const levels = mission.levels.slice();
        levels[i] += step;
        setMissionLevels(levels);
      });
    }
    $("mission-measures").append(row);
  });
  $("mission-end").addEventListener("click", closeMission);
  $("mission-example").addEventListener("click", () => {
    mission.shown = true;
    setMissionLevels(mission.open.example.slice());
  });
  drawMissionCards();
}

function drawMissionCards() {
  for (const m of MISSIONS) {
    const button = $("mission-cards").querySelector(`[data-mission="${m.id}"]`);
    const solved = recall("mission-" + m.id) === "1";
    button.innerHTML = `<b>${escapeHtml(t("mission_" + m.id))}${solved ? ` <span class="pass">✓ ${escapeHtml(t("mission_solved"))}</span>` : ""}</b><span>${escapeHtml(
      m.goals.map(goalText).join(" · "),
    )}</span>`;
    button.setAttribute("aria-pressed", String(mission.open === m));
  }
}

/** @param {MissionGoal} goal */
const goalText = (goal) =>
  `${t("world_kpi_" + goal.number)} ${goal.most ? "≤" : "≥"} ${goal.number === "poor" ? partNumber(goal.limit, { people: true }) : WORLD_NUMBER_TEXT[goal.number](goal.limit)}`;

/** @param {Mission} m */
function openMission(m) {
  mission.open = m;
  mission.shown = false;
  world.coupled = true;
  stopWorld();
  // Every other setting back to its file value: the goals are made for these five measures alone.
  for (const k of WORLD_KEYS) setWorldSetting(k.id, k.value);
  world.year = MISSION_YEAR;
  stopTour();
  setWorldLayer(world.layer);
  setMissionLevels(MISSION_MEASURES.map(() => 0));
}

/** Ends the mission; the measures stay as settings of the world model. */
function closeMission() {
  mission.open = null;
  drawMission();
  drawWorld();
}

/** @param {number[]} levels */
function setMissionLevels(levels) {
  if (levels.some((n) => n < 0 || n > MISSION_LEVELS) || missionCost(levels) > MISSION_POINTS) return;
  mission.levels = levels;
  for (const [key, v] of Object.entries(missionSettings(levels))) setWorldSetting(key, v);
  drawMission();
  runWorldModel();
}

/** A setting was changed elsewhere (a slider, the reset button, another topic): the mission no longer fits. */
function missionDisturbed() {
  if (!mission.open) return;
  const wanted = missionSettings(mission.levels);
  if (WORLD_KEYS.some((k) => worldSettings[k.id] !== (k.id in wanted ? wanted[k.id] : k.value))) closeMission();
}

function drawMission() {
  const m = mission.open;
  drawMissionCards();
  $("mission-play").hidden = !m;
  if (!m) return;
  $("mission-title").textContent = t("mission_" + m.id);
  $("mission-text").textContent = t("mission_text_" + m.id);
  const cost = missionCost(mission.levels), left = MISSION_POINTS - cost;
  $("mission-points").textContent = t("mission_points", { left, all: MISSION_POINTS });
  $("mission-bar").style.width = (100 * left) / MISSION_POINTS + "%";
  [...$("mission-measures").children].forEach((row, i) => {
    const n = mission.levels[i];
    row.querySelectorAll("i").forEach((/** @type {HTMLElement} */ pip, /** @type {number} */ k) => pip.classList.toggle("on", k < n));
    row.querySelector("[data-step='-1']").disabled = n === 0;
    row.querySelector("[data-step='1']").disabled = n === MISSION_LEVELS || n + 1 > left;
    row.querySelector("small").textContent = n === MISSION_LEVELS ? t("mission_full") : t("mission_next", { cost: n + 1 });
  });
  if (!world.run || !world.base) return;
  const now = worldNumbers(world.run, MISSION_YEAR), base = worldNumbers(world.base, MISSION_YEAR);
  $("mission-goals").innerHTML = m.goals
    .map((goal) => {
      const ok = goalReached(goal, now);
      return `<li class="${ok ? "reached" : ""}"><span aria-hidden="true">${ok ? "✓" : "○"}</span> <b>${escapeHtml(goalText(goal))}</b>
        <span>${escapeHtml(t(ok ? "mission_reached" : "mission_open", { now: WORLD_NUMBER_TEXT[goal.number](now[goal.number]) }))}</span></li>`;
    })
    .join("");
  const solved = m.goals.every((goal) => goalReached(goal, now));
  const box = $("mission-result");
  box.hidden = !solved;
  if (!solved) return;
  // What the plan changed beyond its goals, better and worse.
  const others = worldChanges(now, base).filter((c) => !m.goals.some((goal) => goal.number === c.id));
  const list = (/** @type {number} */ good) => others.filter((c) => c.good === good).map((c) => c.text).join(", ") || t("mission_nothing");
  box.textContent = t("mission_done", { points: cost, better: list(1), worse: list(-1), other: list(0) });
  box.textContent += " " + t(cost > m.best ? "mission_cheaper" : "mission_cheapest", { best: m.best });
  if (!mission.shown && recall("mission-" + m.id) !== "1") {
    remember("mission-" + m.id, "1");
    drawMissionCards();
  }
}
