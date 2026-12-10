# Population by age group: formulas

*German translation: [../de/formeln/bevoelkerung_alter.md](../de/formeln/bevoelkerung_alter.md)*

Code: `modules/population/src/ages.rs` (module `population_ages`). Data: pack `un_wpp_2024_ages`
(stocks, deaths and ageing by group) and the series `births` of `un_wpp_2024_population`, both UN World
Population Prospects 2024. Scenario: `scenarios/population_ages.toml`.

The total model ([population.md](population.md)) stays unchanged; this model adds four age groups.

## Groups and balance
Groups `g`: 0–14, 15–49, 50–64, 65+. For every region and year `Y` (stocks at the end of the year,
flows during the year):
```
P_g(Y) = max(0, P_g(Y-1) + I_g(Y) − D_g(Y) − O_g(Y) + M_g(Y))      always in this order

I_0–14  = B                       inflow of the youngest group: births
I_g     = O_(g-1)                 inflow of the other groups: people leaving the group below
O_65+   = 0                       nobody leaves the oldest group by ageing
```
| Symbol | Meaning | Variable | Unit |
|---|---|---|---|
| `P_g` | people of the group | `population_ages.age_0_14`, `…_15_49`, `…_50_64`, `…_65_plus` | people |
| `B` | births | `population_ages.births` | people/year |
| `D_g` | deaths of the group | sum: `population_ages.deaths` | people/year |
| `O_g` | people turning 15, 50 or 65 (leaving the group) | – | people/year |
| `M_g` | net migration of the group | sum: `population_ages.net_migration` | people/year |
| `P` | sum of the groups | `population_ages.total` | people |

## Flows from the UN data
`P_g,UN`, `D_g,UN`, `O_g,UN` from the pack `un_wpp_2024_ages`, `B_UN` from `un_wpp_2024_population`;
`f_B`, `f_D`, `f_M` the factors of the scenario (assumptions `population_ages.*_factor`).
```
s_g(Y)  = P_g(Y-1) / P_g,UN(Y-1)                 (1 if P_g,UN(Y-1) = 0)
B(Y)    = f_B · B_UN(Y) · s_15–49(Y)             births per person aged 15–49 as in the UN data
D_g(Y)  = f_D · D_g,UN(Y) · s_g(Y)               deaths per person of the group as in the UN data
O_g(Y)  = O_g,UN(Y) · s_g(Y)                     the same share of the group turns 15, 50 or 65
M_g(Y)  = f_M · M_g,UN(Y)                        migration in people, not per person
P_g(Y0-1) = P_g,UN(Y0-1)                         start: UN groups at the end of the year before
```
With the option `birth_change = "<variable>"` the births are multiplied by `1 + change` of that
per-country variable of another module in the same year, at least 0 (e.g. `education.birth_change`,
[education.md](education.md)); not set = no change.
With the option `child_death_change = "<variable>"` the deaths of the group 0–14 are multiplied by
`1 + change` of that per-country variable **of the year before**, at least 0 (e.g. `health.child_death_change`,
[health_population.md](../health_population.md)); the year before, because the other model reads births and people
of this model in the same year; in the first year the value is 0. Not set = no change.
With `birth_change_year = "previous"` the births read `birth_change` of the year before as well (0 in the first
year), for scenarios where the other model reads this one in the same year ([education_economy.md](../education_economy.md));
default `"current"`.
With the option `migration_change = "<variable>"` that per-country variable (people per year) **of the year before**
is added to the net migration, shared by the age groups as the people at the start of the year:
`net_migration_g(Y) += change(Y−1) × population_g(Y−1) / population(Y−1)` (e.g. `conflict.migration_change`,
[conflict_population.md](../conflict_population.md)); in the first year the value is 0. Not set = no change.
The UN publishes no migration by age, so it is computed from the balance of the UN numbers:
```
M_g,UN(Y) = P_g,UN(Y) − (P_g,UN(Y-1) + I_g,UN(Y) − D_g,UN(Y) − O_g,UN(Y))
```
It holds migration, rounding and the error of the estimate `O_g,UN` below.

`O_g,UN` (people turning a = 15, 50, 65 during Y) is not published either. It is estimated from single
ages, in `tools/make_wpp_ages_pack.py`:
```
O_UN(a, Y) = people aged a on 1 January of Y+1 + ½ · deaths at age a during Y
```
Everyone aged a on 1 January of Y+1 turned a during Y. About half of the deaths at age a in a year happen
to people who turned a in that year (Lexis approximation), so they are added back.

## Calibrated rates (backtest)
With `calibration_years = k` the model does not follow the UN flows of the simulated years. It learns
fixed rates per person from the k years before the start (`C` = start−k … start−1) and reads **no data
after them** ([../backtest.md](../backtest.md)). For every region and group, with stocks at the start of
each calibration year:
```
b    = Σ_C B_UN / Σ_C P_15–49,UN(Y-1)              births per person aged 15–49
d_g  = Σ_C D_g,UN / Σ_C P_g,UN(Y-1)                deaths per person of the group
a_g  = Σ_C O_g,UN / Σ_C P_g,UN(Y-1)                share turning 15, 50, 65
m_g  = Σ_C M_g,UN / Σ_C P_g,UN(Y-1)                net migration per person of the group
(0 where the sum of the stocks is 0)

B(Y)   = f_B · b · P_15–49(Y-1)
D_g(Y) = f_D · d_g · P_g(Y-1)
O_g(Y) = a_g · P_g(Y-1)
M_g(Y) = f_M · m_g · P_g(Y-1)                      here per person, not in people
```
The balance is the same as above. Sums over years (not means of yearly rates) weight every year by its
population. The UN population of the last year is not known to such a run (`world_end_un` is empty).

### Formulas that change the rates over time
Code: `modules/population/src/trends.rs`. All of them only use data up to the year before the start
(`S` = start year, `Y` = simulated year). What each adds is shown in [../backtest.md](../backtest.md).

**`migration = "people"`** – migrants in people, not per person:
```
M_g(Y) = f_M · (Σ_C M_g,UN) / k                    the mean of the calibration years, every year
```

**`fertility = "transition"`** – children per woman `F` follow a transition curve:
```
F(S-1)   = F_UN(S-1)                                 series `fertility` (UN total fertility rate)
F(Y)     = max(0, F(Y-1) + c(F(Y-1)))
B(Y)     = f_B · q · F(Y) · P_15–49(Y-1)
q        = Σ_C B_UN / Σ_C (F_UN(Y) · P_15–49,UN(Y-1))  births per person aged 15–49 per child per woman
c(level) = median of F(y) − F(y-1) over all countries and years 1951 … S-1 whose F(y-1) lies in the same
           band of 0.5 (0–0.5, 0.5–1, …), counting only countries already in decline: F(y-1) at least
           0.5 below the country's highest F so far; 0 for a band with fewer than 20 cases
```
The curve says how fast children per woman fall at each level, learned from all countries together
(the demographic transition; the idea of Alkema, Raftery et al. 2011, much simplified). It is applied
to every country, also to those whose decline had not started by `S` – as transition theory says
(and as the UN assumed around 1990).

**`mortality = "transition"`** – death rates follow one curve per age group:
```
L_g(S-1) = ln(D_g,UN(S-1) / P_g,UN(S-2))             logarithm of the death rate of the last year
L_g(Y)   = L_g(Y-1) + c_g(L_g(Y-1))
D_g(Y)   = f_D · e^(L_g(Y)) · P_g(Y-1)
c_g(level) = median of L_g(y) − L_g(y-1) over all countries and years 1951 … S-1 in the same band of
             0.25 (starting at −12); 0 for a band with fewer than 20 cases
```
Countries at the same level of mortality improve at similar speed (the idea behind the UN's projection
of life expectancy, Raftery et al. 2013, much simplified). Where a group had no deaths, `L = −∞` and
there are none later either; such years are left out of the curve.

**`mortality = "trend"`** – each country's own trend (kept for comparison):
```
s_g      = min(0, slope of ln(D_g,UN(y) / P_g,UN(y-1)) over the calibration years)   least squares
D_g(Y)   = f_D · d_g · e^(s_g · (Y − mean of the calibration years)) · P_g(Y-1)
```
A death rate never rises by trend: over long periods death rates fall almost everywhere (Oeppen and
Vaupel 2002); rises are mostly crises.

`ln` and `e^x` come from `libm`, the same on every platform (docs/determinism.md).

## Rates of the year
For the historical mode of the web page the model also writes rates per 1000 people (unit
`per1000/year`). The UN divides by the population in the middle of the year; the model has the
population at the start and the end of the year and uses their mean instead:
```
mean(Y)             = (P(Y-1) + P(Y)) / 2
birth_rate(Y)       = 1000 · B(Y) / mean(Y)
death_rate(Y)       = 1000 · D(Y) / mean(Y)                 D = sum of D_g
migration_rate(Y)   = 1000 · M(Y) / mean(Y)                 M = sum of M_g
births_per_15_49(Y) = 1000 · B(Y) / ((P_15–49(Y-1) + P_15–49(Y)) / 2)
```
A rate is 0 where the mean is 0 (no people). Variables `population_ages.birth_rate`, `…death_rate`,
`…migration_rate`, `…births_per_15_49`. The rates only describe the run; nothing in the model reads
them. They differ slightly from the crude rates the UN publishes (mid-year population, which a mean of
two 1 January values only approximates; in years of sudden migration the difference is larger).
`births_per_15_49` counts men and women (no split by sex), so it is about half the UN's general
fertility rate per woman.

## Properties (checked in `modules/population/tests/ages.rs`)
- **All factors 1:** every `s_g` is exactly 1 and all numbers are whole or half numbers below 2^52, so
  the model gives the UN groups **bit for bit** (no tolerance).
- **Hand calculation** with an invented one-region pack: half the births; the next year fewer
  children turn 15.
- **No deaths:** the group 65+ grows by the deaths it no longer has.
- **Never negative:** a group that would fall below 0 is set to 0; the summary counts these cases
  (`clamped_group_region_years`).
- **Rates:** hand calculation of all four rates (bit for bit), and every rate stays a number at the
  limits (no births, emptied group).
- **Calibrated rates:** hand calculation (bit for bit); the same backtest with the data after the
  calibration years removed gives the same numbers, with the tiny pack and with the UN data
  (`backtest_un_data.rs`); invalid `calibration_years` are rejected.

## What the groups add, and their limits
- **Echo:** births follow the group 15–49. Fewer births today mean fewer people of 15–49 in 15 to 35
  years and so fewer births again. The total model cannot show this.
- **Ageing:** with fewer deaths, the group 65+ grows; the share of 65+ and the ratio of 65+ to 15–64
  become visible.
- **Coarse groups:** inside a group everyone counts the same. A smaller group 0–14 sends fewer people
  into 15–49 at once (by the same share), not 15 years later. Single years of age would be more
  precise but make the pack about 25 times larger.
- **Births per person aged 15–49**, not per woman: there is no split by sex.
- **Migration by age** is the remainder of the balance (see above), scaled as a whole by `f_M`.
- **Factors apply to all countries, groups and simulated years equally.**
- With all factors 1 the model reproduces the UN data and adds no knowledge of its own. It answers
  "what follows if", it does not forecast.
