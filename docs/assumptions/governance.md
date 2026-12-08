# Governance: assumptions

*German translation: [../de/annahmen/regierungsfuehrung.md](../de/annahmen/regierungsfuehrung.md)*

Every number of `models/governance_war.toml` and `scenarios/governance_war.toml`, with its source. Formulas:
[../formulas/governance.md](../formulas/governance.md).

| Assumption | Value | Source and reason |
|---|---|---|
| rule-of-law score | per country, 2024 | World Bank Worldwide Governance Indicators, 2025 revision, score 0–100 |
| the score stays (`reform` = 0) | 0 points a year (range −1 to 1) | the ten-year trend was worse than keeping the score (median error 6.8 % against 4.5 %, 2023 from 2004–2013, `tools/fit_governance_war.py`); in 2014–2024 the 10th percentile of the yearly change was −0.54, the 90th +0.54 points |
| war year | at least 1000 battle-related deaths in the country in the year | UCDP's threshold for a war (UCDP via World Bank WDI, pack `unhcr_displacement_2026`) |
| `intercept` | −3.7541 | own fit, `tools/fit_governance_war.py`, 203 countries 2005–2024 |
| `slope` | −0.13649 per point | own fit, as above |
| `centre` | 50 points | definition: the score the fit is centred at |
| `link` | 1 (range 0–1.5) | view: 1 = as fitted, 0 = the score does not matter (every country then has 2.3 % a year) |
| `top` | 100 points | definition: the best score of the WGI scale |
| countries | 203 | a rule-of-law score in every year 2004–2024 |
