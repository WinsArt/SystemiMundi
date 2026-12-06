# Builds data/wdi_health_2026/ from four World Bank World Development Indicators, licence CC BY 4.0 (World
# Bank metadata, License_Type of each), retrieved 2026-12-06 from
#   https://api.worldbank.org/v2/en/indicator/<code>?downloadformat=csv
#     SH.DYN.MORT.zip     sha256 5ed2f7d4da9a76661174b734963dccf0789bfcc218ddc6af0a5a39c53ce05613
#                         under-five mortality per 1000 live births (UN IGME: UNICEF, WHO, World Bank, UN DESA)
#     SP.DYN.LE00.IN.zip  sha256 6fe2f2ed4332e9c37dcf635e0fc7022b0ba3a6834036861bc190eeb7b6cdd44a
#                         life expectancy at birth, years (UN World Population Prospects)
#     SH.H2O.BASW.ZS.zip  sha256 ad6fee07856ba13aa9004363594b123689d5782d854bb0cf5a52fa1a73e5b744
#                         people using at least basic drinking water services, % (WHO/UNICEF JMP)
#     SH.STA.BASS.ZS.zip  sha256 8e1f89c1f3e74c97fa42333bf5f7dd91985f8b58f1ae93e6f05a59382448506e
#                         people using at least basic sanitation services, % (WHO/UNICEF JMP)
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wdi_health_pack.py <folder with the four zip files> data
#
# Processing:
# - World Bank codes are matched to the ids of data/countries/regions.csv; aggregates are left out; values
#   as published (text of the source file), years 1990-2024;
# - regions.csv: the countries of data/pwt_11_0/regions.csv (the growth model) with under-five mortality,
#   life expectancy and basic sanitation in every year 2014-2023;
# - fit (printed; constants of models/health_mortality.toml): over these countries, the means 2014-2023 of
#   the logarithm of under-five mortality (resp. life expectancy) against the logarithm of GDP per person
#   (data/wdi_gdp_2026 / data/un_wpp_2024_population) and the share with basic sanitation, least squares;
#   then the yearly shift that the fit does not explain: the mean over the countries of
#   (change 2014-2023 - effect of the change of income and sanitation) / 9.
import csv, math, os, sys, zipfile

folder, out = sys.argv[1], sys.argv[2]
PACK = 'wdi_health_2026'
FIRST, LAST = 1990, 2024
YEARS = range(2014, 2024)
INDICATORS = [('SH.DYN.MORT', 'child_mortality'), ('SP.DYN.LE00.IN', 'life_expectancy'),
              ('SH.H2O.BASW.ZS', 'water_basic'), ('SH.STA.BASS.ZS', 'sanitation_basic')]

names = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        names[r['id']] = r['name']
values = {}  # (iso, year) -> {column: text}
for code, column in INDICATORS:
    z = zipfile.ZipFile(os.path.join(folder, code + '.zip'))
    name = [n for n in z.namelist() if n.startswith('API_')][0]
    rows = list(csv.reader(z.read(name).decode('utf-8-sig').splitlines()[4:]))
    year_col = {int(h): i for i, h in enumerate(rows[0]) if h.isdigit()}
    for r in rows[1:]:
        if r[1] not in names:
            continue
        for y, i in year_col.items():
            if FIRST <= y <= LAST and i < len(r) and r[i] != '':
                values.setdefault((r[1], y), {})[column] = r[i]


def series(path, column):
    d = {}
    with open(path, encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            if r[column] != '':
                d[(r['region'], int(r['year']))] = float(r[column])
    return d


gdp = series(os.path.join(out, 'wdi_gdp_2026', 'gdp.csv'), 'gdp')
people = series(os.path.join(out, 'un_wpp_2024_population', 'population.csv'), 'value')
with open(os.path.join(out, 'pwt_11_0', 'regions.csv'), encoding='utf-8', newline='') as f:
    growth_regions = [r['id'] for r in csv.DictReader(f)]
NEEDED = ['child_mortality', 'life_expectancy', 'sanitation_basic']
kept = [iso for iso in growth_regions
        if all(c in values.get((iso, y), {}) for y in YEARS for c in NEEDED)]

d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
ORDER = [c for _, c in INDICATORS]
nrows = 0
with open(os.path.join(d, 'health.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + ORDER)
    for (iso, y) in sorted(values):
        w.writerow([iso, y] + [values[(iso, y)].get(c, '') for c in ORDER])
        nrows += 1
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len({i for i, _ in values})} countries, {nrows} rows; {len(kept)} of the {len(growth_regions)} '
      f'growth-model countries complete 2014-2023 (left out: {" ".join(i for i in growth_regions if i not in kept)})')


def v(iso, y, c):
    return float(values[(iso, y)][c])


def mean(iso, c):
    return sum(v(iso, y, c) for y in YEARS) / len(YEARS)


def ln_gdp(iso, y):
    return math.log(gdp[(iso, y)] / people[(iso, y)])


def ols(rows, target):
    # Least squares with a constant, solved by Gaussian elimination (deterministic, no package).
    x = [[1.0] + r for r in rows]
    k = len(x[0])
    a = [[sum(r[i] * r[j] for r in x) for j in range(k)] for i in range(k)]
    b = [sum(r[i] * t for r, t in zip(x, target)) for i in range(k)]
    for i in range(k):
        for j in range(i + 1, k):
            f = a[j][i] / a[i][i]
            a[j] = [aj - f * ai for aj, ai in zip(a[j], a[i])]
            b[j] -= f * b[i]
    beta = [0.0] * k
    for i in reversed(range(k)):
        beta[i] = (b[i] - sum(a[i][c] * beta[c] for c in range(i + 1, k))) / a[i][i]
    fit = [sum(bb * xx for bb, xx in zip(beta, r)) for r in x]
    mu = sum(target) / len(target)
    r2 = 1 - sum((t - p) ** 2 for t, p in zip(target, fit)) / sum((t - mu) ** 2 for t in target)
    return beta, r2


rows = [[sum(ln_gdp(iso, y) for y in YEARS) / len(YEARS), mean(iso, 'sanitation_basic')] for iso in kept]
for label, target, transform in [('under-five mortality (ln)', 'child_mortality', math.log),
                                 ('life expectancy', 'life_expectancy', lambda x: x)]:
    t = [transform(mean(iso, target)) for iso in kept]
    (const, b_income, b_sanitation), r2 = ols(rows, t)
    shifts = []
    for iso in kept:
        change = transform(v(iso, 2023, target)) - transform(v(iso, 2014, target))
        explained = (b_income * (ln_gdp(iso, 2023) - ln_gdp(iso, 2014))
                     + b_sanitation * (v(iso, 2023, 'sanitation_basic') - v(iso, 2014, 'sanitation_basic')))
        shifts.append((change - explained) / 9)
    print(f'{label}: income {b_income:.4f} per ln(GDP per person), sanitation {b_sanitation:.5f} per '
          f'percentage point, R2 {r2:.3f}, yearly shift {sum(shifts) / len(shifts):.5f}, {len(kept)} countries')
