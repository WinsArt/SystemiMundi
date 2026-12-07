# Builds data/unhcr_displacement_2026/ from
#  - the UNHCR Refugee Population Statistics Database, licence CC BY 4.0 (UNHCR "Terms of use for datasets",
#    https://www.unhcr.org/what-we-do/data-and-publications/data-and-statistics/terms-use-datasets, read
#    6 Dec 2026), retrieved 2026-12-06 from
#      https://api.unhcr.org/population/v1/population/?limit=20000&yearFrom=1990&yearTo=2025&coo_all=true&cf_type=ISO
#        unhcr_coo.json  sha256 1acc1ca15f33d471f0aceb5bde53fab03f9b47240abced63222caebd56c5ffd8
#      https://api.unhcr.org/population/v1/population/?limit=20000&yearFrom=1990&yearTo=2025&coa_all=true&cf_type=ISO
#        unhcr_coa.json  sha256 37efb3782b8d43269ed3e044d5763d51647860caff228a6931a90c24a5cced63
#  - the World Bank World Development Indicators VC.BTL.DETH "Battle-related deaths (number of people)"
#    (source: UCDP Battle-Related Deaths Dataset, Uppsala University), licence CC BY 4.0 (World Bank metadata,
#    License_Type), retrieved 2026-12-06 from
#      https://api.worldbank.org/v2/en/indicator/VC.BTL.DETH?downloadformat=csv
#        VC.BTL.DETH.zip  sha256 d4e179e0f4dea5dea1fb330df4d9dfcd03b717b10d80114923f5964f57f02a13
# Only UNHCR's own figures are used: refugees, asylum-seekers and returned refugees (not the IDMC or UNRWA
# figures, which come from third parties). The downloads are not kept in the repository.
#
# Usage: python -I tools/make_unhcr_pack.py <folder with the three downloads> data
#
# Processing:
# - countries matched by ISO alpha-3 code to the ids of data/countries/regions.csv, years 1990-2024
#   (complete years; the API also gives 2025), values as published: by country of origin `refugees_origin`,
#   `asylum_origin`, `returned`; by country of asylum `refugees_hosted`, `asylum_hosted`; battle-related
#   deaths `battle_deaths` (1989-2024, UCDP: only countries and years with a conflict are listed);
# - `displaced_abroad` = refugees + asylum-seekers from the country, `hosted` = refugees + asylum-seekers in
#   the country, for every country of data/countries/regions.csv and every year 1990-2024 (0 if not listed);
# - written only in 2024, for every country:
#   `war` 1 if UCDP counts at least 1000 battle-related deaths in the country in one of the years 2015-2024
#   (UCDP's line for a war), else 0; `battle_deaths_mean` the mean of 2015-2024 (0 if not listed);
#   `new_flight`: the people who flee the country in an average year of 2015-2024, given the world return
#   rate r (printed; constant of models/conflict_displacement.toml):
#     mean over 2015-2024 of (displaced_abroad_t - displaced_abroad_t-1 + r x displaced_abroad_t-1),
#     at least 0;
#   r = sum of the returned refugees 2015-2024 / sum of the people displaced abroad a year before.
import csv, hashlib, json, os, sys, zipfile

folder, out = sys.argv[1], sys.argv[2]
PACK = 'unhcr_displacement_2026'
FIRST, LAST = 1990, 2024
YEARS = range(2015, 2025)

for f in sorted(os.listdir(folder)):
    print(f, hashlib.sha256(open(os.path.join(folder, f), 'rb').read()).hexdigest())

with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    regions = [r['id'] for r in csv.DictReader(f)]
known = set(regions)


def unhcr(file, key):
    d = {}
    with open(os.path.join(folder, file), encoding='utf-8') as f:
        for it in json.load(f)['items']:
            if it[key] in known and FIRST <= it['year'] <= LAST:
                d[(it[key], it['year'])] = it
    return d


def text(item, column):
    # Published counts; '-' or '0' as text where nothing is reported.
    v = item.get(column, '') if item else ''
    return str(v) if v not in ('', '-', None) else ''


def number(item, column):
    t = text(item, column)
    return float(t) if t else 0.0


origin, asylum = unhcr('unhcr_coo.json', 'coo_iso'), unhcr('unhcr_coa.json', 'coa_iso')
z = zipfile.ZipFile(os.path.join(folder, 'VC.BTL.DETH.zip'))
name = [n for n in z.namelist() if n.startswith('API_')][0]
rows = list(csv.reader(z.read(name).decode('utf-8-sig').splitlines()[4:]))
year_col = {int(h): i for i, h in enumerate(rows[0]) if h.isdigit()}
deaths = {}
for r in rows[1:]:
    if r[1] in known:
        for y, i in year_col.items():
            if 1989 <= y <= LAST and i < len(r) and r[i] != '':
                deaths[(r[1], y)] = r[i]


def abroad(iso, y):
    o = origin.get((iso, y))
    return number(o, 'refugees') + number(o, 'asylum_seekers')


returned = sum(number(origin.get((iso, y)), 'returned_refugees') for iso in regions for y in YEARS)
before = sum(abroad(iso, y - 1) for iso in regions for y in YEARS)
r = returned / before
print(f'world return rate 2015-2024: {r:.6f} ({returned / 1e6:.2f} million returned / {before / 1e6:.1f} million-years abroad)')

new_flight, war, mean_deaths = {}, {}, {}
for iso in regions:
    flows = [abroad(iso, y) - abroad(iso, y - 1) + r * abroad(iso, y - 1) for y in YEARS]
    new_flight[iso] = max(0.0, sum(flows) / len(flows))
    ds = [float(deaths.get((iso, y), '0')) for y in YEARS]
    war[iso] = 1 if max(ds) >= 1000 else 0
    mean_deaths[iso] = sum(ds) / len(ds)

d = os.path.join(out, PACK)
os.makedirs(d, exist_ok=True)
COLUMNS = ['refugees_origin', 'asylum_origin', 'returned', 'refugees_hosted', 'asylum_hosted', 'battle_deaths',
           'displaced_abroad', 'hosted', 'war', 'battle_deaths_mean', 'new_flight']
nrows = 0
with open(os.path.join(d, 'displacement.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year'] + COLUMNS)
    for iso in regions:
        for y in range(1989, LAST + 1):
            o, a = origin.get((iso, y)), asylum.get((iso, y))
            row = [text(o, 'refugees'), text(o, 'asylum_seekers'), text(o, 'returned_refugees'),
                   text(a, 'refugees'), text(a, 'asylum_seekers'), deaths.get((iso, y), '')]
            if y >= FIRST:
                row += [repr(abroad(iso, y)), repr(number(a, 'refugees') + number(a, 'asylum_seekers'))]
            else:
                row += ['', '']
            if y == LAST:
                row += [str(war[iso]), repr(mean_deaths[iso]), repr(new_flight[iso])]
            else:
                row += ['', '', '']
            if any(row):
                w.writerow([iso, y] + row)
                nrows += 1
print(f'{len(regions)} countries, {nrows} rows')
total = lambda f: sum(f(iso) for iso in regions)
print(f'2024: {total(lambda i: abroad(i, LAST)) / 1e6:.2f} million displaced abroad, '
      f'{total(lambda i: number(asylum.get((i, LAST)), "refugees") + number(asylum.get((i, LAST)), "asylum_seekers")) / 1e6:.2f} million hosted; '
      f'new flight {total(lambda i: new_flight[i]) / 1e6:.2f} million a year, from countries with a war '
      f'{total(lambda i: new_flight[i] * war[i]) / 1e6:.2f} million; {sum(war.values())} countries with a war 2015-2024')
for iso in sorted(regions, key=lambda i: -new_flight[i])[:12]:
    print(iso, round(new_flight[iso]), war[iso], round(mean_deaths[iso]), round(abroad(iso, LAST)))
