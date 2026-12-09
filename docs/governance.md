# Governance: rule of law and, as a view, the chance of a war

*German translation: [de/regierungsfuehrung.md](de/regierungsfuehrung.md)*

The nineteenth coupled model. It asks: **how well do laws, courts and police work in each country, and do
countries with weak rule of law have more wars?** The World Bank scores the rule of law of 205 countries from 0
to 100 (Worldwide Governance Indicators). In 2024 the median country scores 56; Germany 85, the United States
75, India 58, China 50, Nigeria 42, Russia 39, and 10 countries score below 30.

- Scenario: `scenarios/governance_war.toml` (205 countries, 2025–2050) with the model file
  `models/governance_war.toml`. Ask "what if" with
  `--set modules.stock_flow.governance.constants.reform.value=0.5` (half a point more every year) or
  `--set modules.stock_flow.governance.constants.link.value=0` (the score does not matter for war).
- Coupled with the conflict model: `scenarios/governance_conflict.toml` (205 countries, 2025–2050, with the
  population model): flight and battle deaths change with the chance of a war year (see below).
- Web page: section "Population", the part "What if? Rule of law and war" ([web.md](web.md)); it runs the coupled
  scenario.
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
chance of a war year    = 1 / (1 + exp(−(−3.741 − 0.1335 × link × (rule of law − 50))))
```

- **The score stays.** Governance changes slowly and not in straight lines: from the trend of 2004–2013 the score
  of 2023 was further off (median 6.8 %) than keeping the score of 2013 (4.5 %). So every country keeps its
  score of 2024; `reform` adds or removes points every year. In 2014–2024 one country in ten gained half a
  point a year or more, one in ten lost as much.
- **War as a view.** A war year is a year with at least 1000 battle-related deaths in the country (UCDP). Over
  205 countries and 2005–2024 there were 154 war years in 4088 country-years (3.8 %). A logistic curve fitted to
  them gives the chance of a war year from the score of the year before: 57 % at a score of 20, 26 % at 30,
  8 % at 40, 2.3 % at 50, 0.6 % at 60, 0.16 % at 70. Wars also destroy the rule of law, so the curve shows
  how both go together, not how much a reform would prevent; `link` sets how strongly it counts.
- **Why rule of law and not political stability.** The WGI score for political stability fits the war years
  even better, but it partly measures violence itself, so it would explain war with war.

## Results (8 Dec 2026)
| 205 countries | expected war years a year in 2050 | countries above 10 % |
|---|---|---|
| file values (score as in 2024) | 9.2 | 24 |
| reform +0.5 points a year, `reform = 0.5` | 2.0 | 2 |
| reform −0.5 points a year, `reform = -0.5` | 30.3 | 80 |
| half the link, `link = 0.5` | 4.9 | 5 |
| no link, `link = 0` | 4.8 | 0 |

In 2015–2024 the 205 countries had 8.8 war years a year.

- **Highest chances in 2025:** Somalia 50 % (score 22), Venezuela 50 % (22), South Sudan 38 % (26), Yemen 35 %,
  Afghanistan 34 %, Syria 29 %, Myanmar and Sudan 28 %. Germany 0.02 %, the United States 0.08 %, India 0.8 %, China 2.3 %,
  Nigeria 6 %, Mexico 8 %, Russia 9 %.
- **Small changes, large effects.** Half a point a year for 26 years is 13 points; on the steep part of the curve
  that changes the chance several times, in both directions. Losing points is as strong as gaining them.

## With the conflict model
`scenarios/governance_conflict.toml` lets the chance of a war year act on the conflict model
([conflict.md](conflict.md)):
```
risk_ratio = chance of a war year / chance of a war year with the score of 2024
flight, battle deaths of the conflict model × risk_ratio
```
Without reform the ratio is exactly 1 and the conflict model runs bit for bit as on its own, for the 205
countries of the governance pack. A reform of +0.5 points a year halves a small chance about every 10 years (5.2
points); −0.5 doubles it as fast. Returns stay as they are.

| 205 countries in 2050 | people abroad | new flight a year | battle deaths a year |
|---|---|---|---|
| file values (score as in 2024) | 77.3 million | 3.0 million | 118,000 |
| reform +0.5, `reform = 0.5` | 46.8 million | 0.7 million | 24,000 |
| reform −0.5, `reform = -0.5` | 142.1 million | 9.7 million | 438,000 |
| reform +0.5, half the link, `link = 0.5` | 56.6 million | | |
| reform +0.5 and double returns (`return_factor = 2`) | 28.6 million | | |

In 2025 there are 40.9 million people abroad. A better rule of law slows the growth but does not undo it: the
people who have fled stay abroad until they return, at 2.59 % a year. Syria still rises from 6.32 to 6.58
million with reform +0.5, although its chance in 2050 is only 0.23 times that of 2024.

```
systemimundi --data data run --scenario scenarios/governance_conflict.toml --set modules.stock_flow.governance.constants.reform.value=0.5
```

The plain conflict model uses `models/conflict_steady.toml`, which sets the factor to 1.

## Check of the fit
Fitted on 2005–2014 only, the curve predicts the war years of 2015–2024 better than the base rate of
2005–2014 (log loss 0.127 against 0.179), but it expects 71 war years where there were 88: there were more wars
after 2014 than the scores of the year before suggest. There is no command-line backtest: the score is kept as
it is, which is the same as the yardstick "keep the last value".

## Limits
- **Perceptions.** The WGI scores combine surveys and expert ratings; they are estimates with wide margins.
- **Not a cause.** The curve describes how weak rule of law and war go together. Venezuela has a high chance
  without a war; Ukraine (score 46, chance 4 %) was invaded from outside, which the score of the country itself
  cannot show.
- **The coupling is a view.** The curve is not a cause, so neither is the effect on flight and battle deaths.
  It shows what would follow if the curve held.
- **Wars stay where they were.** The ratio scales the flight and battle deaths of 2015–2024; a country with no
  war then gets no new war from a falling score (Ukraine, Venezuela).
- **Not yet linked** to policy in other models (water rules, climate policy, growth).
- **One score.** The other five scores are in the pack but not in the model.
