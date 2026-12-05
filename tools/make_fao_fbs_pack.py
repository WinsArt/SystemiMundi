# Builds data/fao_food_balances_2026/ from the FAOSTAT bulk file "Food Balances (2010-)" (FBS), licence
# CC BY 4.0 with the FAO Statistical Database Terms of Use, retrieved 2026-12-06 from
# https://bulks-faostat.fao.org/production/
#   FoodBalanceSheets_E_All_Data_(Normalized).zip
#     sha256 0543004bacfcb0edef6637febb836a082828bf5016f86e3da735ff2734d2751a (dated 2026-11-23)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_fao_fbs_pack.py <path of the zip file> data
#
# Processing:
# - item 2905 "Cereals - Excluding Beer": the quantities of the balance (1000 t, converted to t by
#   multiplying by 1000, exact decimals) and the food supply per person (kg/cap/yr, kcal/cap/d);
# - item 2901 "Grand Total": the food supply of all foods per person (kcal/cap/d);
# - FAO areas are matched to the countries of data/countries/regions.csv by their M49 code (as in
#   tools/make_fao_packs.py); regions and historical units match no country and are left out;
# - every year that FAO has a value for is kept; an empty cell means FAO has no value;
# - exceptions: an export that FAO does not publish is written as 0 where the balance closes without it
#   (see ROUNDING below);
# - regions.csv lists the countries of the cereal pack's region set (data/fao_cereals_2025) that have
#   every value the balance model learns from (NEEDED below) in every year 2014-2023, with a domestic
#   supply, a food quantity and a food supply per person above 0 in each of them.
import csv, io, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'fao_food_balances_2026'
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


# (item, element) -> (column, unit in the bulk file, factor to the pack's unit)
COLUMNS = {
    ('2905', '5511'): ('production', '1000 t', 1000),
    ('2905', '5611'): ('imports', '1000 t', 1000),
    ('2905', '5911'): ('exports', '1000 t', 1000),
    ('2905', '5072'): ('stock_variation', '1000 t', 1000),
    ('2905', '5301'): ('domestic_supply', '1000 t', 1000),
    ('2905', '5142'): ('food', '1000 t', 1000),
    ('2905', '5521'): ('feed', '1000 t', 1000),
    ('2905', '5527'): ('seed', '1000 t', 1000),
    ('2905', '5123'): ('losses', '1000 t', 1000),
    ('2905', '5131'): ('processing', '1000 t', 1000),
    ('2905', '5154'): ('other_uses', '1000 t', 1000),
    ('2905', '5171'): ('tourist_consumption', '1000 t', 1000),
    ('2905', '5170'): ('residuals', '1000 t', 1000),
    ('2905', '645'): ('food_per_person', 'kg/cap', 1),
    ('2905', '664'): ('food_kcal', 'kcal/cap/d', 1),
    ('2901', '664'): ('all_food_kcal', 'kcal/cap/d', 1),
}
ORDER = [c for c, _, _ in COLUMNS.values()]
# What scenarios/food_balance.toml learns from: these must be complete in 2014-2023.
NEEDED = ['production', 'imports', 'exports', 'domestic_supply', 'food', 'feed',
          'food_per_person', 'food_kcal', 'all_food_kcal']
POSITIVE = ['domestic_supply', 'food', 'food_per_person']

values = {}  # (iso, year) -> {column: text}
z = zipfile.ZipFile(zip_path)
with z.open('FoodBalanceSheets_E_All_Data_(Normalized).csv') as f:
    for r in csv.DictReader(io.TextIOWrapper(f, encoding='utf-8')):
        spec = COLUMNS.get((r['Item Code'], r['Element Code']))
        if spec is None:
            continue
        country = countries.get(r['Area Code (M49)'].lstrip("'").zfill(3))
        if country is None or r['Value'] == '':
            continue
        column, unit, factor = spec
        assert r['Unit'] == unit, r
        key = (country[0], int(r['Year']))
        assert column not in values.get(key, {}), r  # one value per country, year and column
        values.setdefault(key, {})[column] = text(Decimal(r['Value']) * factor)  # exact


# FAO publishes no export row for some countries and years. Where the balance closes without exports
# (production + imports - stock variation equals the domestic supply to within ROUNDING, the rounding of
# the published 1000 t values), the export is written as 0; otherwise it stays empty.
ROUNDING = Decimal(2000)
exports_set_to_0 = []
for (iso, y), v in sorted(values.items()):
    parts = ['production', 'imports', 'stock_variation', 'domestic_supply']
    if 'exports' in v or any(c not in v for c in parts):
        continue
    gap = Decimal(v['production']) + Decimal(v['imports']) - Decimal(v['stock_variation']) - Decimal(v['domestic_supply'])
    if abs(gap) <= ROUNDING:
        v['exports'] = '0'
        exports_set_to_0.append(f'{iso} {y}')


def complete(iso):
    for y in range(FIRST_NEEDED, LAST_NEEDED + 1):
        v = values.get((iso, y), {})
        if any(c not in v for c in NEEDED) or any(Decimal(v[c]) <= 0 for c in POSITIVE):
            return False
    return True


isos = sorted({iso for iso, _ in values})
years = sorted({y for _, y in values})
kept = [iso for iso in cereal_regions if complete(iso)]
names = {iso: n for iso, n in countries.values()}
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
rows = 0
with open(os.path.join(d, 'cereals_balance.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + ORDER)
    for iso in isos:
        for y in years:
            v = values.get((iso, y))
            if v:
                w.writerow([iso, y] + [v.get(c, '') for c in ORDER])
                rows += 1
left_out = [iso for iso in cereal_regions if iso not in kept]
print(f'{len(isos)} countries with data, {len(kept)} of {len(cereal_regions)} cereal countries complete '
      f'{FIRST_NEEDED}-{LAST_NEEDED} (left out: {" ".join(left_out)}), {rows} rows, years {years[0]}-{years[-1]}')
print(f'exports written as 0 (no FAO value, balance closes): {len(exports_set_to_0)} country-years')
