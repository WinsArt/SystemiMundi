# Builds the pack data/primap_gases_2024/: methane (CH4), nitrous oxide (N2O) and F-gases per country from
# PRIMAP-hist v2.6 (Guetschow, Busch, Pflueger 2024, https://doi.org/10.5281/zenodo.13752654), licence
# CC BY 4.0 (stated on the Zenodo record: "Climate Resource makes this data available CC BY 4.0 licence",
# read 2026-12-06), retrieved 2026-12-06:
#   Guetschow_et_al_2024a-PRIMAP-hist_v2.6_final_13-Sep-2024.csv
#     sha256 7cb15c6da98626cbb61d4387758b90aa9c404f1b1583a26fa0ab44677584b051
# The download is not kept in the repository (73 MB).
#
# Usage: python -I tools/make_primap_gases_pack.py <the csv file> data [region sets ...]
#   region sets: regions.csv files or scenario files with `ids = [...]`; prints which of their countries
#   the pack does not have and what the set leaves out (the constants ch4_rest, n2o_rest, fgases_rest)
#
# Processing:
# - scenario HISTCR (country-reported data first, third-party data where there is none), category
#   M.0.EL (national total without land use, land-use change and forestry), entities CH4, N2O and
#   "FGASES (AR6GWP100)" (HFCs, PFCs, SF6 and NF3 as CO2 equivalent with the GWP100 of IPCC AR6); and
#   category 3.A (livestock: enteric fermentation and manure management), entity CH4;
#   years FIRST..LAST. The file gives three significant digits;
# - gigagrams (Gg = 1000 t) per year are converted to tonnes per year, exact decimals;
# - areas that are no country of data/countries/regions.csv (groups such as EARTH, ANNEXI, and ANT,
#   the former Netherlands Antilles) are left out and printed; EARTH is kept for the check below;
# - ZERO: territories of the climate region sets (data/gcb_co2_2026/regions.csv) that the source does not
#   list (Bermuda); written as 0 in every year and series (named in pack.toml and README.md), so the
#   climate model can learn a value for every country of its set (the engine never fills in a value);
# - F-gases and livestock methane: see no_value below;
# - regions.csv: every country with all three series in every year FIRST..LAST.
import csv, os, re, sys
from decimal import Decimal

source, out = sys.argv[1], sys.argv[2]
FIRST, LAST = 1990, 2023
PACK = 'primap_gases_2024'
ZERO = ['BMU']  # Bermuda: not in the source
# (entity, series, unit, category): the national totals, and the methane of livestock (enteric fermentation and
# manure management, category 3.A) for the livestock coupling (docs/livestock_climate.md).
ENTITIES = [('CH4', 'ch4', 'CH4 * gigagram / a', 'M.0.EL'), ('N2O', 'n2o', 'N2O * gigagram / a', 'M.0.EL'),
            ('FGASES (AR6GWP100)', 'fgases', 'CO2 * gigagram / a', 'M.0.EL'),
            ('CH4', 'ch4_livestock', 'CH4 * gigagram / a', '3.A')]
CATEGORIES = {c for _, _, _, c in ENTITIES}

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


values = {s: {} for _, s, _, _ in ENTITIES}  # series -> (id, year) -> text in t/year
earth = {s: {} for _, s, _, _ in ENTITIES}
left_out = set()
with open(source, encoding='utf-8', newline='') as f:
    rows = csv.reader(f)
    header = next(rows)
    assert header[:7] == ['source', 'scenario (PRIMAP-hist)', 'provenance', 'area (ISO3)', 'entity', 'unit',
                          'category (IPCC2006_PRIMAP)'], header[:7]
    col = {int(h): i for i, h in enumerate(header) if h.isdigit()}
    for row in rows:
        if row[1] != 'HISTCR' or row[6] not in CATEGORIES:
            continue
        for entity, series, unit, category in ENTITIES:
            if row[4] != entity or row[6] != category:
                continue
            assert row[5] == unit, row[:7]
            area = row[3]
            for y in range(FIRST, LAST + 1):
                text = row[col[y]]
                if text == '':
                    continue
                if area == 'EARTH':
                    earth[series][y] = Decimal(text) * 1000
                elif area in countries:
                    values[series][(area, y)] = plain(Decimal(text) * 1000)
                else:
                    left_out.add(area)

source_ids = sorted({cid for v in values.values() for cid, _ in v})
# F-gases and livestock methane: countries with methane and nitrous oxide but no value of these in any year
# (small countries the source has no data for; EARTH does not count them either, see the check below) are
# written as 0 in every year (named in pack.toml and README.md). A country with only some years missing stops
# the script.
no_value = {'fgases': [], 'ch4_livestock': []}
for series, missing in no_value.items():
    for cid in source_ids:
        have = [y for y in range(FIRST, LAST + 1) if (cid, y) in values[series]]
        if not have:
            missing.append(cid)
            for y in range(FIRST, LAST + 1):
                values[series][(cid, y)] = '0'
        else:
            assert len(have) == LAST + 1 - FIRST, (cid, series, have)
for cid in ZERO:
    assert cid not in source_ids, cid  # now in the source: take it out of ZERO
    for _, s, _, _ in ENTITIES:
        for y in range(FIRST, LAST + 1):
            values[s][(cid, y)] = '0'
ids = sorted({cid for v in values.values() for cid, _ in v})
complete = [cid for cid in ids
            if all((cid, y) in values[s] for _, s, _, _ in ENTITIES for y in range(FIRST, LAST + 1))]


def write(file, header, rows):
    os.makedirs(os.path.join(out, PACK), exist_ok=True)
    with open(os.path.join(out, PACK, file), 'w', encoding='utf-8', newline='\n') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(header)
        w.writerows(rows)


keys = sorted({k for v in values.values() for k in v})
write('gases.csv', ['region', 'year'] + [s for _, s, _, _ in ENTITIES],
      [[cid, year] + [values[s].get((cid, year), '') for _, s, _, _ in ENTITIES] for cid, year in keys])
write('regions.csv', ['id', 'name'], [[cid, countries[cid]] for cid in complete])
print(f'{len(ids)} countries, {len(keys)} rows, complete in {FIRST}-{LAST}: {len(complete)}')
print('left out (no country):', ' '.join(sorted(left_out)))
for series, missing in no_value.items():
    print(f'{series} written as 0:', ' '.join(missing))
# Check: the countries against EARTH (Mt per year, 2023).
for _, s, _, _ in ENTITIES:
    total = sum(Decimal(values[s][(c, LAST)]) for c in ids if (c, LAST) in values[s])
    print(f'{s} {LAST}: countries {total / 10**6:.2f} Mt, EARTH {earth[s][LAST] / 10**6:.2f} Mt')
for extra in sys.argv[3:]:
    with open(extra, encoding='utf-8', newline='') as f:
        set_ids = [r['id'] for r in csv.DictReader(f)] if extra.endswith('.csv') else []
    if not set_ids:  # a scenario file with ids = [...]
        set_ids = re.findall(r'"([A-Z]{3})"', open(extra, encoding='utf-8').read().split('ids = [', 1)[1].split(']')[0])
    print(f'{extra}: {len(set_ids)} countries, not in the pack:', ' '.join(c for c in set_ids if c not in complete))
    # What the set leaves out: EARTH minus the set, mean 2019-2023 (the constants *_rest of the model).
    for _, s, _, _ in ENTITIES:
        rest = sum(earth[s][y] - sum(Decimal(values[s][(c, y)]) for c in set_ids) for y in range(2019, 2024)) / 5
        print(f'  {s} rest {plain(rest)} t/year (2019-2023)')
