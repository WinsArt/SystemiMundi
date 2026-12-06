# Research and productivity: assumptions

*German translation: [../de/annahmen/forschung.md](../de/annahmen/forschung.md)*

Every number of `models/research_productivity.toml` and `scenarios/economy_research.toml`, with its source.
Formulas: [../formulas/research.md](../formulas/research.md). The growth model: [economy.md](economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| form | extra productivity growth = rate of return × extra R&D per GDP | rate-of-return form of the R&D production function (Griliches; Hall, Mairesse and Mohnen 2010, section 2.1, equation 4), with the depreciation of R&D taken as about zero, as there |
| R&D per GDP of 2014–2023 | per country | World Bank WDI GB.XPD.RSDV.GD.ZS (UNESCO UIS): mean of 2014–2023; else the latest value of 1996–2013 (16 countries); else the median of the countries in the same quarter of GDP per person 2023 (49 countries) (`tools/make_wdi_research_pack.py`) |
| only a change counts | `rd_factor` 1 (range 0–3) | the productivity growth of 2014–2023 already contains the effect of the R&D of those years; scenario choice for the factor |
| private rate of return (`rd_return`) | 25 % a year (range 10–50 %) | "more likely to be in the 20% to 30% range" (Hall, Mairesse and Mohnen 2010, section 4.1, on developed economies) |
| spillover return (`spill_return`) | 30 % a year (range 0–60 %) | social minus private return: median social rate of return about 56 % against a median private rate of about 25 % (Mansfield et al. 1977, summarised in Hall, Mairesse and Mohnen 2010, section 5); social returns "almost always estimated to be substantially greater than the private returns" (same, conclusion) |
| spillovers by GDP | every country gets spill_return × extra R&D of all countries / GDP of all countries | the simplest spread; studies find spillovers that depend on trade and distance (not modelled) |
| returns stay constant | for any change of R&D | not known for large changes; ideas may get harder to find (Jones 1995, R&D-based models of economic growth, Journal of Political Economy) — results for large changes are an upper bound |
