# Education and population (`scenarios/education_population.toml`): formulas

*German translation: [../de/formeln/bildung.md](../de/formeln/bildung.md)*

The formulas below are exactly those of `models/education_births.toml` and of the option `birth_change`
of the population model. Results and limits: [../education.md](../education.md).

Population: the age-group model ([population_ages.md](population_ages.md)) with the UN data. For the
country `r` and the year `Y`, with `p` = `education_path` and `c` = `causal_share`:
```
path_up   = max(0, p)          path_down = max(0, 0 − p)
women_upper_secondary(r, Y) = U2(r, Y) + path_up · gapU1(r, Y) + path_down · gapU3(r, Y)        %
fertility_index(r, Y)       = F2(r, Y) + path_up · gapF1(r, Y) + path_down · gapF3(r, Y)        children/woman
birth_change(r, Y)          = c · (fertility_index(r, Y) / F2(r, Y) − 1)                         1
births(r, Y)                = births of the population model(r, Y) · (1 + birth_change(r, Y)), at least 0
```
The population model reads `education.birth_change` of the same year (option
`birth_change = "education.birth_change"` of `[modules.population_ages]`); the education model runs first.
With `p = 0` the change is 0 and the births are those of the population model bit for bit.

Series of the pack `wic_education_2023`, read for the simulated year (`data`):
- `U2(r, Y)`: share of the women aged 20–39 with upper secondary or post-secondary education, SSP2
  (`women_upper_secondary_ssp2`);
- `F2(r, Y)`: fertility index of SSP2 (`fertility_index_ssp2`);
- `gapU1`, `gapU3`, `gapF1`, `gapF3`: the same of SSP1 or SSP3 minus SSP2, five years earlier
  (`upper_secondary_gap_ssp1`, `upper_secondary_gap_ssp3`, `fertility_gap_ssp1`, `fertility_gap_ssp3`).

In the pack (`tools/make_wic_pack.py`), from the Wittgenstein Centre projection (population `N` in
thousands by country, year `t` = 2020, 2025, …, 2100, scenario `s`, education level `e` = 1…6 from no
education to post-secondary, five-year age group `a`; births per 1000 women `ASFR`):
```
share(e | a, t, s)    = N(women, e, a, t, s) / Σ_e N(women, e, a, t, s)
women_upper_secondary = 100 · Σ_{a = 20…35} N(women, e5 + e6, a, t, s) / Σ_{a = 20…35} Σ_e N(women, e, a, t, s)
fertility_index       = 5 · Σ_{a = 15…45} Σ_e share(e | a, t, s) · ASFR_SSP2,2020–2025(e, a) / 1000
gap_s(Y)              = value_s(Y − 5) − value_SSP2(Y − 5), 0 up to 2025
```
Years between the five-year steps on a straight line. `education_path` = 0 (range −1 to 1),
`causal_share` = 0.5 (range 0 to 1) ([../assumptions/education.md](../assumptions/education.md)). The test
`modules/stock_flow/tests/education_population.rs` recalculates `women_upper_secondary`, `fertility_index`
and `birth_change` bit for bit from the pack for the paths 1, −1 and 0.5, and checks that path 0 leaves the
population of the UN data bit for bit.

Written to the world, next to those of the population model: `education.women_upper_secondary`,
`education.fertility_index`, `education.birth_change`.
