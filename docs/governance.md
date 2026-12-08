# Governance: rule of law and, as a view, the chance of a war

*German translation: [de/regierungsfuehrung.md](de/regierungsfuehrung.md)*

The nineteenth coupled model. It asks: **how well do laws, courts and police work in each country, and do
countries with weak rule of law have more wars?** The World Bank scores the rule of law of 203 countries from 0
to 100 (Worldwide Governance Indicators). In 2024 the median country scores 56; Germany 85, the United States
75, India 58, China 50, Nigeria 42, Russia 39, and 9 countries score below 30.

- Scenario: `scenarios/governance_war.toml` (203 countries, 2025–2050) with the model file
  `models/governance_war.toml`. Ask "what if" with
  `--set modules.stock_flow.governance.constants.reform.value=0.5` (half a point more every year) or
  `--set modules.stock_flow.governance.constants.link.value=0` (the score does not matter for war).
- Web page: section "Population", the part "What if? Rule of law and war" ([web.md](web.md)).
- Data: `wb_wgi_2026` (World Bank Worldwide Governance Indicators, six scores) ([data.md](data.md)). Profile
  `open` only for now, like the other World Bank packs. The battle deaths for the fit come from
  `unhcr_displacement_2026` (UCDP via World Bank WDI, [conflict.md](conflict.md)).
- Fit: `python -I tools/fit_governance_war.py data` reads only these two packs and prints the constants and the
  checks below.
- Formulas: [formulas/governance.md](formulas/governance.md). Assumptions:
  [assumptions/governance.md](assumptions/governance.md).

```
systemimundi --data data run --scenario scenarios/governance_war.toml --set modules.stock_flow.governance.constants.reform.value=0.5
```

## The model
```
rule of law (next year) = rule of law + reform                  (between 0 and 100)
chance of a war year    = 1 / (1 + exp(−(−3.754 − 0.1365 × link × (rule of law − 50))))
```

- **The score stays.** Governance changes slowly and not in straight lines: from the trend of 2004–2013 the score
  of 2023 was further off (median 6.8 %) than keeping the score of 2013 (4.5 %). So every country keeps its
  score of 2024; `reform` adds or removes points every year. In 2014–2024 one country in ten gained half a
  point a year or more, one in ten lost as much.
- **War as a view.** A war year is a year with at least 1000 battle-related deaths in the country (UCDP). Over
  203 countries and 2005–2024 there were 153 war years in 4060 country-years (3.8 %). A logistic curve fitted to
  them gives the chance of a war year from the score of the year before: 58 % at a score of 20, 26 % at 30,
  8 % at 40, 2.3 % at 50, 0.6 % at 60, 0.15 % at 70. Wars also destroy the rule of law, so the curve shows
  how both go together, not how much a reform would prevent; `link` sets how strongly it counts.
- **Why rule of law and not political stability.** The WGI score for political stability fits the war years
  even better, but it partly measures violence itself, so it would explain war with war.

## Results (8 Dec 2026)
| 203 countries | expected war years a year in 2050 | countries above 10 % |
|---|---|---|
| file values (score as in 2024) | 9.0 | 24 |
| reform +0.5 points a year, `reform = 0.5` | 1.9 | 2 |
| reform −0.5 points a year, `reform = -0.5` | 30.4 | 79 |
| half the link, `link = 0.5` | 4.7 | 4 |
| no link, `link = 0` | 4.6 | 0 |

In 2015–2024 the 203 countries had 8.8 war years a year.

- **Highest chances in 2025:** Somalia 52 % (score 22), Venezuela 52 % (22), Yemen 37 %, Afghanistan 36 %,
  Syria 30 %, Myanmar and Sudan 29 %. Germany 0.02 %, the United States 0.08 %, India 0.7 %, China 2.3 %,
  Nigeria 6 %, Mexico 8 %, Russia 9 %.
- **Small changes, large effects.** Half a point a year for 26 years is 13 points; on the steep part of the curve
  that changes the chance several times, in both directions. Losing points is as strong as gaining them.

## Check of the fit
Fitted on 2005–2014 only, the curve predicts the war years of 2015–2024 better than the base rate of
2005–2014 (log loss 0.127 against 0.180), but it expects 67 war years where there were 88: there were more wars
after 2014 than the scores of the year before suggest. There is no command-line backtest: the score is kept as
it is, which is the same as the yardstick "keep the last value".

## Limits
- **Perceptions.** The WGI scores combine surveys and expert ratings; they are estimates with wide margins.
- **Not a cause.** The curve describes how weak rule of law and war go together. Venezuela has a high chance
  without a war; Ukraine (score 46, chance 4 %) was invaded from outside, which the score of the country itself
  cannot show.
- **Not yet linked.** The chance is not used by the conflict model ([conflict.md](conflict.md)), and the score
  does not yet act on policy in other models (water rules, climate policy, growth).
- **One score.** The other five scores are in the pack but not in the model.
