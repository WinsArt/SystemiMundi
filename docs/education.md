# Education and population: schooling of young women changes the births

*German translation: [de/bildung.md](de/bildung.md)*

The sixth coupled model. It asks: **what if schooling spread faster, or stalled, in every country?**
Women with more schooling have fewer children: in almost every country women with upper secondary
education have far fewer children than women without schooling. The UN projection that drives the
engine's population model already expects schooling to keep spreading as it did. An education model
reads the education of the women aged 20–39 on a chosen path and writes how much the births change; the
population model of the same year multiplies its births by that.

- Scenario: `scenarios/education_population.toml` (200 countries, 2025–2100), model file
  `models/education_births.toml`. "What if" with
  `--set modules.stock_flow.education.constants.education_path.value=1` (faster) or `=-1` (stalled),
  `--set modules.stock_flow.education.constants.causal_share.value=1` and all factors of the population
  model.
- Web page: section "Population", the part "What if? Schooling of young women" with the chosen country
  ([web.md](web.md)).
- Data: `wic_education_2023` (Wittgenstein Centre 2023, V15), `un_wpp_2024_population`,
  `un_wpp_2024_ages` ([data.md](data.md)). All three may be used commercially.
- Formulas: [formulas/education.md](formulas/education.md). Assumptions:
  [assumptions/education.md](assumptions/education.md).

```
systemimundi --data data run --scenario scenarios/education_population.toml --set modules.stock_flow.education.constants.education_path.value=1
```

## Three education paths
The Wittgenstein Centre for Demography and Global Human Capital (KC et al. 2024) projects the population
of 200 countries by age, sex and education level up to 2100, in five scenarios. Three are used here:

- **SSP2, middle of the road** (`education_path = 0`): schooling keeps spreading as it did. This is about
  what the UN projection expects; the model then leaves the UN projection as it is, bit for bit.
- **SSP1, rapid development** (`education_path = 1`): schooling spreads faster. In 2050, 93 % of the women
  aged 20–39 have upper secondary education in the median country, instead of 89 %; Niger 49 % instead
  of 19 %, Ethiopia 67 % instead of 39 %.
- **SSP3, stalled development** (`education_path = −1`): the share of children going to school stays as
  it is. In the median country 73 % instead of 89 % in 2050; Niger 11 %, Ethiopia 23 %.

Values between mix the paths (0.5 = halfway to SSP1). The scenarios of the Wittgenstein Centre part in
2020; a simulation from 2025 starts from the UN projection, so here the faster or stalled path starts in
2025: the gap to SSP2 of a year is that of the Wittgenstein Centre five years earlier.

## From schooling to births
The Wittgenstein Centre gives the births per woman of every age and education level. For every country
and year the pack holds the **children per woman if every education level kept its births per woman of
2020–2025** (the fertility index): only the education of the women changes it. In Niger women without
schooling have far more children than women with upper secondary education; when more women go to school,
the index falls.

```
index of the year = index of SSP2 + path × gap of SSP1 (or SSP3)
births change     = causal share × (index of the year / index of SSP2 − 1)
births            = births of the population model × (1 + births change)
```

How much of the difference between education levels does schooling cause? Studies of school reforms find
an effect, but less than the whole difference (women who go to school longer differ in other ways too):
in Nigeria one more year of schooling meant about 0.26 fewer births before the age of 25 (Osili and Long
2008); in Norway longer schooling delayed births, but women ended with about as many children (Monstad et
al. 2008). The Wittgenstein Centre counts the whole difference (causal share 1); the model takes half.

## Results (6 Dec 2026)
| 200 countries | world 2050 | world 2100 | births 2050 Niger | Niger 2100 | Ethiopia 2100 | Nigeria 2100 | India 2100 |
|---|---|---|---|---|---|---|---|
| middle path, `education_path = 0` | 9.68 bn | 10.17 bn | ±0 % | 91.0 M | 368 M | 477 M | 1.50 bn |
| faster, `education_path = 1` | 9.60 bn (−0.9 %) | 9.83 bn (−3.3 %) | −10.3 % | 79.4 M | 341 M | 451 M | 1.48 bn |
| stalled, `education_path = −1` | 9.73 bn (+0.5 %) | 10.80 bn (+6.2 %) | +4.9 % | 104.5 M | 456 M | 502 M | 1.56 bn |
| faster, whole difference (`causal_share = 1`) | 9.51 bn (−1.8 %) | 9.51 bn (−6.5 %) | −20.6 % | 69.0 M | 315 M | 426 M | 1.46 bn |
| stalled, whole difference | 9.79 bn (+1.1 %) | 11.49 bn (+12.9 %) | +9.9 % | 119.4 M | 559 M | 529 M | 1.63 bn |

The effect is small at first and grows: the women who go to school more in the 2030s have their children
in the 2040s and 2050s, and their children have children later. It is largest where few women go to
school today: Mozambique, Niger, Côte d'Ivoire, the Central African Republic, Chad and Ethiopia have 9–11 %
fewer births in 2050 on the faster path. Where almost all young women already have upper secondary
education (Germany 95 %), the path changes almost nothing. On the stalled path the world has 0.63 bn more
people in 2100, more than the faster path saves (0.34 bn): stalling costs more where much is still to
gain, and a faster path cannot go beyond almost everyone.

## Limits
- **Education changes only the births here.** With the growth model it also raises the skills of the workers
  ([education_economy.md](education_economy.md)). Schooling also lowers child mortality and changes migration; the Wittgenstein Centre puts some of that into its scenarios (SSP1 has lower
  mortality, for instance), the model does not.
- **The births per education level stay those of 2020–2025.** In the index, every education level keeps
  its births per woman; that they fall in all levels is in the UN projection, not in the change.
- **The UN projection is taken as the middle path.** It is close to SSP2 but not the same; the change is
  a ratio against SSP2, applied to the UN births.
- **Start in 2025 only.** The gaps of the pack start at 0 in 2025; a scenario starting later would begin
  with a gap.
- **Women aged 20–39 and upper secondary education** are what the text shows; the index uses all six
  education levels and all ages 15–49.
- **No feedback:** more people do not change the schools here.
