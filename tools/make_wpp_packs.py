# Builds data/countries/regions.csv and data/un_wpp_2024_population/population.csv from the
# UN World Population Prospects 2024 files (CC BY 3.0 IGO), retrieved 2026-12-04 from
# https://population.un.org/wpp/assets/Excel%20Files/1_Indicator%20(Standard)/CSV_FILES/
#   WPP2024_Locations_notes.csv                    sha256 afaf6c08ff4336fe7dd4fded31b197fddb8526fd14746e17d487f39fe131b6d9
#   WPP2024_Demographic_Indicators_Medium.csv.gz   sha256 286ac36bb1415e2e1ade03acfef0a29f0e4c087e2f78e38c48f50c5df89082bc
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wpp_packs.py <download dir> data
#
# Series `fertility`: the column TFR (total fertility rate) of the same file, unchanged.
#
# Processing: rows of type "Country/Area" only (237 countries and areas); population at the end of
# year Y = TPopulation1Jan of year Y+1, converted from thousands to people with exact decimals.
# Flows during year Y (Births, Deaths, NetMigrations of year Y) are converted the same way.
# The published flows do not add up exactly to the change of the population (rounding; for 33 of
# 35 787 country-years by more than 100 people). The difference is kept as its own series
# `adjustment` = change - births + deaths - net migration, so that the stock and the flows balance.
import csv, gzip, sys, os
from decimal import Decimal
src, out = sys.argv[1], sys.argv[2]
notes = {}
with open(os.path.join(src, 'WPP2024_Locations_notes.csv'), encoding='utf-8-sig', newline='') as f:
    for r in csv.DictReader(f):
        notes[r['Notes']] = r['Text']
countries = {}
jan1 = {}
flows = {}  # (iso, year) -> (births, deaths, net migration) in thousands, as text
tfr = {}  # (iso, year) -> total fertility rate (children per woman), as published
with gzip.open(os.path.join(src, 'WPP2024_Demographic_Indicators_Medium.csv.gz'), 'rt', encoding='utf-8-sig', newline='') as f:
    for r in csv.DictReader(f):
        if r['LocTypeName'] != 'Country/Area':
            continue
        iso = r['ISO3_code']
        countries[iso] = (r['LocID'], r['Location'], notes.get(r['Notes'], '') if r['Notes'] else '')
        jan1[(iso, int(r['Time']))] = r['TPopulation1Jan']
        flows[(iso, int(r['Time']))] = (r['Births'], r['Deaths'], r['NetMigrations'])
        tfr[(iso, int(r['Time']))] = r['TFR']
os.makedirs(os.path.join(out, 'countries'), exist_ok=True)
with open(os.path.join(out, 'countries', 'regions.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['id', 'm49', 'name', 'note'])
    for iso in sorted(countries):
        w.writerow([iso, *countries[iso]])
os.makedirs(os.path.join(out, 'un_wpp_2024_population'), exist_ok=True)
def people(thousands):
    # Thousands with at most three decimals -> whole people, exactly.
    v = Decimal(thousands) * 1000
    assert v == v.to_integral_value(), thousands
    return int(v)

rows = 0
with open(os.path.join(out, 'un_wpp_2024_population', 'population.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'value'])
    for iso in sorted(countries):
        for year in range(1950, 2101):
            # Population at the end of `year` = population on 1 January of the next year.
            w.writerow([iso, year, people(jan1[(iso, year + 1)])])
            rows += 1

# Flows during each year 1950..2100, plus the adjustment that closes the balance.
names = ['births', 'deaths', 'net_migration', 'adjustment']
files = {n: open(os.path.join(out, 'un_wpp_2024_population', n + '.csv'), 'w', encoding='utf-8', newline='') for n in names}
writers = {n: csv.writer(f, lineterminator='\n') for n, f in files.items()}
for wr in writers.values():
    wr.writerow(['region', 'year', 'value'])
for iso in sorted(countries):
    for year in range(1950, 2101):
        b, d, m = (Decimal(x) for x in flows[(iso, year)])
        change = Decimal(jan1[(iso, year + 1)]) - Decimal(jan1[(iso, year)])
        adjustment = change - b + d - m
        for n, v in zip(names, (b, d, m, adjustment)):
            writers[n].writerow([iso, year, people(v)])
for f in files.values():
    f.close()

# Total fertility rate of each year 1950..2100, unchanged (children per woman, up to four decimals).
with open(os.path.join(out, 'un_wpp_2024_population', 'fertility.csv'), 'w', encoding='utf-8', newline='') as f:
    w = csv.writer(f, lineterminator='\n')
    w.writerow(['region', 'year', 'value'])
    for iso in sorted(countries):
        for year in range(1950, 2101):
            assert Decimal(tfr[(iso, year)]) >= 0, (iso, year)
            w.writerow([iso, year, tfr[(iso, year)]])
print(len(countries), 'countries,', rows, 'rows per series')
