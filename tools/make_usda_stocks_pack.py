# Builds the pack data/usda_grain_stocks_2026/: ending stocks and domestic consumption of cereals by country
# from the USDA Foreign Agricultural Service, Production, Supply and Distribution (PSD Online). USDA content
# is public domain (https://www.usda.gov/about-usda/policies-and-links, read 9 Dec 2026; terms copied in
# LICENSES/LicenseRef-USDA-PublicDomain.txt). Retrieved 2026-12-09 from
#   https://apps.fas.usda.gov/psdonline/downloads/psd_grains_pulses_csv.zip (file dated 10 Nov 2026)
#     sha256 325cdf09f530780b484d36ea7797df603702f90c186cda2ff36c160f8b9ba612
# The download is not kept in the repository.
#
# Usage: python -I tools/make_usda_stocks_pack.py <folder with psd_grains_pulses_csv.zip> data
#
# Processing:
# - the nine cereals of PSD (wheat, milled rice, corn, barley, sorghum, millet, oats, rye, mixed grain) are
#   added up, as FAO's "Cereals - Excluding Beer" with rice as milled rice; attributes "Ending Stocks" and
#   "Domestic Consumption", 1000 t times 1000 = t, exact; market years FIRST..LAST (market year 2023 is
#   2023/24, its ending stocks are those at the end of that season);
# - PSD country names are matched to data/countries/regions.csv, with the list NAMES for other spellings;
#   former states are left out;
# - PSD gives the European Union only as a whole: its values are shared out among the 27 member states in
#   proportion to their mean cereal production 2014-2023 (pack fao_cereals_2025), rounded to whole tonnes;
# - countries of the region set fao_food_balances_2026 that PSD does not list get 0 (no stocks known), also in
#   the years after PSD stopped listing them (Barbados after 2022); years before PSD lists a country are left
#   out (United Kingdom before 2016, apart from the EU until then).
import csv, io, os, sys, zipfile
from decimal import Decimal, ROUND_HALF_EVEN

folder, out = sys.argv[1], sys.argv[2]
FIRST, LAST = 2010, 2024
CEREALS = {'Wheat', 'Rice, Milled', 'Corn', 'Barley', 'Sorghum', 'Millet', 'Oats', 'Rye', 'Mixed Grain'}
ATTRIBUTES = {'Ending Stocks': 'stocks', 'Domestic Consumption': 'consumption'}
NAMES = {
    'Bolivia': 'BOL', 'Burma': 'MMR', 'Brunei': 'BRN', 'Congo (Brazzaville)': 'COG', 'Congo (Kinshasa)': 'COD',
    'Gambia, The': 'GMB', 'Hong Kong': 'HKG', 'Iran': 'IRN', "Cote d'Ivoire": 'CIV', 'Korea, North': 'PRK',
    'Korea, South': 'KOR', 'Laos': 'LAO', 'Moldova': 'MDA', 'Reunion': 'REU', 'Russia': 'RUS', 'Syria': 'SYR',
    'Turkey': 'TUR', 'Taiwan': 'TWN', 'Tanzania': 'TZA', 'United States': 'USA', 'Venezuela': 'VEN',
    'Vietnam': 'VNM', 'Macau': 'MAC',
}
FORMER = {'Former Czechoslovakia', 'EU-15', 'Czech Republic', 'Serbia and Montenegro', 'Union of Soviet Socialist Repu',
          'Yemen (Sanaa)', 'Yemen (Aden)', 'Former Yugoslavia', 'Yugoslavia (>05/92)'}
EU = ['AUT', 'BEL', 'BGR', 'HRV', 'CYP', 'CZE', 'DNK', 'EST', 'FIN', 'FRA', 'DEU', 'GRC', 'HUN', 'IRL', 'ITA', 'LVA',
      'LTU', 'LUX', 'MLT', 'NLD', 'POL', 'PRT', 'ROU', 'SVK', 'SVN', 'ESP', 'SWE']


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


def read_csv(path):
    with open(path, encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))


countries = {r['id']: r['name'] for r in read_csv(os.path.join(out, 'countries', 'regions.csv'))}
by_name = {name.lower(): cid for cid, name in countries.items()}
balance_set = [r['id'] for r in read_csv(os.path.join(out, 'fao_food_balances_2026', 'regions.csv'))]

values = {}  # (country or 'EU', series, year) -> Decimal
unknown = set()
with zipfile.ZipFile(os.path.join(folder, 'psd_grains_pulses_csv.zip')) as z, \
        z.open('psd_grains_pulses.csv') as raw:
    for r in csv.DictReader(io.TextIOWrapper(raw, encoding='utf-8', newline='')):
        if r['Commodity_Description'] not in CEREALS or r['Attribute_Description'] not in ATTRIBUTES:
            continue
        year = int(r['Market_Year'])
        if not FIRST <= year <= LAST:
            continue
        if r['Unit_Description'] != '(1000 MT)':
            raise SystemExit(f'unexpected unit {r["Unit_Description"]!r}')
        name = r['Country_Name']
        if name == 'European Union':
            cid = 'EU'
        elif name in NAMES:
            cid = NAMES[name]
        elif name.lower() in by_name:
            cid = by_name[name.lower()]
        else:
            if name not in FORMER:
                unknown.add(name)
            continue
        key = (cid, ATTRIBUTES[r['Attribute_Description']], year)
        values[key] = values.get(key, Decimal(0)) + Decimal(r['Value']) * 1000
if unknown:
    raise SystemExit('PSD names without a country: ' + ', '.join(sorted(unknown)))

# Share of every EU member state: mean cereal production 2014-2023 (FAOSTAT pack of this repository).
production = {}
for r in read_csv(os.path.join(out, 'fao_cereals_2025', 'cereals.csv')):
    if r['region'] in EU and 2014 <= int(r['year']) <= 2023 and r['production']:
        production[r['region']] = production.get(r['region'], Decimal(0)) + Decimal(r['production'])
missing = [c for c in EU if c not in production]
if missing:
    raise SystemExit('no FAO production for ' + ', '.join(missing))
eu_total = sum(production.values())
for (cid, series, year), value in list(values.items()):
    if cid != 'EU':
        continue
    del values[(cid, series, year)]
    for member in EU:
        if (member, series, year) in values:
            raise SystemExit(f'{member} listed by PSD and as part of the EU')
        share = value * production[member] / eu_total
        values[(member, series, year)] = share.quantize(Decimal(1), rounding=ROUND_HALF_EVEN)

listed = {c for c, _, _ in values}
for cid in balance_set:
    if cid not in listed:
        for series in ATTRIBUTES.values():
            for year in range(FIRST, LAST + 1):
                values[(cid, series, year)] = Decimal(0)

rows = []
gaps = set()
for cid in sorted({c for c, _, _ in values}):
    for year in range(FIRST, LAST + 1):
        s, u = values.get((cid, 'stocks', year)), values.get((cid, 'consumption', year))
        if s is None and u is None and cid in balance_set and any(y < year for c, _, y in values if c == cid):
            # PSD stopped listing the country: no stocks known any more, as for countries never listed.
            s = u = Decimal(0)
            gaps.add(cid)
        elif s is None or u is None:
            continue
        rows.append([cid, year, plain(s), plain(u)])

path = os.path.join(out, 'usda_grain_stocks_2026')
os.makedirs(path, exist_ok=True)
with open(os.path.join(path, 'stocks.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'stocks', 'consumption'])
    w.writerows(rows)
print('balance-set countries with 0 after PSD stopped listing them:', ', '.join(sorted(gaps)))
print(f'{len(listed)} countries from PSD, {len(set(balance_set) - listed)} of the balance set without PSD values (0): '
      + ', '.join(sorted(set(balance_set) - listed)))
for year in (2014, 2023):
    world = sum(v for (c, s, y), v in values.items() if s == 'stocks' and y == year)
    use = sum(v for (c, s, y), v in values.items() if s == 'consumption' and y == year)
    print(f'{year}: stocks {world / 1000000:.1f} Mt, consumption {use / 1000000:.1f} Mt, ratio {world / use:.3f}')
