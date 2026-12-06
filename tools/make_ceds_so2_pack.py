# Builds the pack data/ceds_so2_2025/: sulphur dioxide (SO2) per country from the Community Emissions
# Data System CEDS v_2025_03_18 (Hoesly, Smith et al. 2025, https://doi.org/10.5281/zenodo.15059443),
# licence CC BY 4.0 (stated on the Zenodo record, read 2026-12-06), retrieved 2026-12-06:
#   CEDS_v_2025_03_18_aggregate.zip
#     sha256 b55f0dddb4eb8e14435b13d835f99497b789cb3378eee391d1c78af58c5e8095
#   with CEDS_v_2025_03_18_aggregate/SO2_CEDS_estimates_by_country_v_2025_03_18.csv
#     md5 a0c99830f2fb89e37c8422ea7bc0b132 (printed by the script)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_ceds_so2_pack.py <the zip file> data [region sets ...]
#   region sets: regions.csv files or scenario files with `ids = [...]`; prints which of their countries
#   the pack does not have, what the set leaves out in LAST (the constant so2_rest) and the world in 1750
#   and 2019 (the constants so2_1750 and so2_2019)
#
# Processing:
# - the file has one row per country (lower-case ISO 3 code) with kilotonnes of SO2 per year 1750-2023;
#   years FIRST..LAST are kept, converted to tonnes per year (exact decimals, written as the source's
#   digits times 1000);
# - "srb (kosovo)" is Kosovo (XKX of data/countries/regions.csv); "global" holds international shipping
#   and aviation, which belong to no country: it is left out of the countries and counted in the rest;
# - ZERO: territories of the climate region sets (data/gcb_co2_2026/regions.csv) that the source does not
#   list (Andorra, Nauru, Tuvalu); written as 0 in every year (named in pack.toml and README.md), so the
#   climate model can learn a value for every country of its set (the engine never fills in a value);
# - regions.csv: every country with a value in every year FIRST..LAST.
import csv, hashlib, io, os, re, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
FIRST, LAST = 1990, 2023
PACK = 'ceds_so2_2025'
ZERO = ['AND', 'NRU', 'TUV']
MEMBER = 'CEDS_v_2025_03_18_aggregate/SO2_CEDS_estimates_by_country_v_2025_03_18.csv'
RENAME = {'SRB (KOSOVO)': 'XKX'}

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


raw = zipfile.ZipFile(zip_path).read(MEMBER)
print('md5 of the csv', hashlib.md5(raw).hexdigest())
rows = list(csv.reader(io.TextIOWrapper(io.BytesIO(raw), encoding='utf-8')))
header = rows[0]
assert header[:3] == ['em', 'country', 'units'], header[:3]
col = {int(h[1:]): i for i, h in enumerate(header) if h.startswith('X')}
values = {}  # (id, year) -> text in t/year
world = {}  # year -> Decimal t/year, all rows including "global"
left_out = set()
for row in rows[1:]:
    assert row[0] == 'SO2' and row[2] == 'ktSO2', row[:3]
    area = RENAME.get(row[1].upper(), row[1].upper())
    for y, i in col.items():
        v = Decimal(row[i]) * 1000
        assert v >= 0, (area, y)
        world[y] = world.get(y, Decimal(0)) + v
        if FIRST <= y <= LAST:
            if area in countries:
                values[(area, y)] = plain(v)
            else:
                left_out.add(area)

source_ids = sorted({cid for cid, _ in values})
for cid in ZERO:
    assert cid not in source_ids, cid  # now in the source: take it out of ZERO
    for y in range(FIRST, LAST + 1):
        values[(cid, y)] = '0'
ids = sorted({cid for cid, _ in values})
complete = [cid for cid in ids if all((cid, y) in values for y in range(FIRST, LAST + 1))]


def write(file, head, lines):
    os.makedirs(os.path.join(out, PACK), exist_ok=True)
    with open(os.path.join(out, PACK, file), 'w', encoding='utf-8', newline='\n') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(head)
        w.writerows(lines)


keys = sorted(values)
write('so2.csv', ['region', 'year', 'so2'], [[cid, year, values[(cid, year)]] for cid, year in keys])
write('regions.csv', ['id', 'name'], [[cid, countries[cid]] for cid in complete])
print(f'{len(ids)} countries, {len(keys)} rows, complete in {FIRST}-{LAST}: {len(complete)}')
print('left out (no country):', ' '.join(sorted(left_out)))
print(f'world (all rows): 1750 {plain(world[1750])} t, 2019 {plain(world[2019])} t, {LAST} {plain(world[LAST])} t')
for extra in sys.argv[3:]:
    with open(extra, encoding='utf-8', newline='') as f:
        set_ids = [r['id'] for r in csv.DictReader(f)] if extra.endswith('.csv') else []
    if not set_ids:  # a scenario file with ids = [...]
        set_ids = re.findall(r'"([A-Z]{3})"', open(extra, encoding='utf-8').read().split('ids = [', 1)[1].split(']')[0])
    print(f'{extra}: {len(set_ids)} countries, not in the pack:', ' '.join(c for c in set_ids if c not in complete))
    # What the set leaves out in LAST: the world (with shipping and aviation) minus the set. Shipping fell
    # sharply in 2020 (new limits for sulphur in ship fuel), so the last year is taken, not a mean.
    rest = world[LAST] - sum(Decimal(values[(c, LAST)]) for c in set_ids)
    print(f'  so2 rest {plain(rest)} t/year ({LAST})')
