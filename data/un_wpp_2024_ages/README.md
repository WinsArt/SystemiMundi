# Population by age group, 1950–2100 (UN WPP 2024)

Four age groups for the 237 units of the region set `countries`: **0–14, 15–49, 50–64, 65 and older**.
Used by the age-group model (`modules/population`, module `population_ages`,
docs/formulas/population_ages.md). All series are columns of `ages.csv`.

| series | unit | meaning |
|---|---|---|
| `population_<group>` | people | people of the group at the end of year Y = on 1 January of Y+1 (1949–2100) |
| `deaths_<group>` | people/year | deaths at the ages of the group during Y (1950–2100) |
| `ageing_15`, `ageing_50`, `ageing_65` | people/year | people who turned 15, 50 or 65 during Y and so moved into the next group (1950–2100) |

- **Why 15–49:** births are scaled to the number of people of the ages at which nearly all children
  are born. The group 15–64 (often used as "working age") is 15–49 plus 50–64.
- **Conversion:** the UN publishes thousands with three decimals; the values here are exact whole
  people (thousands × 1000).
- **People moving into the next group** are not published by the UN. They are estimated from single
  ages: people aged a on 1 January of Y+1 (they all turned a during Y) plus half of the deaths at age a
  during Y (of the deaths at age a in a year, about half happen to people who turned a in that year:
  the usual Lexis approximation). The result is a whole or half number of people.
- **Migration by age** is not published either. The model computes it from the balance of the
  other numbers (docs/formulas/population_ages.md); it also holds rounding and the error of the
  estimate above.
- **Sum of the groups and the total series:** the sums of the single ages can differ from the total
  population in `un_wpp_2024_population` by rounding (a few people).
- **Estimates and projection:** values up to 1 January 2024 are UN estimates, later values the
  medium-variant projection.

## Source and licence
Adapted from: United Nations, Department of Economic and Social Affairs, Population Division (2024).
World Population Prospects 2024, Online Edition. Licence CC BY 3.0 IGO (see `LICENSE`).
Built with `tools/make_wpp_ages_pack.py` from the files below (not kept in the repository).

SHA256_LIST
