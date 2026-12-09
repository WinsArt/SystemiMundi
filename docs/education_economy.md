# Education and economy: schooling changes births and the skills of workers

*German translation: [de/bildung_wirtschaft.md](de/bildung_wirtschaft.md)*

A coupled model. The education model ([education.md](education.md)) lets a faster (SSP1) or stalled (SSP3)
spread of schooling change the births. Now **the same path also changes the human capital per worker** of the
growth model ([economy.md](economy.md)): people with more years of school produce more. So schooling acts on
GDP in two ways: more skilled workers at once, and fewer children, which means fewer people to share the GDP
now and fewer workers later.

- Scenario: `scenarios/education_economy.toml` (140 countries, 2024–2050). "What if" with `education_path`
  (−1 stalled, 0 middle, 1 faster) and `causal_share` of the education model, the constants of the growth
  model and the factors of the population model.
- Data: `wic_education_2023` (new series: years of schooling and human capital of the people aged 15–64),
  `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (profile `open` only).
- Formulas: [formulas/education_economy.md](formulas/education_economy.md). Assumptions:
  [assumptions/education_economy.md](assumptions/education_economy.md).

```
systemimundi --data data run --scenario scenarios/education_economy.toml --set modules.stock_flow.education.constants.education_path.value=1
```

## From schooling to human capital
The Penn World Table builds its human capital index from the mean years of schooling, with a return that
falls with the years: every year of school raises the index by 13.4 % for the first four years, by 10.1 %
for the next four and by 6.8 % after eight (Feenstra, Inklaar and Timmer 2015, after Caselli 2005). The
growth model carries on the rise of this index of 2014–2023, roughly the middle path.

The Wittgenstein Centre gives the people of every country by age and six levels of education for the three
paths. From these the pack now holds the mean years of schooling of the people aged 15–64 (durations 0, 3, 6,
9, 12 and 15 years for the levels) and the index of the Penn World Table for it. The scenario multiplies the
skills of the growth model by the ratio of the index of the chosen path to that of the middle path. On the
middle path the ratio is exactly 1, and GDP and population are those of `economy_growth.toml` bit for bit
(test `education_economy.rs`). As for the births, the paths only part five years after 2020, so nothing
changes before 2026.

| mean years of schooling, ages 15–64 | 2025 (SSP1 / SSP2 / SSP3) | 2050 |
|---|---|---|
| Germany | 12.5 / 12.4 / 12.4 | 13.1 / 12.9 / 12.5 |
| India | 8.6 / 8.3 / 8.2 | 11.7 / 11.0 / 10.0 |
| Nigeria | 8.2 / 7.6 / 7.5 | 10.7 / 9.4 / 8.3 |
| Niger | 4.0 / 2.7 / 2.6 | 8.3 / 5.5 / 3.5 |

**A check of the source.** The Wittgenstein Centre also publishes a file "mean years of schooling"
(`MYS_AG_SSPs_V15.csv`). Its values do not fit its unit (Germany about 1.0, Niger 0.1–0.8, for the world 0.8
to 1.3), so it is not used; the years are calculated from the population by education level, the same file
the education pack was already built from. Rebuilding the pack from the downloaded files gives the old columns
unchanged.

## The births one year later
The growth model needs the workers of the year from the population model, and the population model the
births change of the education model. Since all model files of a scenario run as one module, reading both in
the same year would be a loop. The population model therefore reads the births change of the year before
(`birth_change_year = "previous"`); `education_population.toml` keeps reading the same year.

## Results (9 Dec 2026)
| 2050, 140 countries | GDP (trillion USD 2021 PPP) | GDP per person | people | aged 15–64 |
|---|---|---|---|---|
| stalled schooling (SSP3, `education_path = -1`) | 277.8 | 30,308 | 9.167 bn | 5.782 bn |
| **middle path (= `economy_growth.toml`)** | **284.9** | **31,227** | **9.122 bn** | **5.768 bn** |
| faster schooling (SSP1, `education_path = 1`) | 289.5 | 31,995 | 9.049 bn | 5.740 bn |
| faster schooling, births unchanged (`causal_share = 0`) | 289.8 | 31,773 | – | – |

- Faster schooling raises GDP per person in 2050 by 2.5 %: 1.7 points from more skilled workers, the rest
  from fewer people. Stalled schooling lowers it by 2.9 %.
- The effect is largest where schooling is lowest: Niger 4,503 → 5,590 dollars per person (+24 %), Ethiopia
  5,921 → 7,322 (+24 %), Nigeria 7,407 → 7,809 (+5 %). Germany changes by less than 1 %.
- Fewer births give slightly *less* GDP in 2050 (289.5 instead of 289.8 trillion): the children not born
  since 2026 would have been the first workers by then. Per person it is more.

## Limits
- Only the years of schooling count, not what is learned (test scores differ widely between countries with
  the same years).
- The returns per year are averages over countries (Psacharopoulos 1994, as used by the Penn World Table).
- Durations per level are the same for all countries; only the ratio between paths is used, so errors in the
  durations largely cancel.
- Education does not raise productivity (TFP) beyond the skills; research ([research.md](research.md)) is a
  separate coupling.
- Schooling costs nothing here (no teachers, no years out of work).
