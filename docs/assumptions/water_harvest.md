# Water and harvest: assumptions

*German translation: [../de/annahmen/wasser_ernte.md](../de/annahmen/wasser_ernte.md)*

Model: [../water_harvest.md](../water_harvest.md), formulas:
[../formulas/water_harvest.md](../formulas/water_harvest.md). The assumptions of the water model with
real data ([water_sectors.md](water_sectors.md)) and of the cereal model ([food_cereals.md](food_cereals.md))
apply unchanged.

| Choice | Value | Why |
|---|---|---|
| `ky`, yield response factor | 1.0, range 0.9–1.25 | FAO Irrigation and Drainage Paper 33 (Doorenbos and Kassam 1979), whole growing season: wheat 1.0 (spring 1.15), maize 1.25, sorghum 0.9. 1.0 for "cereals" as a whole |
| irrigated share | land equipped for irrigation / cropland, at most 1, of the last calibration year | the only area of irrigation for most countries (FAOSTAT Land Use, item 6690); equipped land is not always irrigated, and irrigated fields give more than rain-fed ones |
| water deficit | 1 − received / demand of the group "Agriculture" | the demand is today's withdrawal, with which the fields gave the trend yield |
| effect | the year itself only | a dry year does not change the trend of later years (no soil damage, no fewer investments) |
| even deficit | every irrigated field gets the same share less | simplest choice; farmers would rather leave fields dry, which costs less yield |
