# Fish catch and aquaculture by country (World Bank WDI: FAO)

| Series | Unit | Meaning |
|---|---|---|
| `capture` | t/year | wild fish, crustaceans, molluscs and other aquatic animals caught at sea and in inland waters, live weight, for all purposes (commercial, industrial, recreational, subsistence) |
| `aquaculture` | t/year | farmed fish, molluscs, crustaceans and aquatic plants (seaweed), harvested for consumption |
| `fish` | t/year | `capture` + `aquaculture` (derived) |

- **Source:** World Bank, World Development Indicators ER.FSH.CAPT.MT and ER.FSH.AQUA.MT, from FAO (FishStat).
- **Use:** fisheries and aquaculture ([../../docs/fishery.md](../../docs/fishery.md)).
- **Years:** 1960–2024.
- **Production, not food:** the values are what a country catches or farms, not what its people eat. Part is
  exported, part becomes fishmeal and oil; aquatic plants are counted by their wet weight.
- **Countries:** `regions.csv` lists the 204 countries with both values in every year 2004–2024 and fish above 0
  in each of these years.

## Source and licence
World Bank, World Development Indicators, retrieved 7 December 2026, CC BY 4.0 (see `LICENSE`). Values from
FAO: profile `open` only, like the FAO packs. Built with `tools/make_wdi_fish_pack.py`.
