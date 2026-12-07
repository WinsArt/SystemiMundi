# Builds data/imf_weo_fiscal_2026/ from the IMF World Economic Outlook database, October 2026 (dataflow
# IMF.RES:WEO), general government fiscal indicators. Terms: IMF "Copyright and Usage", section "The Use of
# IMF Data" (read 7 Dec 2026): data may be downloaded, adapted and redistributed with attribution; commercial
# reuse needs the IMF's permission, so the pack is for the profile `open` only. Retrieved 2026-12-07 with
# one request to the IMF data API (SDMX 2.1, CSV):
#   https://api.imf.org/external/sdmx/2.1/data/IMF.RES,WEO/.GGXWDG_NGDP+GGXONLB_NGDP+GGXCNL_NGDP+GGR_NGDP+GGX_NGDP+NGDP_RPCH+NGDP+NGDP_D+NGDPD.A?startPeriod=2000
#   (header Accept: application/vnd.sdmx.data+csv;version=1.0.0)
#   weo.csv  sha256 dda6f768736e33e4eaf61291d951bf4d433d87f3dc95ee4def6c606e6535f0c3
# The download is not kept in the repository.
#
# Usage: python -I tools/make_imf_weo_pack.py <path of weo.csv> data
#
# Processing (docs/formulas/finance.md):
# - IMF country codes are ISO 3166 alpha-3 codes; matched to the ids of data/countries/regions.csv;
#   groups of countries left out; years 2000-2025 (2025 is partly an estimate of the IMF);
# - published, % of GDP: `debt` (gross debt, GGXWDG_NGDP), `primary_balance` (GGXONLB_NGDP), `balance`
#   (net lending/borrowing, GGXCNL_NGDP), `revenue` (GGR_NGDP), `spending` (GGX_NGDP); `real_growth`
#   (% a year, NGDP_RPCH);
# - derived: `interest` = primary_balance - balance (net interest paid, % of GDP);
#   `debt_share` = debt / 100; `primary_share` = primary_balance / 100 (share of GDP per year);
#   `effective_rate` (per year) = (b_t + p_t)(1 + g_t) / b_(t-1) - 1 with b the debt share, p the primary
#   share and g the real growth as a share: the real yearly growth of the debt that the primary balance does
#   not explain. It contains the real interest and all other changes of the debt (exchange rates, debts
#   taken over, arrears: the "stock-flow adjustment").
# - regions.csv: the countries of the growth model (pack pwt_11_0) with debt above 0 and a primary balance
#   and real growth in every year 2003-2024 (so `effective_rate` exists 2004-2024: the years the scenario and
#   the backtest learn from), in the order of data/countries/regions.csv.
import csv, os, sys

csv_path, out = sys.argv[1], sys.argv[2]
PACK = 'imf_weo_fiscal_2026'
FIRST, LAST = 2000, 2025
NEEDED = range(2003, 2025)
PUBLISHED = [('debt', 'GGXWDG_NGDP'), ('primary_balance', 'GGXONLB_NGDP'), ('balance', 'GGXCNL_NGDP'),
             ('revenue', 'GGR_NGDP'), ('spending', 'GGX_NGDP'), ('real_growth', 'NGDP_RPCH')]

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)
with open(os.path.join(out, 'pwt_11_0', 'regions.csv'), encoding='utf-8', newline='') as f:
    growth_model = {r['id'] for r in csv.DictReader(f)}

text = {}  # (indicator, iso, year) -> published text
with open(csv_path, encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        if r['COUNTRY'] in names and r['OBS_VALUE'] != '' and FIRST <= int(r['TIME_PERIOD']) <= LAST:
            float(r['OBS_VALUE'])  # must be a number
            text[(r['INDICATOR'], r['COUNTRY'], int(r['TIME_PERIOD']))] = r['OBS_VALUE']


def value(code, iso, y):
    t = text.get((code, iso, y))
    return None if t is None else float(t)


def effective_rate(iso, y):
    b0, b, p, g = (value('GGXWDG_NGDP', iso, y - 1), value('GGXWDG_NGDP', iso, y),
                   value('GGXONLB_NGDP', iso, y), value('NGDP_RPCH', iso, y))
    if None in (b0, b, p, g) or b0 <= 0:
        return None
    return (b / 100 + p / 100) * (1 + g / 100) / (b0 / 100) - 1


def complete(iso):
    return all(value('GGXWDG_NGDP', iso, y) is not None and value('GGXWDG_NGDP', iso, y) > 0
               and value('GGXONLB_NGDP', iso, y) is not None and value('NGDP_RPCH', iso, y) is not None
               for y in NEEDED)


kept = [iso for iso, _ in countries if iso in growth_model and complete(iso)]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
nrows = 0
with open(os.path.join(d, 'fiscal.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + [n for n, _ in PUBLISHED] + ['interest', 'debt_share', 'primary_share', 'effective_rate'])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            row = [text.get((code, iso, y), '') for _, code in PUBLISHED]
            if not any(row):
                continue
            p, n = value('GGXONLB_NGDP', iso, y), value('GGXCNL_NGDP', iso, y)
            b = value('GGXWDG_NGDP', iso, y)
            rate = effective_rate(iso, y)
            row += [repr(p - n) if None not in (p, n) else '',
                    repr(b / 100) if b is not None else '',
                    repr(p / 100) if p is not None else '',
                    repr(rate) if rate is not None else '']
            w.writerow([iso, y] + row)
            nrows += 1
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
left_out = sorted(growth_model - set(kept))
print(f'{nrows} rows, {len(kept)} countries; of the growth model left out: {" ".join(left_out)}')
