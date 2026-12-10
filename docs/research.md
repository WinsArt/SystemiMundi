# Research and productivity: R&D makes productivity grow, at home and abroad

*German translation: [de/forschung.md](de/forschung.md)*

The ninth coupled model. It asks: **what if countries spent more (or less) on research and development?**
In the growth model ([economy.md](economy.md)) productivity grows as in 2014–2023. That growth already
contains the research of those years. Here a change of the spending on research and development (R&D)
changes the growth of productivity: in the country that spends (its own return) and, because ideas,
products and know-how spread, in all others (spillovers).

- Scenario: `scenarios/economy_research.toml` (140 countries, 2024–2050): the model files
  `models/economy_growth.toml` and `models/research_productivity.toml`. With `rd_factor = 1` (the R&D of
  2014–2023) it gives the numbers of `economy_growth.toml` bit for bit. "What if" with
  `--set modules.stock_flow.economy.constants.rd_factor.value=1.5` (half as much R&D again in every country),
  `rd_return` and `spill_return` (the returns), and all values of the growth model.
- Web page: section "Population", the part "What if? Economy", slider "Research and development"
  ([web.md](web.md)).
- Data: `wdi_research_2026` (World Bank WDI, collected by the UNESCO Institute for Statistics) with the packs of
  the growth model ([data.md](data.md)); profile `open` only.
- Formulas: [formulas/research.md](formulas/research.md). Assumptions:
  [assumptions/research.md](assumptions/research.md).

```
systemimundi --data data run --scenario scenarios/economy_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5
```

## The model
```
extra growth of productivity = rate of return × extra R&D per GDP of the country
                             + spillover return × extra R&D of all countries / GDP of all countries
```
This is the rate-of-return form of the R&D production function (Griliches). Studies of firms and countries
find private rates of return to R&D "more likely to be in the 20% to 30% range" (Hall, Mairesse and Mohnen
2010); the model uses 25 %. The return to society is higher, because others use the ideas too: in a classic
study of innovations the median social return was about 56 % against a private return of about 25 %
(Mansfield et al. 1977, as summarised there). The difference, 30 %, is spread over all countries by their GDP.

The R&D of 2014–2023 per country comes from the World Bank (UNESCO data): the USA spent 3.1 % of GDP, China 2.2 %,
Germany 3.0 %, Korea 4.3 %, Israel 5.2 %, India 0.67 %, Nigeria 0.28 %. For 65 of the 197 countries there is no
value in 2014–2023: 16 get their latest older value, 49 the median of the countries with a similar GDP per
person (0.23 % in the poorest quarter).

## Results (6 Dec 2026)
| 140 countries, 2050 | World GDP 2050 | growth per year 2024–2050 | USA | China | India | Germany | Nigeria |
|---|---|---|---|---|---|---|---|
| R&D as in 2014–2023 (= growth model) | 285 trillion USD | 2.1 % | 108,700 | 57,900 | 19,500 | 66,800 | 7,400 |
| half the R&D everywhere, `rd_factor = 0.5` | 242 | 1.4 % | 87,500 | 47,900 | 17,200 | 54,800 | 6,600 |
| 1.5 × the R&D everywhere, `rd_factor = 1.5` | 338 | 2.7 % | 135,500 | 70,200 | 22,200 | 81,600 | 8,300 |
| twice the R&D everywhere, `rd_factor = 2` | 402 | 3.4 % | 169,300 | 85,400 | 25,400 | 100,000 | 9,300 |

GDP per person in USD of 2021 (PPP). If only the USA doubled its R&D, its GDP in 2050 would be 37 % higher;
every other country would gain about 5 % through the spillovers alone (Germany 4.8 %, China 5.5 %), the world 10 %.
Research pays most where a country already does much of it: a doubling adds the same share of GDP again, and
that share is large in Korea or Germany and small in Nigeria, which gains mostly from the others.

## Limits
- **Constant returns.** The returns of 25 % and 30 % come from the R&D countries did; whether twice as much R&D
  brings twice the gain is not known. Growth theory suggests that ideas get harder to find (Jones 1995):
  the number of researchers has grown many times since the 1950s while productivity growth has not. The
  results for large changes are therefore an upper bound; `spill_return = 0` and a lower `rd_return` show
  the cautious side.
- **R&D costs nothing here.** The extra spending is not taken from consumption or investment; the model
  only counts what it brings.
- **The gain comes at once.** In reality research pays off after years; the model has no delay yet.
- **Spillovers by GDP.** Every country gets the same extra growth from the R&D of the world. In reality
  neighbours, trade partners and countries with enough schooling to use the ideas get more.
- **Productivity of the economy, and CO₂ per dollar only in the coupled scenario.** In
  [research_efficiency.md](research_efficiency.md) the gain also lowers the CO₂ per dollar; the water and harvest
  models still use their fixed rates ([economy.md](economy.md) limits apply too).
- **Guessed R&D for 49 countries** that report none (median of similar countries).
