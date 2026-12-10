# Sea level and natural disasters

*German translation: [de/naturkatastrophen_meer.md](de/naturkatastrophen_meer.md)*

A coupled model. The disaster model ([disasters.md](disasters.md)) lets displacements grow with the people and with
the heavier rain and storms of the warming. The sea-level model ([sea_level.md](sea_level.md)) gives the rise of the
sea and the people living near it. In this scenario **a higher sea makes coastal floods more frequent**, and the
displacements of countries with many people near the coast grow.

- Scenario: `scenarios/disaster_sea.toml` (177 countries, 2025–2050): `disaster_climate.toml` plus the model files
  `sea_level` and `disaster_sea`. "What if" with `flood_doubling` (how much rise doubles coastal floods), `sea_effect`,
  `ice_extra` of the sea model (faster melting of the ice sheets) and the constants of the disaster and CO₂ models.
- Data: `wdi_disaster_2026`, `wdi_coast_2026` and those of the CO₂ model (World Bank data: profile `open` only).
- Formulas: [formulas/disaster_sea.md](formulas/disaster_sea.md). Assumptions:
  [assumptions/disaster_sea.md](assumptions/disaster_sea.md).

```
systemimundi --data data run --scenario scenarios/disaster_sea.toml
systemimundi --data data run --scenario scenarios/disaster_sea.toml --set modules.stock_flow.sea.constants.ice_extra.value=0.005
```

## How the coupling is made
The share of the displacements of a country that happen near the coast is taken to be the share of its people living
5 metres or less above sea level (2015). That part grows with the sea-level rise since 2025:

```
sea_factor     = 2 ^ (sea_rise / flood_doubling)                  (flood_doubling = 0.15 m)
sea_multiplier = 1 + coastal share · (sea_factor − 1)
displaced      = displaced with the weather of the warming · sea_multiplier
```

With `sea_effect = 0` the multiplier is exactly 1 and every value is that of `disaster_climate.toml` (tested).
`climate_extra` now holds both the weather and the sea level; `sea_extra` the sea level alone.

## Results (10 Dec 2026)
| 2050, 177 countries | sea-level rise since 2025 | displacements a year | from the sea level | from the warming in all |
|---|---|---|---|---|
| without the sea level (`disaster_climate`) | — | 28.7 million | — | 1.6 million |
| **floods double every 15 cm** (file value) | **0.16 m** | **30.2 million** | **1.6 million** | **3.2 million** |
| floods double every 30 cm | 0.16 m | 29.3 million | 0.7 million | 2.2 million |
| floods double every 5 cm | 0.16 m | 40.3 million | 11.6 million | 13.2 million |
| faster ice melt (`ice_extra = 0.005`), 15 cm | 0.29 m | 32.7 million | 4.1 million | 5.7 million |

Most added displacements in 2050 (file values): the Philippines 0.63 million (10 % of their displacements), China
0.23 million (5 %), Bangladesh 0.18 million (8 %), Vietnam 0.13 million (24 %), India 0.08 million (2 %).

- **The sea level doubles the climate's share of displacements** by 2050: 1.6 million a year from the weather, and as
  many again from the higher sea.
- **The answer depends on the coasts:** where tides and storms are small (the tropics), a little rise means many more
  floods; the range of `flood_doubling` changes the result by a factor of almost 20.
- **Low deltas are hit most:** Vietnam, the Philippines and Bangladesh have many people near the sea and many
  displacements already.

## Limits
- **Coastal share from where people live.** Not every displacement of people near the coast is a coastal flood, and
  storms also displace people further inland.
- **One doubling for all coasts.** The rise that doubles floods depends on the tides and storms of each place.
- **Dikes stay as they are;** protection is the `protection` slider of the disaster model for all hazards.
- **No damage and no moving away:** the model counts displacements, not the costs or people leaving the coast for
  good.
