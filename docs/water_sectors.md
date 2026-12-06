# Water with real data: the sectors of a country

*German translation: [de/wasser_sektoren.md](de/wasser_sektoren.md)*

The water model ([formulas/water.md](formulas/water.md)) is a teaching model: invented groups share
an invented river. Here its groups and its water come from data of a real country; everything else
(year-to-year fluctuation, droughts, the rules and how groups react) stays invented. It asks: **with
the water a country has and the way it uses it, which rules keep the peace?**

- Data: pack `wdi_water_sectors_2026` (World Bank World Development Indicators: water withdrawal by
  sector and water stress from FAO AQUASTAT, employment by sector from the ILO; 166 countries, values of
  2022, often repeated from an older report (see Limits); [data.md](data.md)). Licence CC BY 4.0; **profile `open` only** for now (owner's decision of 6 Dec 2026; terms
  of FAO and World Bank read on 6 Dec 2026: [data.md](data.md)).
- Formulas: [formulas/water_sectors.md](formulas/water_sectors.md). Assumptions:
  [assumptions/water_sectors.md](assumptions/water_sectors.md).
- Example scenario: `scenarios/water_sectors_egypt.toml`. Web page: "Whose water?" ([web.md](web.md)).

## From data to the model
```
systemimundi water-sectors --region EGY              values as JSON
systemimundi water-sectors --region EGY --overrides  the same as TOML for a scenario
```

| Water model | From the data (country, 2022) |
|---|---|
| groups | Agriculture, Industry, Households |
| demand (`need`) of a group | its share of the freshwater withdrawal, scaled so that the three add up to 100 |
| head count (`pop`) of a group | share of the people working in agriculture, industry or services (services stand for the households) |
| mean water (`mean`) | 100 × 100 / water stress: the renewable freshwater after environmental flows, in units of the country's withdrawal (= 100) |
| fluctuation (`spread`) | 0.3 × mean (invented) |

Water stress is SDG indicator 6.4.2: the withdrawal as a percentage of the renewable freshwater minus
what rivers and wetlands need. Above 100 % a country withdraws more than that; the rest comes from
groundwater that does not refill, desalination or the water the rivers need. The model only knows the
renewable water, so it shows what would happen if a country had to live on it.

## Results (5 Dec 2026, 500 runs of 30 years, other values as in the example)
Share of runs without any wish to split off, and in brackets the supply of the worst-off group
(`systemimundi compare`, [formulas/water.md](formulas/water.md)).

| Country | Water stress | Last reported (shares / stress) | Water | Demand agri. / ind. / households | Working agri. / ind. / services | Majority | Veto | Lottery | Council |
|---|---|---|---|---|---|---|---|---|---|
| Egypt | 141 % | 2017 / 2017 | 71 | 79 / 7 / 14 | 19 / 29 / 52 | 50 (62) | 64 (59) | 0 (20) | 49 (56) |
| Pakistan | 110 % | 2008 / 2022 | 91 | 94 / 1 / 5 | 37 / 25 / 38 | 0 (30) | 100 (79) | 12 (49) | 100 (80) |
| India | 66 % | 2010 / 2010 | 150 | 90 / 2 / 7 | 43 / 26 / 31 | 96 (90) | 100 (98) | 99 (93) | 100 (98) |
| Spain | 43 % | 2020 / 2020 | 231 | 65 / 19 / 16 | 4 / 20 / 76 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| China | 42 % | 2020 / 2020 | 241 | 62 / 18 / 20 | 24 / 31 / 45 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| Germany | 35 % | 2019 / 2019 | 283 | 4 / 54 / 42 | 1 / 27 / 72 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| USA | 28 % | 2015 / 2015 | 355 | 40 / 47 / 13 | 2 / 19 / 79 | 100 (100) | 100 (100) | 100 (100) | 100 (100) |
| Saudi Arabia | 974 % | 2018 / 2018 | 10 | 82 / 5 / 13 | 3 / 17 / 80 | 0 (0) | 0 (8) | 0 (0) | 0 (5) |

## What this means
- **Where water is short, the rule matters.** In Pakistan the farmers use 94 % of the water but are
  only 37 % of the working people: under "majority" the others serve themselves first and agriculture
  wants to split off in every run; veto and council keep the peace. In Egypt no rule keeps the peace
  in more than two of three runs.
- **For most countries the national water is plenty.** 110 of the 166 countries withdraw less than a
  quarter of their renewable water. The national average hides dry regions and dry seasons: Spain and
  China have very dry river basins, but as a whole they have twice their withdrawal.
- **Saudi Arabia lives on water that does not renew** (fossil groundwater, desalination); with
  renewable water only, nothing works. The model cannot show that this water is being used up.

## Limits
- **Whole countries, whole years.** No river basins, no seasons, no upstream and downstream.
- **Employment is not head count.** The model's "head count" decides majorities and the council's
  share; working people are a stand-in for how many people depend on a sector, and households stand
  for everyone in services. Children, pensioners and the unemployed are not counted.
- **Old values.** AQUASTAT reports withdrawals only every few years; the World Bank repeats the last
  value in between ([data.md](data.md)). Of the 166 countries, 51 reported their withdrawal shares in
  2022, 60 between 2010 and 2021 and 55 before 2010 (for 17 the same values go back to the first year the
  pack has for the country, so they may be older still). `water-sectors` and the web page show the year: `withdrawal_since` and
  `water_stress_since` are the first year of the run of unchanged values that ends in the year asked
  for (`*_or_earlier`: the run reaches the start of the data). Pakistan combines withdrawal shares of
  2008 with water stress of 2022. A country that reports exactly the same value twice looks older
  than it is. Values reported 10 or more years before the year shown are flagged as old
  (`withdrawal_old`, `water_stress_old`; on the page in red): 66 countries for the withdrawal shares,
  69 for the water stress, 71 for at least one of them.
- **No falling groundwater.** The model knows only renewable water. Where groundwater is pumped faster
  than it refills, the stock shrinks year by year; satellite measurements of gravity (GRACE) show large
  losses, for example in northern India, Pakistan and Iran (Rodell et al. 2018, *Nature* 557, 651–659).
  The page says so for every country.
- **Invented behaviour.** Fluctuation, droughts, the veto threshold, the cost of the council and how
  satisfaction reacts are the teaching model's invented values. The results show how rules work under
  a country's water situation, not what will happen there.
