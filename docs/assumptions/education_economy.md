# Education and economy: assumptions

*German translation: [../de/annahmen/bildung_wirtschaft.md](../de/annahmen/bildung_wirtschaft.md)*

Every assumption of `scenarios/education_economy.toml` that is not already in [education.md](education.md)
or [economy.md](economy.md). Formulas: [../formulas/education_economy.md](../formulas/education_economy.md).

| Assumption | Value | Source and reason |
|---|---|---|
| human capital from schooling | exp(φ(S)), φ rising by 0.134, 0.101 and 0.068 per year of school (up to 4, 4 to 8, over 8 years) | the human capital index of the Penn World Table (Feenstra, Inklaar and Timmer 2015, after Caselli 2005; returns from Psacharopoulos 1994); the growth model uses the same index, so the coupling speaks its language |
| whose schooling | the people aged 15–64, both sexes | the workers of the growth model are the people aged 15–64 |
| years per level | 0, 3, 6, 9, 12, 15 for no education, some primary, primary, lower secondary, upper secondary, post-secondary | usual durations (ISCED); the Wittgenstein Centre uses durations per country that are not in its files; only the ratio between two paths is used, so the durations matter little |
| what changes | the skills of the growth model × the ratio of the human capital of the chosen path to the middle path | the growth model already carries on the rise of 2014–2023, about the middle path (SSP2); only the difference is added |
| start of the paths | five years after the WIC paths part (gaps 0 up to 2025) | as the births of [education.md](education.md): the simulation starts from the middle path |
| births | the change of the year before (`birth_change_year = "previous"`) | the growth model reads the workers of the population model in the same year; a read of the same year would be a loop |
| source file not used | `MYS_AG_SSPs_V15.csv` of the same record | its values (about 1 for Germany) do not fit its unit (years); the years are calculated from the population by education level instead |
