# Education of young women and children per woman by country (Wittgenstein Centre 2023, V15)

| Series | Unit | Meaning |
|---|---|---|
| `women_upper_secondary_ssp1`, `…_ssp2`, `…_ssp3` | % | share of the women aged 20–39 with upper secondary or post-secondary education |
| `fertility_index_ssp1`, `…_ssp2`, `…_ssp3` | children/woman | children per woman if every education level kept its births per woman of SSP2 in 2020–2025 |
| `upper_secondary_gap_ssp1`, `…_ssp3` | % | SSP1 or SSP3 minus SSP2 of the share above, five years earlier (0 up to 2025) |
| `fertility_gap_ssp1`, `…_ssp3` | children/woman | SSP1 or SSP3 minus SSP2 of the index, five years earlier (0 up to 2025) |
| `schooling_ssp1`, `…_ssp2`, `…_ssp3` | year | mean years of schooling of the people aged 15–64 (both sexes), with durations of 0, 3, 6, 9, 12 and 15 years for the six levels |
| `human_capital_ssp1`, `…_ssp2`, `…_ssp3` | 1 | human capital index of the Penn World Table for that schooling: exp(φ), φ rising by 0.134 per year for the first 4 years, 0.101 for the next 4, 0.068 after (Feenstra, Inklaar and Timmer 2015, after Caselli 2005) |
| `human_capital_gap_ssp1`, `…_ssp3` | 1 | ln of the index of SSP1 or SSP3 minus ln of SSP2, five years earlier (0 up to 2025) |

- **Source:** Wittgenstein Centre for Demography and Global Human Capital, Population and Human Capital
  Projections 2023, version V15 (KC et al. 2024), Zenodo: population by country, year, sex, five-year age
  group and six education levels (no education, some primary, primary, lower secondary, upper secondary,
  post-secondary) for 2020–2100, and the births per 1000 women by age and education level.
- **Scenarios:** SSP2 "middle of the road" (schooling keeps spreading as it did), SSP1 "rapid development"
  (faster), SSP3 "stalled development" (the share of children going to school stays as it is).
- **Use:** education and population ([../../docs/education.md](../../docs/education.md)).
- **Index:** `5 × Σ age Σ level share of the level among the women of that age × births per woman of SSP2 in
  2020–2025`. Only the education of the women changes it. Example 2050: Niger 5.71 (SSP2), 4.56 (SSP1),
  6.47 (SSP3); Germany about 1.5 in all three.
- **Gaps:** the WIC scenarios part in 2020. For a simulation from 2025 that starts from the UN projection
  (about SSP2), the gap of the year Y is the WIC gap of Y − 5, so the paths start together in 2025.
- **Years:** WIC gives every fifth year (the year of the population, start of the five-year period); the
  years between are interpolated on a straight line. Values with 6 significant digits.
- **Countries:** the 200 WIC countries, mapped by their M49 code to `data/countries/regions.csv`.

## Source and licence
KC, S., Moradhvaj, Potančoková, M., Adhikari, S., Yildiz, D., Mamolo, M., Sobotka, T., Zeman, K., Abel, G.,
Lutz, W. & Goujon, A. (2024). Wittgenstein Center (WIC) Population and Human Capital Projections – 2023
(V15) [Data set]. Zenodo. https://doi.org/10.5281/zenodo.14718294 (V15:
https://doi.org/10.5281/zenodo.20447835), retrieved 6 December 2026. CC BY 4.0 (see `LICENSE`).
Methods: KC et al. (2024), IIASA Working Paper WP-24-003. Built with `tools/make_wic_pack.py`.
