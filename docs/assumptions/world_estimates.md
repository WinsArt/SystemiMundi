# Estimates for gaps in the world model

*German translation: [../de/annahmen/weltschaetzungen.md](../de/annahmen/weltschaetzungen.md)*

52 of the 159 countries of the [world model](../world_model.md) lack some start values. The pack `data/world_estimates`
fills these gaps. **These are not measured data.** Every value is one line of `values.csv` with its method and what it
was made from; `tools/make_world_estimates_pack.py` calculates all of them.

| Method | Values | How |
|---|---|---|
| `published` | 249 | the same series over fewer or earlier years (at most 15 years back), or another free source: World Bank (water of Ukraine, Israel and Palestine; poverty shares), Penn World Table 11.0 (GDP of Yemen, Taiwan, South Sudan), Maddison Project Database 2023 (GDP of Cuba, North Korea, Venezuela) |
| `similar` | 357 | the median of the 9 complete countries with the closest GDP per person; amounts are compared per person |
| `set` | 35 | set by hand: no cereal harvest in city states (1 t, so that nothing is divided by 0), no irrigated land or land-use emissions where none are published |

Choices:

| Assumption | Value | Reason |
|---|---|---|
| similar countries | 9, by GDP per person only | odd number, so the median is the value of a real country; income explains health, food and poverty best. Climate, history and war are left out, so Afghanistan is compared with countries in Africa |
| Maddison to 2021 dollars | × 1.366 | median of World Bank / Maddison 2022 over the countries with both |
| Penn World Table to World Bank | × 1 | the median ratio of 2022 is 1.03 |
| Venezuela | Maddison, not the Penn World Table | the table gives about $180 per person, a broken exchange rate |
| Eritrea | GDP per person of Ethiopia | no source gives one for these years |
| missing food balances | own harvest plus the net imports per person of similar countries; uses as in these countries | FAO publishes none for Burundi, Somalia and others |

The most values are estimated for Palestine, Somalia, Equatorial Guinea, Eritrea, South Sudan and Singapore: their
results are little more than an example of a country with that income. The engine takes an estimate only where the source has a
gap (`estimates`, [../model_files.md](../model_files.md)), counts them in the summary and stops with an error at
a gap without one. When a source closes a gap, its value is used after the pack is built again.
