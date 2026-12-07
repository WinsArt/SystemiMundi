# Public finances: assumptions

*German translation: [../de/annahmen/staatsfinanzen.md](../de/annahmen/staatsfinanzen.md)*

Every number of `models/finance_debt.toml`, `scenarios/finance_debt.toml` and
`scenarios/finance_backtest.toml`, with its source. Formulas: [../formulas/finance.md](../formulas/finance.md).

| Assumption | Value | Source and reason |
|---|---|---|
| debt and primary balance of the year before the first | per country | IMF World Economic Outlook, October 2026: general government gross debt and primary balance, % of GDP |
| effective rate | per country: median of the ten years before the first | derived from the IMF data so that the debt equation holds each year; the median, because single years (a crisis, a devaluation, debt relief) swing it strongly |
| lowest and highest rate (`rate_low`, `rate_high`) | −5 % and +5 % a year | choice: of the 129 countries 8 have a lower median 2014–2023 and 26 a higher (10th percentile −3.1 %, median 2.2 %, 90th percentile 8.8 %); a decade of high inflation, devaluations or bank rescues is not carried on in full. The backtest changes little between ±3 % and ±10 % |
| extra rate (`rate_extra`) | 0 (range −3 to +5 percentage points) | scenario choice |
| change of the primary balance (`primary_extra`) | 0 (range −5 to +5 % of GDP) | scenario choice |
| fiscal reaction (`reaction`) | 0.01 (range 0–0.1) | own estimate from the IMF data of the 129 countries 2004–2023 without the crisis years 2009, 2020 and 2021: slope of the primary balance on the debt of the year before, within each country (0.0105; 0.0065 with the crisis years). The idea is from Bohn (1998) |
| 100 % (`hundred`) | 100 % | definition: a share of 1 is 100 % |
| GDP growth | growth model | `models/economy_growth.toml` ([../economy.md](../economy.md)) |
| countries | 129 | the countries of the growth model with debt above 0, a primary balance and real growth in every year 2003–2024 (left out: Armenia, Brunei, Hong Kong, Iraq, Korea, Macao, Mauritania, Mongolia, Singapore, Togo, Zimbabwe) |

Bohn, H. (1998): The behavior of U.S. public debt and deficits. Quarterly Journal of Economics 113(3), 949–963.
