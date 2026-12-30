# How we check the numbers

*German translation: [de/verifikation.md](de/verifikation.md)*

Two different questions, often mixed up:

| Question | Name | Answered by |
|---|---|---|
| Does the program compute what the formulas say? | **verification** | tests, this document |
| Do the formulas describe the real world? | **validation** | comparison with real data (later milestones) |

## What the reference in `reference/` proves – and what not

`reference/engine.js` is the JavaScript prototype the model started with. The golden tests
(`modules/water_allocation/tests/golden.rs`) require the Rust engine to reproduce its results bit
for bit. That proves **one** thing: the port from JavaScript to Rust lost nothing. It does **not**
prove that the prototype was right – a mistake in the prototype would be reproduced just as exactly.
The golden tests remain useful as a guard: any unintended change in the arithmetic shows up at once.

The population model has its own checks in `modules/population/tests/population.rs`: exact replay of
the UN data (no tolerance), the balance of stock and flows every year, a hand calculation and the
limits ([formulas/population.md](formulas/population.md)). The age-group model is checked in
`modules/population/tests/ages.rs` (exact replay, hand calculation, ageing, limits, rates of the year) and against the UN
data in `ages_un_data.rs` ([formulas/population_ages.md](formulas/population_ages.md)). The backtest
(`backtest_un_data.rs`) checks that the model reads no data after 1990 ([backtest.md](backtest.md)).

Model files (`modules/stock_flow/tests/`): the population model written as a model file gives the
same numbers as the Rust module bit for bit, for every country and year and five sets of factors
(`population_as_file.rs`); small invented models are checked by hand, for the balance of every stock
and for the errors a model file must give (`models.rs`, [model_files.md](model_files.md)). The
cereal model reads no FAOSTAT data after 1990 in its backtest (run with all data and with every later
row removed, equal bit for bit) and compares all 141 countries (`cereals_fao_data.rs`, [food.md](food.md)). The water model with real
countries is checked by hand for Egypt, for every country of its region set, and for the override text and
the example scenario, which must give the same numbers as the data (`sectors.rs`,
[water_sectors.md](water_sectors.md)). Water and harvest coupled: every year of the Egypt scenario the
water factor, the yield and the irrigated share are recalculated by hand from the water model's value
and the pack, bit for bit; with ten times the water the harvest equals the trend; an unknown group is
an error that names the groups (`water_harvest.rs`, [water_harvest.md](water_harvest.md)). Climate and
harvest coupled: the 158 countries are exactly the CO₂ countries with cereal data in every calibration year;
the heat factor and the yield are recalculated by hand from the warming of the same year and the shares of
wheat, rice and maize from the packs, bit for bit; every country loses between the rice and the maize loss,
Bangladesh less than the USA; with `heat_scale = 0` the harvest equals the trend bit for bit; the warming is within 0.01 °C of the
climate scenario; two models that read each other in the same year are refused (`climate_harvest.rs`,
[climate_harvest.md](climate_harvest.md)). Climate and water coupled: the 152 countries are exactly the CO₂
countries with water and CMIP6 data; the water factor and the water stress are recalculated by hand from the
warming of the same year and the packs, bit for bit; Spain and Morocco get drier, India wetter; with no
sensitivity and growth of the withdrawal the water stress equals the data bit for bit; the withdrawal factor
(households with the people, industry with the GDP, 1 % saving a year) is recalculated bit for bit; the mean drought index and the chance of a
drought year are recalculated bit for bit, most countries get drought years more often, a threshold of −2
lowers every chance and leaves the water unchanged; the warming is within 0.01 °C of the climate
scenario (`climate_water.rs`, [climate_water.md](climate_water.md)). Climate, water and harvest coupled:
the 140 countries are those of the harvest and water scenarios with irrigation data in every year
2014–2024; the irrigation supply, the irrigation, drought and heat factors and the yield are recalculated
bit for bit from the values of the same year; without water and drought losses the yield is trend × heat
bit for bit (`climate_water_harvest.rs`, [climate_water_harvest.md](climate_water_harvest.md)). Economy coupled to
CO₂, meat and water: the 138, 108 and 131 countries are those of the CO₂, meat and water scenarios that are in the
growth model; the GDP the CO₂, meat and water models use is that of the growth model of the same year bit for bit,
and CO₂ = GDP × CO₂ per dollar bit for bit; the rests of the countries left out agree with the packs; the harvest
stays that of the meat scenario; faster productivity gives more CO₂, warming, meat, feed and withdrawal
(`climate_economy.rs`, `livestock_economy.rs`, `water_economy.rs`, [climate_economy.md](climate_economy.md)). Health
and population coupled: with the file values the change of the child deaths is 0 bit for bit and the population
equals that of `health_economy.toml` bit for bit; the reference mortality does not move when the scenario does;
the change is recalculated bit for bit; in 2024 nothing changes, in 2025 the children aged 0–14 differ by the UN
deaths times the change of 2024 (to a millionth); more sanitation gives fewer child deaths and more people
(`health_population.rs`, [health_population.md](health_population.md)). Education and economy coupled: on the
middle path GDP, skills and population equal `economy_growth.toml` bit for bit; the change of the skills is
recalculated bit for bit from the pack, and the skills are those of the middle path times 1 + the change; nothing
changes before 2026; faster schooling gives more GDP per person, stalled less; a wrong `birth_change_year` is
refused (`education_economy.rs`, [education_economy.md](education_economy.md)). Rebuilding `wic_education_2023`
from the downloaded WIC files gives the earlier columns byte for byte. Education
and population coupled: the regions are the 200 countries of the Wittgenstein Centre pack; on the middle path
the population, births and children equal those without the education model bit for bit; on the paths 1,
−1 and 0.5 the education of the women, the fertility index and the change of the births are recalculated bit
for bit from the pack, the paths start together in 2025, faster schooling gives fewer people and stalled
schooling more in 2050 and 2100; without a causal effect nothing changes (`education_population.rs`,
[education.md](education.md)). Meat and feed: the regions are the 127 countries of the meat pack, all in the
food balance; meat per person, the feed factor, feed and food are recalculated bit for bit from the packs and
the GDP per person of the year; the harvest is that of the food balance bit for bit; with 2 % less meat a
year every country feeds less and eats more cereals in 2050 (`food_livestock.rs`,
[livestock.md](livestock.md)). Economy: the regions are the 140 countries of the Penn World Table pack; capital,
productivity, skills, workers, the GDP index, GDP and GDP per person are recalculated bit for bit from the packs
and the population model; more investment or productivity gives more GDP, no growth of skills less; the
backtest reads no economic data after 2013 (bit for bit equal without those rows), beats the naive forecast and
misses the world GDP of 2023 by −1.2 %, less than the straight line (−3.6 %) (`economy.rs`,
[economy.md](economy.md)). Research: with the R&D of 2014–2023 every value equals the growth model bit for bit;
the R&D share and the productivity are recalculated bit for bit with 1.5 × the R&D; if only the USA doubles its
R&D every other country gains less than the USA, and nothing without spillovers (`research.rs`,
[research.md](research.md)). Health: the regions are the 133 countries of the health pack; child mortality,
life expectancy and child deaths are recalculated bit for bit from the packs and the GDP per person and births
of the year; faster sanitation or growth lowers mortality in every country (`health.rs`, [health.md](health.md)). Poverty:
the regions are the 122 countries of the PIP pack; mean and median income, the shares below the poverty line
and the food line, the people in them and the Gini index are recalculated bit for bit from the packs and the
GDP per person of the year; a smaller spread keeps the mean bit for bit and lowers the Gini index, dearer food
raises the share without a healthy diet, faster growth lowers poverty in every country (`poverty.rs`,
[poverty.md](poverty.md)). Conflicts: flight, returns, the people abroad (equal to the stock of the next year),
the hosted people and the battle deaths are recalculated bit for bit for all 237 countries; peace in the
countries with a war leaves the other countries bit-identical and only lowers the numbers, more returns lower
them too (`conflict.rs`, [conflict.md](conflict.md)). Urbanization: the regions are the 204 countries of the
urban pack; the urban share, urban and rural people are recalculated bit for bit with the learned slope of
ln(urban / rural); with speed 0 the share stays at that of 2024 bit for bit, faster goes further the same way;
the backtest's first year follows bit for bit from 2004–2013 (`urban.rs`, [urban.md](urban.md)). Public
finances: the regions are the 129 countries of the IMF pack; rate, primary balance, steady balance and debt
are recalculated bit for bit for every year with the median rate and the GDP growth of the growth model, also
in the backtest from 2004–2013; saving lowers the debt of every country and a higher rate raises it
(`finance.rs`, [finance.md](finance.md)). Sea level: rate, rise since 2024 and since 1993 and the people near
sea level are recalculated bit for bit from the warming and the people the other models wrote, for all 177
countries; the rise is the same in every country; 5 mm a year more melt adds 13 cm by 2050 and leaves warming
and people bit-identical (`sea_level.rs`, [sea_level.md](sea_level.md)). Forests: the regions are the 201 countries of the forest
pack; forest, share, forest against 1993 and species at risk are recalculated bit for bit from the slope of the
ten years before the first; with change factor 0 every forest stays as in the year before; the backtest learns
only until 2013 (`forest.rs`, [forest.md](forest.md)). Forests and climate coupled: the regions are the 171 CO₂
countries with forest data and the rests hold the countries left out; on the trend the CO₂ of the forest is exactly 0
and the land use of every country that of `climate_co2.toml` bit for bit; the land use is that of the trend plus
the CO₂ of the forest bit for bit; stopping and doubling the trend change the first year by the same amount in
opposite directions; less clearing and new forest lower the warming, more clearing raises it
(`forest_climate.rs`, [forest_climate.md](forest_climate.md)). Climate damage coupled: regions and rests are those of
`climate_economy.toml`; with no damage every value equals it bit for bit; the damage factor is recalculated bit for
bit from the warming of the year before (1 in the first year, where GDP is that without damage); a stronger damage
gives less GDP, CO₂ and warming, DICE-2023 about 1 % less GDP in 2050 (`climate_damage.rs`,
[climate_damage.md](climate_damage.md)). Meat and climate coupled: the regions are the 124 CO₂ countries with meat and
gas data and the rests hold the countries left out; on the reference the extra methane is exactly 0 and the methane
and GWP* emissions of every country those of `climate_co2.toml` bit for bit; the methane is that of the reference
plus the extra methane bit for bit, with one methane per kg of meat for all countries; less meat lowers the warming,
more raises it (`livestock_climate.rs`, [livestock_climate.md](livestock_climate.md)). Education and health coupled: on the middle path
every value equals `health_population.toml` bit for bit; the change of child mortality is recalculated bit for bit
from the pack, and child mortality is that without the schooling link times 1 + the change while births and income
are the same; nothing changes before 2026; faster schooling gives fewer child deaths, stalled more, and the link adds
to the effect of births and income (`education_health.rs`, [education_health.md](education_health.md)). Debt with climate damage: the regions are the 127 CO₂
countries of the growth model and the debt pack and the rests hold the countries left out; in the first year the
damage changes no debt; in the second year it raises the debt ratio of every country with debt; a stronger damage
gives a higher debt ratio of all countries together (`finance_climate.rs`, [finance_climate.md](finance_climate.md)). World model: the regions are the countries with at least 1 million people, every value of `world_estimates` fills a gap and a gap without one is an error, the rests agree with the packs, without damage the GDP and the people are bit for bit those of `climate_economy`, the loops act a year later, the link from food to child mortality is exactly 0 while it is off and is recalculated bit for bit when on, and education, less CO₂ and more equal incomes reach the other parts (`world_model.rs`, [world_model.md](world_model.md)). Refugees and population: with all factors 1
the migration change is exactly 0 and every value equals the conflict scenario bit for bit; in the first year the
people do not change; in the second year they differ by the change of the year before; peace gives Ukraine, Syria,
Afghanistan and Sudan more people and Germany and the USA fewer, more war the opposite (`conflict_population.rs`,
[conflict_population.md](conflict_population.md)). Towns and household water: the regions are the 149 countries of
the water scenario with urbanization data and the rests hold the countries left out; with `urban_water_ratio = 1`
every value equals the scenario without the coupling bit for bit; with a ratio of 2 the water stress rises where the
urban share rose since 2022 and falls where it fell; faster urbanization gives more household water
(`urban_water.rs`, [urban_water.md](urban_water.md)). Inequality and health: the regions are the 118 poverty
countries with health data; with `spread_factor = 1` the income gap is exactly 0 and every value equals the scenario
without the coupling bit for bit; less inequality gives lower child mortality and longer lives in every country, more
inequality the opposite (`poverty_health.rs`, [poverty_health.md](poverty_health.md)). Research and CO₂ per dollar: with the R&D of
2014–2023 every value equals `climate_economy.toml` bit for bit; more R&D gives more GDP and a lower CO₂ per dollar in
every country; without the saving the CO₂ per dollar stays as with the R&D of 2014–2023 and the CO₂ is higher
(`climate_research.rs`, [research_efficiency.md](research_efficiency.md)). Sea level and disasters: with
`sea_effect = 0` every value equals `disaster_climate.toml` bit for bit; with the sea level no country has fewer
displacements and more than 100 countries have more; a smaller rise per doubling and a faster rise give more
(`disaster_sea.rs`, [disaster_sea.md](disaster_sea.md)). Fish: the regions are the 204 countries of the fish
pack; catch, aquaculture, share farmed and fish per person are recalculated bit for bit from the pack and the
people of the population model; with farm factor 0 aquaculture stays as in 2024; the backtest learns only until
2013 (`fishery.rs`, [fishery.md](fishery.md)). Disasters: the regions are those of the climate model;
the expected displacements, per 1000 people and from the warming are recalculated bit for bit from the IDMC
share, the people and the warming; without the warming term they follow the people only and the climate stays
bit-identical; the backtest learns only until 2017 (`disaster.rs`, [disasters.md](disasters.md)). Governance: the regions are the 205 countries of the
governance pack; score and chance of a war year are recalculated bit for bit, also when the score falls; without
reform the score stays as in 2024; without the link every country has the chance at a score of 50
(`governance.rs`, [governance.md](governance.md)). Governance and conflicts: without reform the conflict model
runs bit for bit as on its own for the 205 countries; with reform flight and battle deaths are those of the plain
conflict model times the risk ratio, bit for bit, and fewer people are abroad (`governance_conflict.rs`). Population
and food coupled: with all factors 1 cereals per person equal the UN-based forecast bit for bit and are
recalculated by hand from the population model; with fewer births the harvest stays bit-identical and
every country has fewer people and at least as much per person (`food_population.rs`,
[food_population.md](food_population.md)). Food balance: harvest, people and cereals per person are
bit-identical to the population-coupled forecast for each of the 132 countries; food per person and
the share of the need are recalculated by hand, bit for bit; supply, food and feed are never below 0
and food plus feed never above the supply; without cereal trade every net importer has less food energy
and every exporter at least as much (`food_balance.rs`, [food_balance.md](food_balance.md)). World market: the harvest is bit-identical to the
food balance; in every year no country imports and exports at once, nobody trades more than offered
or asked, and every importer gets the same share of its wish; with the scenario's values every wish is
met exactly, with a tenth less harvest everywhere it is not and nobody has more food energy
(`food_market.rs`, [food_market.md](food_market.md)). Grain stocks: without a bad year the world market
with stocks runs bit for bit as without; in a bad year the market is the same, the stocks move by intake
and release bit for bit, never fall below the working stocks and are filled up again; 11 instead of 16
countries below the need in 2026 (`grain_stocks.rs`, [grain_stocks.md](grain_stocks.md)). World price: with
`price_response = 0`, and with the trend harvest (enough grain, price 1), every value is that of the world market
without a price, bit for bit; with a tenth less harvest the price rises (1.32), the market clears, every country
gives up exactly its elasticity times the rise of the price, and poorer countries have the larger elasticities;
the countries without WDI income get one from the Penn World Table; unknown or circular `missing` sources and a
wrong `missing_factor` unit are errors (`food_prices.rs`, [food_prices.md](food_prices.md)). Climate in the world
market: with `heat_scale = 0`, and with no warming beyond 2024, every value is that of `food_prices`, bit for bit;
the warming follows its path to 2.033 K, the world harvest of 2050 is 3 to 5 % below the trends, maize countries
lose more than rice countries, and a bad year in 2045 raises the price more than without the warming
(`food_climate_market.rs`, [food_climate_market.md](food_climate_market.md)). `total(...)` is checked by hand in `formula.rs`.
CO₂ (Kaya identity): GDP and CO₂ are recalculated by hand from the written factors and the UN population,
bit for bit, for all 177 countries and years; a faster fall of CO₂ per dollar and no growth give less
CO₂; both backtests (from 2000 and 2010) are closer than the naive forecast for the world and the
median country; a learned value divided by a series in the wrong unit is refused; the world's CO₂ and the warming are
recalculated by hand from the countries' CO₂, bit for bit; with the engine's age-group model (all factors
1) CO₂ and warming are bit-identical to a run with the UN series, and fewer births give less; CO₂ in the air, the strength of the sinks (weaker with warming), uptake and airborne share are recalculated bit for bit, sinks that do not weaken leave less CO₂ in the air, methane, nitrous oxide and F-gases of 177 countries are recalculated bit for bit from the pack (lines learned up to 2023 with `until`; a later `until` still ends at the year before the first), their CO₂-warming-equivalent (GWP*) adds to the warming bit for bit and leaves the CO₂ in the air unchanged, less methane lowers the warming (`climate_gases.rs`), SO₂ of 177 countries (a fall by a share of the mean, a rise by an amount) and the aerosol warming are recalculated bit for bit from the pack with and without an extra change, SO₂ never gets below 0, countries without data stay 0, cleaner air warms and leaves the CO₂ in the air unchanged (`climate_aerosols.rs`), 2025 is within 1 ppm of NOAA's
measurement, the share falls with falling emissions and the concentration peaks before 2050 when CO₂ falls
fast (`climate_co2.rs`). With energy: GDP, CO₂ per person, CO₂ per dollar and energy per person are recalculated from the
written values bit for bit for 175 countries; cleaner energy leaves the energy bit-identical and lowers CO₂
in every country, more efficiency lowers both; the backtest from 2010 is closer than the naive forecast for
the world (`climate_energy.rs`). Land use: the start value of every country is recalculated from the pack
(mean of the three models over 2020–2024) and every year with and without a yearly change, bit for bit;
the 177 countries sum up to 4.40–4.43 Gt, Brazil above 1 Gt, China below 0; the world CO₂ of the warming
adds the countries' land use in the order of the formula, and less land use lowers the warming; Aruba,
Bermuda, Hong Kong and Macao are 0, so all three climate scenarios run (`climate_land_use.rs`,
[climate_co2.md](climate_co2.md)).

## Independent checks (`modules/water_allocation/tests/verification.rs`)

These tests do not use the prototype. They compare the engine with [formulas/water.md](formulas/water.md):

1. **Worked by hand.** Inputs small enough to calculate on paper or with exact fractions:
   - Majority with 80 units: City and Farmers get their full 75, Upstream 3 and Fishers 2.
   - Veto with 80 units: everyone gets 80 %; with 70 units it blocks, 56 units remain, 56 % each.
   - Council with 100 and 60 units: base share by head count, rest by open demand (exact fractions).
   - Satisfaction 70 → 55 → 44.5 → 37.15 → 32.005 and the split-off wish in year 4.
   - Voice bonus only for Veto and Council; lost water 20 % (veto blocked) and 3 % (council).
2. **Invariants** for all four rules, 300 parameter sets drawn from the documented ranges, 30 years
   each: nobody receives more than their demand, no more water is handed out than there is,
   satisfaction stays within 0–100, Majority and Lottery waste nothing, an unblocked veto gives
   everyone the same share, only Veto blocks, Majority fills its members first, Lottery serves at
   most one group partly, all rules face the same weather for the same seed.
3. **Limit cases.** No water: everyone gets 0, no division by zero, nothing counted as lost. Plenty
   of water: every rule keeps the peace and satisfaction approaches 100 as `100 − 30 · 0.7ⁿ`.
4. **Statistics of the weather** (20 000 or 40 000 years, bound 4 standard errors, fixed seeds so the
   test is deterministic): average water `mean` without droughts and
   `mean · (1 − drought/100 · (1 − drought_factor))` with droughts (85 → 79.9); drought years occur
   with the assumed probability; the lottery puts each of four equal groups first in a quarter of the
   years.

Hand-calculated decimal values (0.3, 0.97 …) are not exact in binary floating point. These tests
therefore allow a difference of 1e-9 against hand values, stated in the test file. Results of the
engine against each other (terminal, browser, golden data) stay bit-exact.

**Do the tests catch mistakes?** Checked on 4 Dec 2026 by planting two errors in the model and
restoring it afterwards: "the majority is formed by the smallest groups" → 4 tests fail; "the
council's base share follows demand instead of head count" → 1 test fails.

## Findings

- **Rounding crumbs under Majority.** When the water does not even cover the majority, the others
  should get nothing. They get about 1e-17 of their demand: "water minus the majority's share" is not
  exactly zero after rounding. The formula is right; the effect is far below anything visible and is
  kept, because the golden data of the prototype contains it too. The invariant test allows up to
  1e-12 and would catch anything real.

## Validation – what is possible

The water model's numbers are invented ([assumptions/water.md](assumptions/water.md)), so it cannot
be validated against measurements; it is a teaching model about rules. What can be checked:

- **Plausibility:** do results move in the expected direction? (More water → more peace; more
  droughts → less peace. Both visible in the rule comparison.)
- **Sensitivity:** which conclusions hinge on which invented numbers ([sensitivity.md](sensitivity.md)).
- **Review:** the formulas are short and public; anyone can recompute them.

Real validation starts with real data: population (milestone 4) and the backtest from 1990 with
separate calibration and test periods (milestone 5, [backtest.md](backtest.md)). Its first result: an
age-group model with fixed rates overshoots the world population of 2023 by about 29 %.

## Run

```
cargo test -p systemimundi-water-allocation --test verification
```

Part of `cargo test --workspace` and therefore of CI.
