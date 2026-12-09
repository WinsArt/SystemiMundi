# Builds the pack data/wic_education_2023/: the education of young women and what it does to the number
# of children, for every country under three scenarios, from the Wittgenstein Centre (WIC) Population and
# Human Capital Projections 2023, version V15 (KC et al. 2024, https://doi.org/10.5281/zenodo.14718294,
# this version https://doi.org/10.5281/zenodo.20447835), licence CC BY 4.0, retrieved 2026-12-06 from
# Zenodo. The downloads are not kept in the repository (about 1 GB).
#
# Usage: python -I tools/make_wic_pack.py <folder with the WIC files> data
#   files: PROJresult_AGE_SSP1_V15.csv, PROJresult_AGE_SSP2_V15.csv, PROJresult_AGE_SSP3_V15.csv
#          (population in thousands by country, year, sex, education level and five-year age group) and
#          ASFR_AE_SSPs_V15.csv (births per 1000 women per year by age and education level, one column
#          per scenario).
#
# Scenarios (Shared Socioeconomic Pathways, KC et al. 2024): SSP2 "middle of the road" (schooling keeps
# spreading as it did), SSP1 "rapid development" (schooling spreads faster), SSP3 "stalled development"
# (the share of children going to school stays as it is).
#
# Processing, for every country, scenario s and WIC year t (2020, 2025, ..., 2100):
# - women_upper_secondary = share of the women aged 20-39 with upper secondary or post-secondary
#   education (WIC levels e5 and e6), in %;
# - fertility_index = 5 x sum over the age groups a = 15, 20, ..., 45 and education levels e of
#     share(e | a, t, s) x ASFR(e, a) / 1000,
#   with share(e | a, t, s) the share of the women aged a with education e in the year t of scenario s,
#   and ASFR(e, a) the births per 1000 women of SSP2 in 2020-2025 (the first period of the projection),
#   for every year and scenario. That is the children per woman if every education level kept the rates of
#   2020-2025: only the education of the women changes it. The ratio between two scenarios is the effect
#   of their different education alone;
# - the values of the years between are interpolated on a straight line; the WIC year t is the year of the
#   population (the start of the five-year period);
# - the gaps for the model: the scenarios of WIC part in 2020, so SSP1 already has more schooled women in
#   2025 than SSP2. A simulation from 2025 starts from the UN projection (about SSP2), so the faster or
#   stalled path can only start then. The gap of the year Y is the WIC gap five years earlier:
#     upper_secondary_gap_ssp1(Y) = women_upper_secondary_ssp1(Y - 5) - women_upper_secondary_ssp2(Y - 5)
#     fertility_gap_ssp1(Y)       = fertility_index_ssp1(Y - 5) - fertility_index_ssp2(Y - 5)
#   (the same for SSP3), 0 up to 2025 (the scenarios are the same in 2020);
# - schooling = mean years of schooling of the people aged 15-64 (both sexes, WIC age groups 15-60), with the
#   durations 0, 3, 6, 9, 12 and 15 years for the levels e1 (no education) to e6 (post-secondary); WIC uses
#   durations per country, which are not in the files; only the ratio between two scenarios is used, so the
#   durations matter little;
# - human_capital = exp(phi(schooling)), the human capital index of the Penn World Table (Feenstra, Inklaar and
#   Timmer 2015 after Caselli 2005): phi rises by 0.134 per year of schooling for the first 4 years, by 0.101
#   for the next 4 and by 0.068 after 8;
# - human_capital_gap_ssp1(Y) = ln(human_capital_ssp1(Y - 5)) - ln(human_capital_ssp2(Y - 5)), the same for
#   SSP3, 0 up to 2025, as the other gaps;
# - every value is written with 6 significant digits (the source has fewer certain digits; keeps the
#   page small);
# - countries: WIC region codes "reg<M49>" with region_level "country", mapped to the ids of
#   data/countries/regions.csv by the M49 code; WIC regions without a match are printed and left out.
import csv, math, os, sys

folder, out = sys.argv[1], sys.argv[2]
PACK = 'wic_education_2023'
SCENARIOS = ['SSP1', 'SSP2', 'SSP3']
LEVELS = ['e1', 'e2', 'e3', 'e4', 'e5', 'e6']
MOTHER_AGES = [15, 20, 25, 30, 35, 40, 45]
YOUNG = [20, 25, 30, 35]  # women aged 20-39
WORKING = [15, 20, 25, 30, 35, 40, 45, 50, 55, 60]  # people aged 15-64
YEARS_OF = {'e1': 0.0, 'e2': 3.0, 'e3': 6.0, 'e4': 9.0, 'e5': 12.0, 'e6': 15.0}
RATES_YEAR = 2020         # ASFR of the period 2020-2025
FIRST, LAST = 2020, 2100

by_m49 = {}
names = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        names[r['id']] = r['name']
        if r['m49']:
            by_m49[int(r['m49'])] = r['id']

# Births per 1000 women of SSP2 in 2020-2025: (region, age, level) -> rate.
asfr = {}
with open(os.path.join(folder, 'ASFR_AE_SSPs_V15.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        if int(r['Time']) == RATES_YEAR and r['sex'] == 'f':
            asfr[(r['region'], int(r['agest']), r['edu'])] = float(r['SSP2'])

# Women in thousands: (scenario, region, year, age, level) -> people. People aged 15-64 of both sexes in
# thousands: (scenario, region, year, level) -> people.
women = {}
working = {}
labels = {}
for s in SCENARIOS:
    with open(os.path.join(folder, 'PROJresult_AGE_%s_V15.csv' % s), encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            if r['region_level'] != 'country' or r['edu'] not in LEVELS:
                continue
            age = int(r['agest'])
            if age in WORKING and r['sex'] in ('f', 'm'):
                key = (s, r['region'], int(r['Time']), r['edu'])
                working[key] = working.get(key, 0.0) + float(r['pop'])
            if r['sex'] != 'f':
                continue
            if age < 15 or age > 45:
                continue
            labels[r['region']] = r['region_label']
            women[(s, r['region'], int(r['Time']), age, r['edu'])] = float(r['pop'])

regions = {}
for code in sorted(labels):
    m49 = int(code[3:])
    if m49 in by_m49:
        regions[by_m49[m49]] = code
    else:
        print('left out, no country id:', code, labels[code])

years5 = list(range(FIRST, LAST + 1, 5))


def shares(s, code, t, age):
    people = [women[(s, code, t, age, e)] for e in LEVELS]
    total = sum(people)
    return [p / total for p in people] if total > 0 else None


def values(s, code, t):
    young_total = young_upper = 0.0
    for age in YOUNG:
        for e in LEVELS:
            p = women[(s, code, t, age, e)]
            young_total += p
            if e in ('e5', 'e6'):
                young_upper += p
    index = 0.0
    for age in MOTHER_AGES:
        sh = shares(s, code, t, age)
        if sh is None:
            return None
        for e, x in zip(LEVELS, sh):
            index += x * asfr[(code, age, e)]
    people = sum(working[(s, code, t, e)] for e in LEVELS)
    years = sum(working[(s, code, t, e)] * YEARS_OF[e] for e in LEVELS) / people
    return 100.0 * young_upper / young_total, 5.0 * index / 1000.0, years, human_capital(years)


def human_capital(years):
    """Human capital index of the Penn World Table for the mean years of schooling `years`."""
    phi = 0.134 * min(years, 4.0) + 0.101 * min(max(years - 4.0, 0.0), 4.0) + 0.068 * max(years - 8.0, 0.0)
    return math.exp(phi)


rows = []
missing = []
for cid in sorted(regions):
    code = regions[cid]
    try:
        points = {s: [values(s, code, t) for t in years5] for s in SCENARIOS}
    except KeyError as e:
        missing.append((cid, str(e)))
        continue
    if any(v is None for s in SCENARIOS for v in points[s]):
        missing.append((cid, 'no women'))
        continue
    def at(s, column, year):
        k = min((year - FIRST) // 5, len(years5) - 2)
        w = (year - years5[k]) / 5.0
        a, b = points[s][k][column], points[s][k + 1][column]
        return a + (b - a) * w

    def gap(s, column, year):
        if year - 5 < FIRST:
            return 0.0
        return at(s, column, year - 5) - at('SSP2', column, year - 5)

    def log_gap(s, column, year):
        if year - 5 < FIRST:
            return 0.0
        return math.log(at(s, column, year - 5)) - math.log(at('SSP2', column, year - 5))

    for year in range(FIRST, LAST + 1):
        row = [cid, year]
        for column in range(2):
            for s in SCENARIOS:
                row.append(at(s, column, year))
        for column in range(2):
            for s in ('SSP1', 'SSP3'):
                row.append(gap(s, column, year))
        for column in (2, 3):
            for s in SCENARIOS:
                row.append(at(s, column, year))
        for s in ('SSP1', 'SSP3'):
            row.append(log_gap(s, 3, year))
        rows.append(row)

for cid, why in missing:
    print('left out, incomplete:', cid, why)

os.makedirs(os.path.join(out, PACK), exist_ok=True)
columns = ['women_upper_secondary_' + s.lower() for s in SCENARIOS] + \
          ['fertility_index_' + s.lower() for s in SCENARIOS] +           ['upper_secondary_gap_ssp1', 'upper_secondary_gap_ssp3', 'fertility_gap_ssp1', 'fertility_gap_ssp3'] +           ['schooling_' + s.lower() for s in SCENARIOS] + ['human_capital_' + s.lower() for s in SCENARIOS] +           ['human_capital_gap_ssp1', 'human_capital_gap_ssp3']
with open(os.path.join(out, PACK, 'education.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + columns)
    for row in rows:
        w.writerow(row[:2] + [format(x, '.6g') for x in row[2:]])
ids = sorted({row[0] for row in rows})
with open(os.path.join(out, PACK, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for cid in ids:
        w.writerow([cid, names[cid]])
print(len(ids), 'countries')

# A few values to check by eye: 2025 and 2050.
for cid in ['DEU', 'NGA', 'IND', 'NER', 'BRA']:
    if cid in ids:
        r25 = next(r for r in rows if r[0] == cid and r[1] == 2025)
        r50 = next(r for r in rows if r[0] == cid and r[1] == 2050)
        print(cid, 'upper secondary 2025', ['%.1f' % x for x in r25[2:5]], '2050', ['%.1f' % x for x in r50[2:5]],
              '| index 2025', ['%.2f' % x for x in r25[5:8]], '2050', ['%.2f' % x for x in r50[5:8]],
              '| schooling 2025', ['%.1f' % x for x in r25[12:15]], '2050', ['%.1f' % x for x in r50[12:15]])
