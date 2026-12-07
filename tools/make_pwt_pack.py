# Builds data/pwt_11_0/ from the Penn World Table version 11.0 (Feenstra, Inklaar and Timmer 2015,
# Groningen Growth and Development Centre), licence CC BY 4.0, retrieved 2026-12-06 from the DataverseNL
# dataset https://doi.org/10.34894/FABVLR (released 2025-10-10):
#   pwt110.xlsx  sha1 f6045409aae2b7e468ba7e97952cbd7cd530a9eb (datafile 554105)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_pwt_pack.py <path of pwt110.xlsx> data
#
# Processing (sheet "Data"; one row per country and year):
# - values as published, converted from millions to units: real GDP at constant national prices
#   (rgdpna), capital stock at constant national prices (rnna), persons engaged (emp), human capital
#   index (hc), labour share (labsh), depreciation rate (delta); years 1990-2023;
# - capital_share = 1 - labsh; for a country without a labour share in every year 1990-2023, the
#   median over the countries that have one, in every year (listed by this script and in README.md);
# - capital_output = rnna / rgdpna (years of GDP the capital stock is worth);
# - investment_rate (year t) = (rnna_t - (1 - delta_t) * rnna_(t-1)) / rgdpna_(t-1): the investment that
#   built the capital of year t, relative to the GDP of the year before (PWT's perpetual inventory
#   K_t = (1 - delta_t) K_(t-1) + I_t, read with the investment paid out of the year before);
# - human_capital_growth (year t) = hc_t / hc_(t-1) - 1;
# - tfp_growth (year t) = exp(r) - 1 with the residual of growth accounting
#     r = ln(Y_t/Y_(t-1)) - a ln(K_t/K_(t-1)) - (1 - a) (ln(L_t/L_(t-1)) + ln(h_t/h_(t-1))),
#   Y = rgdpna, K = rnna, L = emp, h = hc, a = mean capital share of the two years: the change of total
#   factor productivity of a Cobb-Douglas production function Y = A K^a (L h)^(1-a), the same function
#   as models/economy_growth.toml;
# - regions.csv: the countries of data/countries/regions.csv with rgdpna, rnna, emp, hc and delta in
#   every year 2003-2023 (so that the derived series exist 2004-2023) and a GDP of data/wdi_gdp_2026 and
#   people aged 15-64 of data/un_wpp_2024_ages in every year 2003-2023;
# - printed: the 10th and 90th percentile of the mean TFP growth 2014-2023 over these countries
#   (constants tfp_low and tfp_high of models/economy_growth.toml).
# Derived values are written with 10 significant digits; published values as text unchanged.
import csv, math, os, re, sys, zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal

xlsx, out = sys.argv[1], sys.argv[2]
PACK = 'pwt_11_0'
FIRST, LAST = 1990, 2023
NEEDED_FROM = 2003
M = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'


def sheet_rows(path, name):
    # Rows of one worksheet as lists of text (the workbook's shared strings resolved).
    z = zipfile.ZipFile(path)
    wb = ET.fromstring(z.read('xl/workbook.xml'))
    rels = ET.fromstring(z.read('xl/_rels/workbook.xml.rels'))
    rid = [s.attrib['{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id']
           for s in wb.iter(M + 'sheet') if s.attrib['name'] == name][0]
    target = [r.attrib['Target'] for r in rels if r.attrib['Id'] == rid][0]
    shared = [''.join(t.text or '' for t in si.iter(M + 't'))
              for si in ET.fromstring(z.read('xl/sharedStrings.xml'))]
    for _, el in ET.iterparse(z.open('xl/' + target.lstrip('/').removeprefix('xl/'))):
        if el.tag != M + 'row':
            continue
        row = []
        for c in el.iter(M + 'c'):
            i = 0
            for ch in re.match(r'[A-Z]+', c.attrib['r']).group(0):
                i = i * 26 + ord(ch) - 64
            v = c.find(M + 'v')
            val = '' if v is None else (shared[int(v.text)] if c.attrib.get('t') == 's' else v.text)
            row.extend([''] * (i - 1 - len(row)))
            row.append(val)
        yield row
        el.clear()


rows = sheet_rows(xlsx, 'Data')
header = next(rows)
col = {h: i for i, h in enumerate(header)}
pwt = {}  # (iso, year) -> {column: text}
for r in rows:
    r = r + [''] * (len(header) - len(r))
    if r[col['year']] == '':
        continue
    y = int(float(r[col['year']]))
    if FIRST <= y <= LAST:
        pwt[(r[col['countrycode']], y)] = {c: r[col[c]] for c in ['rgdpna', 'rnna', 'emp', 'hc', 'labsh', 'delta']}

names = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        names[r['id']] = r['name']


def series(path, columns):
    d = {}
    with open(path, encoding='utf-8', newline='') as f:
        for r in csv.DictReader(f):
            if all(r[c] != '' for c in columns):
                d[(r['region'], int(r['year']))] = sum(float(r[c]) for c in columns)
    return d


gdp = series(os.path.join(out, 'wdi_gdp_2026', 'gdp.csv'), ['gdp'])
ages = series(os.path.join(out, 'un_wpp_2024_ages', 'ages.csv'), ['population_15_49', 'population_50_64'])


def text(value, factor=1):
    # Published value times factor, exact decimal text without trailing zeros.
    return format((Decimal(value) * factor).normalize(), 'f')


def g10(x):
    return format(x, '.10g')


def has(iso, y, c):
    return pwt.get((iso, y), {}).get(c, '') != ''


isos = sorted({iso for iso, _ in pwt if iso in names})
kept = [iso for iso in isos
        if all(has(iso, y, c) for y in range(NEEDED_FROM, LAST + 1) for c in ['rgdpna', 'rnna', 'emp', 'hc', 'delta'])
        and all((iso, y) in gdp and (iso, y) in ages for y in range(NEEDED_FROM, LAST + 1))]
with_share = [iso for iso in isos if all(has(iso, y, 'labsh') for y in range(FIRST, LAST + 1))]
median = {}
for y in range(FIRST, LAST + 1):
    v = sorted(1 - float(pwt[(iso, y)]['labsh']) for iso in with_share)
    n = len(v)
    median[y] = v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def share(iso, y):
    return 1 - float(pwt[(iso, y)]['labsh']) if iso in with_share else median[y]


def value(iso, y, c):
    return float(pwt[(iso, y)][c])


ORDER = ['gdp_national', 'capital', 'workers', 'human_capital', 'labour_share', 'depreciation',
         'capital_share', 'capital_output', 'investment_rate', 'human_capital_growth', 'tfp_growth']
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
nrows = 0
means = {}
with open(os.path.join(d, 'pwt.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + ORDER)
    for iso in isos:
        for y in range(FIRST, LAST + 1):
            p = pwt.get((iso, y))
            if p is None or all(p[c] == '' for c in ['rgdpna', 'rnna', 'emp', 'hc', 'delta']):
                continue
            v = {
                'gdp_national': text(p['rgdpna'], 1000000) if p['rgdpna'] else '',
                'capital': text(p['rnna'], 1000000) if p['rnna'] else '',
                'workers': text(p['emp'], 1000000) if p['emp'] else '',
                'human_capital': text(p['hc']) if p['hc'] else '',
                'labour_share': text(p['labsh']) if p['labsh'] else '',
                'depreciation': text(p['delta']) if p['delta'] else '',
            }
            if iso in with_share or iso in kept:
                v['capital_share'] = g10(share(iso, y))
            if p['rgdpna'] and p['rnna']:
                v['capital_output'] = g10(value(iso, y, 'rnna') / value(iso, y, 'rgdpna'))
            q = pwt.get((iso, y - 1))
            if q and p['rnna'] and q['rnna'] and q['rgdpna'] and p['delta']:
                v['investment_rate'] = g10((value(iso, y, 'rnna') - (1 - value(iso, y, 'delta')) * value(iso, y - 1, 'rnna'))
                                           / value(iso, y - 1, 'rgdpna'))
            if q and p['hc'] and q['hc']:
                v['human_capital_growth'] = g10(value(iso, y, 'hc') / value(iso, y - 1, 'hc') - 1)
            if q and 'capital_share' in v and all(p[c] and q[c] for c in ['rgdpna', 'rnna', 'emp', 'hc']):
                a = (share(iso, y) + share(iso, y - 1)) / 2
                r = (math.log(value(iso, y, 'rgdpna') / value(iso, y - 1, 'rgdpna'))
                     - a * math.log(value(iso, y, 'rnna') / value(iso, y - 1, 'rnna'))
                     - (1 - a) * (math.log(value(iso, y, 'emp') / value(iso, y - 1, 'emp'))
                                  + math.log(value(iso, y, 'hc') / value(iso, y - 1, 'hc'))))
                v['tfp_growth'] = g10(math.exp(r) - 1)
                if iso in kept and 2014 <= y <= 2023:
                    means.setdefault(iso, []).append(float(v['tfp_growth']))
            w.writerow([iso, y] + [v.get(c, '') for c in ORDER])
            nrows += 1
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
filled = [iso for iso in kept if iso not in with_share]
print(f'{len(isos)} countries, {nrows} rows, {len(kept)} kept (complete {NEEDED_FROM}-{LAST})')
print(f'left out: {" ".join(i for i in isos if i not in kept)}')
print(f'capital share = median of {len(with_share)} countries for {len(filled)} kept countries: {" ".join(filled)}')
print(f'median capital share 1990 {median[FIRST]:.4f}, 2023 {median[LAST]:.4f}')
m = sorted(sum(v) / len(v) for v in means.values())
pct = lambda p: m[round(p * (len(m) - 1))]
print(f'mean TFP growth 2014-2023 over {len(m)} countries: 10th percentile {pct(0.1):.4f}, '
      f'median {pct(0.5):.4f}, 90th percentile {pct(0.9):.4f}')
