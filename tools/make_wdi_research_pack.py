# Builds data/wdi_research_2026/ from the World Bank World Development Indicators GB.XPD.RSDV.GD.ZS
# "Research and development expenditure (% of GDP)" (source: UNESCO Institute for Statistics), licence
# CC BY 4.0 (World Bank metadata, License_Type), retrieved 2026-12-06 from
#   https://api.worldbank.org/v2/en/indicator/GB.XPD.RSDV.GD.ZS?downloadformat=csv
#     GB.XPD.RSDV.GD.ZS.zip  sha256 5fdd6c17ba81a60915255e41378e3fac803941284a6e7abda8b2c82800c2f958
# The download is not kept in the repository.
#
# Usage: python -I tools/make_wdi_research_pack.py <path of the zip file> data
#
# Processing:
# - World Bank codes are matched to the ids of data/countries/regions.csv; aggregates are left out;
#   values as published (text of the source file), years 1996-2024 (`rd_share`, %);
# - `rd_reference` (share, written only in the year 2023): the R&D share of a country to start from,
#   for every country with a GDP (data/wdi_gdp_2026) and people (data/un_wpp_2024_population) in 2023:
#     1. the mean of the published values of 2014-2023 (as many as there are), else
#     2. the latest published value of 1996-2013, else
#     3. the median of the values of rules 1-2 of the countries in the same quarter of GDP per person
#        2023 (quarters over all countries with a GDP and people in 2023);
#   divided by 100. The rule of every country is in `rd_reference_rule` (1, 2 or 3; year 2023).
import csv, io, os, sys, zipfile
from decimal import Decimal

zip_path, out = sys.argv[1], sys.argv[2]
PACK = 'wdi_research_2026'
FIRST, LAST = 1996, 2024
REF_YEAR = 2023

names = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        names[r['id']] = r['name']

z = zipfile.ZipFile(zip_path)
name = [n for n in z.namelist() if n.startswith('API_')][0]
lines = z.read(name).decode('utf-8-sig').splitlines()
rows = list(csv.reader(lines[4:]))
head = rows[0]
year_col = {int(h): i for i, h in enumerate(head) if h.isdigit()}
published = {}  # (iso, year) -> text
for r in rows[1:]:
    iso = r[1]
    if iso not in names:
        continue
    for y, i in year_col.items():
        if FIRST <= y <= LAST and i < len(r) and r[i] != '':
            published[(iso, y)] = r[i]


def series(path, column):
    d = {}
    with open(path, encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            if r[column] != '':
                d[(r['region'], int(r['year']))] = float(r[column])
    return d


gdp = series(os.path.join(out, 'wdi_gdp_2026', 'gdp.csv'), 'gdp')
people = series(os.path.join(out, 'un_wpp_2024_population', 'population.csv'), 'value')
countries = sorted(iso for iso in names if (iso, REF_YEAR) in gdp and (iso, REF_YEAR) in people)

reference, rule = {}, {}
for iso in countries:
    recent = [Decimal(published[(iso, y)]) for y in range(2014, 2024) if (iso, y) in published]
    older = [y for y in range(FIRST, 2014) if (iso, y) in published]
    if recent:
        reference[iso], rule[iso] = sum(recent) / len(recent), 1
    elif older:
        reference[iso], rule[iso] = Decimal(published[(iso, max(older))]), 2
income = sorted(countries, key=lambda iso: gdp[(iso, REF_YEAR)] / people[(iso, REF_YEAR)])
n = len(income)
for q in range(4):
    group = income[q * n // 4:(q + 1) * n // 4]
    known = sorted(reference[iso] for iso in group if iso in reference)
    k = len(known)
    median = known[k // 2] if k % 2 else (known[k // 2 - 1] + known[k // 2]) / 2
    for iso in group:
        if iso not in reference:
            reference[iso], rule[iso] = median, 3
    print(f'quarter {q + 1}: GDP per person up to {gdp[(group[-1], REF_YEAR)] / people[(group[-1], REF_YEAR)]:.0f}, '
          f'{k} of {len(group)} with data, median {median:.4f} %')

d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
isos = sorted({iso for iso, _ in published} | set(countries))
nrows = 0
with open(os.path.join(d, 'research.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'rd_share', 'rd_reference', 'rd_reference_rule'])
    for iso in isos:
        for y in range(FIRST, LAST + 1):
            share = published.get((iso, y), '')
            ref = format((reference[iso] / 100).normalize(), 'f') if y == REF_YEAR and iso in reference else ''
            ref = format(Decimal(ref), '.10g') if ref else ''
            r = rule[iso] if y == REF_YEAR and iso in rule else ''
            if share or ref:
                w.writerow([iso, y, share, ref, r])
                nrows += 1
print(f'{len(isos)} countries, {nrows} rows; reference for {len(countries)} countries: '
      f'{sum(1 for v in rule.values() if v == 1)} by rule 1, {sum(1 for v in rule.values() if v == 2)} by rule 2, '
      f'{sum(1 for v in rule.values() if v == 3)} by rule 3')
for iso in ['USA', 'CHN', 'DEU', 'IND', 'NGA', 'ETH', 'KOR', 'ISR']:
    print(iso, reference.get(iso), rule.get(iso))
