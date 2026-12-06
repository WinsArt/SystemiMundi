# Builds the pack data/cckp_cmip6_2026/: how precipitation, temperature and drought (SPEI-12) of every
# country change per degree of global warming, from the CMIP6 country averages of the World Bank Climate Change Knowledge
# Portal (CCKP, https://climateknowledgeportal.worldbank.org), licence CC BY 4.0 with the World Bank's
# Terms of Use for Datasets (read 2026-12-06 under "Download Data", tab "Terms of Use"), retrieved
# 2026-12-06 from the CCKP API, one file per period (ensemble median of the CMIP6 models, 0.25 degree
# grid averaged over the land of the country), e.g.
#   https://cckpapi.worldbank.org/cckp/v1/cmip6-x0.25_climatology_pr,tas_climatology_annual_1995-2014_median_historical_ensemble_all_mean/all_countries?_format=json
# The downloads are not kept in the repository (12 kB each).
#
# Usage: python -I tools/make_cckp_pack.py <folder with the eight json files> data
#   files: 1995-2014_median_historical.json, 2040-2059_median_ssp245.json,
#          2080-2099_median_ssp245.json, 2080-2099_median_ssp585.json (pr and tas, as above), and the same
#          four with the prefix spei12_ (variable spei12 instead of pr,tas: the standardized precipitation
#          evapotranspiration index over 12 months, annual mean)
#
# Processing:
# - climatology.csv: the source values as they are (precipitation mm/year, temperature degC), one row per
#   country and period, for readers; the engine does not read it;
# - pattern scaling: change from 1995-2014 to 2040-2059 under SSP2-4.5, divided by the global warming
#   between the two periods, GLOBAL_WARMING = 2.0 - 0.85 = 1.15 K (IPCC AR6 WG1: SSP2-4.5 2041-2060
#   2.0 degC over 1850-1900, Table SPM.1; 1995-2014 0.85 degC over 1850-1900, Cross-Chapter Box 2.3):
#     pr_per_k  = (pr(2040-2059) / pr(1995-2014) - 1) / GLOBAL_WARMING     share per K of global warming
#     tas_per_k = (tas(2040-2059) - tas(1995-2014)) / GLOBAL_WARMING        K of the country per K
#     spei_start = spei12(1995-2014)                                          mean SPEI-12 of the reference period
#     spei_per_k = (spei12(2040-2059) - spei12(1995-2014)) / GLOBAL_WARMING   change of the mean per K
#   The two later periods are only printed, to show how far the pattern holds;
# - the values are a property of the climate models, not of a year; they are written for the year 2014
#   (the end of the reference period), so a scenario learns them with `method = "last"` and
#   `until = 2014`;
# - only countries of data/countries/regions.csv (CCKP also has territories and sub-national units) with
#   all values (a few territories have no SPEI-12).
import csv, json, os, sys

folder, out = sys.argv[1], sys.argv[2]
PACK = 'cckp_cmip6_2026'
YEAR = 2014
GLOBAL_WARMING = 1.15
PERIODS = [('1995-2014_median_historical', '1995-2014', 'historical'),
           ('2040-2059_median_ssp245', '2040-2059', 'ssp245'),
           ('2080-2099_median_ssp245', '2080-2099', 'ssp245'),
           ('2080-2099_median_ssp585', '2080-2099', 'ssp585')]
CHECK = {('2080-2099', 'ssp245'): 2.7 - 0.85, ('2080-2099', 'ssp585'): 4.4 - 0.85}  # AR6 Table SPM.1

countries = {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']

data = {}  # (period, scenario) -> {'pr': {id: value}, 'tas': {id: value}}
for name, period, scenario in PERIODS:
    with open(os.path.join(folder, name + '.json'), encoding='utf-8') as f:
        d = json.load(f)
    assert d['metadata']['status'] == 'success', name
    values = {}
    for var in ('pr', 'tas'):
        values[var] = {}
        for cid, by_month in d['data'][var].items():
            assert len(by_month) == 1, (name, cid)
            values[var][cid] = float(list(by_month.values())[0])
    with open(os.path.join(folder, 'spei12_' + name + '.json'), encoding='utf-8') as f:
        d = json.load(f)
    assert d['metadata']['status'] == 'success', name
    values['spei12'] = {}
    for cid, by_month in d['data'].items():
        if by_month and list(by_month.values())[0] is not None:
            assert len(by_month) == 1, (name, cid)
            values['spei12'][cid] = float(list(by_month.values())[0])
    data[(period, scenario)] = values

hist, mid = data[('1995-2014', 'historical')], data[('2040-2059', 'ssp245')]
ids = sorted(c for c in hist['pr'] if c in countries and all(c in v[var] for v in data.values() for var in v))
left_out = sorted(c for c in hist['pr'] if c not in countries)


def num(x):
    # Shortest text that reads back as the same number (as the engine reads it).
    return repr(x)


os.makedirs(os.path.join(out, PACK), exist_ok=True)
with open(os.path.join(out, PACK, 'climatology.csv'), 'w', encoding='utf-8', newline='\n') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'period', 'scenario', 'pr', 'tas', 'spei12'])
    for cid in ids:
        for (period, scenario), v in data.items():
            w.writerow([cid, period, scenario, num(v['pr'][cid]), num(v['tas'][cid]), num(v['spei12'][cid])])
with open(os.path.join(out, PACK, 'pattern.csv'), 'w', encoding='utf-8', newline='\n') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'pr_per_k', 'tas_per_k', 'spei_start', 'spei_per_k'])
    for cid in ids:
        pr = (mid['pr'][cid] / hist['pr'][cid] - 1) / GLOBAL_WARMING
        tas = (mid['tas'][cid] - hist['tas'][cid]) / GLOBAL_WARMING
        spei = (mid['spei12'][cid] - hist['spei12'][cid]) / GLOBAL_WARMING
        w.writerow([cid, YEAR, num(pr), num(tas), num(hist['spei12'][cid]), num(spei)])
with open(os.path.join(out, PACK, 'regions.csv'), 'w', encoding='utf-8', newline='\n') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for cid in ids:
        w.writerow([cid, countries[cid]])
print(f'{len(ids)} countries; left out (no country of data/countries): {len(left_out)}')
# How far the pattern holds: the same per-degree change from the later periods (median over countries).
for key, warming in CHECK.items():
    later = data[key]
    diffs = sorted(abs((later['pr'][c] / hist['pr'][c] - 1) / warming - (mid['pr'][c] / hist['pr'][c] - 1) / GLOBAL_WARMING)
                   for c in ids)
    print(f'{key}: median difference of pr_per_k against 2040-2059 {diffs[len(diffs) // 2]:.4f} per K')
    diffs = sorted(abs((later['spei12'][c] - hist['spei12'][c]) / warming - (mid['spei12'][c] - hist['spei12'][c]) / GLOBAL_WARMING)
                   for c in ids)
    print(f'{key}: median difference of spei_per_k against 2040-2059 {diffs[len(diffs) // 2]:.4f} per K')
