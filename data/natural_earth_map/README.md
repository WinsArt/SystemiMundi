# World map (Natural Earth 1:50m)

Outlines of the units of the region set `countries`, for the world map on the web page. Display only:
no simulation number depends on them.

`shapes.csv`: columns `id` (as in `countries`) and `path` (SVG path; coordinates in tenths of a
degree, x = longitude, y = −latitude; equirectangular). Simplified with a tolerance of 0.06°.

## How the outlines were matched to the UN units
Built with `tools/make_map_pack.py` from Natural Earth "Admin 0 – Countries" 1:50m, version 5.1.1.
- Matched by ISO code. Kosovo is `XKX`.
- Natural Earth draws some areas separately that the UN counts within a country: Somaliland (in
  Somalia), Northern Cyprus (in Cyprus), Åland (in Finland), Norfolk Island (in Australia). Their
  outlines belong to that country here, following the UN data.
- Natural Earth draws some areas as part of a country that the UN counts separately: French Guiana,
  Guadeloupe, Martinique, Réunion and Mayotte (in France) and Bonaire, Sint Eustatius and Saba (in
  the Netherlands). Their outlines were moved to their own unit by location.
- No outline at this scale: Gibraltar (`GIB`) and Tokelau (`TKL`).
- Left out: Antarctica and areas without a population unit (e.g. South Georgia), and the Siachen
  Glacier (disputed, no population unit).

## Borders
The borders are those drawn by Natural Earth, which shows the de facto situation. Several borders
are disputed; the project takes no position. Historical states since 1990 are drawn by merging the
outlines of their present-day members (pack `historical_states`); earlier borders need other data.

## Source and terms
Natural Earth, https://www.naturalearthdata.com/. Terms of use of the publisher:
https://www.naturalearthdata.com/about/terms-of-use/. Credit: "Made with Natural Earth."
