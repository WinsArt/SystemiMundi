# Determinism

*German translation: [de/determinismus.md](de/determinismus.md)*

**Promise:** same seed + same scenario = bit-identical results – on Windows, Linux, macOS and in the
browser (WebAssembly).

## Why this is not automatic
Floating-point numbers (f64) follow IEEE 754; `+ - * /` and `sqrt` give the same result everywhere.
Differences come from:

| Cause | Rule |
|---|---|
| Fused multiply-add (`a*b+c` in one step) rounds differently | no `mul_add`; Rust never fuses on its own |
| `exp`, `ln`, `powf`, `sin` ... use the system math library | only through the `libm` crate |
| Summation order changes rounding | `num::sum` (left to right); no parallel sums |
| `HashMap` iterates in random order | `BTreeMap` or `Vec` |
| `f64::min/max` ignore NaN, JavaScript does not | `num::js_min/js_max` |
| Time, threads, environment variables | never in the calculation path |
| Formulas in model files | the same rules: left to right as written, `js_min/js_max`, `libm` ([model_files.md](model_files.md)) |
| JSON numbers are read imprecisely | `serde_json` with `float_roundtrip` |

## Randomness
- Generator: Mulberry32 (`core::rng`), 32-bit integer arithmetic only.
- New modules get their randomness via `ctx.rng_stream("name")`. Each stream depends only on the
  scenario seed and the name – a new module does not change the random numbers of the others.
- The water module uses the prototype's seeding (weather: `seed`, lottery: `seed*7919+13`) so that it
  matches `reference/referenz.json`.
- `stream_seed` is frozen (test `stream_seed_is_frozen`). Changing it breaks all results.

## Verification
- Golden tests compare every f64 by bit pattern with the target values from `reference/`. They prove
  equality with the prototype, not correctness; independent checks: [verification.md](verification.md).
- Tests run in debug and release (optimisations must not change anything).
- WebAssembly: `crates/wasm/check.mjs` compares the browser build character by character with the
  command line tool and bit by bit with `reference/referenz.json` (details: [web.md](web.md)).
