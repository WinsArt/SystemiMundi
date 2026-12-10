# Poverty: extreme poverty and the affordability of a healthy diet

*German translation: [de/armut.md](de/armut.md)*

The eleventh coupled model. It asks: **how many people live on less than $3.00 a day, and how many cannot
afford a healthy diet, when economies grow and incomes become more or less equal?** In 2024, about 720
million of the 7.4 billion people in the 122 countries lived on less than $3.00 a day (the World Bank's line
for extreme poverty, 2021 prices). About 2.5 billion could not afford a healthy diet. Here the incomes of
every country grow with the growth model ([economy.md](economy.md)). How they are spread can be changed, and
so can the price of healthy food.

- Scenario: `scenarios/poverty_economy.toml` (122 countries, 2024–2050): the growth model and the model file
  `models/poverty_income.toml`. Ask "what if" with:
  - `--set modules.stock_flow.poverty.constants.spread_factor.value=0.9`: incomes 10 % less spread, at the
    same average;
  - `--set modules.stock_flow.poverty.constants.food_price_factor.value=1.3`: a healthy diet costs 30 % more
    compared with incomes;
  - `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005`: faster growth;
  - all values of the growth and population models.
- Web page: section "Population", the part "What if? Poverty and a healthy diet" ([web.md](web.md)).
- Data: `wb_pip_2026` (World Bank Poverty and Inequality Platform and Food Prices for Nutrition), with the
  packs of the growth model ([data.md](data.md)). Profile `open` only.
- Formulas: [formulas/poverty.md](formulas/poverty.md). Assumptions:
  [assumptions/poverty.md](assumptions/poverty.md).

```
systemimundi --data data run --scenario scenarios/poverty_economy.toml --set modules.stock_flow.poverty.constants.spread_factor.value=0.9
```

## The model
In every country incomes (or consumption, where the surveys measure that) follow a **log-normal
distribution**: a few people have very much, many have little. Two numbers describe it: the mean income
and the spread. The World Bank publishes the mean and the median for every country and year; the spread
follows from them.

```
mean income       = mean of 2023 × (GDP per person / GDP per person of 2023) ^ passthrough
median income     = mean income × exp(−spread² / 2)
share below line  = normal(ln(line / median income) / spread)
Gini index        = 2 × normal(spread / √2) − 1
```

- **Passthrough.** Not all growth of GDP reaches the households in the surveys. Following the World Bank's
  own method, 70 % of it does where surveys measure consumption and all of it where they measure income.
- **Two lines per country:**
  - **Poverty line.** It gives the published share below $3.00 a day in 2023.
  - **Food line.** Below it a healthy diet is not affordable. It gives the published share who could not
    afford one in 2021 (Food Prices for Nutrition).

  Both stand in for the real shape of the distribution near the bottom. The cost of a healthy diet is a
  median 47 % of the food line. That is close to the rule of the UN reports, which count a diet as
  unaffordable when it costs more than 52 % of income.
- **Sliders:**
  - **Spread factor** multiplies the spread and keeps the mean, so it makes incomes more equal (below 1) or
    less equal.
  - **Food price factor** multiplies the food line.

## Results (6 Dec 2026)
| 122 countries | below $3.00 a day 2050 | share | no healthy diet 2050 | share | Nigeria | DR Congo | Ethiopia | India |
|---|---|---|---|---|---|---|---|---|
| 2024 | 721 million | 9.7 % | 2.52 billion | 33.9 % | 42 % | 83 % | 33 % | 3.6 % |
| file values | 839 million | 9.7 % | 2.13 billion | 24.5 % | 44 % | 75 % | 10 % | 0.2 % |
| more equal, `spread_factor = 0.9` | 744 million | 8.6 % | 1.93 billion | 22.2 % | 40 % | 75 % | 7 % | 0.1 % |
| less equal, `spread_factor = 1.1` | 950 million | 10.9 % | 2.34 billion | 26.9 % | 47 % | 76 % | 13 % | 0.5 % |
| healthy food 30 % dearer, `food_price_factor = 1.3` | 839 million | 9.7 % | 2.91 billion | 33.5 % | 44 % | 75 % | 10 % | 0.2 % |
| healthy food 20 % cheaper, `food_price_factor = 0.8` | 839 million | 9.7 % | 1.61 billion | 18.5 % | 44 % | 75 % | 10 % | 0.2 % |
| faster growth, `tfp_extra = 0.005` | 710 million | 8.2 % | 1.80 billion | 20.7 % | 36 % | 71 % | 6 % | 0.1 % |
| slower growth, `tfp_extra = −0.005` | 987 million | 11.4 % | 2.51 billion | 28.9 % | 52 % | 80 % | 14 % | 0.5 % |

The country columns give the share below $3.00 a day.

**The share stays, but the place changes.** Extreme poverty almost disappears in India and falls fast in
Ethiopia. In Nigeria, DR Congo and other countries where incomes grow slowly while the population grows
fast, it stays high, so the number of poor people there rises. The six countries with the most poor people
hold half of them in 2024 (Nigeria, DR Congo, Pakistan, India, Ethiopia, Tanzania). In 2050 they hold 61 %:
DR Congo, Nigeria, Angola, Mozambique, Tanzania and Uganda.

Comparison with the published values for these countries:

| 2024 | Below $3.00 a day | No healthy diet |
|---|---|---|
| Model | 721 million | 2.52 billion |
| World Bank | 693 million (PIP nowcast) | 2.55 billion (Food Prices for Nutrition) |

The model starts from the lines fitted to 2023 and 2021, so it is close to the published values.

## Limits
- **A smooth distribution.** The log-normal distribution matches the published shares well. For 2023 the
  median error is 0.8 percentage points at $3.00 and 1.5 at $8.30, but the largest is 10 and 13 points.
  The fitted lines make the start right. Their effect in later years is only as good as the shape.
- **Inequality is a choice, not a forecast.** The spread stays as in 2023 unless the slider changes it.
  Nothing in the model makes inequality rise or fall by itself.
- **Real food prices stay as in 2021** unless the slider changes them. The world cereal market
  ([food_market.md](food_market.md)) has no prices yet, so harvests do not move food prices.
- **Feedback to health only through inequality**, in [poverty_health.md](poverty_health.md): a different spread
  moves child mortality and life expectancy. No feedback to births or conflicts, and the cost of a healthy diet
  does not reach health.
- **Countries without data are missing:** among others Sudan, Myanmar, Zimbabwe and Ukraine. In Argentina
  the surveys cover only the cities.
