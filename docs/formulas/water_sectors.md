# Water with real data (`water-sectors`): formulas

*German translation: [../de/formeln/wasser_sektoren.md](../de/formeln/wasser_sektoren.md)*

Code: `modules/water_allocation/src/sectors.rs` (`sector_setup`). Data: pack `wdi_water_sectors_2026`,
values in percent as published. Results and limits: [../water_sectors.md](../water_sectors.md).

For a country `c` and year `y` (default 2022), with the withdrawal shares `w_agri`, `w_ind`, `w_dom`,
the employment shares `e_agri`, `e_ind`, `e_srv` and the water stress `s` (all in %):
```
W              = w_agri + w_ind + w_dom                 sum left to right (num::sum)
need(Agriculture) = 100 · w_agri / W                    water units per year
need(Industry)    = 100 · w_ind  / W
need(Households)  = 100 · w_dom  / W
pop(Agriculture)  = e_agri                              % of the people working
pop(Industry)     = e_ind
pop(Households)   = e_srv                               services stand for the households
mean           = 100 · 100 / s                          water units per year (withdrawal = 100 units)
spread         = 0.3 · mean                             water units (invented share)
```
The three demands add up to 100 like the demands of the invented example, so `mean` is measured on
the same scale: the country's withdrawal is 100 units, its renewable water after environmental flows
is `mean` units. Everything else is the water model unchanged ([water.md](water.md)).

The engine refuses a country or year without all seven values, a sum `W` that is not above 0 and a
water stress that is not above 0. The table `[modules.water_allocation.sectors]` (region, year,
`mean` from the data, source) names the source in the list of assumptions and sets the ranges of the
sensitivity analysis: `mean` from 0.5 to 1.5 times the value from the data, `spread` from 0 to 0.6
times it ([../assumptions/water_sectors.md](../assumptions/water_sectors.md)).
