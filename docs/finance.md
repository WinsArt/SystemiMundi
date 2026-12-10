# Public finances: what the state owes

*German translation: [de/staatsfinanzen.md](de/staatsfinanzen.md)*

The fourteenth coupled model. It asks: **how much will the state owe, as a share of the economy, and what
would keep that share steady?** Public debt decides how much room a country has to pay for adapting to
climate change, for schools or for health. In 2023 the general government of the 129 countries owed 84 % of
their GDP together: 120 % in the USA, 84 % in China, 220 % in Japan, 62 % in Germany, 36 % in Nigeria.

- Scenario: `scenarios/finance_debt.toml` (129 countries, 2024–2050): the population model, the growth model
  ([economy.md](economy.md)) and the model file `models/finance_debt.toml`. Ask "what if" with
  `--set modules.stock_flow.finance.constants.primary_extra.value=0.01` (a primary balance 1 % of GDP
  higher, for example by saving) or `--set modules.stock_flow.finance.constants.rate_extra.value=0.01`
  (interest rates one percentage point higher).
- Backtest: `scenarios/finance_backtest.toml` learns 2004–2013 and simulates 2014–2023
  ([backtest.md](backtest.md)).
- Web page: section "Population", the part "What if? Public debt" ([web.md](web.md)).
- Data: `imf_weo_fiscal_2026` (IMF World Economic Outlook, October 2026) ([data.md](data.md)). Profile
  `open` only: the IMF asks to be contacted for commercial reuse.
- Formulas: [formulas/finance.md](formulas/finance.md). Assumptions:
  [assumptions/finance.md](assumptions/finance.md).

```
systemimundi --data data run --scenario scenarios/finance_debt.toml --set modules.stock_flow.finance.constants.primary_extra.value=0.01
```

## The model
The model follows the debt as a share of GDP (the "debt ratio"), as the IMF does in its debt sustainability
analyses:

```
debt share (end of year) = debt share (start) × (1 + rate) / (1 + GDP growth) − primary balance
primary balance          = that of 2023 + change of the scenario + reaction × (debt share − that of 2023)
```

- **The rate** is the effective real growth rate of the debt: real interest, and every other change of the
  debt that the budget does not show (exchange rates on debt in foreign currency, debts the state takes
  over, arrears). Each country keeps the median of 2014–2023, kept between −5 % and +5 % a year.
- **GDP growth** comes from the growth model. When the economy grows faster than the rate, the debt share
  shrinks by itself.
- **The primary balance** is revenue minus spending without interest (+ = surplus). It starts as in 2023
  and rises by 0.01 for every unit of debt share above that of 2023: 1 % of GDP more surplus for 100 % of
  GDP more debt. This "fiscal reaction" is estimated from the IMF data (Bohn 1998 introduced the idea).
- **The steady balance** is the primary balance that would keep the debt share as it is.

## Results (7 Dec 2026)
Debt in % of GDP; "together" is the debt of all 129 countries in % of their GDP.

| 129 countries | together | above 100 % | USA | China | Japan | Germany | Italy | India | Brazil | Nigeria |
|---|---|---|---|---|---|---|---|---|---|---|
| 2023 (IMF) | 84 % | 17 | 120 | 84 | 220 | 62 | 134 | 85 | 84 | 36 |
| 2050, file values | 183 % | 58 | 182 | 320 | 327 | 100 | 326 | 179 | 233 | 35 |
| no reaction, `reaction = 0` | 197 % | 65 | 190 | 352 | 341 | 105 | 353 | 190 | 254 | 35 |
| stronger reaction, `reaction = 0.05` | 145 % | 50 | 160 | 231 | 289 | 86 | 251 | 146 | 175 | 36 |
| saving, `primary_extra = 0.01` | 158 % | 49 | 162 | 287 | 300 | 76 | 295 | 152 | 198 | 14 |
| dearer debt, `rate_extra = 0.01` | 220 % | 76 | 216 | 381 | 409 | 122 | 400 | 215 | 288 | 43 |

- **With the deficits of 2023 the debt keeps rising.** In 2024 the USA have a primary balance of −4.9 % of
  GDP, while −1.8 % would keep their debt steady; China −5.8 % against +0.1 %, Italy −3.7 % against +1.8 %,
  Germany −1.6 % against 0.0 %.
- **This is a projection without plans to save.** The IMF assumes that governments carry out their plans:
  for 2030 it expects 94 % for these countries together, the model 104 % (USA 141 and 140, Germany 74 and 73,
  Japan 190 and 241, Italy 136 and 176, IMF first).
- **Aging slows the economy** in Europe, Japan and China (growth model), so a growing GDP does less to shrink
  the debt there.

## Backtest (2014–2023)
The model learns 2004–2013 (the debt and primary balance of 2013, the rate of 2004–2013) and simulates
2014–2023 with the GDP of the growth model. The debt of single countries is hard to foresee: in 2023 the
median error is 43.5 % of the debt, while keeping the debt of 2013 gives 32.0 %; 53 of the 129 countries are
closer than keeping the debt. For all countries together the model does better: the sum of the debt shares
is 9.7 % too low, against 25.4 % for keeping the debt. Two reasons for the errors:

- **2013 was a year after a crisis.** Ireland (+362 %), Slovenia, Cyprus and Croatia still had large
  deficits after the euro crisis; the model carries them on, while these countries saved and (Ireland) grew
  fast. Liberia, the United Arab Emirates and Botswana fall to 0 (−100 %): surpluses or a falling rate in
  2004–2013.
- **The pandemic of 2020** raised the debt of almost every country; no model learned from 2004–2013 knows it.

## Limits
- **No plans and no politics.** Governments react to debt more strongly in a crisis, and less before an
  election; the model has one reaction for all countries and years.
- **One rate for all debt.** Rates do not rise when the debt grows, and there is no default or debt relief.
  The rate holds every change of the debt besides the budget, also one-off events of 2014–2023.
- **No feedback to the economy.** Saving does not slow growth, and higher debt does not raise interest rates
  or lower investment.
- **General government gross debt** as the IMF publishes it; assets of the state are not subtracted.
- **Climate** reaches the debt only in [finance_climate.md](finance_climate.md), through the GDP lowered by climate
  damage.
