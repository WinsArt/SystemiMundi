# Builds data/wb_pip_2026/ from the World Bank Poverty and Inequality Platform (PIP, release 20260922,
# 2021 PPP) and the World Bank Food Prices for Nutrition database (FPN 5.0), licence CC BY 4.0 (World Bank
# Data Catalog, datasets 0063646 and 0061222), retrieved 2026-12-06 from
#   https://api.worldbank.org/pip/v1/pip?country=all&year=all&povline=3&fill_gaps=true&ppp_version=2021&format=csv
#     pip_lineup_3.csv    sha256 d180d3e52855ee84fef862b41b7b4356ca46c4ccc4ab43bab83cee3664144d37
#   https://api.worldbank.org/pip/v1/pip?country=all&year=all&povline=8.3&fill_gaps=true&ppp_version=2021&format=csv
#     pip_lineup_8_3.csv  sha256 504395510661bcf359550de85e0b65c89b35026cc7de154c9d7613119438eeb9
#   https://api.worldbank.org/v2/sources/88/country/all/series/<series>/time/all?format=json&per_page=20000
#     CoHD_PPP.json        sha256 12d22fe31195f419452b31b5b390ef38cd9170802be251beeddbde433b70c37c
#     CoHD_headcount.json  sha256 fe3bbaf869ea9d3de385c57fcb51b3e7654c3fd331d5ec45f0fde642fa063dc2
#   (<series> = CoHD_PPP, CoHD_headcount; the script prints the sha256 of every file in the folder)
# PIP "lineup" values: one estimate per country and year, from the household surveys moved to the year
# with growth of national accounts (PIP methodology handbook, chapter 5). The downloads are not kept in the
# repository.
#
# Usage: python -I tools/make_wb_pip_pack.py <folder with the four downloads> data
#
# Processing:
# - national rows only, PIP codes matched to the ids of data/countries/regions.csv, years 1990-2025;
#   values as published (text of the source): mean and median income or consumption (2021 PPP $ per
#   person per day), share of people below $3.00 and $8.30 a day (headcount, converted to %: the
#   published share times 100, written with 12 significant digits), `consumption` 1 if the survey measures
#   consumption, 0 if income;
# - `income_spread`: the spread of a log-normal distribution with the published mean and median,
#   sqrt(2 ln(mean / median)) (docs/formulas/poverty.md);
# - FPN: cost of a healthy diet (PPP $ per person per day) and share of people who cannot afford it (%),
#   as published, 2017-2025;
# - `food_line` (2021 PPP $ per person per day, written only in the year 2023): the income below which a
#   healthy diet is not affordable, chosen so that the log-normal distribution of 2021 gives the published
#   share who cannot afford it in 2021: median 2021 x exp(spread 2021 x z), z the point of the standard
#   normal distribution below which that share lies (shares below 0.1 % or above 99.9 % taken as 0.1 % and
#   99.9 %);
# - `poverty_line_fit` (2021 PPP $ per person per day, written only in the year 2023): in the same way, the
#   line at which the log-normal distribution of 2023 gives the published share below $3.00 a day of 2023
#   (stands in for the shape of the real distribution near the bottom; docs/formulas/poverty.md);
# - regions.csv: the countries of data/pwt_11_0/regions.csv (the growth model) with mean, median and
#   spread in 2021 and 2023 and a share who cannot afford a healthy diet in 2021.
import csv, hashlib, json, math, os, sys

folder, out = sys.argv[1], sys.argv[2]
PACK = 'wb_pip_2026'
FIRST, LAST = 1990, 2025
REF_YEAR = 2023
FOOD_YEAR = 2021

for f in sorted(os.listdir(folder)):
    print(f, hashlib.sha256(open(os.path.join(folder, f), 'rb').read()).hexdigest())

names = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        names[r['id']] = r['name']


def lineup(file):
    d = {}
    with open(os.path.join(folder, file), encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            y = int(r['reporting_year'])
            if r['reporting_level'] == 'national' and r['country_code'] in names and FIRST <= y <= LAST:
                d[(r['country_code'], y)] = r
    return d


def fpn(file):
    d = {}
    with open(os.path.join(folder, file), encoding='utf-8') as f:
        data = json.load(f)['source']['data']
    for e in data:
        iso, y = e['variable'][0]['id'], int(e['variable'][3]['id'][2:])
        if e['value'] is not None and iso in names:
            d[(iso, y)] = e['value']
    return d


def percent(text):
    # Shares are published from 0 to 1; the pack gives % like the other World Bank packs.
    return format(float(text) * 100, '.12g') if text != '' else ''


low, high = lineup('pip_lineup_3.csv'), lineup('pip_lineup_8_3.csv')
cost, unaffordable = fpn('CoHD_PPP.json'), fpn('CoHD_headcount.json')


def spread(iso, y):
    r = low.get((iso, y))
    if r is None or r['mean'] == '' or r['median'] == '':
        return None
    m, md = float(r['mean']), float(r['median'])
    return math.sqrt(2 * math.log(m / md)) if m > md else None


def normal(x):
    return 0.5 * math.erfc(-x / math.sqrt(2))


def normal_point(p):
    # The z with normal(z) = p, by halving the interval (deterministic, no package).
    lo, hi = -10.0, 10.0
    for _ in range(200):
        mid = (lo + hi) / 2
        if normal(mid) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


with open(os.path.join(out, 'pwt_11_0', 'regions.csv'), encoding='utf-8', newline='') as f:
    growth_regions = [r['id'] for r in csv.DictReader(f)]
kept = [iso for iso in growth_regions
        if spread(iso, FOOD_YEAR) is not None and spread(iso, REF_YEAR) is not None
        and (iso, FOOD_YEAR) in unaffordable]

def fitted_line(iso, y, share):
    share = min(max(share, 0.001), 0.999)
    return float(low[(iso, y)]['median']) * math.exp(spread(iso, y) * normal_point(share))


poverty_line = {iso: fitted_line(iso, REF_YEAR, float(low[(iso, REF_YEAR)]['headcount'])) for iso in kept}
food_line = {}
for iso in kept:
    food_line[iso] = fitted_line(iso, FOOD_YEAR, unaffordable[(iso, FOOD_YEAR)] / 100)

d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
COLUMNS = ['mean_income', 'median_income', 'poverty_3', 'poverty_8_3', 'consumption', 'income_spread',
           'healthy_diet_cost', 'healthy_diet_unaffordable', 'food_line', 'poverty_line_fit']
keys = sorted(set(low) | {k for k in cost if FIRST <= k[1] <= LAST} | {k for k in unaffordable if FIRST <= k[1] <= LAST})
nrows = 0
with open(os.path.join(d, 'poverty.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + COLUMNS)
    for iso, y in keys:
        r = low.get((iso, y), {})
        s = spread(iso, y)
        row = [
            r.get('mean', ''),
            r.get('median', ''),
            percent(r.get('headcount', '')),
            percent(high[(iso, y)]['headcount']) if (iso, y) in high else '',
            {'consumption': '1', 'income': '0'}.get(r.get('welfare_type', ''), ''),
            repr(s) if s is not None else '',
            repr(cost[(iso, y)]) if (iso, y) in cost else '',
            repr(unaffordable[(iso, y)]) if (iso, y) in unaffordable else '',
            repr(food_line[iso]) if y == REF_YEAR and iso in food_line else '',
            repr(poverty_line[iso]) if y == REF_YEAR and iso in poverty_line else '',
        ]
        if any(row):
            w.writerow([iso, y] + row)
            nrows += 1
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len({i for i, _ in keys})} countries, {nrows} rows; {len(kept)} of the {len(growth_regions)} growth-model '
      f'countries (left out: {" ".join(i for i in growth_regions if i not in kept)})')

# Checks printed for docs/poverty.md: how well the log-normal distribution of 2023 gives the published
# shares below $3.00 and $8.30 a day, and how the food line compares with the cost of a healthy diet.
for line, src, label in [(3.0, low, '$3.00'), (8.3, high, '$8.30')]:
    errors = []
    for iso in kept:
        r = low[(iso, REF_YEAR)]
        fit = normal(math.log(line / float(r['median'])) / spread(iso, REF_YEAR))
        errors.append(abs(fit - float(src[(iso, REF_YEAR)]['headcount'])) * 100)
    errors.sort()
    print(f'{label}: log-normal against published share 2023, percentage points: median {errors[len(errors) // 2]:.2f}, '
          f'90th percentile {errors[int(0.9 * len(errors))]:.2f}, largest {errors[-1]:.2f}')
ratios = sorted(cost[(iso, FOOD_YEAR)] / food_line[iso] for iso in kept if (iso, FOOD_YEAR) in cost)
print(f'cost of a healthy diet 2021 / food line: median {ratios[len(ratios) // 2]:.2f}, '
      f'10th-90th percentile {ratios[len(ratios) // 10]:.2f}-{ratios[9 * len(ratios) // 10]:.2f} ({len(ratios)} countries)')
lines = sorted(poverty_line[iso] for iso in kept)
print(f'fitted $3.00 line 2023: median {lines[len(lines) // 2]:.2f}, 10th-90th percentile '
      f'{lines[len(lines) // 10]:.2f}-{lines[9 * len(lines) // 10]:.2f}')
for iso in ['IND', 'NGA', 'CHN', 'USA', 'ETH', 'BRA']:
    if iso in kept:
        r = low[(iso, REF_YEAR)]
        print(iso, r['mean'], r['median'], round(spread(iso, REF_YEAR), 4), round(food_line[iso], 3), round(poverty_line[iso], 3), unaffordable[(iso, FOOD_YEAR)])
