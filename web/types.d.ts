// Types for the type check of the page scripts (npm run typecheck in web/, docs/web.md).
// Nothing of this file goes into the page; it only describes what the scripts get:
// the globals the build provides and the JSON the engine returns (crates/wasm/src/lib.rs).
// If the engine's JSON changes, change it here as well: the check then finds every place that
// reads a field that no longer exists.

// ---- Globals provided by web/build.mjs (data.js) and i18n.js ----------------------------------

declare const SCENARIO: string;
declare const REFERENCE: CompareRow[];
declare const POPULATION_SCENARIO: string;
declare const POPULATION_MODEL: string;
declare const POPULATION_AGES: string;
declare const POPULATION_BACKTEST: string;
declare const FOOD_BACKTEST: string;
declare const FOOD_FORECAST: string;
declare const HARVEST_SCENARIO: string;
declare const BALANCE_SCENARIO: string;
declare const MARKET_SCENARIO: string;
declare const STOCKS_SCENARIO: string;
declare const PRICES_SCENARIO: string;
declare const CLIMATE_MARKET_SCENARIO: string;
declare const CLIMATE_SCENARIO: string;
declare const CLIMATE_HARVEST_SCENARIO: string;
declare const CLIMATE_WATER_SCENARIO: string;
declare const CLIMATE_FULL_SCENARIO: string;
declare const CLIMATE_ENERGY_SCENARIO: string;
declare const EDUCATION_SCENARIO: string;
declare const LIVESTOCK_SCENARIO: string;
declare const ECONOMY_SCENARIO: string;
declare const HEALTH_SCENARIO: string;
declare const POVERTY_SCENARIO: string;
declare const CONFLICT_SCENARIO: string;
declare const URBAN_SCENARIO: string;
declare const FINANCE_SCENARIO: string;
declare const SEA_SCENARIO: string;
declare const FOREST_SCENARIO: string;
declare const FISH_SCENARIO: string;
declare const GOVERNANCE_SCENARIO: string;
declare const DISASTER_SCENARIO: string;
declare const COUPLED_SCENARIOS: Record<string, string>;
/** Licence profile of the build: "open" or "commercial" (web/build.mjs). */
declare const PROFILE: string;
/** "site" (engine and packs fetched from the same site) or "offline" (all built in); web/build.mjs. */
declare const BUILD: "site" | "offline";
/** Site: pack id -> file of the site. Offline: pack id -> JSON text of the pack's files {file name: text}. */
declare const PACK_SOURCES: Record<string, string>;
/** Site: the engine's .wasm file. Offline: the engine as base64. */
declare const WASM_SOURCE: string;
/** The 3D globe (web/globe/globe.mjs with three.js). Site: its file. Offline: its text. */
declare const GLOBE_SOURCE: string;
/** Set by that script when the topic "World" has loaded it. */
declare const SystemiGlobe: { createGlobe(box: HTMLElement, shapes: string[][], options: object): any };
/** Site only: the name of the offline file offered for download. */
declare const OFFLINE_FILE: string;
/** Site only: its size in MB (rounded). */
declare const OFFLINE_MB: number;
/** World numbers of the start page, computed by the engine when the page is built (web/build.mjs); a missing
 * entry had no data in this build. */
declare const WORLD: {
  people?: { year: number; value: number; endYear: number; end: number };
  co2?: { year: number; value: number; endYear: number; warming: number };
  sea?: { year: number; value: number; endYear: number };
  displaced?: { year: number; value: number; endYear: number; end: number };
};
/** The packs every topic needs: topic -> pack ids (web/build.mjs). */
declare const TOPIC_PACKS: Record<string, string[]>;
/** The model files of models/ as JSON text: {name: text} (docs/model_files.md). */
declare const MODELS: string;

/** The engine, from wasm-bindgen ("no-modules" target). Every function returns JSON text or throws. */
declare const wasm_bindgen: {
  initSync(options: { module: Uint8Array }): void;
  version(): string;
  load_packs(packs: string): number;
  add_packs(packs: string): number;
  load_models(models: string): number;
  run(scenario: string, overrides: string): string;
  run_loaded(scenario: string, overrides: string): string;
  assumptions(scenario: string, overrides: string): string;
  assumptions_loaded(scenario: string, overrides: string): string;
  compare_water(scenario: string, overrides: string, runs: number): string;
  sweep_water(
    scenario: string,
    overrides: string,
    param: string,
    steps: number,
    runs: number,
    metric: string,
    tie: number,
  ): string;
  data_table_loaded(pack: string, file: string): string;
  historical_states_loaded(): string;
  historical_sums_loaded(year: number, regions: string, values: string): string;
  borders_sums_loaded(year: number, regions: string, values: string): string;
  backtest_loaded(scenario: string, overrides: string): string;
  water_sectors_loaded(region: string, year: number): string;
};

// ---- Engine JSON ---------------------------------------------------------------------------

/** One model number (`assumptions`, and `assumptions` of a backtest). */
interface Assumption {
  id: string;
  value: number;
  unit: string;
  range: [number, number];
  source: string;
  description: string;
}

/** A data pack used by a run (`data` of a run or backtest report). */
interface PackInfo {
  id: string;
  title: string;
  source: string;
  attribution: string;
  license: string;
  commercial: boolean;
  share_alike: boolean;
  retrieved: string;
  notes: string;
}

/** A variable of a run: values per region (`labels`) or one value. */
interface VariableInfo {
  id: string;
  kind: string;
  unit: string;
  description: string;
  labels: string[];
}

interface Frame {
  year: number;
  /** variable id -> one value per label */
  values: Record<string, number[]>;
}

/** Summary of the water module (`summary.water_allocation`). */
interface WaterSummary {
  rule: string;
  peaceful: boolean;
  worst: number;
  lost: number;
  split: unknown[];
}

/** `run` / `run_loaded`: same JSON as `systemimundi run --format json`. */
interface RunReport {
  scenario: string;
  seed: number;
  modules: string[];
  data: PackInfo[];
  record: { variables: VariableInfo[]; frames: Frame[] };
  /** module id -> summary of that module (shape per module). */
  summary: Record<string, any> & { water_allocation?: WaterSummary };
}

/** One rule in `compare_water` (and in REFERENCE). */
interface CompareRow {
  rule: string;
  name: string;
  peace: number;
  worst: number;
  lost: number;
}

/** A ranking: places from first to last; rules on one place are tied. */
type Ranking = string[][];

/** `sweep_water`: same JSON as `systemimundi sweep --format json`. */
interface SweepResult {
  param: string;
  unit: string;
  range: [number, number];
  current: number;
  metric: "peace" | "worst" | "lost";
  tie: number;
  runs: number;
  years: number;
  ranking_at_current: Ranking;
  points: { value: number; rows: CompareRow[]; ranking: Ranking }[];
  flips: { between: [number, number]; before: Ranking; after: Ranking; /** [a, b]: rule a overtakes rule b */
    overtakes: [string, string][] }[];
}

/** `water_sectors_loaded`: groups and water of a real country ("Whose water?", docs/water_sectors.md). */
interface WaterSectors {
  region: string;
  year: number;
  groups: Group[];
  mean: number;
  spread: number;
  /** agriculture, industry, households */
  withdrawal_percent: [number, number, number];
  water_stress_percent: number;
  /** agriculture, industry, services */
  employment_percent: [number, number, number];
  withdrawal_since: number;
  withdrawal_since_or_earlier: boolean;
  water_stress_since: number;
  water_stress_since_or_earlier: boolean;
  withdrawal_old: boolean;
  water_stress_old: boolean;
  old_after_years: number;
  sectors: { region: string; year: number; mean: number; source: string };
  /** the same as TOML overrides of the water scenario */
  overrides: string;
}

/** `data_table_loaded`: a CSV file of a pack. */
interface DataTable {
  header: string[];
  rows: string[][];
}

/** `historical_states_loaded`. */
interface HistoricalStates {
  first_year: number;
  state: {
    id: string;
    name: string;
    from: number;
    to: number;
    members: string[];
    exact: boolean;
    source: string;
    checked: boolean;
    note: string;
  }[];
}

/** One unit of `historical_sums_loaded` or `borders_sums_loaded` for one year. */
interface SumUnit {
  id: string;
  name: string;
  members: string[];
  exact: boolean;
  note: string;
  value: number;
  /** only borders_sums: true for a record of cshapes_2_0 */
  record?: boolean;
  parts?: unknown[];
}

/** `backtest_loaded`: same JSON as `systemimundi backtest --format json`. */
interface BacktestReport {
  scenario: string;
  modules: string[];
  data: PackInfo[];
  assumptions: Assumption[];
  summary: Record<string, any>;
  backtest: {
    observed: string;
    first_year: number;
    last_year: number;
    start_total: number;
    regions_compared: number;
    regions_left_out: string[];
    median_abs_error_percent: number;
    naive_median_abs_error_percent: number;
    better_than_naive: number;
    variable: string;
    unit: string;
    within_5_percent: number;
    within_10_percent: number;
    /** sum over the compared regions per year */
    total: { year: number; observed: number; simulated: number; error_percent: number; naive_error_percent: number }[];
    regions: {
      region: string;
      observed: number;
      simulated: number;
      error_percent: number;
      naive_error_percent: number;
      mean_abs_error_percent: number;
    }[];
  };
}

// ---- Page values ---------------------------------------------------------------------------

/** A group of the water model (scenario file and controls). */
interface Group {
  name: string;
  pop: number;
  need: number;
}

/** A tool of the page for AI agents in the browser (WebMCP draft, web/webmcp.js, docs/webmcp.md). */
interface WebMcpTool {
  name: string;
  description: string;
  inputSchema?: object;
  annotations?: { readOnlyHint?: boolean };
  execute(input: any): Promise<any>;
}

/** WebMCP: document.modelContext in the draft, navigator.modelContext in early Chrome versions. */
interface ModelContext {
  registerTool(tool: WebMcpTool, options?: { signal?: AbortSignal }): unknown;
}
interface Document {
  modelContext?: ModelContext;
}
interface Navigator {
  modelContext?: ModelContext;
}
