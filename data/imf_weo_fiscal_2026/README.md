# Public finances by country (IMF World Economic Outlook, October 2026)

| Series | Unit | Meaning |
|---|---|---|
| `debt` | % | general government gross debt, % of GDP |
| `primary_balance` | % | balance without interest payments, % of GDP (+ = surplus) |
| `balance` | % | net lending (+) or borrowing (−), % of GDP |
| `revenue`, `spending` | % | general government revenue and total expenditure, % of GDP |
| `real_growth` | % | growth of GDP at constant prices, % a year |
| `interest` | % | net interest paid, % of GDP = `primary_balance` − `balance` (derived) |
| `debt_share` | 1 | `debt` / 100 (derived) |
| `primary_share` | 1/year | `primary_balance` / 100 (derived) |
| `effective_rate` | 1/year | real growth of the debt that the primary balance does not explain (derived) |

- **Source:** International Monetary Fund, World Economic Outlook Database, October 2026 (dataflow
  IMF.RES:WEO), general government ("GG") indicators and real GDP growth.
- **Use:** public finances ([../../docs/finance.md](../../docs/finance.md)).
- **Years:** 2000–2025, values as published. 2025 is partly an estimate of the IMF; the projections after
  2025 are left out.
- **Derived:** with b the debt share, p the primary share and g the real growth (shares),
  `effective_rate` of year t = (b_t + p_t)(1 + g_t) / b_(t−1) − 1. It holds the real interest and every other
  change of the debt: exchange rates on debt in foreign currency, debts the state takes over, arrears.
- **Countries:** `regions.csv` lists the 129 countries of the growth model (pack `pwt_11_0`) with debt
  above 0, a primary balance and real growth in every year 2003–2024. Left out from the growth model:
  Armenia, Brunei, Hong Kong, Iraq, Korea, Macao, Mauritania, Mongolia, Singapore, Togo, Zimbabwe.

## Source and terms
Source: International Monetary Fund, World Economic Outlook Database, October 2026,
https://data.imf.org/en/datasets/IMF.RES:WEO, retrieved 7 December 2026. Materially transformed (see above).
Terms: IMF "Copyright and Usage", section "The Use of IMF Data" (`LICENSE`). Commercial reuse needs the
IMF's permission: profile `open` only. Built with `tools/make_imf_weo_pack.py`.
