# Borders of the time 1950–1989 (CShapes 2.0)

States and dependencies as they existed at the end of each year 1950–1989, for the world map of the web
page before 1990. Display only: no simulation number depends on them. From 1990 the map uses
`natural_earth_map` and `historical_states`.

**Licence: CC BY-NC-SA 4.0 (non-commercial).** The pack is loaded only in the profile `open`; a
commercial build leaves it out (`docs/data.md`).

`coverage.toml`: the years the pack covers completely (1950–1989); other years are refused.

`states.csv`, one row per CShapes record:

| column | meaning |
|---|---|
| `id` | `GW<gwcode>_<start date>`, unique |
| `gwcode` | Gleditsch–Ward code of the state (not ISO) |
| `name` | name as given in CShapes |
| `from`, `to` | first and last year at whose end the record exists (end-of-year rule as in `historical_states`) |
| `members` | present-day units (region set `countries`) lying at least half inside |
| `parts` | present-day units lying 10–50 % inside: the record covers part of them, so it has no separate data for that area (e.g. Germany in the GDR) |
| `exact` | `true` when every member lies at least 95 % inside, the members cover at least 95 % of the area and there are no parts |
| `path` | SVG path as in `natural_earth_map` (tenths of a degree, x = longitude, y = −latitude), simplified with 0.06° |

## How the members were found (generated, not checked)
Built with `tools/make_cshapes_pack.py`. Each present-day unit of the Natural Earth map is sampled
with grid points (0.5°, finer for small units, the mean of its outline for the smallest), and each
point is tested against the record's outline. All memberships are generated; none has been checked
by hand. 282 records, 180 of them `exact`.

## Known limits
- Present-day units can only be summed, not split. Where a state of the time covered only part of a
  present-day unit (GDR, North and South Vietnam, North Yemen, Malaya, West Irian, British Togoland
  ...), the page marks it as "no separate data".
- Not in CShapes for some or all years 1950–1989 (drawn with their present-day outline and own data):
  many small islands and territories (e.g. Greenland, Faroe Islands, Falkland Islands, most Caribbean
  and Pacific islands, Andorra, San Marino), Bahrain until 1970, Kuwait until 1960; the Maldives
  because their sample point falls outside the simplified CShapes outline.
- Borders follow CShapes; several were disputed. The project takes no position.

## Source and licence
CShapes 2.0, https://icr.ethz.ch/data/cshapes/. Citation requested by the authors: Schvitz, Guy,
Seraina Rüegger, Luc Girardin, Lars-Erik Cederman, Nils Weidmann, Kristian Skrede Gleditsch (2022).
"Mapping The International System, 1886-2017: The CShapes 2.0 Dataset". Journal of Conflict
Resolution 66(1), 144–61. Licence: CC BY-NC-SA 4.0.
