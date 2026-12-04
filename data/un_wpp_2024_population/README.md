# Population by country and area, 1950–2100 (UN WPP 2024)

Series `population` (unit `people`) for the 237 units of the region set `countries`.

- **End of year:** the value for year Y is the population on 1 January of Y+1, so it is an
  end-of-year stock like every stock in SystemiMundi (docs/coupling.md).
- **Estimates and projection:** values up to 1 January 2024 are UN estimates; later values are the
  UN's medium-variant projection, not observations.
- **Conversion:** the UN publishes thousands with three decimals; the values here are exact whole
  people (thousands × 1000). No other change.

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
