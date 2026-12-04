# Countries and areas (UN WPP 2024)

The region set `countries`: the 237 countries and areas for which the UN World Population Prospects
2024 publish data. Use it in a scenario with

```toml
[regions]
set = "countries"
```

Columns of `regions.csv`:
- `id`: ISO 3166-1 alpha-3 code, used as region id everywhere. Sorted alphabetically; this is the
  order of all per-region values.
- `m49`: UN M49 numeric code.
- `name`: name as used by the UN.
- `note`: the UN's note on the area, e.g. which areas the data for a country does not include.

## What a "country" is here
The list follows the UN statistics, not a political judgement. It includes dependent territories
(e.g. Greenland, Puerto Rico) as separate units, because the statistics count them separately, and
it includes areas with disputed status as the UN lists them:
- **Kosovo** (`XKX`, a user-assigned code, not an official ISO code) is a separate unit; the data for
  Serbia does not include it.
- **Taiwan** (`TWN`, "China, Taiwan Province of China"), **Hong Kong** and **Macao** are separate units;
  the data for China does not include them.
- **Western Sahara** (`ESH`) and the **State of Palestine** (`PSE`, including East Jerusalem) are
  separate units.

The project takes no position on any of these; it uses the units of its data source.

## Source and licence
Adapted from: United Nations, Department of Economic and Social Affairs, Population Division (2024).
World Population Prospects 2024, Online Edition. Licence CC BY 3.0 IGO (see `LICENSE`).
Built with `tools/make_wpp_packs.py` from the files listed there.
