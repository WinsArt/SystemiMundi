# Economy: GDP from capital, workers, skills and productivity

*German translation: [de/wirtschaft.md](de/wirtschaft.md)*

The eighth coupled model. It asks: **where does the growth of GDP come from, and what if a country invests
more, learns more or becomes more productive?** Until now GDP per person went on along the straight line of
2014–2023 ([climate_co2.md](climate_co2.md)). Here GDP is made by a production function, as in the growth
model of Robert Solow: capital (machines, buildings, roads), workers, the skills of the workers (human
capital from schooling) and how productively they are used together (total factor productivity, TFP).

- Scenario: `scenarios/economy_growth.toml` (140 countries, 2024–2050), model file
  `models/economy_growth.toml`; backtest `scenarios/economy_backtest.toml` (learns 2004–2013, simulates
  2014–2023). "What if" with
  `--set modules.stock_flow.economy.constants.investment_factor.value=1.2` (a fifth more investment),
  `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005` (productivity half a percent a year faster),
  `--set modules.stock_flow.economy.constants.skill_factor.value=0` (schooling stops raising the skills) and
  every value of the population model.
- Web page: section "Population", the part "What if? Economy" with the chosen country ([web.md](web.md)).
- Data: `pwt_11_0` (Penn World Table 11.0), `wdi_gdp_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages`
  ([data.md](data.md)); profile `open` only (World Bank pack).
- Formulas: [formulas/economy.md](formulas/economy.md). Assumptions:
  [assumptions/economy.md](assumptions/economy.md).

```
systemimundi --data data run --scenario scenarios/economy_growth.toml --set modules.stock_flow.economy.constants.investment_factor.value=1.2
systemimundi --data data backtest --scenario scenarios/economy_backtest.toml
```

## The model
```
GDP = productivity × capital^a × (workers × skills)^(1−a)
capital of the year = capital of the year before × (1 − depreciation) + investment rate × GDP of the year before
```
`a` is the share of GDP that goes to capital (one minus the share paid as wages; about 0.4 in most
countries). Every country goes on as in its calibration years 2014–2023, from the Penn World Table 11.0:
it invests the same share of its GDP, its capital wears out at the same rate, the skills per worker grow by
the same share a year, and so does productivity. Productivity is what is left of the growth of GDP after
the growth of capital, workers and skills ("growth accounting"); in 2014–2023 it grew little in most
countries (median of the 140: −0.1 % a year). A country whose productivity grew faster or slower than nine
in ten of the others is held at that line (−1.95 % and +1.27 % a year), so that a crisis or boom decade is
not carried on in full. The workers are the people aged 15–64 of the population model: fewer births or a
higher life expectancy change the economy.

The model writes indexes (1 = 2023) and GDP = the GDP of 2023 of the World Bank × the GDP index; GDP per
person = GDP / people of the population model. For comparison it also writes GDP per person on the
straight line of 2014–2023.

## Backtest (learns 2004–2013, simulates 2014–2023)
The same model, learning only from 2004–2013 (a test removes all economic data after 2013 and gets the same
numbers bit for bit), compared with the GDP the World Bank measured:

| 2023, 140 countries | World GDP | error | median error of the countries | within 5 % / 10 % |
|---|---|---|---|---|
| measured (World Bank) | 163.6 trillion USD | | | |
| growth model | 161.7 | −1.2 % | 10.2 % | 40 / 67 |
| straight line of GDP per person × people | 157.7 | −3.6 % | 11.1 % | |
| naive: GDP stays as in 2013 | 120.6 | −26.3 % | 23.4 % | |

The growth model is closer for the world and the median country; for single countries it is not always
better than the straight line (closer in 60 of 140). The largest errors are countries with a crisis or a
boom after 2013 that their past did not show: Macao (casinos and Covid), Sudan (war), Angola, Qatar,
Iraq, Trinidad and Tobago (oil prices). The bounds of productivity (10th and 90th percentile) were taken
from 2014–2023, the test period; with other bounds (−1 % to 0 % below, +1.27 % to +2 % above) the world
error stays between −1 % and +4 % and the median between 9.7 % and 10.6 %.

## Results (6 Dec 2026)
| 140 countries, 2050 | World GDP 2050 | growth per year 2024–2050 | China | India | USA | Germany | Nigeria |
|---|---|---|---|---|---|---|---|
| GDP per person 2024 (USD) | 168 trillion USD (2024) | | 23,700 | 9,200 | 73,700 | 62,300 | 7,700 |
| straight line of 2014–2023 | 263 | 1.8 % | 48,500 | 16,300 | 101,900 | 73,200 | 7,500 |
| file values | 285 | 2.1 % | 57,900 | 19,500 | 108,700 | 66,800 | 7,400 |
| a fifth more investment, `investment_factor = 1.2` | 318 | 2.5 % | 64,500 | 22,200 | | 70,600 | 8,500 |
| a fifth less investment, `investment_factor = 0.8` | 251 | 1.6 % | 51,100 | 16,800 | | 62,700 | 6,400 |
| productivity +0.5 % a year, `tfp_extra = 0.005` | 341 | 2.7 % | 69,100 | 23,500 | | 78,100 | 8,900 |
| productivity −0.5 % a year, `tfp_extra = −0.005` | 238 | 1.4 % | 48,500 | 16,200 | | 57,100 | 6,200 |
| skills stay as in 2023, `skill_factor = 0` | 249 | 1.5 % | 49,400 | 15,500 | | 65,200 | 6,200 |

Fewer workers slow the economy where the population ages: in 2050 China has a quarter fewer people aged
15–64 than in 2023, Germany 17 % fewer, Japan 26 % fewer; their GDP per person grows less than on the straight
line, Japan's not at all. Where the workers grow (Nigeria ×1.8, India ×1.15) GDP grows, but in Nigeria the
productivity of 2014–2023 fell, so GDP per person falls too. Skills (schooling) carry a large part of the
growth: without their growth the world economy of 2050 would be an eighth smaller.

## Limits
- **Every country goes on as in ten years.** Investment, depreciation, the growth of skills and of
  productivity stay as in 2014–2023 (or 2004–2013 in the backtest); crises, wars, booms and reforms are not
  in it. Productivity is held between the 10th and 90th percentile of the countries.
- **Countries do not catch up.** Poor countries often grow faster because they can copy technology
  ("convergence"); here each country keeps its own productivity growth.
- **The share of people aged 15–64 who work stays as in 2023**; more women working or a later retirement
  are not in it. The skills grow on their own; the education model ([education.md](education.md)) changes
  the births but not yet the skills.
- **No feedback from climate, harvest or prices yet.** Damages from warming are not in it. The GDP of the
  model drives CO₂ ([climate_economy.md](climate_economy.md)), meat ([livestock_economy.md](livestock_economy.md))
  and water withdrawal ([water_economy.md](water_economy.md)) in coupled scenarios, and the education path
  changes its skills ([education_economy.md](education_economy.md)); the other scenarios of
  those models still use the straight line.
- **Two sources.** The growth rates come from the Penn World Table (national prices), the level of GDP
  from the World Bank (PPP); 22 countries without a labour share in the Penn World Table (e.g. Bangladesh,
  Ethiopia, Pakistan, Viet Nam) get the median capital share of the others.
