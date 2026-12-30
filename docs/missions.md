# Three missions

*German translation: [de/missionen.md](de/missionen.md)*

In the topic *World* three missions set goals for 2050. The player spends 15 points on five measures and sees at once
what the world model ([world_model.md](world_model.md)) makes of them. Not a game with rounds, opponents or saved
games: only which missions were solved is kept, in the browser of the user.

## Rules
Points and goals are **rules of the game**, chosen by hand. They are no model values and say nothing about real costs
or about what is politically possible. Only the effects come from the engine.

| Measure | One level | Level 5 | Setting |
|---|---|---|---|
| Education | +0.2 | the fast path SSP1 | `education_path` |
| Toilets and sewers | +0.8 × the spread of 2014–2023 | 5 × | `sanitation_factor` |
| Productive economy | +0.2 % a year | +1 % a year | `tfp_extra` |
| More equal incomes | −5 % spread | −25 % | `spread_factor` |
| Clean energy | −1.5 % CO₂ per dollar a year | −7.5 % a year | `intensity_extra` |

Level n costs n points on top of the level before (1, 3, 6, 10, 15 in all), so a mix is cheaper than one extreme.
All other settings go back to their file values when a mission starts; changing one of them ends the mission.

| Mission | Goals for 2050 (without measures) | Plans that reach them | Cheapest |
|---|---|---|---|
| A cooler planet | warming ≤ 1.90 °C (2.05), poor ≤ 880 m (1,063 m) | 34 of 958 | 11 points |
| Every child counts | child mortality ≤ 17 ‰ (22.7), warming ≤ 2.00 °C (2.05) | 39 of 958 | 10 points |
| Prosperity within limits | income ≥ 37,000 $ (30,178), warming ≤ 1.90 °C, child mortality ≤ 18.5 ‰ | 5 of 958 | 13 points |

All 958 plans within 15 points were run with the engine (30 Dec 2026). `crates/wasm/check.mjs` checks in the CI that
no mission is solved without measures and that the example of each one solves it. After a change of the world model or
its data the counts and the cheapest plans have to be calculated again.

## What it teaches, and what not
- A solved mission shows what else changed, better and worse. *Productive economy* helps with poverty, child deaths and
  debt, but warms the Earth.
- The limits of the world model apply: nothing is said about how a measure is brought about, who pays, or who loses.
- Fewer births are left out as a measure on purpose: they are no lever to be pulled, but follow from education and
  health.
