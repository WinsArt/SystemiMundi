# Population: formulas

*German translation: [../de/formeln/bevoelkerung.md](../de/formeln/bevoelkerung.md)*

Code: `modules/population/src/lib.rs`. Data: pack `un_wpp_2024_population` (UN World Population
Prospects 2024, see `data/un_wpp_2024_population/README.md`). Scenario: `scenarios/population_model.toml`.

## Stock and flows
For every region `r` and year `Y` (stocks at the end of the year, flows during the year):
```
P(Y) = max(0, P(Y-1) + B(Y) − D(Y) + M(Y) + A(Y))        always in this order
```
| Symbol | Variable | Unit |
|---|---|---|
| `P` | `population.total` | people |
| `B` | `population.births` | people/year |
| `D` | `population.deaths` | people/year |
| `M` | `population.net_migration` | people/year |
| `A` | `population.adjustment` | people/year |

## Flows from the UN data
`P_UN`, `B_UN`, `D_UN`, `M_UN`, `A_UN` are the series of the pack; `f_B`, `f_D`, `f_M` the factors of
the scenario (assumptions `population.*_factor`).
```
scale(Y) = P(Y-1) / P_UN(Y-1)            (1 if P_UN(Y-1) = 0)
B(Y)     = f_B · B_UN(Y) · scale(Y)      births per person as in the UN data, times f_B
D(Y)     = f_D · D_UN(Y) · scale(Y)      deaths per person as in the UN data, times f_D
M(Y)     = f_M · M_UN(Y)                 migration in people, not per person
A(Y)     = A_UN(Y)                       the UN's rounding gap, unchanged
P(Y0-1)  = P_UN(Y0-1)                    start: UN population at the end of the year before
```
`A_UN = (P_UN(Y) − P_UN(Y-1)) − B_UN + D_UN − M_UN`: the published flows do not add up exactly to
the change of the population (rounding). With `A` the balance closes for every country and year.

## Properties (checked in `modules/population/tests/population.rs`)
- **All factors 1:** `scale` is exactly 1, all numbers are whole and below 2^53, so the model gives
  the UN population **bit for bit** (test without tolerance).
- **Balance:** `P(Y) = P(Y-1) + B − D + M + A` holds exactly every year, for any factors.
- **Hand calculation** with an invented one-region pack.
- **Never negative:** a population that would fall below 0 is set to 0; the summary counts these
  region-years (`clamped_region_years`).

## Limits
- **No age groups.** Births and deaths are "per person", not per woman of child-bearing age or per
  age group. Fewer births today do not lead to fewer mothers in 25 years, and an ageing population
  does not raise the death rate. The model answers "what if births per person were 20 % lower than
  in the UN projection", not "what if women had fewer children".
- **Factors apply to all countries and all simulated years equally.**
- **Migration is not balanced between countries:** changing `f_M` changes each country's net
  migration, but the world total of migration need not stay 0.
- With all factors 1 the model reproduces the UN data; it adds no knowledge of its own. Its use is
  "what follows if" – a comparison, not a forecast.
