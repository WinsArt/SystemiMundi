# Income, poverty and the affordability of a healthy diet by country (World Bank PIP, Food Prices for Nutrition)

| Series | Unit | Meaning |
|---|---|---|
| `mean_income` | USD2021PPP/people/day | mean income or consumption per person per day (PIP) |
| `median_income` | USD2021PPP/people/day | median income or consumption per person per day (PIP) |
| `poverty_3` | % | people living on less than $3.00 a day (PIP) |
| `poverty_8_3` | % | people living on less than $8.30 a day (PIP) |
| `consumption` | 1 | 1 = the survey measures consumption, 0 = income |
| `income_spread` | 1 | spread of a log-normal distribution with this mean and median |
| `healthy_diet_cost` | USD2021PPP/people/day | cost of a healthy diet (Food Prices for Nutrition) |
| `healthy_diet_unaffordable` | % | people who cannot afford a healthy diet (Food Prices for Nutrition) |
| `food_line` | USD2021PPP/people/day | income below which a healthy diet is not affordable (2023 only, derived) |
| `poverty_line_fit` | USD2021PPP/people/day | line that gives the published share below $3.00 a day (2023 only, derived) |

- **Source:** World Bank Poverty and Inequality Platform, release 20260922, 2021 PPP. These are "lineup"
  estimates: one value per country and year, from household surveys moved to the year with national
  accounts growth. Also the World Bank Food Prices for Nutrition DataHub 5.0.
- **Use:** poverty ([../../docs/poverty.md](../../docs/poverty.md)).
- **Years:** PIP 1990–2025, Food Prices for Nutrition 2017–2025. National estimates only, values as
  published, except that PIP shares (0–1) are given in %.
- **Derived:**
  - `income_spread` = √(2 ln(mean / median)), the spread σ of a log-normal distribution with the
    published mean and median.
  - `food_line` (year 2023 only): the income at which the log-normal distribution of 2021 leaves the
    published share of 2021 unable to afford a healthy diet. The cost of a healthy diet is a median 0.47
    of this line, close to the rule of the UN SOFI reports, which take a diet as unaffordable when it costs
    more than 52 % of income.
  - `poverty_line_fit` (year 2023 only): in the same way, the line at which the log-normal distribution
    of 2023 gives the published share below $3.00 a day of 2023. Its median is $3.00, its 10th–90th
    percentile $2.29–12.97. It stands in for the shape of the real distribution near the bottom: in India
    the log-normal distribution would put 10 % below $3.00 instead of the published 4.0 %, so the line is
    $2.36. In rich countries the small published shares come from people who report little or no
    income, so the line is high (USA $12.59).
  - Shares below 0.1 % or above 99.9 % are taken as 0.1 % and 99.9 % for both lines.
- **Countries:** `regions.csv` lists the 122 countries of the growth model (`pwt_11_0`) that have mean,
  median and spread in 2021 and 2023, and an affordability share in 2021. Left out: Argentina (urban
  only), Bahrain, Barbados, Brunei, Hong Kong, Cambodia, Kuwait, Macao, Myanmar, New Zealand, Saudi Arabia,
  Sudan, Singapore, El Salvador, Thailand, Tajikistan, Ukraine, Zimbabwe.
- **Fit of the log-normal distribution** in 2023, against the published shares of the 122 countries
  (`tools/make_wb_pip_pack.py`), in percentage points:

  | Line | Median error | 90th percentile | Largest |
  |---|---|---|---|
  | $3.00 | 0.81 | 5.19 | 10.06 |
  | $8.30 | 1.47 | 4.01 | 13.29 |

## Source and licence
World Bank, Poverty and Inequality Platform and Food Prices for Nutrition, retrieved 6 December 2026,
CC BY 4.0 (see `LICENSE`). Built with `tools/make_wb_pip_pack.py`.
