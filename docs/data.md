# Data, data packs and licence profiles

*German translation: [de/daten.md](de/daten.md)*

## Principle
Data never lives in code. The engine loads it at run time from **data packs**. Every pack carries its
own licence, and every run knows which licences went into its result.

## NC licences
"NC" means *NonCommercial*, e.g. CC BY-NC 4.0 or CC BY-NC-SA 3.0 IGO. Such data may only be used
non-commercially. Schools, public research and private use are usually allowed, a game that is sold is
not – even if the data is only downloaded later: the licence governs the **use** of the data, not just
where it is stored.

## Data pack
```
data/<pack>/
  pack.toml        metadata (required)
  LICENSE          licence text or reference
  *.csv            data
```
`pack.toml`:
```toml
id = "un_wpp_2024_population"
title = "UN World Population Prospects 2024 – population by country and year"
source = "https://population.un.org/wpp/"
retrieved = "2026-12-03"
license = "CC-BY-3.0-IGO"     # SPDX identifier
commercial = true             # false for NC licences
share_alike = false           # true for SA/ODbL: derivatives under the same licence
attribution = "United Nations, DESA, Population Division (2024). World Population Prospects 2024."
```

## Licence profiles
Every run has a profile:

| Profile | Loads | Use |
|---|---|---|
| `open` (default) | all packs incl. NC | simulation for schools and research |
| `commercial` | only packs with `commercial = true` | any commercial product, e.g. the game |

Rules (implemented with the data loader, milestone 4):
1. In the `commercial` profile the engine refuses NC packs with an error instead of silently skipping them.
2. Every module names an **alternative** without NC for the data it needs, or it does not run in the
   `commercial` profile. A missing alternative thus becomes visible early.
3. Every output (record, export, user interface) lists the packs used with attribution
   (attribution requirement).
4. **Calibration:** parameters estimated from NC data count as derived from the NC pack and are
   labelled the same way. For the commercial profile, calibration uses free data.
   (Legally a grey area – when in doubt, keep them separate.)
5. A commercial build bundles only `commercial = true` packs; CI checks this.

## Preferred sources
CC0, CC BY, ODbL before NC. Candidates: UN WPP (CC BY 3.0 IGO), World Bank (CC BY 4.0), Our World in
Data (CC BY 4.0, but check the licence of the underlying data), FAOSTAT (check current licence), Global
Carbon Project, Penn World Table.
