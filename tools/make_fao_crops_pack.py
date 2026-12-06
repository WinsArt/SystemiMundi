# Builds data/fao_cereal_crops_2025/: production of wheat, rice and maize by country from the same FAOSTAT
# bulk file as data/fao_cereals_2025/ (tools/make_fao_packs.py; "Crops and livestock products" (QCL),
# licence CC BY 4.0 with the FAO Statistical Database Terms of Use), retrieved 2026-12-05 from
# https://bulks-faostat.fao.org/production/
#   Production_Crops_Livestock_E_All_Data_(Normalized).zip
#     sha256 c5835418c18f9322e7decbd6800f93a216eaae3cdfa31acb08f0518c0c6d6853 (last update 2025-12-31)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_fao_crops_pack.py <path of the zip file> data
#
# Processing:
# - items 15 "Wheat", 27 "Rice" (paddy) and 56 "Maize (corn)", element Production (t); the three are
#   parts of item 1717 "Cereals; primary" of data/fao_cereals_2025 (with barley, sorghum, millet, oats ...);
# - FAO areas matched to data/countries/regions.csv by M49 code, as in tools/make_fao_packs.py;
# - a country-year with cereal production (item 1717) but no row for a crop: the crop is not grown
#   there, written as 0 (counted and printed). FAO's cereal total is the sum of its crops, so the three
#   together must not be more than it (checked; FAO rounds, so up to 0.1 % + 1 t more is allowed);
# - every year 1961-2024 with a cereal value is kept; regions.csv: the countries of fao_cereals_2025.
import csv, io, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'fao_cereal_crops_2025'
CROPS = [('15', 'wheat'), ('27', 'rice'), ('56', 'maize')]
CEREALS = '1717'

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['m49'].zfill(3)] = r['id']


def text(d):
    return format(d.normalize(), 'f')


wanted = {code: name for code, name in CROPS}
cereals, crops = {}, {}  # (iso, year) -> Decimal; (iso, year, crop) -> Decimal
z = zipfile.ZipFile(zip_path)
with z.open('Production_Crops_Livestock_E_All_Data_(Normalized).csv') as f:
    for r in csv.DictReader(io.TextIOWrapper(f, encoding='latin-1')):
        if r['Element'] != 'Production' or (r['Item Code'] not in wanted and r['Item Code'] != CEREALS):
            continue
        iso = countries.get(r['Area Code (M49)'].lstrip("'").zfill(3))
        if iso is None or r['Value'] == '':
            continue
        assert r['Unit'] == 't', r
        v = Decimal(r['Value'])
        assert v >= 0, r
        if r['Item Code'] == CEREALS:
            cereals[(iso, int(r['Year']))] = v
        else:
            crops[(iso, int(r['Year']), wanted[r['Item Code']])] = v

zeros, rows = 0, []
for (iso, year) in sorted(cereals):
    row = [iso, year]
    for _, crop in CROPS:
        v = crops.get((iso, year, crop))
        if v is None:
            v = Decimal(0)
            zeros += 1
        row.append(text(v))
    total = sum(Decimal(x) for x in row[2:])
    assert total <= cereals[(iso, year)] * Decimal('1.001') + 1, (iso, year, total, cereals[(iso, year)])
    rows.append(row)

d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'crops.csv'), 'w', encoding='utf-8', newline='\n') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + [c for _, c in CROPS])
    w.writerows(rows)
with open(os.path.join(out, 'fao_cereals_2025', 'regions.csv'), encoding='utf-8') as src:
    regions = src.read()
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='\n') as f:
    f.write(regions)
print(f'{len(rows)} rows, {len({r[0] for r in rows})} countries, {zeros} crop values written as 0 (not grown)')
# Check: world shares 2015-2024 of the cereal production.
for i, (_, crop) in enumerate(CROPS):
    part = sum(Decimal(r[2 + i]) for r in rows if 2015 <= r[1] <= 2024)
    total = sum(v for (iso, y), v in cereals.items() if 2015 <= y <= 2024)
    print(f'{crop}: {part / total * 100:.1f} % of cereals 2015-2024')
