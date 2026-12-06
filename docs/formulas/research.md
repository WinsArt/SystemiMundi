# Research and productivity (`scenarios/economy_research.toml`): formulas

*German translation: [../de/formeln/forschung.md](../de/formeln/forschung.md)*

The formulas below are exactly those of `models/research_productivity.toml` and of the auxiliary
`tfp_growth` that `scenarios/economy_research.toml` puts over that of `models/economy_growth.toml`. The rest of
the growth model: [economy.md](economy.md). Results and limits: [../research.md](../research.md).

For the country `r` and the year `Y`, with `ρ(r)` = `rd_reference` of the pack `wdi_research_2026` (R&D per GDP
to start from, a share), `f(r)` = `rd_factor`, `gdp(r, B)` the GDP of the last calibration year `B` and
`output(r, Y−1)` the GDP index of the year before (1 in `B`):
```
rd_share(r)           = f(r) · ρ(r)                                                     1
rd_extra(r, Y)        = (f(r) − 1) · ρ(r) · gdp(r, B) · output(r, Y−1)                  USD2021PPP/year
gdp_before(r, Y)      = gdp(r, B) · output(r, Y−1)                                       USD2021PPP/year
own_gain(r)           = rd_return · (f(r) − 1) · ρ(r)                                    1/year
spill_gain(Y)         = spill_return · Σ_c rd_extra(c, Y) / Σ_c gdp_before(c, Y)         1/year
research_gain(r, Y)   = own_gain(r) + spill_gain(Y)
tfp_growth(r, Y)      = max(tfp_low, min(tfp_high, tfp_growth̅(r))) + tfp_extra + research_gain(r, Y)
```
The sums run over all countries of the scenario (`total(...)`, in the order of the regions). With `f = 1` the
gain is 0 and the growth model is unchanged. `tfp_growth` drives the productivity index as in
[economy.md](economy.md): `tfp(r, Y) = tfp(r, Y−1) + tfp_growth(r, Y) · tfp(r, Y−1) · dt`.

## Checked
`modules/stock_flow/tests/research.rs`: with `rd_factor = 1` every value equals `economy_growth.toml` bit for
bit; with `rd_factor = 1.5` the R&D share and the productivity of every country and year are recalculated bit
for bit; if only the USA doubles its R&D, every other country gains less than the USA, and nothing without
spillovers; less R&D gives less GDP everywhere. Terminal and browser: `crates/wasm/check.mjs` (three runs).
