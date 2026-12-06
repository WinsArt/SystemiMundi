# Climate: CO₂ by country with the Kaya identity

*German translation: [de/klima_co2.md](de/klima_co2.md)*

The first model of "energy and climate" (milestone 6), a model file without Rust
([model_files.md](model_files.md)). It asks: **how much CO₂ does every country emit to 2050, if
population, prosperity and the carbon intensity of the economy go on as in the ten years before?**

The Kaya identity splits a country's CO₂ into three factors:
```
CO₂ = people × GDP per person × CO₂ per dollar of GDP
```
More people and more prosperity raise emissions; a cleaner economy (less CO₂ per dollar) lowers them.
Energy (energy per dollar, CO₂ per unit of energy) is the next step: the usual energy data (Energy
Institute) has terms that are not checked yet.

- Model: `models/co2_kaya.toml`; warming from the summed-up CO₂: `models/co2_warming.toml`, CO₂ in the
  air: `models/co2_air.toml` (forecast only, see "Warming" and "CO₂ in the air" below). Scenarios: `scenarios/climate_co2.toml` (2025–2050) and
  `scenarios/climate_co2_backtest.toml` (backtest from 2000, or from 2010 with
  `--set start_year=2010 --set years=15`).
- Data: `gcb_co2_2026` (Global Carbon Budget 2026, CO₂ from fossil fuels and cement, CC BY 4.0),
  `wdi_gdp_2026` (World Bank, GDP in constant 2021 international dollars, CC BY 4.0; profile `open` only
  for now) and `un_wpp_2024_population` ([data.md](data.md)). 177 countries with CO₂ and GDP in every
  year 1990–2024.
- New in model files: a learned value can be learned from one series divided by another, e.g. GDP per
  person: `per = { pack = "un_wpp_2024_population", series = "population" }` ([model_files.md](model_files.md)).
- On the web page (build `open` only): section "Climate" with country, CO₂ or CO₂ per person, the warming
  of the world and four sliders ([web.md](web.md)).
- Formulas: [formulas/climate_co2.md](formulas/climate_co2.md). Assumptions:
  [assumptions/climate_co2.md](assumptions/climate_co2.md).

```
systemimundi --data data run --scenario scenarios/climate_co2.toml
systemimundi --data data run --scenario scenarios/climate_co2.toml --set modules.stock_flow.co2.constants.intensity_extra.value=-0.03
systemimundi --data data backtest --scenario scenarios/climate_co2_backtest.toml
```

## How the factors go on
- **People:** the engine's own age-group model ([formulas/population_ages.md](formulas/population_ages.md)),
  which runs first in every year and writes `population_ages.total`; the CO₂ model reads it. With all its
  factors 1 it gives the UN projection (medium variant) exactly, and CO₂ and warming are bit-identical to
  a run with the UN series (test `climate_co2.rs`). "What if" with
  `--set modules.population_ages.birth_rate_factor=0.8` (also `death_rate_factor`, `migration_factor`).
  The backtest uses the real population (UN series).
- **GDP per person:** on the straight line of 2015–2024, as the cereal yield; a falling line is not
  carried on. `growth_factor` (1) changes the growth.
- **CO₂ per dollar:** falls by the same share every year as in 2015–2024 (the slope of the line divided
  by its last value); a rising share is not carried on. `intensity_extra` (0 per year) adds an extra
  change, e.g. −0.03 for 3 % a year faster.

## Results (6 Dec 2026)
| | CO₂ of the 177 countries |
|---|---|
| Global Carbon Budget 2024 / 2025 (first estimate) | 36.9 / 37.2 Gt |
| model 2025 | 36.1 Gt (−2.9 %; countries: median −2.0 %, half within ±4.5 %) |
| model 2050 | 32.1 Gt |
| 2050 with `intensity_extra = −0.03` | 14.3 Gt |
| 2050 without growth of GDP per person (`growth_factor = 0`) | 20.3 Gt |
| 2050 with births × 0.8 / × 1.2 (people 8.6 / 10.1 instead of 9.3 billion) | 30.3 / 34.0 Gt |

Examples 2025 → 2050: China 12.1 → 9.9 Gt, USA 4.7 → 2.6 Gt, India 3.1 → 4.5 Gt, Indonesia 0.8 → 1.5 Gt,
Germany 0.54 → 0.13 Gt. The world total falls only slowly because growing economies in Asia and Africa
make up for the fall in Europe, North America and China.

## Warming
`models/co2_warming.toml` sums up the CO₂ of the whole world since the end of 2024 and turns it into
degrees with the TCRE (transient climate response to cumulative CO₂ emissions): every 1000 Gt of CO₂ warm
the Earth by about 0.45 °C (IPCC AR6, likely 0.27–0.63 °C). The whole world is the 177 countries plus a
constant amount for what they do not cover: fossil CO₂ outside the set, mostly ships and planes on
international routes (1.73 Gt a year, Global Carbon Budget 2015–2024), and land use (4.1 Gt a year,
Global Carbon Budget 2014–2023). The start is the human-induced warming of 2024, 1.36 °C (Forster et al.
2025), so the file only fits scenarios that start in 2025; the backtest does not include it.

| 2050 | CO₂ 2025–2050, whole world | warming over 1850–1900 |
|---|---|---|
| trends of 2015–2024 | 1051 Gt | 1.83 °C |
| `intensity_extra = −0.03` | 763 Gt | 1.70 °C |
| `growth_factor = 0` | 848 Gt | 1.74 °C |
| births × 0.8 / × 1.2 | 1025 / 1076 Gt | 1.82 / 1.84 °C |
| trends, TCRE 0.27 / 0.63 °C per 1000 Gt | 1051 Gt | 1.64 / 2.02 °C |

Fewer births change the warming to 2050 hardly at all: the children born until then emit little before
2050, and most CO₂ comes from how much each person emits. Even a fast fall of CO₂ only slows the warming: it stops only when the world's CO₂ is near zero.

## CO₂ in the air
`models/co2_air.toml`: the CO₂ in the air is a stock. Every year the CO₂ emitted goes in, and the ocean,
plants and soils take up a fixed share of the CO₂ above the pre-industrial 278 ppm (the sink rate,
0.022 per year). The rate is calibrated: in 2014–2023 the sinks took up 2.9 + 3.2 GtC a year (Global Carbon
Budget 2024) while the air held 130.7 ppm (277.5 GtC) above 278 ppm (NOAA). 2.124 Gt of carbon (7.78 Gt
CO₂) make 1 ppm. Start: 422.79 ppm, NOAA's global mean of 2024.

| | CO₂ in the air | share of the year's CO₂ that stays in the air |
|---|---|---|
| NOAA, measured 2024 / 2025 | 422.8 / 425.6 ppm | 2014–2023: 48 % (Global Carbon Budget) |
| model 2025 (not learned from) | 425.0 ppm | 41 % |
| model 2050, trends | 462 ppm | 17 % |
| 2050 with `intensity_extra = −0.03` | 432 ppm (highest: 437 ppm in 2039) | below 0: the air loses CO₂ |
| 2050 with sink rate 0.018 / 0.026 | 476 / 449 ppm | 27 % / 9 % |

The sinks grow with the CO₂ in the air, so when emissions fall the concentration rises more slowly and
then falls. The warming does not fall with it: it follows the summed-up emissions (TCRE). With a fixed
share of 48 % staying in the air (the first version of this file) 2050 would be at 488 ppm.

Limits: the sinks do not weaken when the ocean warms and soils dry, and a pulse of CO₂ is not taken up
in several speeds (fast surface ocean, slow deep ocean). Both make the real sinks smaller in the long
run, so the model's concentration is rather too low; 2025 is 0.6 ppm below the measurement.

## Backtest
Learned from ten years, run with the real population, compared with the Global Carbon Budget:

| Start | World in 2024 | naive (CO₂ stays as in the last learned year) | Countries 2024: median size of the error (naive) |
|---|---|---|---|
| 2000 (learned 1990–1999) | −27 % | −36 % | 43 % (51 %) |
| 2010 (learned 2000–2009) | +4.5 % | −19 % | 31 % (35 %) |

From 2000 the model misses China's boom after 2001 and the 1990s are disturbed by the end of the
Soviet Union; from 2010 the world total stays within 10 %. Single countries are far off (small
economies with oil, gas or one large plant). A projection, not a prediction.

## Limits
- No energy yet: the model cannot say whether CO₂ falls through less energy or cleaner energy.
- Territorial emissions: CO₂ emitted inside the country; emissions caused by imported goods count for
  the exporting country.
- Land use is a constant amount for the whole world, not per country; other greenhouse gases, aerosols
  (which cool) and the concentration in the air are left out. The start value of 2024 contains all of them;
  after 2024 the warming comes from CO₂ alone.
- TCRE is a straight line: it holds for warming of up to about 2 °C and emissions that do not fall to zero;
  the slow answer of the deep ocean is not in it.
- GDP per person goes on along a straight line, CO₂ per dollar by a fixed share: no crises, no policy
  changes, no limits of resources.
