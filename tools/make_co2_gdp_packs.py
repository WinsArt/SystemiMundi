# Builds two packs for the first climate model (docs/climate_co2.md):
#
# data/gcb_co2_2026/  CO2 emissions per country from the Global Carbon Budget 2026, licence CC BY 4.0
#   (ICOS data licence), retrieved 2026-12-06 from the ICOS Carbon Portal,
#   https://doi.org/10.18160/GCP-2026 (data object https://meta.icos-cp.eu/objects/Zwy3Vk45XdhwcM2gGmo2QuPw):
#     National_Fossil_Carbon_Emissions_2026_v0.1.xlsx
#       sha256 670cb7564e395dd87070cda01a6a3642e3f0adf222bed98b1978a50a4741bc79 (as stated by ICOS)
# data/wdi_gdp_2026/  GDP per country, World Bank World Development Indicators NY.GDP.MKTP.PP.KD, licence
#   CC BY 4.0, retrieved 2026-12-06 from https://api.worldbank.org/v2/en/indicator/NY.GDP.MKTP.PP.KD?downloadformat=csv
#     NY.GDP.MKTP.PP.KD.zip  sha256 ee36328e49211bc4c946d419568940e574dc056689b33b524b0b4e3321b99ab6
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_co2_gdp_packs.py <folder with both downloads> data
#
# Processing:
# - CO2: sheet "Territorial Emissions" (fossil fuels and cement, without bunker fuels), million tonnes of
#   carbon per year, converted to tonnes of CO2 by multiplying by 3.664 (the factor the file gives) and by
#   1 000 000, exact decimals; years FIRST_CO2..LAST_CO2. The workbook is read with the standard library
#   (an xlsx file is a zip of XML files), no extra package;
# - GCB country names are matched to the names of data/countries/regions.csv, with the spellings in
#   NAMES below; regions (OECD, Africa, ...), bunker fuels, the statistical difference and the world
#   total match no country and are left out;
# - GDP: World Bank codes are matched to the ids of data/countries/regions.csv (ISO 3166 alpha-3);
#   aggregates are left out; values as published (text of the source file, no rounding); years
#   FIRST_GDP..LAST_GDP;
# - gcb_co2_2026/regions.csv (the region set of the climate model) lists the countries with CO2 above 0
#   and GDP above 0 in every year FIRST_GDP..LAST_GDP.
import csv, io, os, re, sys, zipfile
import xml.etree.ElementTree as ET
from decimal import Decimal

folder, out = sys.argv[1], sys.argv[2]
XLSX = 'National_Fossil_Carbon_Emissions_2026_v0.1.xlsx'
GDP_ZIP = 'NY.GDP.MKTP.PP.KD.zip'
FIRST_CO2, LAST_CO2 = 1950, 2025
FIRST_GDP, LAST_GDP = 1990, 2024
CO2_PER_C = Decimal('3.664')

# GCB spelling -> name in data/countries/regions.csv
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
}
NOT_COUNTRIES = {'KP Annex B', 'Non KP Annex B', 'OECD', 'Non-OECD', 'EU27', 'Africa', 'Asia', 'Central America',
                 'Europe', 'Middle East', 'North America', 'Oceania', 'South America', 'International Shipping',
                 'International Aviation', 'Statistical Difference', 'World'}

countries, by_name = {}, {}
with open(os.path.join(out, 'countries', 'regions.csv'), encoding='utf-8', newline='') as f:
    for r in csv.DictReader(f):
        countries[r['id']] = r['name']
        by_name[r['name']] = r['id']


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


# ---- CO2 from the workbook ----------------------------------------------------------------------
M = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
R = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}'
book = zipfile.ZipFile(os.path.join(folder, XLSX))
shared = [''.join(t.text or '' for t in si.iter(M + 't')) for si in ET.fromstring(book.read('xl/sharedStrings.xml'))]
targets = {r.get('Id'): r.get('Target') for r in ET.fromstring(book.read('xl/_rels/workbook.xml.rels'))}
sheet = next(targets[s.get(R + 'id')] for s in ET.fromstring(book.read('xl/workbook.xml')).find(M + 'sheets')
             if s.get('name') == 'Territorial Emissions')
rows = {}
for row in ET.fromstring(book.read('xl/' + sheet)).iter(M + 'row'):
    cells = {}
    for c in row.findall(M + 'c'):
        v = c.find(M + 'v')
        if v is not None:
            cells[re.match(r'[A-Z]+', c.get('r')).group(0)] = shared[int(v.text)] if c.get('t') == 's' else v.text
    rows[int(row.get('r'))] = cells
assert rows[2]['B'].startswith('All values in million tonnes of carbon per year'), rows[2]
header = rows[12]  # column -> country name (row 11 has the same in capitals)
column_of = {}
for col, name in header.items():
    if col == 'A' or name in NOT_COUNTRIES:
        continue
    cid = by_name[NAMES.get(name, name)]  # KeyError: a new name, add it to NAMES
    column_of[cid] = col
co2 = {}  # (id, year) -> text in t/year
for cells in rows.values():
    year = cells.get('A', '')
    if not year.isdigit() or not FIRST_CO2 <= int(year) <= LAST_CO2:
        continue
    for cid, col in column_of.items():
        if cells.get(col, '') != '':
            co2[(cid, int(year))] = plain(Decimal(cells[col]) * CO2_PER_C * 1000000)

# ---- GDP from the World Bank file ---------------------------------------------------------------
z = zipfile.ZipFile(os.path.join(folder, GDP_ZIP))
name = next(n for n in z.namelist() if n.startswith('API_'))
lines = list(csv.reader(io.StringIO(z.read(name).decode('utf-8-sig'))))
head = next(i for i, r in enumerate(lines) if r and r[0] == 'Country Name')
gdp = {}
for r in lines[head + 1:]:
    if len(r) < 5 or r[1] not in countries:
        continue
    for j in range(4, min(len(r), len(lines[head]))):
        year = lines[head][j].strip()
        if year.isdigit() and FIRST_GDP <= int(year) <= LAST_GDP and r[j].strip() != '':
            gdp[(r[1], int(year))] = r[j].strip()

# ---- Region set ---------------------------------------------------------------------------------
def complete(cid):
    for year in range(FIRST_GDP, LAST_GDP + 1):
        if Decimal(co2.get((cid, year), '0')) <= 0 or Decimal(gdp.get((cid, year), '0')) <= 0:
            return False
    return True

region_set = sorted(cid for cid in countries if complete(cid))


def write(pack, file, header, rows):
    os.makedirs(os.path.join(out, pack), exist_ok=True)
    with open(os.path.join(out, pack, file), 'w', encoding='utf-8', newline='\n') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(header)
        w.writerows(rows)


write('gcb_co2_2026', 'co2.csv', ['region', 'year', 'co2'],
      [[cid, year, co2[(cid, year)]] for cid, year in sorted(co2)])
write('gcb_co2_2026', 'regions.csv', ['id', 'name'], [[cid, countries[cid]] for cid in region_set])
write('wdi_gdp_2026', 'gdp.csv', ['region', 'year', 'gdp'],
      [[cid, year, gdp[(cid, year)]] for cid, year in sorted(gdp)])
print(f'co2: {len({c for c, _ in co2})} countries, {len(co2)} rows; gdp: {len({c for c, _ in gdp})} countries, '
      f'{len(gdp)} rows; region set: {len(region_set)} countries')
left = sorted(countries[c] for c in {c for c, _ in co2} if c not in region_set)
print('with CO2 but not in the region set:', len(left), '; '.join(left))
