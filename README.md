# SystemiMundi

*Deutsch: [README.de.md](README.de.md)*

Open, transparent simulation engine for parts of the world – the basis for a learning simulation
(schools, research) and later a turn-based game.

**Status:** version 0.2.0 (30 Dec 2026). The engine, a water teaching model and about 25 coupled
models with real data (34 data packs) and a world model on a 3D globe: population, food and a world market for cereals, climate and
environment, economy and society, conflicts. The web page computes bit for bit like the terminal and
also works offline as one file. Each topic is a first step: what-if calculations, not forecasts. Still to
come: actors that react, and a game ([PLAN.md](PLAN.md), German).

## Quick start
```
cargo test --workspace
cargo run -p systemimundi-cli -- compare
cargo run -p systemimundi-cli -- run --rule veto --format csv
cargo run -p systemimundi-cli -- assumptions
cargo run -p systemimundi-cli -- sweep --param all   # which assumptions change the ranking, see docs/sensitivity.md
cargo run -p systemimundi-cli -- backtest            # population model from 1990 vs what happened, see docs/backtest.md
(cd web && npm ci)       # once: tools for the page
node web/build.mjs        # web site and one offline HTML file, see docs/web.md
```

**Live:** https://systemimundi.wins.software/

**Teaching material:** lesson plan and worksheets in [docs/teaching/](docs/teaching/README.md).

## Layout
| Folder | Content |
|---|---|
| `crates/core` | engine without domain knowledge: randomness, world state, module interface, scheduling, scenarios |
| `crates/cli` | command line tool `systemimundi` |
| `crates/wasm` | WebAssembly binding for the browser |
| `modules/water_allocation` | water allocation model (plugin) |
| `modules/population` | population and age groups with UN data (plugin) |
| `modules/stock_flow` | stock-and-flow models written in the scenario file, without Rust ([docs/model_files.md](docs/model_files.md)) |
| `scenarios/` | scenario files (TOML) |
| `reference/` | JavaScript prototype and target values for the tests |
| `web/` | web page (English) |
| `docs/` | architecture, determinism, formulas, assumptions, [verification](docs/verification.md); German translation in `docs/de/` |

Plan and milestones (German): [PLAN.md](PLAN.md).

## Licence
| Part | Licence |
|---|---|
| Engine, modules, tools | Apache-2.0 |
| Docs, teaching material, scenarios | CC BY 4.0 |
| Data | own licence per data pack ([docs/data.md](docs/data.md)) |

Data packs have their own licences and terms; `commercial = true` is no legal review. Whoever uses
external data checks its terms for their own use and is responsible for that use
([docs/data.md](docs/data.md#licence-profiles)).

Licence of every file: [REUSE.toml](REUSE.toml). Contributing: [CONTRIBUTING.md](CONTRIBUTING.md).
