# Backtest: how good is a forecast from 1990?

*German translation: [de/rueckwaertstest.md](de/rueckwaertstest.md)*

A model that only replays data proves nothing: with all factors 1 the population models give the UN
numbers exactly, because they read them. The backtest asks a harder question: **if the model had
started at the end of 1990 and knew nothing later, how close would it get to what really happened?**
This is milestone 5 of `PLAN.md` (calibration and test period separate, deviation shown).

## How it works
- **Learning period:** data up to the end of 1990 only. The age-group model learns rates per person
  from the 10 years 1981–1990 (`calibration_years`) and, for the formulas below, curves from all
  countries 1950–1990. Formulas: [formulas/population_ages.md](formulas/population_ages.md).
- **Start:** the UN population by age group at the end of 1990.
- **Test period:** 1991–2023 (the last UN estimate). The model **reads no data after 1990**. A test
  runs the backtest twice – with all data and with every value after 1990 removed from the packs – and
  requires equal results bit for bit (`modules/population/tests/backtest_un_data.rs`).
- **Comparison:** only after the run, the engine reads the observed values (scenario section
  `[backtest]`) and computes for every country and year
  `error = 100 × (simulated − observed) / observed` in percent (`crates/core/src/backtest.rs`).
- **Yardstick:** a naive forecast in which the population stays as it was at the end of 1990. A model
  is only useful where it beats this.

Reported: the error of every country in 2023, the mean absolute error over the test period, the
median over the countries, how many countries are within 5 % and 10 %, in how many the model beats
the naive forecast, and the sum of all countries year by year.

```
systemimundi backtest                                     # scenarios/population_backtest.toml, table
systemimundi backtest --set 'modules.population_ages.fertility="fixed"'
systemimundi backtest --set start_year=2001 --set years=23
systemimundi backtest --format csv                        # one line per country
systemimundi backtest --format json                       # everything, as the web page gets it
```
The web page has the same backtest (section "Backtest") with a switch for each formula, computed by
the same engine code; terminal and browser give byte-identical JSON (`crates/wasm/check.mjs`).

## The three formulas
All three are learned from data up to 1990 and can be switched on one by one
(`[modules.population_ages]`):

| Setting | Off (simple) | On (the scenario's default) |
|---|---|---|
| `mortality` | `"fixed"`: death rates of 1981–1990 | `"transition"`: death rates fall as they fell in all countries at the same level, 1950–1990 |
| `migration` | `"rate"`: net migration per person of 1981–1990 | `"people"`: the mean number of migrants per year of 1981–1990 |
| `fertility` | `"fixed"`: births per person aged 15–49 of 1981–1990 | `"transition"`: children per woman follow the demographic transition of all countries, 1950–1990 |

A third choice for mortality, `"trend"`, continues each country's own trend of 1981–1990 (see below).

## Result (UN WPP 2024, 10 calibration years, 5 Dec 2026)
UN estimate for 2023: 8.13 bn. Naive forecast: 5.37 bn (−33.9 %), median error of the countries 35.1 %.

| Formulas | World 2023 | Error world | Median of the countries | Within 5 % / 10 % | Beats naive |
|---|---|---|---|---|---|
| none (all rates of 1981–1990) | 10.45 bn | +28.6 % | 29.1 % | 30 / 54 | 129 of 237 |
| migration only | 10.37 bn | +27.6 % | 28.9 % | 23 / 53 | 136 |
| mortality only | 11.50 bn | +41.5 % | 35.9 % | 20 / 41 | 106 |
| fertility only | 7.78 bn | −4.2 % | 18.5 % | 36 / 73 | 174 |
| migration + fertility | 7.72 bn | −5.1 % | 16.3 % | 39 / 74 | 178 |
| mortality + fertility | 8.52 bn | +4.9 % | 15.9 % | 45 / 87 | 167 |
| **all three** | **8.45 bn** | **+4.0 %** | **13.8 %** | **50 / 98** | **176** |
| all three, mortality `"trend"` | 8.37 bn | +3.0 % | 14.2 % | 51 / 88 | 172 |

With all three, the model's world deaths are 91–100 % and its births 102–111 % of the UN numbers over
1991–2023. Calibration years: 5 → +4.6 % (median 13.5 %), 20 → +1.9 % (median 14.7 %).

**Other start years** (same method, everything learned up to the year before the start):

| Start | Test period | All three formulas | No formula | Naive |
|---|---|---|---|---|
| 1981 | 1981–2023 | world −6.0 %, median 22.2 %, 62 within 10 % | +36.8 %, median 34.8 % | median 47.2 % |
| 1991 | 1991–2023 | world +4.0 %, median 13.8 %, 98 within 10 % | +28.6 %, median 29.1 % | median 35.1 % |
| 2001 | 2001–2023 | world +0.8 %, median 9.8 %, 121 within 10 % | +10.2 %, median 12.5 % | median 24.6 % |

Countries in 2023 (start 1991, all three): USA +0.4 %, Germany +0.1 %, Japan −1.3 %, India +2.4 %,
Niger +3.8 %, Pakistan +6.4 %, Ethiopia −7.6 %, Brazil +9.3 %, Russia +13.1 %, Nigeria −16.2 %,
Korea +23.2 %, China +23.4 %, Iran +33.3 %, Eswatini +68.7 %.

## What this means
- **The fall of births is the big thing.** It alone takes the world error from +29 % to −4 %.
  Demographic transition theory, the UN's own assumption around 1990, already said where births go;
  the curve of all countries up to 1990 says how fast.
- **Better mortality alone makes things worse** (+41 %), because with fixed births more survivors only
  mean more people. Together with the fertility curve it is right: deaths are then close to the UN
  numbers instead of being too many and hiding too many births.
- **What no formula of this kind can see:** policies and shocks. China's and Korea's births fell far
  below every curve; Iran's fell about as fast as anywhere ever; HIV raised mortality in southern
  Africa (Eswatini); wars and crises in the calibration years are carried on (Kuwait 1990 −100 %,
  Liberia −93 %). Small territories with large migration remain far off.
- By the rule in `PLAN.md` the model now meets the backtest for the world and most large countries;
  for single countries with shocks it remains a story.

## How we got here – and why that matters
The first fertility curve took every country-year up to 1990. Countries whose decline had not started
yet (Ethiopia, Nigeria, Pakistan) then pulled the curve at high levels to "no change", and births stayed
too high; with that curve, better mortality made the world +14 %. Looking at births and deaths
separately showed this. The curve now only learns from countries already in decline (0.5 children
below their highest level, the usual definition of the onset). This rule comes from the theory, not
from tuning a number, but it was chosen **after** seeing the test result. That is a weak form of
learning from the test period. This is why the result is also shown for start years 1981 and 2001,
which were run only after the method was fixed: the formulas help there just as much. No further
adjustments were made after those runs.

The first mortality formula (`"trend"`: each country's own trend of 1981–1990, falling only, after
Lee and Carter 1992) is kept for comparison. It works about as well in the world total but worse for
single countries: ten years of one country are a short base for 33 years.

## Limits of the backtest itself
- **The data of 1950–1990 is today's estimate.** WPP 2024 was made with knowledge of later censuses;
  in 1990 the numbers known for the 1980s were different. The backtest therefore checks the model, not
  what a forecaster of 1990 could have done.
- **The observed values are UN estimates, not counts.** For countries with poor statistics they have
  their own uncertainty.
- **Today's countries throughout.** The Soviet Union, Yugoslavia and others are compared as their
  present-day parts.
- **Fixed settings, not fitted:** band widths, the minimum number of cases and the onset rule are
  listed in [assumptions/population.md](assumptions/population.md); none was fitted to the test period.
- **Variables so far:** population, cereal production with a model file ([food.md](food.md)), CO₂
  ([climate_co2.md](climate_co2.md)), GDP ([economy.md](economy.md)), the urban share ([urban.md](urban.md)), public debt
  ([finance.md](finance.md)), the forest area ([forest.md](forest.md)), fish ([fishery.md](fishery.md)) and displacements by
  disasters ([disasters.md](disasters.md)). Governance keeps the last score, the same as the yardstick, so it
  has no backtest of its own; its fit is checked out of sample instead ([governance.md](governance.md)). Other modules get their own
  `[backtest]` section when they have real data.
