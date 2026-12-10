# Public debt with climate damage: assumptions

*German translation: [../de/annahmen/staatsfinanzen_klima.md](../de/annahmen/staatsfinanzen_klima.md)*

Every number of `scenarios/finance_climate.toml` that is not already in [finance.md](finance.md) (debt) or
[climate_damage.md](climate_damage.md) (GDP with damage, CO₂, warming), with its source. Formulas:
[../formulas/finance_climate.md](../formulas/finance_climate.md).

| Assumption | Value | Source and reason |
|---|---|---|
| start | 2025: debt and primary balance of 2024, effective rate the median of 2015–2024 | the CO₂ model needs the start in 2025; the debt pack has 2024 |
| channel of the damage | only through GDP growth | the climate damage of the model is a loss of GDP; direct costs to budgets are not in it |
| countries | 127: those of `gcb_co2_2026` that are also in `pwt_11_0` and `imf_weo_fiscal_2026` | 50 of the 177 CO₂ countries have no growth or debt data |
| emissions outside the 127 | `other_fossil` 3.23 Gt, `land_use_rest` 0.168 Gt, `ch4_rest` 26.9 Mt, `n2o_rest` 0.711 Mt, `fgases_rest` 0.0813 Gt CO₂ eq., `so2_rest` 8.70 Mt per year | the rests of the model files (outside the 177 countries) plus the 50 countries left out, from the packs: CO₂ mean 2015–2024 (1.50 Gt), land use mean of the three models 2020–2024 (0.135 Gt), methane, nitrous oxide and F-gases mean 2019–2023 (19.3 Mt, 0.442 Mt, 48.7 Mt), SO₂ 2023 (3.15 Mt); rounded to three digits and checked by `finance_climate.rs` |
