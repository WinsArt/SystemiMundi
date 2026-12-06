# Health: assumptions

*German translation: [../de/annahmen/gesundheit.md](../de/annahmen/gesundheit.md)*

Every number of `models/health_mortality.toml` and `scenarios/health_economy.toml`, with its source.
Formulas: [../formulas/health.md](../formulas/health.md). The growth model: [economy.md](economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| child mortality, life expectancy, sanitation of 2023 | per country | World Bank WDI: SH.DYN.MORT (UN IGME), SP.DYN.LE00.IN (UN WPP), SH.STA.BASS.ZS (WHO/UNICEF JMP) |
| income effect on child mortality (`mortality_income`) | −0.617 per ln(GDP per person) (range −0.9 to −0.2) | fitted over 133 countries, means 2014–2023, together with sanitation, R² 0.85 (`tools/make_wdi_health_pack.py`); a long-run difference between countries; within one decade of one country the link is weaker |
| sanitation effect on child mortality (`mortality_sanitation`) | −0.0129 per percentage point (range −0.03 to 0) | fitted with the income effect |
| yearly shift of child mortality (`mortality_shift`) | −0.74 % a year (range −3 % to 0) | mean of what the change of income and sanitation did not explain in 2014–2023 |
| income effect on life expectancy (`life_income`) | 3.34 years per ln(GDP per person) (range 1–6) | fitted over 133 countries, means 2014–2023, together with sanitation, R² 0.83 |
| sanitation effect on life expectancy (`life_sanitation`) | 0.134 years per percentage point (range 0–0.3) | fitted with the income effect |
| yearly shift of life expectancy (`life_shift`) | +0.106 years a year (range 0–0.3) | mean of what income and sanitation did not explain in 2014–2023; lowered by Covid-19 |
| spread of sanitation | slope of 2014–2023 per country, never falling, up to 100 %; `sanitation_factor` 1 (range 0–5) | WHO/UNICEF JMP via WDI; scenario choice for the factor |
| drinking water | not in the model | in the fit it adds nothing beyond income and sanitation (they rise together) |
| countries | 133 | the 140 of the growth model with child mortality, life expectancy and sanitation in every year 2014–2023 (left out: Angola, Argentina, Congo, Hong Kong, Croatia, Macao, Nicaragua) |
