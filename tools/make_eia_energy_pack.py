# Builds the pack data/eia_energy_2026/: total energy consumption by country from the U.S. Energy
# Information Administration (EIA), International data. EIA data are U.S. government publications in the
# public domain (https://www.eia.gov/about/copyrights_reuse.php, read 6 Dec 2026; terms copied in
# LICENSES/LicenseRef-EIA-PublicDomain.txt). Retrieved 2026-12-06 from
#   https://www.eia.gov/opendata/bulk/INTL.zip
#     sha256 2a79be689b8d93787745b129630b1a5a97365ecb4528381d02da490264628857
# The download is not kept in the repository.
#
# Usage: python -I tools/make_eia_energy_pack.py <folder with INTL.zip> data
#
# Processing:
# - INTL.zip holds one JSON object per line and series. Used: the annual series "Total energy
#   consumption" in terajoules, series ids INTL.44-2-<country>-TJ.A (all energy sources, primary energy);
#   every object must have copyright "None" and source "EIA, U.S. Energy Information Administration";
# - terajoules are divided by 1 000 000 to exajoules, exact decimals of the published numbers;
#   "--" and other non-numbers (no value) are left out; years FIRST..LAST;
# - EIA's country codes are ISO 3166 alpha-3 and matched to data/countries/regions.csv; aggregates
#   (codes with "+"), former states (e.g. SUN, DDR) and special codes match no country and are left out;
# - regions.csv (the region set of the climate model with energy) lists the countries of the region set
#   gcb_co2_2026 with energy above 0 in every year SET_FIRST..LAST.
import csv, io, json, os, sys, zipfile
from decimal import Decimal

folder, out = sys.argv[1], sys.argv[2]
FIRST, LAST = 1980, 2024
SET_FIRST = 2000
SOURCE = 'EIA, U.S. Energy Information Administration'


def plain(d):
    """A decimal as plain text without exponent and without trailing zeros."""
    text = format(d.normalize(), 'f')
    return text if text != '-0' else '0'


def read_ids(path, column='id'):
    with open(path, encoding='utf-8', newline='') as f:
        return {r[column]: r.get('name', '') for r in csv.DictReader(f)}


countries = read_ids(os.path.join(out, 'countries', 'regions.csv'))
co2_set = read_ids(os.path.join(out, 'gcb_co2_2026', 'regions.csv'))

energy = {}
with zipfile.ZipFile(os.path.join(folder, 'INTL.zip')) as z, z.open('INTL.txt') as f:
    for line in f:
        o = json.loads(line, parse_float=Decimal)
        sid = o.get('series_id') or ''
        if not (sid.startswith('INTL.44-2-') and sid.endswith('-TJ.A')):
            continue
        if o.get('copyright') != 'None' or o.get('source') != SOURCE:
            raise SystemExit(f'{sid}: unexpected copyright or source: {o.get("copyright")!r}, {o.get("source")!r}')
        if o.get('units') != 'terajoules':
            raise SystemExit(f'{sid}: unexpected unit {o.get("units")!r}')
        cid = o['geography']
        if cid not in countries:
            continue
        for year, value in o['data']:
            year = int(year)
            if FIRST <= year <= LAST and isinstance(value, Decimal):
                energy[(cid, year)] = value / Decimal(1000000)

region_set = sorted(c for c in co2_set
                    if all(energy.get((c, y), Decimal(0)) > 0 for y in range(SET_FIRST, LAST + 1)))


def write(name, header, rows):
    path = os.path.join(out, 'eia_energy_2026', name)
    with open(path, 'w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, lineterminator='\n')
        w.writerow(header)
        w.writerows(rows)


os.makedirs(os.path.join(out, 'eia_energy_2026'), exist_ok=True)
write('energy.csv', ['region', 'year', 'energy'], [[c, y, plain(energy[(c, y)])] for c, y in sorted(energy)])
write('regions.csv', ['id', 'name'], [[c, countries[c]] for c in region_set])
print(f'energy: {len({c for c, _ in energy})} countries, {len(energy)} rows; region set: {len(region_set)}')
print('in gcb_co2_2026 but not in the set:', ', '.join(sorted(set(co2_set) - set(region_set))))
