# Builds data/wdi_disaster_2026/ from the World Bank World Development Indicator VC.IDP.NWDS (source: Internal
# Displacement Monitoring Centre, IDMC, Global Internal Displacement Database), licence CC BY 4.0 (World Bank
# metadata, License_Type; IDMC's own terms of use also allow reuse with attribution), retrieved 2026-12-07 from
# the World Bank API:
#   https://api.worldbank.org/v2/country/all/indicator/VC.IDP.NWDS?format=json&per_page=30000&date=2000:2025
#     VC.IDP.NWDS.json  sha256 b94375027cb14cccb3aee1aee5df1657cb728148cfb197d0dd34a774c09c149a
# The download is not kept in the repository.
#
# Usage: python -I tools/make_wdi_disaster_pack.py <VC.IDP.NWDS.json> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; years 2008-2023
#   (the years IDMC publishes);
# - `displaced`: new internal displacements associated with disasters (floods, storms, earthquakes, droughts,
#   wildfires ...), number of cases a year, as published; empty where nothing is published;
# - `displaced_all`: the same with 0 for every year 2008-2023 without a published value: IDMC records
#   displacement event by event, so a year without a value is a year without recorded displacement. Written
#   for every country of data/countries/regions.csv, so that models can learn for any country;
# - regions.csv: the countries with at least one published value 2008-2023, in the order of
#   data/countries/regions.csv.
import csv, hashlib, json, os, sys

path, out = sys.argv[1], sys.argv[2]
PACK = 'wdi_disaster_2026'
FIRST, LAST = 2008, 2023

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)

with open(path, 'rb') as f:
    raw = f.read()
print(path, 'sha256', hashlib.sha256(raw).hexdigest())
_, rows = json.loads(raw)
value = {(r['countryiso3code'], int(r['date'])): r['value'] for r in rows
         if r['value'] is not None and r['countryiso3code'] in names and FIRST <= int(r['date']) <= LAST}


def text(v):
    return str(int(v)) if float(v).is_integer() else repr(float(v))


kept = [iso for iso, _ in countries if any((iso, y) in value for y in range(FIRST, LAST + 1))]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'disaster.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'displaced', 'displaced_all'])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            v = value.get((iso, y))
            w.writerow([iso, y, '' if v is None else text(v), '0' if v is None else text(v)])
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len(value)} values, {len(kept)} countries with at least one value, {len(countries)} countries written')
