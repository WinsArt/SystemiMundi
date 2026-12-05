# Water with real data: assumptions

*German translation: [../de/annahmen/wasser_sektoren.md](../de/annahmen/wasser_sektoren.md)*

Withdrawal shares, water stress and employment shares are data of the pack `wdi_water_sectors_2026`
(World Bank WDI: FAO AQUASTAT and ILO; CC BY 4.0, profile `open` only), listed under their source in
every result. Choices made here:

| Choice | Value | Why |
|---|---|---|
| groups | agriculture, industry, households | the three sectors of AQUASTAT's withdrawal statistics |
| head count of a group | share of the people working in its sector; households ↔ services | the only head count by sector in the data; services are the jobs closest to towns and households. Children, pensioners and the unemployed are not counted |
| demands | scaled so that the three shares add up to 100 | the shares of some countries add up to 99–101 % (rounding in the source); countries off by more than 5 points are left out of the region set |
| water | renewable freshwater after environmental flows (100 · 100 / water stress) | SDG 6.4.2 already counts what rivers and wetlands need; withdrawals beyond it are not sustainable |
| `spread` | 0.3 × mean (`SPREAD_SHARE`) | invented, near the example's 25 / 85; no data on year-to-year variability yet |
| ranges | mean 0.5–1.5 × the data value; spread 0–0.6 × the data mean | for the sensitivity analysis: data are old and national averages hide dry years and regions |
| year | 2022 | last year with values for most countries |
| old value | last reported 10 or more years before the year shown (`OLD_AFTER_YEARS`) | only a label for readers, chosen by the owner ("older than about 10 years"); the model does not use it |
| all other values | as in `scenarios/water_reference.toml` | invented ([water.md](water.md)) |
