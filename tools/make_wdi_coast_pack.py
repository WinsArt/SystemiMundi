# Builds data/wdi_coast_2026/ from two World Bank World Development Indicators (source: CIESIN and CIDR, Low
# Elevation Coastal Zone (LECZ) Urban-Rural Population and Land Area Estimates, Version 3), licence CC BY 4.0
# (World Bank metadata, License_Type), retrieved 2026-12-07 from the World Bank API:
#   https://api.worldbank.org/v2/country/all/indicator/EN.POP.EL5M.ZS?format=json&per_page=20000
#     EN.POP.EL5M.ZS.json  sha256 printed by this tool
#   https://api.worldbank.org/v2/country/all/indicator/AG.LND.EL5M.ZS?format=json&per_page=20000
#     AG.LND.EL5M.ZS.json  sha256 printed by this tool
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wdi_coast_pack.py <EN.POP.EL5M.ZS.json> <AG.LND.EL5M.ZS.json> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; values as
#   published (repr of the number in the API answer), years 1990, 2000 and 2015 (the years published);
# - `low_people` = people living where the land is 5 metres or less above sea level, % of the population;
#   `low_land` = land 5 metres or less above sea level, % of the land area;
# - regions.csv: the countries with both values in 2015, in the order of data/countries/regions.csv.
import csv, hashlib, json, os, sys

people_path, land_path, out = sys.argv[1], sys.argv[2], sys.argv[3]
PACK = 'wdi_coast_2026'
YEARS = (1990, 2000, 2015)

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)


def read(path):
    with open(path, 'rb') as f:
        raw = f.read()
    print(path, 'sha256', hashlib.sha256(raw).hexdigest())
    _, rows = json.loads(raw)
    return {(r['countryiso3code'], int(r['date'])): r['value'] for r in rows
            if r['value'] is not None and r['countryiso3code'] in names and int(r['date']) in YEARS}


people, land = read(people_path), read(land_path)
kept = [iso for iso, _ in countries if (iso, 2015) in people and (iso, 2015) in land]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'coast.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'low_people', 'low_land'])
    for iso, _ in countries:
        for y in YEARS:
            if (iso, y) in people or (iso, y) in land:
                w.writerow([iso, y, repr(people[(iso, y)]) if (iso, y) in people else '',
                            repr(land[(iso, y)]) if (iso, y) in land else ''])
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len(kept)} countries with both values in 2015')
