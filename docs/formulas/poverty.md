# Poverty: formulas

*German translation: [../de/formeln/armut.md](../de/formeln/armut.md)*

`models/poverty_income.toml`, per country, every year t. Model: [../poverty.md](../poverty.md). Assumptions:
[../assumptions/poverty.md](../assumptions/poverty.md).

## Start values (year before the first, 2023; pack `wb_pip_2026`)
- `mean_start`: mean income or consumption per person per day (PIP lineup, 2021 PPP dollars).
- `spread_start` = √(2 ln(mean / median)). This is the spread σ of the log-normal distribution with the
  published mean and median. If ln(income) is normal with mean μ and spread σ, the median is e^μ and the
  mean is e^(μ + σ²/2).
- `consumption`: 1 if the surveys measure consumption, 0 if they measure income.
- `poverty_line`: the line z with normal(ln(z / median₂₀₂₃) / σ₂₀₂₃) = published share below $3.00 a
  day in 2023, i.e. z = median₂₀₂₃ × exp(σ₂₀₂₃ × Φ⁻¹(share)). Φ⁻¹ is the inverse of the standard normal
  distribution.
- `food_line`: the same with the median, spread and published share who cannot afford a healthy diet of
  2021.

Both lines take shares below 0.1 % or above 99.9 % as 0.1 % and 99.9 %. They are computed by
`tools/make_wb_pip_pack.py` and stored in the pack.

## Each year
```
pass_through   = consumption × 0.7 + (1 − consumption) × 1
income_change  = ln(GDP per person_t / GDP per person_2023)
mean_income    = mean_start × exp(pass_through × income_change)
spread         = spread_start × spread_factor
median_income  = mean_income × exp(−spread × spread / 2)
poverty_share  = normal(ln(poverty_line / median_income) / spread)
poor_people    = poverty_share × people
diet_unaffordable_share  = normal(ln(food_line × food_price_factor / median_income) / spread)
diet_unaffordable_people = diet_unaffordable_share × people
gini           = 2 × normal(spread / √2) − 1
```

Here `normal(x)` is the share of a standard normal distribution below x, computed as erfc(−x / √2) / 2 with
`libm` ([../model_files.md](../model_files.md)). In the file the `/ 2` and `× 2` are written as `/ (1 + 1)`
and `× (1 + 1)`, since formulas allow only the numbers 0 and 1. √2 is the constant `root_two`.

`exp(pass_through × income_change)` is (GDP per person_t / GDP per person_2023) ^ pass_through. This is the
PIP lineup rule: the survey mean grows with a share of the growth of national accounts per person.

A smaller `spread_factor` keeps the mean and raises the median. Fewer people are then below a line that
lies below the median, and more are below one that lies above it. Where most people are poor, a smaller
spread can therefore raise the share slightly (DR Congo).

## Written variables
| Variable | Unit |
|---|---|
| `mean_income`, `median_income` | USD2021PPP/people/day |
| `poverty_share`, `diet_unaffordable_share`, `gini` | 1 |
| `poor_people`, `diet_unaffordable_people` | people |

All of them are under the section name of the scenario (`poverty.`).
