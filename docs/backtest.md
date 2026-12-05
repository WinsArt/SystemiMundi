# Backtest: how good is a forecast from 1990?

*German translation: [de/rueckwaertstest.md](de/rueckwaertstest.md)*

A model that only replays data proves nothing: with all factors 1 the population models give the UN
numbers exactly, because they read them. The backtest asks a harder question: **if the model had
started at the end of 1990 and knew nothing later, how close would it get to what really happened?**
This is milestone 5 of `PLAN.md` (calibration and test period separate, deviation shown).

## How it works
- **Calibration period:** the `k` years before the start (default 10: 1981–1990). The age-group
  model learns fixed rates per person from them (`calibration_years = k`, formulas in
  [formulas/population_ages.md](formulas/population_ages.md)): births per person aged 15–49, and per
  group deaths, ageing into the next group and net migration per person.
- **Start:** the UN population by age group at the end of 1990.
- **Test period:** 1991–2023 (the last UN estimate). The model computes it with its fixed rates and
  **reads no data after 1990**. A test runs the backtest twice – with all data and with every value
  after 1990 removed from the packs – and requires equal results bit for bit
  (`modules/population/tests/backtest_un_data.rs`).
- **Comparison:** only after the run, the engine reads the observed values (scenario section
  `[backtest]`) and computes for every country and year
  `error = 100 × (simulated − observed) / observed` in percent (`crates/core/src/backtest.rs`).
- **Yardstick:** a naive forecast in which the population stays as it was at the end of 1990. A model
  is only useful where it beats this.

Reported: the error of every country in 2023, the mean absolute error over 1991–2023, the median
over the countries, how many countries are within 5 % and 10 %, in how many the model beats the naive
forecast, and the sum of all countries year by year.

```
systemimundi backtest                                     # scenarios/population_backtest.toml, table
systemimundi backtest --set modules.population_ages.calibration_years=5
systemimundi backtest --format csv                        # one line per country
systemimundi backtest --format json                       # everything, as the web page gets it
```
The web page has the same backtest (section "Backtest"), computed by the same engine code; terminal
and browser give byte-identical JSON (`crates/wasm/check.mjs`).

## Result (UN WPP 2024, all factors 1, 5 Dec 2026)
| Calibration years | World 2023 (model) | Error world | Median error of the countries | Within 5 % / 10 % | Beats naive |
|---|---|---|---|---|---|
| 5 (1986–1990) | 10.31 bn | +26.9 % | 25.4 % | 26 / 49 | 130 of 237 |
| 10 (1981–1990) | 10.45 bn | +28.6 % | 29.1 % | 30 / 54 | 129 of 237 |
| 20 (1971–1990) | 10.57 bn | +30.1 % | 28.7 % | 32 / 56 | 129 of 237 |

UN estimate for 2023: 8.13 bn. Naive forecast (5.37 bn, the end of 1990): −33.9 %, median 35.1 %.

Countries (10 calibration years), error in 2023: Japan 0.0 %, USA +3.3 %, Germany −4.7 %, Nigeria
+5.2 %, Ethiopia +17.1 %, Russia +20.7 %, India +31.9 %, Brazil +39.3 %, China +42.0 %,
Syria +71.4 %. The largest errors are small territories whose migration in the 1980s was large
compared with their size (Saint Martin, Northern Mariana Islands, Sint Maarten): a fixed migration
rate per person compounds over 33 years.

## What this means
- **Fixed rates miss the decline of births.** Since 1990 the number of children per woman fell in
  most countries (China, India, Brazil, Iran, …). A model whose rates never change cannot see this and
  overshoots by almost a third. Countries whose rates changed little (Japan, USA, Germany, Nigeria)
  come out well.
- **The model beats "no change" in about half of the countries** – not enough to call it a forecast.
- **Shorter calibration helps a little** (the latest rates are closer to the later ones), but does not
  solve the problem.
- By the rule in `PLAN.md`, this model is therefore **not yet** more than a story for the time after
  1990. The next step is rates that change over time for documented reasons (e.g. births falling with
  income, education or urbanisation – milestone 6), each with its source, and the same backtest again.

## Limits of the backtest itself
- **The data of 1981–1990 is today's estimate.** WPP 2024 was made with knowledge of later censuses;
  in 1990 the numbers known for the 1980s were different. The backtest therefore checks the model, not
  what a forecaster of 1990 could have done.
- **The observed values 1991–2023 are UN estimates, not counts.** For countries with poor statistics
  they have their own uncertainty.
- **Today's countries throughout.** The Soviet Union, Yugoslavia and others are compared as their
  present-day parts.
- **One variable so far:** population. Other modules get their own `[backtest]` section when they have
  real data.
