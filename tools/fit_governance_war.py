# Fits the war-risk constants of models/governance_war.toml (docs/governance.md, docs/formulas/governance.md)
# from two packs of this repository, so the fit can be repeated without downloads:
# - data/wb_wgi_2026: rule-of-law score (0-100) of every country (World Bank WGI);
# - data/unhcr_displacement_2026: battle-related deaths (UCDP via World Bank WDI); a year without a value counts
#   as 0.
# A "war year" is a year with at least 1000 battle-related deaths in the country (UCDP's threshold for a war).
# Logistic regression of war in year y on the rule-of-law score of year y-1, centred at 50 points:
#   chance of a war year = 1 / (1 + exp(-(intercept + slope x (score - 50))))
# fitted by Newton's method (maximum likelihood) over the countries of wb_wgi_2026 and the years 2005-2024.
# It also prints an out-of-sample check (fit 2005-2014, test 2015-2024 against the base rate) and compares the
# ten-year trend of the score with keeping the last value (learn 2004-2013, compare 2023).
#
# Usage: python -I tools/fit_governance_war.py data
import csv, math, os, statistics, sys

data = sys.argv[1]
THRESHOLD = 1000.0
CENTRE = 50.0


def read(pack, file, column):
    with open(os.path.join(data, pack, file), encoding='utf-8', newline='') as f:
        return {(r['region'], int(r['year'])): float(r[column]) for r in csv.DictReader(f) if r[column] != ''}


with open(os.path.join(data, 'wb_wgi_2026', 'regions.csv'), encoding='utf-8', newline='') as f:
    ids = [r['id'] for r in csv.DictReader(f)]
score = read('wb_wgi_2026', 'governance.csv', 'rule_of_law')
deaths = read('unhcr_displacement_2026', 'displacement.csv', 'battle_deaths')


def rows(years):
    xs, ys = [], []
    for i in ids:
        for y in years:
            if (i, y - 1) in score:
                xs.append(score[(i, y - 1)] - CENTRE)
                ys.append(1.0 if deaths.get((i, y), 0.0) >= THRESHOLD else 0.0)
    return xs, ys


def chance(a, b, x):
    return 1 / (1 + math.exp(-(a + b * x)))


def fit(xs, ys):
    a = b = 0.0
    for _ in range(100):
        ga = gb = haa = hab = hbb = 0.0
        for x, y in zip(xs, ys):
            p = chance(a, b, x)
            w = p * (1 - p)
            ga += y - p
            gb += (y - p) * x
            haa += w
            hab += w * x
            hbb += w * x * x
        det = haa * hbb - hab * hab
        a += (hbb * ga - hab * gb) / det
        b += (haa * gb - hab * ga) / det
    return a, b


def log_loss(ps, ys):
    return sum(-(y * math.log(p) + (1 - y) * math.log(1 - p)) for p, y in zip(ps, ys)) / len(ys)


xs, ys = rows(range(2005, 2025))
a, b = fit(xs, ys)
print(f'{len(ids)} countries, {len(xs)} country-years 2005-2024, {int(sum(ys))} war years '
      f'(base rate {sum(ys) / len(ys):.4f})')
print(f'intercept = {a:.4f}, slope = {b:.5f} per point (score centred at {CENTRE:.0f})')
for s in (20, 30, 40, 50, 60, 70, 90):
    print(f'  score {s}: chance of a war year {chance(a, b, s - CENTRE):.4f}')

tx, ty = rows(range(2005, 2015))
ta, tb = fit(tx, ty)
base = sum(ty) / len(ty)
vx, vy = rows(range(2015, 2025))
print(f'out of sample: fit 2005-2014 (intercept {ta:.4f}, slope {tb:.5f}), test 2015-2024 ({int(sum(vy))} war years):')
print(f'  log loss {log_loss([chance(ta, tb, x) for x in vx], vy):.4f} (base rate of 2005-2014: '
      f'{log_loss([base] * len(vy), vy):.4f}); expected war years {sum(chance(ta, tb, x) for x in vx):.1f}')


def slope(v):
    n = len(v)
    xm, ym = (n - 1) / 2, sum(v) / n
    return sum((k - xm) * (y - ym) for k, y in enumerate(v)) / sum((k - xm) ** 2 for k in range(n))


complete = [i for i in ids if all((i, y) in score for y in range(2004, 2024))]
errors = {}
for factor in (1.0, 0.0):
    errors[factor] = statistics.median(
        abs(score[(i, 2013)] + factor * slope([score[(i, y)] for y in range(2004, 2014)]) * 10 - score[(i, 2023)])
        / score[(i, 2023)] * 100 for i in complete)
print(f'score in 2023 from 2004-2013 ({len(complete)} countries with every year): median error with the trend '
      f'{errors[1.0]:.1f} %, keeping 2013 {errors[0.0]:.1f} %')
