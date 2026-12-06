# Climate and harvest: warming lowers cereal yields

*German translation: [de/klima_ernte.md](de/klima_ernte.md)*

The third coupled model ([water_harvest.md](water_harvest.md) and [food_population.md](food_population.md)
are the first two). It asks: **how much cereals does the warming of the CO₂ forecast cost by 2050?** In
one scenario the CO₂ model ([climate_co2.md](climate_co2.md)) warms the Earth, and the cereal model
([food.md](food.md)) reads the warming of the same year: every degree above the warming of 2024 lowers
the yield of every country by a share, which depends on its crops: maize loses most, rice least. One
direction only: the harvest does not change the CO₂.

- Scenario: `scenarios/food_climate.toml` (158 countries, 2025–2050). "What if" with
  `--set modules.stock_flow.cereals.constants.heat_scale.value=0.5` and all factors of the CO₂ model
  and the population model.
- Web page: section "Climate", the line "Harvest" with the loss of the chosen country and the slider
  "Share of the yield losses per degree not made up by adaptation" ([web.md](web.md)).
- Data: `gcb_co2_2026`, `wdi_gdp_2026`, `fao_cereals_2025` and `fao_cereal_crops_2025` (profile `open` only),
  `un_wpp_2024_population`, `un_wpp_2024_ages`.
- Formulas: [formulas/climate_harvest.md](formulas/climate_harvest.md). Assumptions:
  [assumptions/climate_harvest.md](assumptions/climate_harvest.md).

```
systemimundi --data data run --scenario scenarios/food_climate.toml
```

## Losses per crop and country
Zhao et al. 2017 (PNAS 114) put four kinds of studies together (global and local crop models,
statistics, field warming): every degree of global warming lowers global yields of maize by 7.4 %, wheat
by 6.0 % and rice by 3.2 %, without CO₂ fertilization, effective adaptation and breeding. The scenario
weights these losses by the shares of the crops in every country's cereals (pack
`fao_cereal_crops_2025`, FAOSTAT, mean of 2015–2024); other cereals (barley, sorghum, millet, oats …),
for which the study gives no value, lose 6 % like wheat. Worldwide the cereals were 26 % wheat, 26 % rice
and 39 % maize.

| cereal yield lost per degree | countries |
|---|---|
| 3.2–3.8 % (mostly rice) | Malaysia, Korea, Bangladesh 3.5, Viet Nam 3.6, Thailand 3.8 |
| 4.2–4.6 % | Indonesia 4.2, India 4.6 |
| 5.5–6.3 % | Pakistan 5.5, China 5.7, Nigeria 5.7, Egypt 5.9, Germany 6.1, Russia 6.1, France 6.3 |
| 6.6–7.2 % (mostly maize) | Ukraine 6.6, Argentina 6.9, Brazil 6.9, Mexico 7.0, USA 7.1, South Africa 7.2 |

By 2050 (0.61 °C above 2024) this is 2.1 % for Bangladesh, 2.8 % for India, 3.5 % for China and 4.3 % for
the USA.

The study's values are global means per degree of *global* warming; the same crop in a hot country loses
more than in a cool one, and the study's own country values are not freely available. So a country's
temperature does not count yet, only its crops.

A slider and the constant `heat_scale` (1 = the losses of the study, 0 = all made up by adaptation, CO₂
fertilization and breeding, up to 1.5) stand for the large uncertainty.

## Countries
Both models must run for the same countries. The 158 countries are those of the CO₂ set
(`gcb_co2_2026`, 177) with cereal area and yield in every year 2015–2024. Left out are 19 small
countries and territories (e.g. Singapore, Bahrain, Malta, Hong Kong); their CO₂ (0.145 Gt a year) is
added to `other_fossil`, their land use (0.015 Gt) to `land_use_rest` and their methane and nitrous
oxide, F-gases and SO₂ to `ch4_rest` (8.52 Mt), `n2o_rest` (0.287 Mt), `fgases_rest` (0.040 Gt) and
`so2_rest` (5.78 Mt), so the world's emissions stay nearly the same. The warming in 2050 differs from
`climate_co2.toml` by less than 0.001 °C (test `climate_harvest.rs`). The cereals are learned from
2015–2024 (in `food_cereals.toml` from 2014–2023), so the trends differ a little from the food pages.

## Results (6 Dec 2026)
| 2050, 158 countries | cereals | less than the trend |
|---|---|---|
| trend of 2015–2024, no extra warming | 3.96 billion t | – |
| warming 2.03 °C, losses per crop | 3.80 billion t | 3.9 % |
| `heat_scale` 0.5 / 1.5 | 3.88 / 3.73 billion t | 1.9 % / 5.8 % |
| `so2_change = −0.05` (cleaner air, 2.32 °C) | 3.74 billion t | 5.5 % |

The loss is small against the growth of the trend (3.13 billion t in 2025), because the forecast only
adds 0.67 °C by 2050 (0.16 °C of it from methane, nitrous oxide and F-gases, 0.03 °C from less SO₂). It
falls on every country by a share that depends on its crops; 153 million t are about what 410 million
people eat as cereals in a year. With
CO₂ alone and one loss of 6 % for all (until 6 Dec 2026) it was 3.84 billion t; with one loss of 6 % for
all and methane and nitrous oxide 3.81 billion t; with losses per crop, methane and nitrous oxide
3.82 billion t.

## Limits
- Losses per crop are global means; hot countries lose more than cool ones (some cool ones gain), which
  the model does not know yet. Other cereals lose 6 %, an assumption.
- No adaptation (other varieties, sowing dates, irrigation) and no CO₂ fertilization, which both make up
  part of the loss; `heat_scale = 0` stands for "all made up".
- The yield trend of 2015–2024 already contains the warming of those years (about 0.25 °C a decade); only
  the warming above 2024 counts. Since the trend goes on, the effect of the past warming rate is in the
  trend, and the loss is partly counted twice; the error is small for 0.61 °C.
- No droughts, floods or heat waves of single years; the warming is a smooth line.
