# GDP, capital, workers and growth accounting by country (Penn World Table 11.0)

| Series | Unit | Meaning |
|---|---|---|
| `gdp_national` | USD2021/year | real GDP at constant 2021 national prices (PWT rgdpna, × 10⁶) |
| `capital` | USD2021 | capital stock at constant 2021 national prices (PWT rnna, × 10⁶) |
| `workers` | people | persons engaged (PWT emp, × 10⁶) |
| `human_capital` | 1 | human capital index from years of schooling and returns to education (PWT hc) |
| `labour_share` | 1 | share of labour compensation in GDP (PWT labsh); empty where PWT gives none |
| `depreciation` | 1/year | average depreciation rate of the capital stock (PWT delta) |
| `capital_share` | 1 | 1 − labour share; for countries without a labour share in every year 1990–2023 the median of the others |
| `capital_output` | year | capital / GDP |
| `investment_rate` | 1 | (capital − (1 − depreciation) × capital of the year before) / GDP of the year before |
| `human_capital_growth` | 1/year | growth of the human capital index from the year before |
| `tfp_growth` | 1/year | growth of total factor productivity from growth accounting (Cobb-Douglas, capital share as weight) |

- **Source:** Penn World Table version 11.0, Groningen Growth and Development Centre, DataverseNL,
  file `pwt110.xlsx`, sheet "Data" (185 countries, 1950–2023, released 10 October 2025).
- **Use:** economy ([../../docs/economy.md](../../docs/economy.md)).
- **Years:** 1990–2023. Published values unchanged except the conversion from millions; derived values with 10
  significant digits.
- **Countries:** `regions.csv` lists the 140 countries with GDP, capital, employment, human capital and
  depreciation in every year 2003–2023 and a World Bank GDP (`wdi_gdp_2026`) and people aged 15–64
  (`un_wpp_2024_ages`) in the same years. 22 of them have no labour share in PWT 11.0 and get the median
  capital share: ARE BGD BLZ BRN COD COG DZA ETH GHA GMB HTI KHM LBR MDG MDV MLI MMR MWI NPL PAK UGA VNM.
- **Growth accounting:** `r = ln(Y_t/Y_t−1) − ā ln(K_t/K_t−1) − (1 − ā)(ln(L_t/L_t−1) + ln(h_t/h_t−1))`,
  `tfp_growth = exp(r) − 1`, `ā` the mean capital share of the two years. Mean of 2014–2023 over the 140
  countries: 10th percentile −1.95 %, median −0.09 %, 90th percentile +1.27 % a year.

## Source and licence
Feenstra, Robert C., Robert Inklaar and Marcel P. Timmer (2015), "The Next Generation of the Penn World
Table", American Economic Review, 105(10), 3150–3182. Penn World Table version 11.0,
https://doi.org/10.34894/FABVLR, retrieved 6 December 2026. CC BY 4.0 (see `LICENSE`). Built with
`tools/make_pwt_pack.py`.
