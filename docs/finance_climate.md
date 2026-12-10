# Public debt with climate damage

*German translation: [de/staatsfinanzen_klima.md](de/staatsfinanzen_klima.md)*

A coupled model. The debt model ([finance.md](finance.md)) takes the GDP growth of the growth model. In this
scenario that GDP is **lowered by the damage of the warming** as in [climate_damage.md](climate_damage.md): less
growth makes debt grow faster against GDP. So the loop GDP → CO₂ → warming → GDP now reaches public budgets.

- Scenario: `scenarios/finance_climate.toml` (127 countries, 2025–2050): `climate_damage.toml` plus the model file
  `finance_debt`. "What if" with `damage_coefficient` (the view of the damage), the constants of the debt model
  (`primary_extra`, `rate_extra`, `reaction`), of the growth model and of the CO₂ model.
- Data: `imf_weo_fiscal_2026` and those of [climate_damage.md](climate_damage.md) (profile `open` only).
- Formulas: [formulas/finance_climate.md](formulas/finance_climate.md). Assumptions:
  [assumptions/finance_climate.md](assumptions/finance_climate.md).

```
systemimundi --data data run --scenario scenarios/finance_climate.toml
systemimundi --data data run --scenario scenarios/finance_climate.toml --set modules.stock_flow.economy.constants.damage_coefficient.value=0.007438
```

## How the coupling is made
The debt model reads `economy.gdp_growth`, which here comes from the growth model with climate damage. No line of a
model file is replaced. The model starts in 2025 like the CO₂ model, so the debt and primary balance at the start
are those of 2024 and the effective rate the median of 2015–2024 (in `finance_debt.toml`: 2023 and 2014–2023).

## Countries
The 127 countries of the CO₂ set (177) that are also in the growth model and the debt pack. Left out are 50
countries and territories, among them Korea, Uzbekistan, Belarus, Iraq, Libya, Oman and Zimbabwe; their emissions are
held constant in the rests (test `finance_climate.rs` recalculates them from the packs).

## Results (10 Dec 2026)
| 2050, 127 countries | debt (% of their GDP) | countries above 100 % | GDP (trillion USD) | warming |
|---|---|---|---|---|
| no damage (`damage_coefficient = 0`) | 182.8 | 53 | 282.4 | 2.054 °C |
| **DICE-2023** (file value) | **184.2** | **54** | **279.5** | **2.052 °C** |
| Howard and Sterner (`0.007438`) | 185.8 | 54 | 276.1 | 2.049 °C |
| Howard and Sterner, CO₂ per dollar −3 %/year | 185.2 | 54 | 277.3 | 1.919 °C |
| DICE-2023, no fiscal reaction (`reaction = 0`) | 197.5 | 55 | 279.5 | 2.052 °C |

Debt of all countries together as a share of their GDP.

- **The damage adds 1.4 to 3 points of GDP to the debt by 2050.** Lower growth makes the same deficits weigh more:
  the United States 186 instead of 184 %, Japan 299 instead of 297 %.
- **Budgets matter more than the damage.** Without the reaction of governments to debt the ratio is 13 points
  higher; the damage through growth alone is small against that.
- **Less CO₂ helps budgets a little:** with CO₂ per dollar falling by 3 % a year the warming is 0.13 °C lower and the
  debt 0.6 points lower.

## Limits
- **Only through growth.** Disaster relief, reconstruction, adaptation (dikes, cooling) and lower tax income in a bad
  year do not reach the budget directly; they would likely weigh more than the growth channel.
- **One damage for all countries**, as in [climate_damage.md](climate_damage.md): poor and hot countries, often with
  costly debt, lose more in reality.
- **Rates do not react** to the damage or to higher debt ([finance.md](finance.md)).
