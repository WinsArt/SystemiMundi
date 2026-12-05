# Builds data/wdi_water_sectors_2026/ from seven World Development Indicators (World Bank), licence
# CC BY 4.0, retrieved 2026-12-05 from https://api.worldbank.org/v2/en/indicator/<code>?downloadformat=csv
#   ER.H2O.FWAG.ZS  sha256 5326ac3737ed2fb90d286fbe2df19f62398868a65bf726e2100d6cc2acc57d2e
#   ER.H2O.FWIN.ZS  sha256 f956a9387d8d8c325005d1b7921381378ebaadec43597676de5b97bc5409b7b0
#   ER.H2O.FWDM.ZS  sha256 7f90c630da04a18b7d9194da45b243f3e7c1b256b434396fedf60d2ed544e138
#   ER.H2O.FWST.ZS  sha256 268a94c129122b55a8ad18d2757fc8b387b8a72d517ed566b05093745c58c61e
#   SL.AGR.EMPL.ZS  sha256 daca9ee9e82df6f760b9090d053afe5b28b815377b36759a78c653cfc7813e4a
#   SL.IND.EMPL.ZS  sha256 2d5ee4dc9c040210eedf594483a3211af578e027e73ec82d99619f53ce3c2df3
#   SL.SRV.EMPL.ZS  sha256 302d8f4201c63a603b88f6dcaff0b2f9ee638bcf0f633c65ff0d20878b6eccf6
# The water indicators come from FAO AQUASTAT, the employment indicators from the ILO modelled
# estimates (ILOEST); the World Bank publishes all seven under CC BY 4.0. The downloads are not kept in
# the repository.
#
# Usage: python -I tools/make_wdi_water_pack.py <folder with the seven zip files> data
#
# Processing:
# - World Bank codes are matched to the ids of data/countries/regions.csv (ISO 3166 alpha-3); regions,
#   income groups and other aggregates match no country and are left out;
# - years FIRST..LAST; a row is written for a country and year when all seven values exist;
# - values are copied as published (text of the source file, no rounding);
# - regions.csv lists the countries with a row in YEAR whose three withdrawal shares add up to
#   100 +/- SHARE_TOLERANCE percent and whose water stress is above 0 (the region set of the pack).
import csv, io, os, sys, zipfile
from decimal import Decimal

folder, out = sys.argv[1], sys.argv[2]
PACK = 'wdi_water_sectors_2026'
FIRST, LAST = 2000, 2022
YEAR = 2022
SHARE_TOLERANCE = Decimal(5)

COLUMNS = [  # (column of the pack, World Bank code)
    ('water_agriculture', 'ER.H2O.FWAG.ZS'),
    ('water_industry', 'ER.H2O.FWIN.ZS'),
    ('water_domestic', 'ER.H2O.FWDM.ZS'),
    ('water_stress', 'ER.H2O.FWST.ZS'),
    ('jobs_agriculture', 'SL.AGR.EMPL.ZS'),
    ('jobs_industry', 'SL.IND.EMPL.ZS'),
    ('jobs_services', 'SL.SRV.EMPL.ZS'),
]

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']

values = {}  # (id, year) -> {column: text}
for column, code in COLUMNS:
    z = zipfile.ZipFile(os.path.join(folder, code + '.zip'))
    name = next(n for n in z.namelist() if n.startswith('API_'))
    rows = list(csv.reader(io.StringIO(z.read(name).decode('utf-8-sig'))))
    head = next(i for i, r in enumerate(rows) if r and r[0] == 'Country Name')
    header = rows[head]
    for r in rows[head + 1:]:
        if len(r) < 5 or r[1] not in countries:
            continue
        for j in range(4, min(len(r), len(header))):
            year = header[j].strip()
            if year.isdigit() and FIRST <= int(year) <= LAST and r[j].strip() != '':
                values.setdefault((r[1], int(year)), {})[column] = r[j].strip()

complete = {k: v for k, v in values.items() if len(v) == len(COLUMNS)}
ids = sorted({k[0] for k in complete})

region_set = []
for c in ids:
    v = complete.get((c, YEAR))
    if v is None:
        continue
    shares = sum(Decimal(v[col]) for col in ('water_agriculture', 'water_industry', 'water_domestic'))
    if abs(shares - 100) <= SHARE_TOLERANCE and Decimal(v['water_stress']) > 0:
        region_set.append(c)

dest = os.path.join(out, PACK)
os.makedirs(dest, exist_ok=True)
with open(os.path.join(dest, 'sectors.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + [c for c, _ in COLUMNS])
    for c in ids:
        for year in range(FIRST, LAST + 1):
            v = complete.get((c, year))
            if v is not None:
                w.writerow([c, year] + [v[col] for col, _ in COLUMNS])
with open(os.path.join(dest, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for c in region_set:
        w.writerow([c, countries[c]])
print(f'{len(ids)} countries with rows, {len(complete)} rows, region set {len(region_set)} countries')
left = [c for c in ids if (c, YEAR) in complete and c not in region_set]
print('left out of the region set in', YEAR, ':', ', '.join(left))
