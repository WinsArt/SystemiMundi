# Education and economy (`scenarios/education_economy.toml`): formulas

*German translation: [../de/formeln/bildung_wirtschaft.md](../de/formeln/bildung_wirtschaft.md)*

The formulas below are exactly those of the scenario file, `models/education_skills.toml` and
`tools/make_wic_pack.py`. Results and limits: [../education_economy.md](../education_economy.md).

Births: [education.md](education.md). GDP: [economy.md](economy.md). In the pack, for the country `r`, the
scenario `s` and the WIC year `t` (every fifth year, the years between on a straight line):
```
S_s(r, t)   = Σ_e people_s(r, t, e) · years(e) / Σ_e people_s(r, t, e)       people aged 15–64, both sexes
years(e)    = 0, 3, 6, 9, 12, 15  for e1 (no education) … e6 (post-secondary)
φ(S)        = 0.134 · min(S, 4) + 0.101 · min(max(S − 4, 0), 4) + 0.068 · max(S − 8, 0)
h_s(r, t)   = exp(φ(S_s(r, t)))                                              human_capital_<s>
gap_s(r, Y) = ln h_s(r, Y − 5) − ln h_SSP2(r, Y − 5),   0 up to 2025          human_capital_gap_<s>
```
In the model, with `up = max(0, education_path)` and `down = max(0, −education_path)`:
```
skill_change(r, Y) = exp(up · gap_SSP1(r, Y) + down · gap_SSP3(r, Y)) − 1
skills(r, Y)       = (skill_level(r, Y−1) + skill_change_PWT(r) · dt) · (1 + skill_change(r, Y))
births(r, Y)       = … · (1 + birth_change(r, Y − 1))        (birth_change_year = "previous")
```
`skill_change_PWT` is the growth of the skills of the growth model (the mean of 2014–2023). The education model
runs before the growth model in every year; the population model runs first and reads the births change of the
year before. The test recalculates `skill_change` from the pack and `skills` from the middle path bit for bit
(`education_economy.rs`).
