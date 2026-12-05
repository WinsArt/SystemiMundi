# Builds data/fao_land_use_2026/ from the FAOSTAT bulk file "Land Use" (RL), licence CC BY 4.0 with
# the FAO Statistical Database Terms of Use, retrieved 2026-12-05 from
# https://bulks-faostat.fao.org/production/
#   Inputs_LandUse_E_All_Data_(Normalized).zip
#     sha256 39b739fbfb694971207a2efa572c41e8de2386fc5cb33caaf2a188e9c9a6ca3f (files dated 2026-10-01)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_fao_land_pack.py <path of the zip file> data
#
# Processing:
# - items 6620 "Cropland" and 6690 "Land area equipped for irrigation", element 5110 "Area" only;
# - FAO areas are matched to the countries of data/countries/regions.csv by their M49 code (as in
#   tools/make_fao_packs.py); regions and historical units match no country and are left out;
# - areas converted from 1000 ha to ha (multiplied by 1000, exact decimals);
# - every year that FAO has a value for is kept (an empty value means no value);
# - regions.csv lists the countries of the cereal pack's region set (data/fao_cereals_2025) that have
#   both areas in every year 2014-2023 and a cropland above 0 in each of them: the years the cereal
#   models learn from.
import csv, io, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'fao_land_use_2026'
FIRST_NEEDED, LAST_NEEDED = 2014, 2023

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['m49'].zfill(3)] = (r['id'], r['name'])
with open(os.path.join(out, 'fao_cereals_2025', 'regions.csv'), encoding='utf-8', newline='') as f:
    cereal_regions = [r['id'] for r in csv.DictReader(f)]


def text(value):
    # Exact decimal text without trailing zeros ("4013710.000" -> "4013710").
    return format(Decimal(value).normalize(), 'f')


ITEMS = {'6620': 'cropland', '6690': 'irrigation_equipped'}
values = {}  # (iso, year) -> {'cropland': text, 'irrigation_equipped': text}
z = zipfile.ZipFile(zip_path)
with z.open('Inputs_LandUse_E_All_Data_(Normalized).csv') as f:
    for r in csv.DictReader(io.TextIOWrapper(f, encoding='utf-8')):
        if r['Item Code'] not in ITEMS or r['Element Code'] != '5110':
            continue
        country = countries.get(r['Area Code (M49)'].lstrip("'").zfill(3))
        if country is None or r['Value'] == '':
            continue
        assert r['Unit'] == '1000 ha', r
        v = Decimal(r['Value']) * 1000  # 1000 ha -> ha, exact
        assert v >= 0, r
        values.setdefault((country[0], int(r['Year'])), {})[ITEMS[r['Item Code']]] = text(v)

isos = sorted({iso for iso, _ in values})
years = sorted({y for _, y in values})
complete = [
    iso for iso in cereal_regions
    if all(
        len(values.get((iso, y), {})) == 2 and Decimal(values[(iso, y)]['cropland']) > 0
        for y in range(FIRST_NEEDED, LAST_NEEDED + 1)
    )
]
names = {iso: n for iso, n in countries.values()}
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in complete:
        w.writerow([iso, names[iso]])
rows = 0
with open(os.path.join(d, 'land.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'cropland', 'irrigation_equipped'])
    for iso in isos:
        for y in years:
            v = values.get((iso, y))
            if v:
                w.writerow([iso, y, v.get('cropland', ''), v.get('irrigation_equipped', '')])
                rows += 1
left_out = [iso for iso in cereal_regions if iso not in complete]
print(f'{len(isos)} countries with data, {len(complete)} of {len(cereal_regions)} cereal countries complete '
      f'{FIRST_NEEDED}-{LAST_NEEDED} (left out: {" ".join(left_out)}), {rows} rows, years {years[0]}-{years[-1]}')
