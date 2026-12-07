# Builds data/wdi_forest_2026/ from two World Bank World Development Indicators (source: FAO, FAOSTAT land use,
# from the Global Forest Resources Assessment), licence CC BY 4.0 (World Bank metadata, License_Type),
# retrieved 2026-12-07 from the World Bank API:
#   https://api.worldbank.org/v2/country/all/indicator/AG.LND.FRST.K2?format=json&per_page=30000&date=1990:2025
#     AG.LND.FRST.K2.json  sha256 e5781121a537078b51270b6492b8a286901b73958c9fee01a3c958b59ec95201
#   https://api.worldbank.org/v2/country/all/indicator/AG.LND.TOTL.K2?format=json&per_page=30000&date=1990:2025
#     AG.LND.TOTL.K2.json  sha256 aae63dda6df7a602f3de69e2dc31b42354fa0896b26e0ad544df8f244379b47f
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wdi_forest_pack.py <AG.LND.FRST.K2.json> <AG.LND.TOTL.K2.json> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; years 1990-2023;
# - `forest` and `land` in hectares: the published square kilometres times 100, rounded to 4 decimals;
# - regions.csv: the countries with forest above 0 in 1993 and forest and land in every year 1993-2023, in the
#   order of data/countries/regions.csv. 1993 is the first year with values for the countries of the former
#   Soviet Union (from 1992), Ethiopia and Eritrea (from 1993).
import csv, hashlib, json, os, sys

forest_path, land_path, out = sys.argv[1], sys.argv[2], sys.argv[3]
PACK = 'wdi_forest_2026'
FIRST, LAST = 1990, 2023
REFERENCE = 1993

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)


def read(path):
    with open(path, 'rb') as f:
        raw = f.read()
    print(path, 'sha256', hashlib.sha256(raw).hexdigest())
    _, rows = json.loads(raw)
    return {(r['countryiso3code'], int(r['date'])): r['value'] for r in rows
            if r['value'] is not None and r['countryiso3code'] in names and FIRST <= int(r['date']) <= LAST}


forest, land = read(forest_path), read(land_path)
kept = [iso for iso, _ in countries
        if forest.get((iso, REFERENCE), 0) > 0 and all((iso, y) in forest and (iso, y) in land for y in range(REFERENCE, LAST + 1))]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'forest.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'forest', 'land'])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            if (iso, y) in forest or (iso, y) in land:
                w.writerow([iso, y, repr(round(forest[(iso, y)] * 100, 4)) if (iso, y) in forest else '',
                            repr(round(land[(iso, y)] * 100, 4)) if (iso, y) in land else ''])
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len(kept)} countries')
