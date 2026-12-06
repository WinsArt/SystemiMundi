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
With energy (EIA data) the identity has four factors, see "With energy" below.

- Model: `models/co2_kaya.toml`; land use per country: `models/co2_land_use.toml`, methane, nitrous
  oxide and F-gases per country: `models/co2_gases.toml`, sulphur dioxide (aerosols) per country:
  `models/co2_aerosols.toml`, warming from the summed-up CO₂: `models/co2_warming.toml`,
  CO₂ in the air: `models/co2_air.toml` (forecast only, see "Land use", "Other gases", "Aerosols",
  "Warming" and "CO₂ in the air" below). Scenarios: `scenarios/climate_co2.toml` (2025–2050) and
  `scenarios/climate_co2_backtest.toml` (backtest from 2000, or from 2010 with
  `--set start_year=2010 --set years=15`).
- Data: `gcb_co2_2026` (Global Carbon Budget 2026, CO₂ from fossil fuels and cement, CC BY 4.0),
  `wdi_gdp_2026` (World Bank, GDP in constant 2021 international dollars, CC BY 4.0; profile `open` only
  for now), `gcb_land_use_2026` (Global Carbon Budget 2026, land-use change, CC BY 4.0),
  `primap_gases_2024` (PRIMAP-hist v2.6, methane, nitrous oxide and F-gases, CC BY 4.0), `ceds_so2_2025`
  (CEDS v_2025_03_18, sulphur dioxide, CC BY 4.0) and
  `un_wpp_2024_population` ([data.md](data.md)). 177 countries with CO₂ and GDP in every
  year 1990–2024.
- New in model files: a learned value can be learned from one series divided by another, e.g. GDP per
  person: `per = { pack = "un_wpp_2024_population", series = "population" }`, and from a series that ends
  earlier: `until = 2023` ([model_files.md](model_files.md)).
- On the web page (build `open` only): section "Climate" with country, CO₂ or CO₂ per person, the warming
  of the world and sliders ([web.md](web.md)).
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

## Land use
`models/co2_land_use.toml`: net CO₂ from land-use change per country, forests and other land cleared minus
forests growing back (pack `gcb_land_use_2026`, [data.md](data.md)). The Global Carbon Budget estimates it
with three bookkeeping models (BLUE, OSCAR, LUCE) and uses their mean; so does the file. Start: the mean of
2020–2024, then it changes by `land_use_change` a year (0: stays). Five years instead of ten, because land
use fell: 6.5 Gt CO₂ in 2015 (a dry El Niño year with many fires), 4.3 Gt in 2024 (Global Carbon Budget
2026), and a ten-year mean would start 15 % above the last years. Land use outside the 177 countries
(areas without a country, other countries) is the constant `land_use_rest`, 0.033 Gt a year.

```
systemimundi --data data run --scenario scenarios/climate_co2.toml --set modules.stock_flow.co2.constants.land_use_change.value=-0.05
```

| 2025, Gt CO₂ a year | |
|---|---|
| 177 countries (Global Carbon Budget 2026, mean 2020–2024, all areas: 4.45) | 4.41 |
| Brazil / Indonesia / DR Congo / Russia / Colombia | 1.43 / 0.57 / 0.55 / 0.29 / 0.18 |
| China / India / France (more grows back than is cleared) | −0.16 / −0.08 / −0.04 |
| 2050 with `land_use_change = −0.05` (5 % less every year) | 1.16 |

Until 6 Dec 2026 land use was one fixed amount for the world, 4.1 Gt a year (Global Carbon Budget 2024 for
2014–2023). The 2026 budget gives more for the same years, 5.3 Gt; with the mean of 2020–2024 the start is
4.45 Gt, close to the old value, and the warming of 2050 rose from 1.83 to 1.84 °C.

## Other gases
`models/co2_gases.toml`: methane (CH₄, mostly from cattle, rice, waste, coal, oil and gas), nitrous
oxide (N₂O, mostly from fertilised soils and manure) and F-gases (HFCs, PFCs, SF₆ and NF₃ from cooling,
insulation foams and electrical equipment) per country (pack `primap_gases_2024`, PRIMAP-hist v2.6,
national totals without land use). Every country carries on the straight line through its emissions
of 2014–2023, like GDP per person; the source ends in 2023, so the line is learned up to 2023
(`until = 2023`) and carried one year on to 2024. A slider adds a yearly change by a share
(`ch4_change`, `n2o_change`, `fgases_change`). Gases outside the 177 countries are constant (`ch4_rest`
7.55 Mt, `n2o_rest` 0.27 Mt, `fgases_rest` 0.033 Gt CO₂ equivalent a year).

Methane and nitrous oxide warm differently from CO₂. Methane lives about 12 years in the air: a steady amount keeps the
warming it has caused nearly steady, a rising amount warms fast, a falling amount cools. GWP* (Smith,
Cain and Allen 2021) turns this into CO₂-warming-equivalent emissions that the TCRE can sum up like CO₂:
```
methane: GWP100 × (0.28 × E + 85 years × yearly change of E)        nitrous oxide: GWP100 × E
```
with GWP100 = 27 for methane and 273 for nitrous oxide (IPCC AR6). Nitrous oxide lives about 110 years, so
it counts like CO₂. The F-gases come as CO₂ equivalent with their GWP100 (IPCC AR6) and count like CO₂ too.
The result goes into the warming (`gases_warming`), not into the CO₂ in the air. Ozone stays as in 2024;
aerosols: see "Aerosols".

| | methane | nitrous oxide | F-gases (CO₂ eq.) | CO₂-warming-equivalent | warming added by 2050 |
|---|---|---|---|---|---|
| 2023, PRIMAP-hist (world) | 317 Mt | 10.5 Mt | 1.55 Gt | | |
| 2025 (177 countries) | 316 Mt | 10.3 Mt | 1.60 Gt | 12.3 Gt | |
| 2050 on the trends | 378 Mt | 12.0 Mt | 2.98 Gt | 14.9 Gt | 0.16 °C |
| `ch4_change = −0.03` (3 % less methane a year) | 189 Mt | 12.0 Mt | 2.98 Gt | 0.9 Gt | −0.04 °C |
| `n2o_change = −0.03` | 378 Mt | 5.9 Mt | 2.98 Gt | 13.2 Gt | 0.15 °C |
| `fgases_change = −0.05` | 378 Mt | 12.0 Mt | 1.24 Gt | 13.2 Gt | 0.15 °C |

Methane on the trend rises by 2.5 Mt a year, more than half of it in China (70 → 103 Mt), then Mexico and
Pakistan; it falls in the USA, Canada and Nigeria. Six countries reach 0 before 2050 on their lines (the
stock stops at 0). The rise counts much more than the amount. Cutting it by 3 % a year (about the Global Methane Pledge, 30 % less by 2030) lowers the
warming of 2050 by 0.2 °C, as much as about 450 Gt less CO₂.

F-gases on the trend almost double by 2050 (1.60 → 2.98 Gt CO₂ equivalent): the line of 2014–2023 knows
nothing of the Kigali Amendment, which asks for 80–85 % less HFCs by the late 2040s. Their warming is
small: 0.03 °C by 2050. Counting them like CO₂ is rough: the most used HFCs live 15 years or less, so
like methane a steady amount warms less than this and a falling amount cools.

## Aerosols
`models/co2_aerosols.toml`: sulphur dioxide (SO₂, mostly from burning coal and oil and from smelters) per
country (pack `ceds_so2_2025`, CEDS v_2025_03_18). In the air SO₂ forms tiny sulphate particles that
reflect sunlight and make clouds brighter: they cool. They stay only days to weeks, so less SO₂ warms
within a few years: cleaner air uncovers part of the warming of the greenhouse gases.

Every country carries on from 2023 (learned up to 2023, `until = 2023`): a country whose SO₂ fell in
2014–2023 keeps falling by the same share of its mean every year (slope / mean, at most 38 % a year, Malta),
so it never gets below 0; a country whose SO₂ rose keeps rising by the same amount every year (a straight
line, not a share: a rise by a share would grow without limit). A slider adds a yearly change by a share
(`so2_change`). Ships, planes and countries outside the 177 are constant (`so2_rest` 5.55 Mt a year, of it
2.59 Mt ships and planes, after the new limits for sulphur in ship fuel of 2020).

The warming: all aerosols (also soot, nitrate and organic particles) changed the energy balance of the
Earth by −1.3 W/m² from 1750 to 2019 (IPCC AR6, very likely −2.0 to −0.6), while the world's SO₂ rose
from 0.38 to 78.2 Mt. The model assumes the effect changes in proportion to the world's SO₂ and turns
the change into degrees with the transient climate response (TCR, 1.8 °C for 3.93 W/m², IPCC AR6):
```
aerosol warming = TCR / F2x × aerosol effect × (SO₂ of the countries − SO₂ of the countries in 2024) / (SO₂ 2019 − SO₂ 1750)
```

| 2050 | SO₂ of the world | aerosol warming added by 2050 | warming 2050 |
|---|---|---|---|
| 2023, CEDS (world) | 69.1 Mt | | |
| 2025 (177 countries and rest) | 66.7 Mt | | |
| trends | 63.3 Mt | +0.03 °C | 2.03 °C |
| `so2_change = −0.05` (5 % less a year) | 25.2 Mt | +0.33 °C | 2.33 °C |
| trends, aerosol effect −0.6 / −2.0 W/m² | 63.3 Mt | +0.02 / +0.05 °C | 2.01 / 2.05 °C |

On the trends SO₂ first falls (China 10.8 Mt in 2023 → 0.7 Mt in 2050, the USA 1.5 → 0.07 Mt) and then
rises again with India (9.9 → 10.3 Mt), Bangladesh, Vietnam and other growing economies. Cutting it by
5 % a year everywhere warms the Earth by 0.3 °C more by 2050: as much as about 650 Gt more CO₂.

## Warming
`models/co2_warming.toml` sums up the CO₂ of the whole world since the end of 2024 and turns it into
degrees with the TCRE (transient climate response to cumulative CO₂ emissions): every 1000 Gt of CO₂ warm
the Earth by about 0.45 °C (IPCC AR6, likely 0.27–0.63 °C). The whole world is the 177 countries plus a
constant amount for the fossil CO₂ they do not cover, mostly ships and planes on international routes
(1.73 Gt a year, Global Carbon Budget 2015–2024), plus the land use of the countries and the rest (see
"Land use"). Methane, nitrous oxide and F-gases add their warming (see "Other gases"), and so does less
SO₂ (see "Aerosols"). The start is the human-induced
warming of 2024, 1.36 °C (Forster et al. 2025), so the file only fits scenarios that start in 2025; the
backtest does not include it.

| 2050 | CO₂ 2025–2050, whole world | warming over 1850–1900 (of it other gases / aerosols) |
|---|---|---|
| trends of 2015–2024 | 1060 Gt | 2.03 °C (0.16 / 0.03) |
| `intensity_extra = −0.03` | 772 Gt | 1.90 °C |
| `growth_factor = 0` | 857 Gt | 1.94 °C |
| births × 0.8 / × 1.2 | 1034 / 1085 Gt | 2.02 / 2.05 °C |
| `land_use_change = −0.05` | 1007 Gt | 2.01 °C |
| `land_use_change = −0.05` and `intensity_extra = −0.03` | 719 Gt | 1.88 °C |
| `ch4_change = −0.03` | 1060 Gt | 1.83 °C (−0.04 / 0.03) |
| `so2_change = −0.05` | 1060 Gt | 2.33 °C (0.16 / 0.33) |
| trends, TCRE 0.27 / 0.63 °C per 1000 Gt | 1060 Gt | 1.78 / 2.29 °C (0.10 / 0.23, aerosols 0.03) |

Until 6 Dec 2026 the warming came from CO₂ alone, 1.84 °C in 2050 on the trends; with methane and
nitrous oxide it was 1.97 °C, with F-gases and aerosols it is 2.03 °C.

Fewer births change the warming to 2050 hardly at all: the children born until then emit little before
2050, and most CO₂ comes from how much each person emits. Even a fast fall of CO₂ only slows the warming: it stops only when the world's CO₂ is near zero.

## CO₂ in the air
`models/co2_air.toml`: the CO₂ in the air is a stock. Every year the CO₂ emitted goes in, and the ocean,
plants and soils take up a share of the CO₂ above the pre-industrial 278 ppm (the sink rate,
0.022 per year). The rate is calibrated: in 2014–2023 the sinks took up 2.9 + 3.2 GtC a year (Global Carbon
Budget 2024) while the air held 130.7 ppm (277.5 GtC) above 278 ppm (NOAA). 2.124 Gt of carbon (7.78 Gt
CO₂) make 1 ppm. Start: 422.79 ppm, NOAA's global mean of 2024.

The sinks weaken as the Earth warms: warmer water holds less CO₂, and heat and drought slow plants and
let soils give off more. The Global Carbon Budget 2024 estimates that climate change made the land sink
0.87 GtC a year smaller in 2014–2023 and the ocean sink 0.17 GtC smaller: together 1.04 of the 6.1 GtC
the sinks took up, at a human-induced warming of 1.19 °C over 1850–1900 (Forster et al. 2024). The model
takes this as a straight line: for every degree above the warming of 2014–2023 the sink rate loses
`sink_weakening` = 14 % of its value (1.04 / 6.1 / 1.19 = 0.143). The warming is that at the start of the
year (`co2_warming`). Written as `sink_strength`: 1 at 1.19 °C, 0.976 in 2025 (1.36 °C at the end of 2024),
0.912 in 2050.

| | CO₂ in the air | share of the year's CO₂ that stays in the air |
|---|---|---|
| NOAA, measured 2024 / 2025 | 422.8 / 425.6 ppm | 2014–2023: 48 % (Global Carbon Budget) |
| model 2025 (not learned from) | 425.1 ppm | 43 % |
| model 2050, trends | 468 ppm | 23 % |
| 2050 with `intensity_extra = −0.03` | 436 ppm (highest: 440 ppm in 2041) | below 0: the air loses CO₂ |
| 2050 with sink rate 0.018 / 0.026 | 481 / 455 ppm | 33 % / 15 % |
| 2050 with `sink_weakening` 0 (sinks that do not weaken) / 0.25 | 463 / 472 ppm | 18 % / 28 % |

The sinks grow with the CO₂ in the air, so when emissions fall the concentration rises more slowly and
then falls. The warming does not fall with it: it follows the summed-up emissions (TCRE). The weaker
sinks do not change the warming either: the TCRE is measured on models with sinks that weaken, so it
contains this already; here they only change how much CO₂ stays in the air. With a fixed
share of 48 % staying in the air (the first version of this file) 2050 would be at 488 ppm.

Limits: the weakening is a straight line fitted to one decade; models of the carbon cycle disagree
widely on how fast the land sink weakens (range 0–25 % per degree on the slider). Droughts and fires of
single years, and a land sink that turns into a source, are not in it. A pulse of CO₂ is not taken up in
several speeds (fast surface ocean, slow deep ocean), which makes the real sinks smaller in the long run,
so the model's concentration is rather too low; 2025 is 0.5 ppm below the measurement.

## Backtest
Learned from ten years, run with the real population, compared with the Global Carbon Budget:

| Start | World in 2024 | naive (CO₂ stays as in the last learned year) | Countries 2024: median size of the error (naive) |
|---|---|---|---|
| 2000 (learned 1990–1999) | −27 % | −36 % | 43 % (51 %) |
| 2010 (learned 2000–2009) | +4.5 % | −19 % | 31 % (35 %) |

From 2000 the model misses China's boom after 2001 and the 1990s are disturbed by the end of the
Soviet Union; from 2010 the world total stays within 10 %. Single countries are far off (small
economies with oil, gas or one large plant). A projection, not a prediction.

## With energy
`models/co2_kaya_energy.toml` splits CO₂ per dollar into two factors:
```
CO₂ = people × GDP per person × energy per dollar × CO₂ per unit of energy
```
Energy per dollar falls with efficiency (better machines, more services, less heavy industry); CO₂ per
unit of energy falls with cleaner energy (wind, sun, water, nuclear instead of coal, oil and gas). Each
changes by the same share every year as in 2015–2024, as CO₂ per dollar in the three-factor model;
`efficiency_extra` and `carbon_extra` add an extra change. Energy: total (primary) energy consumption of
the EIA (pack `eia_energy_2026`, public domain, [data.md](data.md)); 175 countries (without Andorra and
Tuvalu, which have no energy series).

- Scenarios: `scenarios/climate_energy.toml` (2025–2050, with warming and CO₂ in the air) and
  `scenarios/climate_energy_backtest.toml` (backtest from 2010; the energy series of the successor states
  of the Soviet Union start in 1992).
- Written besides the variables of `co2_kaya`: `co2.energy` (EJ/year), `co2.energy_intensity` (MJ per
  dollar), `co2.carbon_intensity` (t CO₂ per TJ), `co2.energy_per_person` (GJ).

```
systemimundi --data data run --scenario scenarios/climate_energy.toml --set modules.stock_flow.co2.constants.carbon_extra.value=-0.03
```

| 2050, 175 countries | CO₂ | energy | warming | CO₂ in the air |
|---|---|---|---|---|
| 2025 (first year) | 36.2 Gt | 616 EJ | 1.39 °C | 425 ppm |
| trends of 2015–2024 | 31.3 Gt | 594 EJ | 2.03 °C | 467 ppm |
| cleaner energy, `carbon_extra = −0.03` | 14.1 Gt | 594 EJ | 1.90 °C | 436 ppm |
| more efficiency, `efficiency_extra = −0.02` | 18.4 Gt | 348 EJ | 1.94 °C | 445 ppm |
| both | 8.3 Gt | 348 EJ | 1.85 °C | 423 ppm |

On the trends the world uses about as much energy in 2050 as in 2025 (growth and efficiency cancel out),
and CO₂ per unit of energy falls from 58.7 to 52.8 t per TJ. Germany: 54.2 → 45.9 t per TJ, 1.92 MJ per
dollar.

Backtest from 2010 (learned 2000–2009) for the same 175 countries, compared with the Global Carbon Budget:

| model | world 2024 | naive | median country (naive) |
|---|---|---|---|
| three factors (`co2_kaya`) | +4.5 % | −19 % | 31 % (36 %) |
| with energy (`co2_kaya_energy`) | +1.3 % | −19 % | 37 % (36 %) |

With energy the world total is closer, but single countries are further off: two shares carried on
instead of one add up their errors. So the three-factor model stays the main forecast
(`climate_co2.toml`, the web page), and the model with energy answers the question "efficiency or cleaner
energy?".

## Limits
- The three-factor model cannot say whether CO₂ falls through less energy or cleaner energy; the model
  with energy can, but its countries are further off in the backtest.
- Territorial emissions: CO₂ emitted inside the country; emissions caused by imported goods count for
  the exporting country.
- Land use per country goes on at the level of 2020–2024 (or by a fixed share); no link to the harvest,
  to prices or to forest policy.
- Other gases and aerosols: methane, nitrous oxide, F-gases and SO₂ go on their own trends, not with the
  economy or energy of the country. Ozone stays as in 2024. The aerosol effect is assumed to follow the
  world's SO₂; soot, nitrate and organic particles, where they are emitted and how clouds react are left
  out. The TCR turns the change of the aerosol effect into degrees at once; the real answer takes a few
  years to decades.
- TCRE is a straight line: it holds for warming of up to about 2 °C and emissions that do not fall to zero;
  the slow answer of the deep ocean is not in it.
- GDP per person goes on along a straight line, CO₂ per dollar by a fixed share: no crises, no policy
  changes, no limits of resources.
