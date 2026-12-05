# Builds data/fao_cereals_2025/ from the FAOSTAT bulk file "Crops and livestock products" (QCL),
# licence CC BY 4.0 with the FAO Statistical Database Terms of Use, retrieved 2026-12-05 from
# https://bulks-faostat.fao.org/production/
#   Production_Crops_Livestock_E_All_Data_(Normalized).zip
#     sha256 c5835418c18f9322e7decbd6800f93a216eaae3cdfa31acb08f0518c0c6d6853 (last update 2025-12-31)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_fao_packs.py <path of the zip file> data
#
# Processing:
# - item 1717 "Cereals; primary" only; elements Area harvested (ha), Yield (kg/ha), Production (t);
# - FAO areas are matched to the countries of data/countries/regions.csv by their M49 code; FAO's
#   "China; mainland" (156) is CHN. Regions and historical units (USSR, Yugoslav SFR, Czechoslovakia,
#   Ethiopia PDR, Sudan (former), Belgium-Luxembourg, Serbia and Montenegro) match no country and are
#   left out;
# - yield converted from kg/ha to t/ha (divided by 1000, exact decimals); area and production unchanged;
# - every year 1961-2024 that FAO has a value for is kept (an empty value means no value);
# - regions.csv lists the countries with values for area, yield and production in every year
#   1961-2023 and an area above 0 in every one of these years (the region set of the pack).
import csv, io, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'fao_cereals_2025'
FIRST, LAST_COMPLETE = 1961, 2023

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['m49'].zfill(3)] = (r['id'], r['name'])

def text(value):
    # Exact decimal text without trailing zeros ("1234.500000" -> "1234.5", "7.000000" -> "7").
    d = Decimal(value).normalize()
    s = format(d, 'f')
    return s

ELEMENTS = {'Area harvested': ('area', 'ha'), 'Yield': ('yield', 'kg/ha'), 'Production': ('production', 't')}
values = {}  # (iso, year) -> {'area': text, 'yield': text, 'production': text}
z = zipfile.ZipFile(zip_path)
with z.open('Production_Crops_Livestock_E_All_Data_(Normalized).csv') as f:
    for r in csv.DictReader(io.TextIOWrapper(f, encoding='latin-1')):
        if r['Item Code'] != '1717' or r['Element'] not in ELEMENTS:
            continue
        country = countries.get(r['Area Code (M49)'].lstrip("'").zfill(3))
        if country is None or r['Value'] == '':
            continue
        name, unit = ELEMENTS[r['Element']]
        assert r['Unit'] == unit, (r['Element'], r['Unit'])
        v = Decimal(r['Value'])
        assert v >= 0, r
        if name == 'yield':
            v = v / 1000  # kg/ha -> t/ha, exact for these decimals
        values.setdefault((country[0], int(r['Year'])), {})[name] = text(v)

isos = sorted({iso for iso, _ in values})
years = sorted({y for _, y in values})
complete = [
    iso for iso in isos
    if all(
        len(values.get((iso, y), {})) == 3 and Decimal(values[(iso, y)]['area']) > 0
        for y in range(FIRST, LAST_COMPLETE + 1)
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
with open(os.path.join(d, 'cereals.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'area', 'yield', 'production'])
    for iso in isos:
        for y in years:
            v = values.get((iso, y))
            if v:
                w.writerow([iso, y, v.get('area', ''), v.get('yield', ''), v.get('production', '')])
                rows += 1
print(f'{len(isos)} countries with data, {len(complete)} complete {FIRST}-{LAST_COMPLETE}, {rows} rows, years {years[0]}-{years[-1]}')
