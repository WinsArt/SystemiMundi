# Population by country and area, 1950–2100 (UN WPP 2024)

Series `population` (unit `people`) for the 237 units of the region set `countries`.

- **End of year:** the value for year Y is the population on 1 January of Y+1, so it is an
  end-of-year stock like every stock in SystemiMundi (docs/coupling.md).
- **Estimates and projection:** values up to 1 January 2024 are UN estimates; later values are the
  UN's medium-variant projection, not observations.
- **Conversion:** the UN publishes thousands with three decimals; the values here are exact whole
  people (thousands × 1000). No other change.

Flow series (unit `people/year`, during the calendar year, 1950–2100): `births`, `deaths`,
`net_migration` (immigrants minus emigrants) and `adjustment`. The UN's published flows do not add up
exactly to the change of the population, mostly because each is rounded to a thousandth of a thousand;
for 33 of 35 787 country-years the gap is above 100 people (largest: Ukraine 1989, 4 862). The gap is
kept as the series `adjustment`, so that for every country and year

    population(Y) = population(Y-1) + births(Y) - deaths(Y) + net_migration(Y) + adjustment(Y)

holds exactly. The population model (`modules/population`) uses these flows.

Series `fertility` (unit `children/woman`, 1950–2100): the total fertility rate as published (column
`TFR`, up to four decimals, unchanged). The backtest uses it up to 1990 to learn how births fall during
the demographic transition (docs/backtest.md).

Use in a scenario through the `inputs` module:

```toml
[modules.inputs."population.total"]
unit = "people"
pack = "un_wpp_2024_population"
series = "population"
```

## Source and licence
Adapted from: United Nations, Department of Economic and Social Affairs, Population Division (2024).
World Population Prospects 2024, Online Edition. Licence CC BY 3.0 IGO (see `LICENSE`).
Built with `tools/make_wpp_packs.py`.
