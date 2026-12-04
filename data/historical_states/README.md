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

## Status: not yet checked
Every entry was written from general historical knowledge (`checked = false`). Before results using
this table are published, each entry must be checked against a reference work, its `source` set to
that work, and `checked = true`.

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
