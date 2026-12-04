# Historical states since 1990

The engine calculates in present-day countries, because statistics are published that way, also for
past years. This table says which historical states existed at the end of each year since 1990 and
which present-day units they consisted of, so results can be shown in the borders of the time
(docs/coupling.md, "Borders").

## Rules
- **End-of-year rule:** a year counts for the state that existed at the end of that year. `to` is
  the last year at whose end the state existed (Soviet Union: dissolved 26 Dec 1991, so `to = 1990`).
- **`exact = true`:** the state is exactly the union of its present-day members, so values shown for
  it are as good as the data. **`exact = false`:** the state was only part of a present-day unit;
  the page then shows the notice that results may deviate because of the data.
- Years before `first_year` (1990) are refused, never guessed.

## Status: checked (5 Dec 2026)
`to` and `members` of every entry were compared with the source named in it (`checked = true`). `from`
is for information only and was not checked, because the table starts in 1990.
- **States:** the Gleditsch–Ward list of independent states, as dated in CShapes 2.0 (Schvitz et al.
  2022, https://icr.ethz.ch/data/cshapes/). It is the same reference as the map before 1990, so the
  map has no jump between 1989 and 1990. Only dates are taken from it, no geometry; dates are facts,
  so this table stays CC BY 4.0.
- **Netherlands Antilles** (not a state, so not in that list): Government of the Netherlands, new
  status of Curaçao, Sint Maarten and Bonaire, Sint Eustatius and Saba on 10 Oct 2010.
- **Yugoslavia 1991:** by the Gleditsch–Ward dates, Macedonia was independent at the end of 1991
  (20 Nov 1991), Slovenia, Croatia and Bosnia and Herzegovina only from 27 Apr 1992. The table therefore
  has two entries: `YUG` (up to 1990) and `YUG_1991` (1991, without Macedonia). Other conventions
  (declarations of independence, UN admission) date the break-up differently; the note says so.
- Consistent with the same list and needing no entry: Germany (3 Oct 1990) and Yemen (22 May 1990)
  unified, Namibia independent (21 Mar 1990), Moldova and the other Soviet successors (Aug–Dec 1991).
- **Deviation from that list:** Timor-Leste is shown as its own unit for every year, as in UN
  statistics; the Gleditsch–Ward list counts it as a state only from 20 May 2002.

## Disputed and special cases
The project takes no position on disputed territories; they follow the data source.
- **Kosovo:** a separate unit (`XKX`) in the UN data. It is added to Yugoslavia, Serbia and
  Montenegro, and Serbia up to 2007, and shown separately from 2008 (declaration of independence),
  as in the UN data.
- **Timor-Leste:** shown as its own unit for every year, as in UN statistics (the UN never recognised
  the annexation by Indonesia; UN administration 1999–2002, independent 2002).
- **Western Sahara, Taiwan, Palestine:** follow the data source of the country list.
- **Hong Kong and Macao:** separate units in the statistics before and after their return to China
  (1997, 1999); no grouping.
- **Germany and Yemen** were unified in 1990, before the end of the first year of the table, so they
  need no entry.

## Licence
Own compilation of historical facts by the SystemiMundi contributors, CC BY 4.0 (see `LICENSE`).
Usable in both licence profiles.
