# Climate and harvest: warming lowers cereal yields

*German translation: [de/klima_ernte.md](de/klima_ernte.md)*

The third coupled model ([water_harvest.md](water_harvest.md) and [food_population.md](food_population.md)
are the first two). It asks: **how much cereals does the warming of the CO₂ forecast cost by 2050?** In
one scenario the CO₂ model ([climate_co2.md](climate_co2.md)) warms the Earth, and the cereal model
([food.md](food.md)) reads the warming of the same year: every degree above the warming of 2024 lowers
the yield of every country by a share. One direction only: the harvest does not change the CO₂.

- Scenario: `scenarios/food_climate.toml` (158 countries, 2025–2050). "What if" with
  `--set modules.stock_flow.cereals.constants.heat_loss.value=0.03` and all factors of the CO₂ model
  and the population model.
- Web page: section "Climate", the line "Harvest" and the slider "Cereal yield lost per degree of
  warming" ([web.md](web.md)).
- Data: `gcb_co2_2026`, `wdi_gdp_2026` and `fao_cereals_2025` (profile `open` only),
  `un_wpp_2024_population`, `un_wpp_2024_ages`.
- Formulas: [formulas/climate_harvest.md](formulas/climate_harvest.md). Assumptions:
  [assumptions/climate_harvest.md](assumptions/climate_harvest.md).

```
systemimundi --data data run --scenario scenarios/food_climate.toml
```

## Countries
Both models must run for the same countries. The 158 countries are those of the CO₂ set
(`gcb_co2_2026`, 177) with cereal area and yield in every year 2015–2024. Left out are 19 small
countries and territories (e.g. Singapore, Bahrain, Malta, Hong Kong); their CO₂ (0.145 Gt a year) is
added to `other_fossil`, their land use (0.015 Gt) to `land_use_rest` and their methane and nitrous
oxide to `ch4_rest` (8.52 Mt) and `n2o_rest` (0.287 Mt), so the world's emissions stay nearly the same. The warming in 2050 differs from
`climate_co2.toml` by less than 0.001 °C (test `climate_harvest.rs`). The cereals are learned from
2015–2024 (in `food_cereals.toml` from 2014–2023), so the trends differ a little from the food pages.

## Results (6 Dec 2026)
| 2050, 158 countries | cereals | less than the trend |
|---|---|---|
| trend of 2015–2024, no extra warming | 3.96 billion t | – |
| warming 1.97 °C, loss 6 % per degree | 3.81 billion t | 3.7 % |
| loss 3 % / 8 % per degree | 3.88 / 3.76 billion t | 1.8 % / 4.9 % |

The loss is small against the growth of the trend (3.13 billion t in 2025), because the forecast only
adds 0.61 °C by 2050 (0.13 °C of it from methane and nitrous oxide). It falls on every country by the
same share; 145 million t are about what 390 million people eat as cereals in a year. With CO₂ alone
(until 6 Dec 2026) it was 3.84 billion t.

## Limits
- One share for all cereals and all countries; in reality maize loses more than rice, and hot countries
  lose more than cool ones (some cool ones gain).
- No adaptation (other varieties, sowing dates, irrigation) and no CO₂ fertilization, which both make up
  part of the loss; `heat_loss = 0` stands for "all made up".
- The yield trend of 2015–2024 already contains the warming of those years (about 0.25 °C a decade); only
  the warming above 2024 counts. Since the trend goes on, the effect of the past warming rate is in the
  trend, and the loss is partly counted twice; the error is small for 0.61 °C.
- No droughts, floods or heat waves of single years; the warming is a smooth line.
