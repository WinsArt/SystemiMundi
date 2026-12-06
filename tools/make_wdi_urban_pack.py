# Builds data/wdi_urban_2026/ from the World Bank World Development Indicators SP.URB.TOTL.IN.ZS
# "Urban population (% of total population)" (source: UN Population Division, World Urbanization
# Prospects, national definitions), licence CC BY 4.0 (World Bank metadata, License_Type), retrieved
# 2026-12-07 from
#   https://api.worldbank.org/v2/en/indicator/SP.URB.TOTL.IN.ZS?downloadformat=csv
#     SP.URB.TOTL.IN.ZS.zip  sha256 2e38bb999cb0daddef56d3e33e3f8b54a88ee31eac7e356bc07b26814ba42614
# The download is not kept in the repository.
#
# Usage: python -I tools/make_wdi_urban_pack.py <path of the zip file> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; values as
#   published (text of the source file), years 1960-2025 (`urban_share`, %);
# - `urban_logit` = ln(urban share / rural share) = ln(u / (100 - u)), for every year with 0 < u < 100
#   (docs/formulas/urban.md); its yearly change is what the UN call the urban-rural growth difference;
# - regions.csv: the countries with 0 < u < 100 in every year 2004-2024 (the years the scenario and the
#   backtest learn from), in the order of data/countries/regions.csv.
import csv, math, os, sys, zipfile

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'wdi_urban_2026'
FIRST, LAST = 1960, 2025
NEEDED = range(2004, 2025)

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)

z = zipfile.ZipFile(zip_path)
name = [n for n in z.namelist() if n.startswith('API_')][0]
rows = list(csv.reader(z.read(name).decode('utf-8-sig').splitlines()[4:]))
year_col = {int(h): i for i, h in enumerate(rows[0]) if h.isdigit()}
published = {}  # (iso, year) -> text
for r in rows[1:]:
    if r[1] in names:
        for y, i in year_col.items():
            if FIRST <= y <= LAST and i < len(r) and r[i] != '':
                published[(r[1], y)] = r[i]


def inside(iso, y):
    return (iso, y) in published and 0 < float(published[(iso, y)]) < 100


kept = [iso for iso, _ in countries if all(inside(iso, y) for y in NEEDED)]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
nrows = 0
with open(os.path.join(d, 'urban.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'urban_share', 'urban_logit'])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            if (iso, y) in published:
                u = float(published[(iso, y)])
                w.writerow([iso, y, published[(iso, y)], repr(math.log(u / (100 - u))) if 0 < u < 100 else ''])
                nrows += 1
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
left = [iso for iso, _ in countries if iso not in kept and any((iso, y) in published for y in NEEDED)]
print(f'{len({i for i, _ in published})} countries, {nrows} rows; {len(kept)} with 0 < u < 100 in every year 2004-2024 '
      f'(left out with data: {" ".join(left)})')
