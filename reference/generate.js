// Regenerates the golden reference data from the JavaScript prototype (engine.js).
//
//   node reference/generate.js           writes reference/referenz.json and reference/cases/*.json
//   node reference/generate.js --check   writes nothing, fails if any file would change
//
// referenz.json is the acceptance criterion of milestone 1 and must stay byte-identical.
// The files in cases/ extend coverage (raw RNG output, more seeds, edge-case parameters).
"use strict";
const fs = require("fs");
const path = require("path");
const Sim = require("./engine.js");

const DIR = __dirname;
const DEFAULTS = { mean: 85, spread: 25, drought: 15, years: 30, vetoAt: 75, vetoLoss: 20, base: 50, councilLoss: 3, voice: 5, splitAt: 55 };
const RULE_KEYS = Object.keys(Sim.RULES);

// Same algorithm as rng() inside engine.js (not exported there), used to dump raw sequences.
function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = a + 0x6D2B79F5 | 0;
    let t = Math.imul(a ^ a >>> 15, 1 | a);
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
    return ((t ^ t >>> 14) >>> 0) / 4294967296;
  };
}

function allRules(params, seed) {
  return RULE_KEYS.map(rule => ({ rule, ...Sim.run(rule, seed, params) }));
}

function files() {
  const out = {};
  out["referenz.json"] = JSON.stringify({
    params: DEFAULTS,
    groups: Sim.GROUPS,
    compare500: Sim.compare(DEFAULTS, 500),
    seed1: allRules(DEFAULTS, 1),
  }, null, 1);

  const rngSeeds = [0, 1, 2, 13, 7919 + 13, 500 * 7919 + 13, 4294967295, 4294967296, 1e9 * 7919 + 13];
  out["cases/rng.json"] = JSON.stringify(rngSeeds.map(seed => {
    const r = mulberry32(seed);
    return { seed, values: Array.from({ length: 20 }, () => r()) };
  }), null, 1);

  out["cases/seeds.json"] = JSON.stringify([2, 3, 4, 5, 1000000].map(seed => ({
    seed, params: DEFAULTS, runs: allRules(DEFAULTS, seed),
  })), null, 1);

  const edge = [
    ["no_drought", { drought: 0 }],
    ["always_drought", { drought: 100 }],
    ["no_spread", { spread: 0 }],
    ["no_water", { mean: 0, spread: 0 }],
    ["one_year", { years: 1 }],
    ["slider_max", { mean: 130, spread: 50, drought: 60, years: 100, vetoAt: 100, vetoLoss: 60, base: 100, councilLoss: 25, voice: 20, splitAt: 80 }],
    ["slider_min", { mean: 50, spread: 0, drought: 0, years: 10, vetoAt: 0, vetoLoss: 0, base: 0, councilLoss: 0, voice: 0, splitAt: 20 }],
  ];
  out["cases/edge.json"] = JSON.stringify(edge.map(([name, change]) => {
    const params = { ...DEFAULTS, ...change };
    return { name, params, compare20: Sim.compare(params, 20), seed7: allRules(params, 7) };
  }), null, 1);
  return out;
}

const check = process.argv.includes("--check");
let changed = 0;
for (const [name, text] of Object.entries(files())) {
  const file = path.join(DIR, name);
  const old = fs.existsSync(file) ? fs.readFileSync(file, "utf8") : null;
  if (old === text) continue;
  changed++;
  console.log((check ? "differs: " : "writing: ") + name);
  if (!check) {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, text);
  }
}
if (check && changed) process.exit(1);
console.log(changed ? `${changed} file(s) ${check ? "differ" : "written"}` : "all reference files up to date");
