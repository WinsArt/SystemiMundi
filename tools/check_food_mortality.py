# Checks the link from food to child mortality (models/food_mortality.toml, docs/hunger_mortality.md). Needs numpy.
#
# Usage: python tools/check_food_mortality.py data
#
# 1. The constant `mortality_underweight`: the weights of children (z-scores) follow a normal distribution of width 1;
#    the hazard ratios of Olofin et al. 2013 hold in the classes -1 to -2, -2 to -3 and below -3. Moving the whole
#    distribution changes both the share below -2 (underweight) and the mean mortality; their ratio is the constant.
# 2. The project's own data: ln(under-five mortality) of all countries and years with data against ln(GDP per person),
#    basic sanitation and food energy per person. Between countries (means 2014-2023), and within countries (country
#    fixed effects, without and with year effects; standard errors clustered by country).
import csv, os, sys
from statistics import NormalDist

import numpy as np

N = NormalDist()


def per_point(share, ratios):
    """d ln(mortality) per percentage point of underweight children at the given share."""
    mean = -2 - N.inv_cdf(share)
    below = [N.cdf(z - mean) for z in (-1, -2, -3)]
    density = [N.pdf(z - mean) for z in (-1, -2, -3)]
    mild, moderate, severe = ratios
    mortality = (1 - below[0]) + (below[0] - below[1]) * mild + (below[1] - below[2]) * moderate + below[2] * severe
    slope = density[0] * (mild - 1) + density[1] * (moderate - mild) + density[2] * (severe - moderate)
    return slope / mortality / density[1] / 100


print('mortality_underweight, 17.6 %% underweight: %.4f per percentage point' % per_point(0.176, (1.52, 2.63, 9.40)))
print('  lower and upper hazard ratios: %.4f %.4f' % (per_point(0.176, (1.28, 2.20, 8.02)), per_point(0.176, (1.81, 3.14, 11.03))))
print('  5 %% and 40 %% underweight: %.4f %.4f' % (per_point(0.05, (1.52, 2.63, 9.40)), per_point(0.40, (1.52, 2.63, 9.40))))
print('full effect of 100 kcal less: %+.2f %% child mortality' % (100 * (np.exp(100 * 0.0044 * 0.0214 * 0.65) - 1)))


def series(path, column):
    with open(os.path.join(sys.argv[1], path), encoding='utf-8') as f:
        return {(r['region'], int(r['year'])): float(r[column]) for r in csv.DictReader(f) if r[column]}


mortality = series('wdi_health_2026/health.csv', 'child_mortality')
sanitation = series('wdi_health_2026/health.csv', 'sanitation_basic')
food = series('fao_food_balances_2026/cereals_balance.csv', 'all_food_kcal')
gdp = series('wdi_gdp_2026/gdp.csv', 'gdp')
people = series('un_wpp_2024_population/population.csv', 'value')
keys = sorted(k for k in mortality if k in sanitation and k in food and k in gdp and k in people)
country = np.array([k[0] for k in keys])
year = np.array([k[1] for k in keys])
table = np.array([[np.log(mortality[k]), np.log(gdp[k] / people[k]), sanitation[k], food[k] / 100] for k in keys])


def fit(name, y, x, groups):
    b = np.linalg.lstsq(x, y, rcond=None)[0]
    inverse, middle = np.linalg.inv(x.T @ x), 0
    ids = np.unique(groups)
    for g in ids:
        s = x[groups == g].T @ (y - x @ b)[groups == g]
        middle = middle + np.outer(s, s)
    error = np.sqrt(np.diag(inverse @ middle @ inverse) * len(ids) / (len(ids) - 1))
    print('%s: n = %d, %d countries, 100 kcal more: %+.4f (standard error %.4f)' % (name, len(y), len(ids), b[-1], error[-1]))


calibration = (year >= 2014) & (year <= 2023)
full = [c for c in np.unique(country) if (calibration & (country == c)).sum() >= 8]
means = np.array([table[calibration & (country == c)].mean(0) for c in full])
for name, pick in (('between countries', means[:, 3] > 0), ('between countries below 2700 kcal', means[:, 3] < 27)):
    m = means[pick]
    fit(name, m[:, 0], np.c_[np.ones(len(m)), m[:, 1:]], np.array(full)[pick])
for name, groupings in (('within countries', [country]), ('within countries, year effects', [country, year])):
    z = table.copy()
    for _ in range(60 if len(groupings) > 1 else 1):
        for groups in groupings:
            for g in np.unique(groups):
                z[groups == g] -= z[groups == g].mean(0)
    fit(name, z[:, 0], z[:, 1:], country)
