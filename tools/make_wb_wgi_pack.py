# Builds data/wb_wgi_2026/ from the World Bank Worldwide Governance Indicators (WGI, 2025 revision), the six
# governance scores (0-100), licence CC BY 4.0 (World Bank metadata, License_Type), retrieved 2026-12-08 from the
# World Bank API (source 3), one request per score:
#   https://api.worldbank.org/v2/country/all/indicator/GOV_WGI_<XX>.SC?source=3&format=json&per_page=30000&date=1990:2025
#   with <XX> = VA, PV, GE, RQ, RL, CC; sha256 of the downloads (also printed by this tool):
#     GOV_WGI_VA.SC.json  c4206622ebd77b610e00d538700c45ac29b9ed8119584b055366db480dc585bb
#     GOV_WGI_PV.SC.json  06da31b5350bd56571d18d1408495d6eeeacd0cb0db6c50bd4b6023f26d4db3a
#     GOV_WGI_GE.SC.json  f9e44ebafdc221eca7973f7b2b0b040600f34a1041a88c94b716509fe6f92343
#     GOV_WGI_RQ.SC.json  31fbd07a75a43fbf0b18250fe3a668cab05a8dc7348786e11b78a97efa7c11cb
#     GOV_WGI_RL.SC.json  76a81392b1fa06d82e891fd8213878e0801db624a5443f26d2bc7bdf87535ce3
#     GOV_WGI_CC.SC.json  5e95b695c23165eed8c391789c4d21546202955a608862646604b5b961b9d249
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wb_wgi_pack.py <folder with GOV_WGI_<XX>.SC.json> data
#
# Processing:
# - World Bank codes matched to the ids of data/countries/regions.csv; aggregates left out; years 1996-2025
#   (every second year until 2002);
# - one column per score as published, in points from 0 to 100 (100 = best absolute governance): `voice`
#   (voice and accountability), `stability` (political stability and absence of violence), `effectiveness`
#   (government effectiveness), `regulation` (regulatory quality), `rule_of_law`, `corruption` (control of
#   corruption);
# - regions.csv: the countries with a rule-of-law score in every year 2014-2024 (South Sudan from 2010), in the
#   order of
#   data/countries/regions.csv.
import csv, hashlib, json, os, sys

folder, out = sys.argv[1], sys.argv[2]
PACK = 'wb_wgi_2026'
FIRST, LAST = 1996, 2025
NEEDED = range(2014, 2025)
SCORES = [('voice', 'VA'), ('stability', 'PV'), ('effectiveness', 'GE'), ('regulation', 'RQ'),
          ('rule_of_law', 'RL'), ('corruption', 'CC')]

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    countries = [(r['id'], r['name']) for r in csv.DictReader(f)]
names = dict(countries)

values = {}
for column, code in SCORES:
    path = os.path.join(folder, f'GOV_WGI_{code}.SC.json')
    with open(path, 'rb') as f:
        raw = f.read()
    print(f'GOV_WGI_{code}.SC.json', 'sha256', hashlib.sha256(raw).hexdigest())
    _, rows = json.loads(raw)
    values[column] = {(r['countryiso3code'], int(r['date'])): float(r['value']) for r in rows
                      if r['value'] is not None and r['countryiso3code'] in names and FIRST <= int(r['date']) <= LAST}

kept = [iso for iso, _ in countries if all((iso, y) in values['rule_of_law'] for y in NEEDED)]
d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
with open(os.path.join(d, 'governance.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + [c for c, _ in SCORES])
    for iso, _ in countries:
        for y in range(FIRST, LAST + 1):
            row = [values[c].get((iso, y)) for c, _ in SCORES]
            if any(v is not None for v in row):
                w.writerow([iso, y] + ['' if v is None else repr(v) for v in row])
with open(os.path.join(d, 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'name'])
    for iso in kept:
        w.writerow([iso, names[iso]])
print(f'{len(kept)} countries with a rule-of-law score in every year 2014-2024')
