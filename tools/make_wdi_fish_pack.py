# Builds data/wdi_fish_2026/ from two World Bank World Development Indicators (source: FAO, FishStat), licence
# CC BY 4.0 (World Bank metadata, License_Type), retrieved 2026-12-07 from the World Bank API:
#   https://api.worldbank.org/v2/country/all/indicator/ER.FSH.CAPT.MT?format=json&per_page=30000&date=1960:2025
#     ER.FSH.CAPT.MT.json  sha256 31418721f62ab1686767ca5f52d2d1a7ee826b6a7fa2f28da3346cc4308f02df
#   https://api.worldbank.org/v2/country/all/indicator/ER.FSH.AQUA.MT?format=json&per_page=30000&date=1960:2025
#     ER.FSH.AQUA.MT.json  sha256 220110f5855cb3e5165fb505edcfc92f7c4c317b30f0ff2ca0bd5b5488184053
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wdi_fish_pack.py <ER.FSH.CAPT.MT.json> <ER.FSH.AQUA.MT.json> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; years 1960-2024;
# - `capture` (wild catch) and `aquaculture` (farmed fish, molluscs, crustaceans and aquatic plants) in tonnes
#   per year as published; `fish` = capture + aquaculture where both are published (rounded to 3 decimals, as
#   the published values);
# - regions.csv: the countries with both values in every year 2004-2024 and fish above 0 in every one of these
#   years (the years the scenario and the backtest learn from), in the order of data/countries/regions.csv.
import csv, hashlib, json, os, sys

capture_path, aqua_path, out = sys.argv[1], sys.argv[2], sys.argv[3]
PACK = 'wdi_fish_2026'
FIRST, LAST = 1960, 2024
NEEDED = range(2004, 2025)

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


def text(v):
    # Whole tonnes are written without ".0"; the World Bank publishes some values with decimals.
    return str(int(v)) if float(v).is_integer() else repr(float(v))


capture, aqua = read(capture_path), read(aqua_path)
kept = [iso for iso, _ in countries
        if all((iso, y) in capture and (iso, y) in aqua and capture[(iso, y)] + aqua[(iso, y)] > 0 for y in NEEDED)]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'fish.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'capture', 'aquaculture', 'fish'])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            c, a = capture.get((iso, y)), aqua.get((iso, y))
            if c is None and a is None:
                continue
            w.writerow([iso, y, '' if c is None else text(c), '' if a is None else text(a),
                        '' if c is None or a is None else text(round(c + a, 3))])
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len(kept)} countries')
