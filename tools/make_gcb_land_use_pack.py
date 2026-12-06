# Builds the pack data/gcb_land_use_2026/: CO2 from land-use change (deforestation minus regrowth) per
# country from the Global Carbon Budget 2026, licence CC BY 4.0 (ICOS data licence), retrieved 2026-12-06
# from the ICOS Carbon Portal, https://doi.org/10.18160/GCP-2026
# (data object https://meta.icos-cp.eu/objects/1jHI9TNm3Q9mNDtY2Ux5nneP):
#   National_LandUseChange_Carbon_Emissions_2026_v0.1.xlsx
#     sha256 d631c8f53366dd0f66343b58d94c799e778f2f13bdc1f01719e8e023959ed5d1 (the same as stated by ICOS)
# The download is not kept in the repository.
#
# Usage: python -I tools/make_gcb_land_use_pack.py <folder with the download> data [region sets ...]
#   region sets: regions.csv files or scenario files with `ids = [...]`; prints what each set leaves out
#
# Processing:
# - the workbook has one sheet per bookkeeping model (BLUE, OSCAR, LUCE), each in million tonnes of
#   carbon per year; every sheet becomes one series, converted to tonnes of CO2 by multiplying by 3.664
#   (the factor the file gives) and by 1 000 000, exact decimals; years FIRST..LAST. The Global Carbon
#   Budget's land-use estimate is the mean of these models; the model file takes the mean itself
#   (models/co2_land_use.toml), so the pack keeps the published numbers. The workbook is read with the
#   standard library (an xlsx file is a zip of XML files), no extra package;
# - GCB country names are matched to the names of data/countries/regions.csv with the spellings in
#   NAMES below; DISPUTED, OTHER, Global and EU27 match no country and are left out (printed as a check);
# - ZERO: territories of the climate region sets (data/gcb_co2_2026/regions.csv) that the source does not
#   list; they have no land-use data of their own and almost no land, so they are written as 0 in every
#   year and series (named in pack.toml and README.md). Without them the climate model could not learn a
#   value for every country of its set (the engine never fills in a missing value);
# - regions.csv: every country with a value of all three models in every year FIRST..LAST.
import csv, os, re, sys, zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal

folder, out = sys.argv[1], sys.argv[2]
XLSX = 'National_LandUseChange_Carbon_Emissions_2026_v0.1.xlsx'
SHEETS = [('BLUE', 'blue'), ('OSCAR', 'oscar'), ('LUCE', 'luce')]
FIRST, LAST = 1950, 2025
CO2_PER_C = Decimal('3.664')
PACK = 'gcb_land_use_2026'

# GCB spelling -> name in data/countries/regions.csv (KeyError below: a new name, add it here)
NAMES = {
    'Bonaire, Saint Eustatius and Saba': 'Bonaire, Sint Eustatius and Saba',
    'Cape Verde': 'Cabo Verde',
    'North Korea': "Dem. People's Republic of Korea",
    'Faeroe Islands': 'Faroe Islands',
    'Micronesia (Federated States of)': 'Micronesia (Fed. States of)',
    'Hong Kong': 'China, Hong Kong SAR',
    'Iran': 'Iran (Islamic Republic of)',
    'Kosovo': 'Kosovo (under UNSC res. 1244)',
    'Laos': "Lao People's Democratic Republic",
    'Macao': 'China, Macao SAR',
    'Bolivia': 'Bolivia (Plurinational State of)',
    'South Korea': 'Republic of Korea',
    'Moldova': 'Republic of Moldova',
    'Russia': 'Russian Federation',
    'Syria': 'Syrian Arab Republic',
    'Taiwan': 'China, Taiwan Province of China',
    'Tanzania': 'United Republic of Tanzania',
    'USA': 'United States of America',
    'Venezuela': 'Venezuela (Bolivarian Republic of)',
    'Vatican City': 'Holy See',
}
NOT_COUNTRIES = {'DISPUTED', 'OTHER', 'Global', 'EU27'}
ZERO = ['ABW', 'BMU', 'HKG', 'MAC']  # Aruba, Bermuda, Hong Kong, Macao: not in the source

countries, by_name = {}, {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']
        by_name[r['name']] = r['id']


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


M = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
R = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}'
book = zipfile.ZipFile(os.path.join(folder, XLSX))
shared = [''.join(t.text or '' for t in si.iter(M + 't')) for si in ET.fromstring(book.read('xl/sharedStrings.xml'))]
targets = {r.get('Id'): r.get('Target') for r in ET.fromstring(book.read('xl/_rels/workbook.xml.rels'))}
sheet_files = {s.get('name'): targets[s.get(R + 'id')]
               for s in ET.fromstring(book.read('xl/workbook.xml')).find(M + 'sheets')}


def read_sheet(name):
    rows = {}
    for row in ET.fromstring(book.read('xl/' + sheet_files[name].replace('/xl/', ''))).iter(M + 'row'):
        cells = {}
        for c in row.findall(M + 'c'):
            v = c.find(M + 'v')
            if v is not None:
                cells[re.match(r'[A-Z]+', c.get('r')).group(0)] = shared[int(v.text)] if c.get('t') == 's' else v.text
        rows[int(row.get('r'))] = cells
    return rows


values = {}  # series -> (id, year) -> text in tCO2/year
checks = {}  # series -> {name: {year: Decimal in MtC}} for the columns that are no country
for sheet, series in SHEETS:
    rows = read_sheet(sheet)
    assert rows[2]['A'].startswith('All values in million tonnes of carbon per year'), rows[2]
    assert rows[8]['A'] == 'unit: Tg C/year', rows[8]
    column_of, other = {}, {}
    for col, name in rows[8].items():
        if col == 'A':
            continue
        if name in NOT_COUNTRIES:
            other[name] = col
            continue
        column_of[by_name[NAMES.get(name, name)]] = col
    values[series], checks[series] = {}, {n: {} for n in other}
    for cells in rows.values():
        year = cells.get('A', '')
        if not year.isdigit() or not FIRST <= int(year) <= LAST:
            continue
        for cid, col in column_of.items():
            if cells.get(col, '') != '':
                values[series][(cid, int(year))] = plain(Decimal(cells[col]) * CO2_PER_C * 1000000)
        for n, col in other.items():
            if cells.get(col, '') != '':
                checks[series][n][int(year)] = Decimal(cells[col])

source_ids = sorted({cid for v in values.values() for cid, _ in v})
for cid in ZERO:
    assert cid not in source_ids, cid  # now in the source: take it out of ZERO
    for _, s in SHEETS:
        for y in range(FIRST, LAST + 1):
            values[s][(cid, y)] = '0'
ids = sorted({cid for v in values.values() for cid, _ in v})
complete = [cid for cid in ids
            if all((cid, y) in values[s] for _, s in SHEETS for y in range(FIRST, LAST + 1))]


def write(file, header, rows):
    os.makedirs(os.path.join(out, PACK), exist_ok=True)
    with open(os.path.join(out, PACK, file), 'w', encoding='utf-8', newline='\n') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(header)
        w.writerows(rows)


keys = sorted({k for v in values.values() for k in v})
write('land_use.csv', ['region', 'year'] + [s for _, s in SHEETS],
      [[cid, year] + [values[s].get((cid, year), '') for _, s in SHEETS] for cid, year in keys])
write('regions.csv', ['id', 'name'], [[cid, countries[cid]] for cid in complete])
print(f'{len(ids)} countries, {len(keys)} rows, complete in {FIRST}-{LAST}: {len(complete)}')

# Checks, GtCO2 per year: the countries against the sheet's own Global column, and what the climate
# region sets leave out (Global minus the set, mean of the three models, 2020-2024: the constant
# land_use_rest of models/co2_land_use.toml).
for _, s in SHEETS:
    years = range(2015, 2025)
    countries_sum = sum(Decimal(values[s][(c, y)]) for c in ids for y in years) / 10 / 10**9
    glob = sum(checks[s]['Global'][y] for y in years) / 10 * CO2_PER_C / 1000
    rest = sum(checks[s][n].get(y, 0) for n in ('DISPUTED', 'OTHER') for y in years) / 10 * CO2_PER_C / 1000
    print(f'{s}: countries {countries_sum:.3f}, DISPUTED+OTHER {rest:.3f}, Global {glob:.3f} (2015-2024)')
for extra in sys.argv[3:]:
    with open(extra, encoding='utf-8', newline='') as f:
        set_ids = [r['id'] for r in csv.DictReader(f)] if extra.endswith('.csv') else []
    if not set_ids:  # a scenario file with ids = [...]
        set_ids = re.findall(r'"([A-Z]{3})"', open(extra, encoding='utf-8').read().split('ids = [', 1)[1].split(']')[0])
    years = range(2020, 2025)
    glob = sum(checks[s]['Global'][y] * CO2_PER_C * 1000000 for _, s in SHEETS for y in years) / 15
    in_set = sum(Decimal(values[s][(c, y)]) for _, s in SHEETS for c in set_ids for y in years) / 15
    print(f'{extra}: {len(set_ids)} countries, set {in_set / 10**9:.4f}, Global {glob / 10**9:.4f}, '
          f'rest {plain(glob - in_set)} tCO2/year (2020-2024)')
