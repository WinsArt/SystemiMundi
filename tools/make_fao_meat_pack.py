# Builds data/fao_meat_2026/ from the FAOSTAT bulk file "Food Balances (2010-)" (FBS), the same file as
# data/fao_food_balances_2026 (tools/make_fao_fbs_pack.py), licence CC BY 4.0 with the FAO Statistical
# Database Terms of Use, retrieved 2026-12-06 from https://bulks-faostat.fao.org/production/
#   FoodBalanceSheets_E_All_Data_(Normalized).zip
#     sha256 0543004bacfcb0edef6637febb836a082828bf5016f86e3da735ff2734d2751a (dated 2026-11-23)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_fao_meat_pack.py <path of the zip file> data
#
# Processing:
# - meat (item 2943 "Meat": bovine, mutton and goat, pig, poultry and other meat, carcass weight): food
#   supply per person (kg/cap/yr), food (1000 t, converted to t), production (1000 t, converted to t) and
#   food energy (kcal/cap/d); food supply per person of the four main kinds (items 2731 bovine, 2732
#   mutton and goat, 2733 pig, 2734 poultry); food energy of all animal products (item 2941);
# - FAO areas are matched to the countries of data/countries/regions.csv by their M49 code; regions and
#   historical units match no country and are left out; exact decimals as published;
# - regions.csv lists the countries of the food balance region set (data/fao_food_balances_2026) that
#   have meat per person, meat food and meat production above 0 in every year 2014-2023 and a GDP
#   (data/wdi_gdp_2026) in every year 2014-2023;
# - income curve (printed, used as constants of models/livestock_meat.toml): for these countries, the
#   means 2014-2023 of meat per person M and of GDP per person g (GDP of data/wdi_gdp_2026 divided by the
#   people of data/un_wpp_2024_population) are fitted with a logistic curve in the logarithm of g,
#     M = saturation / (1 + exp(-slope * (ln g - midpoint))),
#   by least squares on M, on a fine grid (deterministic, no random start).
import csv, io, math, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'fao_meat_2026'
FIRST_NEEDED, LAST_NEEDED = 2014, 2023

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['m49'].zfill(3)] = (r['id'], r['name'])
names = {iso: n for iso, n in countries.values()}
with open(os.path.join(out, 'fao_food_balances_2026', 'regions.csv'), encoding='utf-8', newline='') as f:
    balance_regions = [r['id'] for r in csv.DictReader(f)]


def text(value):
    # Exact decimal text without trailing zeros ("4013.000" -> "4013").
    return format(Decimal(value).normalize(), 'f')


# (item, element) -> (column, unit in the bulk file, factor to the pack's unit)
COLUMNS = {
    ('2943', '645'): ('meat_per_person', 'kg/cap', 1),
    ('2943', '5142'): ('meat_food', '1000 t', 1000),
    ('2943', '5511'): ('meat_production', '1000 t', 1000),
    ('2943', '664'): ('meat_kcal', 'kcal/cap/d', 1),
    ('2731', '645'): ('bovine_per_person', 'kg/cap', 1),
    ('2732', '645'): ('mutton_goat_per_person', 'kg/cap', 1),
    ('2733', '645'): ('pig_per_person', 'kg/cap', 1),
    ('2734', '645'): ('poultry_per_person', 'kg/cap', 1),
    ('2941', '664'): ('animal_kcal', 'kcal/cap/d', 1),
}
ORDER = [c for c, _, _ in COLUMNS.values()]
NEEDED = ['meat_per_person', 'meat_food', 'meat_production']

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
        assert column not in values.get(key, {}), r
        values.setdefault(key, {})[column] = text(Decimal(r['Value']) * factor)


def series(path, column):
    d = {}
    with open(path, encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            if r[column] != '':
                d[(r['region'], int(r['year']))] = float(r[column])
    return d


gdp = series(os.path.join(out, 'wdi_gdp_2026', 'gdp.csv'), 'gdp')
people = series(os.path.join(out, 'un_wpp_2024_population', 'population.csv'), 'value')
YEARS = range(FIRST_NEEDED, LAST_NEEDED + 1)


def complete(iso):
    for y in YEARS:
        v = values.get((iso, y), {})
        if any(c not in v or Decimal(v[c]) <= 0 for c in NEEDED):
            return False
        if (iso, y) not in gdp or (iso, y) not in people:
            return False
    return True


kept = [iso for iso in balance_regions if complete(iso)]
isos = sorted({iso for iso, _ in values})
years = sorted({y for _, y in values})
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
rows = 0
with open(os.path.join(d, 'meat.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + ORDER)
    for iso in isos:
        for y in years:
            v = values.get((iso, y))
            if v:
                w.writerow([iso, y] + [v.get(c, '') for c in ORDER])
                rows += 1
left_out = [iso for iso in balance_regions if iso not in kept]
print(f'{len(isos)} countries with data, {len(kept)} of {len(balance_regions)} balance countries complete '
      f'{FIRST_NEEDED}-{LAST_NEEDED} (left out: {" ".join(left_out)}), {rows} rows, years {years[0]}-{years[-1]}')

# Income curve: means 2014-2023 per country.
points = []
for iso in kept:
    m = sum(float(values[(iso, y)]['meat_per_person']) for y in YEARS) / len(YEARS)
    g = sum(gdp[(iso, y)] / people[(iso, y)] for y in YEARS) / len(YEARS)
    points.append((iso, math.log(g), m))


def error(sat, slope, mid):
    return sum((m - sat / (1 + math.exp(-slope * (x - mid)))) ** 2 for _, x, m in points)


best = None
for sat in range(40, 161, 2):
    for k10 in range(5, 41):           # slope 0.5 ... 4.0
        for mid100 in range(800, 1201, 5):  # midpoint ln g 8.00 ... 12.00
            e = error(sat, k10 / 10, mid100 / 100)
            if best is None or e < best[0]:
                best = (e, sat, k10 / 10, mid100 / 100)
# A finer grid around the best point.
_, s0, k0, m0 = best
for sat10 in range(int(s0 * 10) - 20, int(s0 * 10) + 21):
    for k100 in range(int(round(k0 * 100)) - 10, int(round(k0 * 100)) + 11):
        for mid1000 in range(int(round(m0 * 1000)) - 50, int(round(m0 * 1000)) + 51):
            e = error(sat10 / 10, k100 / 100, mid1000 / 1000)
            if e < best[0]:
                best = (e, sat10 / 10, k100 / 100, mid1000 / 1000)
e, sat, slope, mid = best
n = len(points)
mean = sum(m for _, _, m in points) / n
total = sum((m - mean) ** 2 for _, _, m in points)
print(f'income curve: saturation {sat} kg, slope {slope}, midpoint ln g {mid} (GDP per person '
      f'{math.exp(mid):.0f} USD2021PPP), R2 {1 - e / total:.3f}, {n} countries')
for g in (2000, 5000, 10000, 20000, 50000):
    c = 1 / (1 + math.exp(-slope * (math.log(g) - mid)))
    print(f'  GDP per person {g}: curve {sat * c:.1f} kg, income elasticity {slope * (1 - c):.2f}')
