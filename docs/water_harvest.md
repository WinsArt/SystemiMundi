# Water and harvest: the first coupled model

*German translation: [de/wasser_ernte.md](de/wasser_ernte.md)*

Two models that ran apart now run together and talk through a variable of the `World`
([coupling.md](coupling.md)): the water model shares a country's renewable water by a rule
([water_sectors.md](water_sectors.md)), and the cereal model ([food.md](food.md)) reads every year
how much of its demand the group "Agriculture" got. Where irrigated fields get less water, the yield
of that year falls. It asks: **which rule for sharing water keeps the harvest, and what does that cost
in peace?**

- Web page: section "Harvest" below the comparison of the rules, for a country chosen under "Whose
  water?" ([web.md](web.md)).
- Scenario: `scenarios/water_harvest_egypt.toml`; for another rule `--rule veto`, for other years of
  weather `--seed 2`.
- Formulas: [formulas/water_harvest.md](formulas/water_harvest.md). Assumptions:
  [assumptions/water_harvest.md](assumptions/water_harvest.md).
- Data (all three packs: profile `open` only): `wdi_water_sectors_2026` (groups and water),
  `fao_cereals_2025` (yield trend and area), `fao_land_use_2026` (cropland and land equipped for
  irrigation, new; [data.md](data.md)), and `un_wpp_2024_population` for cereals per person.

## How the two are connected
```
water model   ──  water.supply_ratio, group "Agriculture" (received / demand, this year)  ──▶  cereal model
```
- Yield of the year = trend yield × (1 − ky × irrigated share × water deficit), never below 0.
  Water deficit = 1 − received / demand (0 when agriculture gets all it needs).
- **ky** = 1.0 (range 0.9–1.25), the FAO yield response factor of cereals: a 10 % water deficit over
  the season costs about 10 % of the yield.
- **Irrigated share** = land equipped for irrigation / cropland in 2023 (at most 1): Egypt 97 %,
  Pakistan 64 %, India 45 %. Rain-fed fields do not depend on the shared water.
- A demand of 100 % means today's withdrawal, and the trend yield is what fields gave with it. So the
  coupled model shows what happens to the harvest if a country had to live on its renewable water and
  share it by the rule.
- Only the year itself: a dry year does not lower the trend of later years.

The model file reads one element of a variable with groups: `water = { variable =
"water.supply_ratio", unit = "1", element = "Agriculture" }` ([model_files.md](model_files.md)).

## Results (5 Dec 2026, 100 runs of 2024–2050)
Cereal production as a share of the trend (all 27 years together), and in brackets the worst single
year of all runs. The scenarios for Pakistan and India are the Egypt file with that country's water
values (`systemimundi water-sectors --region PAK`) and `ids = ["PAK"]`.

| Country | Water | Irrigated | Majority | Veto | Lottery | Council |
|---|---|---|---|---|---|---|
| Egypt | 71 | 97 % | 62 % (21 %) | 60 % (26 %) | 70 % (14 %) | 57 % (22 %) |
| Pakistan | 91 | 64 % | 89 % (60 %) | 86 % (55 %) | 90 % (58 %) | 87 % (57 %) |
| India | 150 | 45 % | 99 % (84 %) | 99 % (78 %) | 99 % (82 %) | 99 % (81 %) |

## What this means
- **Peace and harvest pull in different directions.** In Egypt the lottery gives the largest harvest
  – in some years agriculture wins all the water – but no run stays peaceful
  ([water_sectors.md](water_sectors.md)); the council and the veto keep the peace more often and give
  the smallest harvests, because they give the other groups their share first.
- **With only its renewable water, Egypt would lose 30–43 % of its cereals, depending on the rule.**
  Egypt withdraws 141 % of its renewable water today (reused drainage water, groundwater); the model
  shows the size of the gap, not a forecast.
- **Rain softens the blow.** India's water is enough on average, and less than half of its cropland is
  irrigated: even in the worst year the harvest stays above three quarters of the trend.

## Limits
- **One country per run.** The water model has groups, not regions; a scenario couples it with one
  country (`[regions] ids = ["EGY"]`).
- **Irrigated land is not irrigated cereals.** The share of cropland equipped for irrigation stands for
  the share of cereals that needs irrigation water; irrigated fields also give more than rain-fed ones,
  so the real share of the harvest is likely larger.
- **The deficit is spread evenly.** The model lowers the yield of all irrigated cereals by the same
  share; farmers would rather leave some fields dry and water the rest fully.
- **Invented behaviour.** Fluctuation, droughts and the rules are those of the teaching model; the
  yield response is a seasonal average (FAO), not a crop model.
- **Reused water counts twice.** Egypt reuses drainage water from its fields for irrigation; the
  statistics count it as a second withdrawal. Part of the gap between withdrawal and renewable water is
  therefore counting, not overuse, and the model's loss is rather an upper bound: it is the harvest
  without reuse, fossil groundwater and the water the river needs.
- **Old values.** Water withdrawals and irrigation areas are often repeated from older AQUASTAT
  reports ([water_sectors.md](water_sectors.md)).
