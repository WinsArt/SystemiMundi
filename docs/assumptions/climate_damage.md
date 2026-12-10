# Climate damage: assumptions

*German translation: [../de/annahmen/klimaschaeden.md](../de/annahmen/klimaschaeden.md)*

Every number of `models/climate_damage.toml` and `scenarios/climate_damage.toml` that is not already in
[climate_economy.md](climate_economy.md), with its source. Formulas:
[../formulas/climate_damage.md](../formulas/climate_damage.md).

| Assumption | Value | Source and reason |
|---|---|---|
| damage function | share of GDP lost = `damage_coefficient` × T² | quadratic damage function of the DICE model (Nordhaus); smooth, fitted to estimates up to about 3–4 °C |
| `damage_coefficient` | 0.003467 per K² (range 0–0.0075) | **a view.** Barrage and Nordhaus 2024 (DICE-2023): 0.003467. Howard and Sterner 2017, meta-analysis of damage estimates (without catastrophic damage): 0.007438. 0 = no damage |
| warming of 2024 (`warming_reference`) | 1.36 K | Forster et al. 2025 (as `warming_start` of the CO₂ model); its damage is already in the growth of 2014–2023, so only the change against it counts |
| timing | the warming of the year before | the CO₂ model runs after the growth model in the same year; one year of delay changes the warming by about 0.02 °C |
| where the damage acts | on the GDP index, so also on the investment of the next year | as in DICE, where damage lowers the output that is shared between consumption and investment |
| countries | the same damage share for all 138 | the model has only the global warming; damage per country (Burke, Hsiang and Miguel 2015) needs temperatures per country |

Barrage, L. and Nordhaus, W. (2024): Policies, projections, and the social cost of carbon: Results from the
DICE-2023 model. PNAS 121 (13). Howard, P. H. and Sterner, T. (2017): Few and Not So Far Between: A Meta-analysis of
Climate Damage Estimates. Environmental and Resource Economics 68, 197–225. Burke, M., Hsiang, S. M. and Miguel, E.
(2015): Global non-linear effect of temperature on economic production. Nature 527, 235–239.
