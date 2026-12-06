# Forschung und Produktivität (`scenarios/economy_research.toml`): Formeln

*English original: [../../formulas/research.md](../../formulas/research.md)*

Die Formeln unten sind genau die von `models/research_productivity.toml` und die der Hilfsgröße `tfp_growth`,
die `scenarios/economy_research.toml` über die von `models/economy_growth.toml` legt. Der Rest des
Wachstumsmodells: [wirtschaft.md](wirtschaft.md). Ergebnisse und Grenzen: [../forschung.md](../forschung.md).

Für das Land `r` und das Jahr `Y`, mit `ρ(r)` = `rd_reference` des Pakets `wdi_research_2026` (FuE je BIP zum
Start, ein Anteil), `f(r)` = `rd_factor`, `gdp(r, B)` dem BIP des letzten Kalibrierjahres `B` und
`output(r, Y−1)` dem BIP-Index des Vorjahres (1 in `B`):
```
rd_share(r)           = f(r) · ρ(r)                                                     1
rd_extra(r, Y)        = (f(r) − 1) · ρ(r) · gdp(r, B) · output(r, Y−1)                  USD2021PPP/year
gdp_before(r, Y)      = gdp(r, B) · output(r, Y−1)                                       USD2021PPP/year
own_gain(r)           = rd_return · (f(r) − 1) · ρ(r)                                    1/year
spill_gain(Y)         = spill_return · Σ_c rd_extra(c, Y) / Σ_c gdp_before(c, Y)         1/year
research_gain(r, Y)   = own_gain(r) + spill_gain(Y)
tfp_growth(r, Y)      = max(tfp_low, min(tfp_high, tfp_growth̅(r))) + tfp_extra + research_gain(r, Y)
```
Die Summen laufen über alle Länder des Szenarios (`total(...)`, in der Reihenfolge der Regionen). Mit `f = 1`
ist der Gewinn 0 und das Wachstumsmodell unverändert. `tfp_growth` treibt den Produktivitätsindex wie in
[wirtschaft.md](wirtschaft.md): `tfp(r, Y) = tfp(r, Y−1) + tfp_growth(r, Y) · tfp(r, Y−1) · dt`.

## Geprüft
`modules/stock_flow/tests/research.rs`: Mit `rd_factor = 1` ist jeder Wert bitgleich zu `economy_growth.toml`;
mit `rd_factor = 1.5` werden der FuE-Anteil und die Produktivität jedes Landes und Jahres bitgenau
nachgerechnet; verdoppeln nur die USA ihre FuE, gewinnt jedes andere Land weniger als die USA und ohne
Spillover nichts; weniger FuE gibt überall weniger BIP. Terminal und Browser: `crates/wasm/check.mjs` (drei Läufe).
