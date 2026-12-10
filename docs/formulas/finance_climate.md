# Public debt with climate damage (`scenarios/finance_climate.toml`): formulas

*German translation: [../de/formeln/staatsfinanzen_klima.md](../de/formeln/staatsfinanzen_klima.md)*

No new formula. Results and limits: [../finance_climate.md](../finance_climate.md). Assumptions:
[../assumptions/finance_climate.md](../assumptions/finance_climate.md).

- GDP with climate damage: [climate_damage.md](climate_damage.md) (growth model, `damage_factor` of the warming of
  the year before).
- Debt: [finance.md](finance.md), with `gdp_growth(r, Y)` = `economy.gdp_growth` of the same year:
```
debt_change(r, Y) = debt_level · (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
debt_share(r, Y)  = max(0, debt_level + debt_change · dt)
```
The population model runs first, then the growth model (with the warming of the year before), then the CO₂ model
and the debt model.
