# Economy and meat: income of the growth model drives meat and feed

*German translation: [de/tierhaltung_wirtschaft.md](de/tierhaltung_wirtschaft.md)*

A coupled model. The meat model ([livestock.md](livestock.md)) lets meat per person follow the GDP per
person, which it carried on along the straight line of 2014–2023. In this scenario **the meat model takes
the GDP per person of the growth model** ([economy.md](economy.md)) of the same year. The feed follows the
meat and is taken from the cereal food as before. One direction only: the food does not change the GDP.

- Scenario: `scenarios/food_livestock_economy.toml` (108 countries, 2024–2050). "What if" with all
  constants of the growth model (`tfp_extra`, `investment_factor`, `skill_factor`), of the meat model
  (`diet_change` …) and the factors of the population model.
- Data: `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`; `fao_meat_2026`, `fao_food_balances_2026`,
  `fao_cereals_2025`, `wdi_gdp_2026` (profile `open` only).
- Formulas: [formulas/livestock_economy.md](formulas/livestock_economy.md). Assumptions:
  [assumptions/livestock_economy.md](assumptions/livestock_economy.md).

```
systemimundi --data data run --scenario scenarios/food_livestock_economy.toml
```

Both models start in 2024, so the growth model runs as in `economy_growth.toml`. The scenario includes
`economy_growth` and `livestock_meat` unchanged and replaces one line of `livestock_meat`: `gdp_per_person`
is `economy.gdp` per person of the population model. The constant `growth_factor` of `livestock_meat` has
no effect here.

## Countries
The 108 countries of `food_livestock.toml` (127) that are also in the growth model (140). Left out are 19,
e.g. Afghanistan, Chad, Guinea, Lebanon, Libya, Oman, Papua New Guinea and small islands. No world value
depends on them (fixed trade, [food_balance.md](food_balance.md)).

## Results (9 Dec 2026)
| 2050, 108 countries | meat | meat per person | cereal feed | cereal food | countries below the need (people) |
|---|---|---|---|---|---|
| straight line of GDP per person (`food_livestock.toml`, same countries) | 393 Mt | 46.4 kg | 1184 Mt | 1736 Mt | 28 (1.36 bn) |
| **growth model** | **402 Mt** | **47.5 kg** | **1209 Mt** | **1712 Mt** | **27 (1.28 bn)** |
| growth model, productivity +0.5 %/year | 425 Mt | 50.2 kg | 1270 Mt | 1651 Mt | 29 (1.33 bn) |
| growth model, productivity −0.5 %/year | 378 Mt | 44.7 kg | 1145 Mt | 1776 Mt | 26 (1.27 bn) |

In sum the two income paths differ little (GDP per person +2.1 % a year with the growth model, +1.8 % on
the straight line). But the growth model moves income to other countries, and with it meat, feed and
hunger:

| 2050 | GDP per person (USD) line → growth model | meat per person (kg) | share of the food need |
|---|---|---|---|
| Mali | 3,387 → 6,192 | 8 → 14 | 72 → 55 % |
| Niger | 2,454 → 4,503 | 14 → 24 | 70 → 56 % |
| Egypt | 27,317 → 38,437 | 37 → 42 | 94 → 88 % |
| Saudi Arabia | 88,847 → 44,700 | 64 → 56 | 93 → 104 % |
| Laos | 14,330 → 8,766 | 42 → 30 | 50 → 69 % |

Poor countries with many young people (Mali, Niger, Togo) grow faster in the growth model, because their
workers grow; there more income first means more meat and feed, taken from the cereal food. Countries whose
productivity fell in 2014–2023 (Saudi Arabia, Angola, Laos) grow more slowly than on their straight line
and keep more cereals for food. Fewer countries fall below the need in sum (27 instead of 28), but not the
same ones.

## Limits
- As [livestock.md](livestock.md): feed follows all meat alike, meat is eaten where it is produced, fixed
  trade, one income curve for all.
- More income does not buy more cereals on the world market here; with fixed trade, feed takes from food.
- The growth model has no catching up of poor countries yet ([economy.md](economy.md)).
