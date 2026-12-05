# Builds data/un_wpp_2024_ages/ages.csv: population by age group, deaths by age group and the people
# moving into the next group, per country and year, from the UN World Population Prospects 2024
# (CC BY 3.0 IGO), files of
# https://population.un.org/wpp/assets/Excel%20Files/1_Indicator%20(Standard)/CSV_FILES/
#   WPP2024_Population1JanuaryBySingleAgeSex_Medium_1950-2023.csv.gz
#   WPP2024_Population1JanuaryBySingleAgeSex_Medium_2024-2100.csv.gz
#   WPP2024_DeathsBySingleAgeSex_Medium_1950-2023.csv.gz
#   WPP2024_DeathsBySingleAgeSex_Medium_2024-2100.csv.gz
# (sha256 of the files used: printed by this tool, copied into data/un_wpp_2024_ages/README.md).
# The downloads are not kept in the repository.
#
# Usage: python -I tools/make_wpp_ages_pack.py <download dir> data
#
# Processing (docs/formulas/population_ages.md):
# - Rows of type "Country/Area" only; the ids are those of data/countries/regions.csv.
# - Groups 0-14, 15-49, 50-64, 65+ (GROUPS). Values in thousands with three decimals are converted to
#   whole people exactly (Decimal).
# - population_g(Y) = people of the group on 1 January of Y+1 (end of year Y, as the total series).
# - deaths_g(Y)     = deaths at ages of the group during Y.
# - ageing_a(Y)     = people who turned a (15, 50, 65) during Y, estimated as
#                     people aged a on 1 Jan Y+1 + half of the deaths at age a during Y
#   (Lexis approximation: about half of the deaths at age a happen after the birthday in that year).
#   The result is a whole or half number of people.
import csv, gzip, hashlib, os, sys
from decimal import Decimal

GROUPS = [("0_14", 0, 14), ("15_49", 15, 49), ("50_64", 50, 64), ("65_plus", 65, 999)]
BORDERS = [15, 50, 65]
FIRST, LAST = 1950, 2100
PARTS = ["1950-2023", "2024-2100"]


def people(thousands):
    v = Decimal(thousands) * 1000
    assert v == v.to_integral_value(), thousands
    return int(v)


def group_of(age):
    for name, lo, hi in GROUPS:
        if lo <= age <= hi:
            return name
    raise ValueError(age)


def read(path, column, ours):
    """(iso, year, age) -> people, for rows of our countries. Ages: AgeGrpStart (100 = 100+)."""
    out = {}
    with gzip.open(path, "rt", encoding="utf-8-sig", newline="") as f:
        rows = csv.DictReader(f)
        for name in ["LocTypeName", "ISO3_code", "Time", "AgeGrpStart", column]:
            if name not in rows.fieldnames:
                sys.exit(f"{os.path.basename(path)}: no column {name} (columns: {rows.fieldnames})")
        for r in rows:
            if r["LocTypeName"] != "Country/Area" or r["ISO3_code"] not in ours:
                continue
            key = (r["ISO3_code"], int(r["Time"]), int(r["AgeGrpStart"]))
            assert key not in out, key
            out[key] = people(r[column])
    return out


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def main(src, out):
    with open(os.path.join(out, "countries", "regions.csv"), encoding="utf-8", newline="") as f:
        ours = [row["id"] for row in csv.DictReader(f)]
    pop, deaths = {}, {}
    for part in PARTS:
        p = os.path.join(src, f"WPP2024_Population1JanuaryBySingleAgeSex_Medium_{part}.csv.gz")
        d = os.path.join(src, f"WPP2024_DeathsBySingleAgeSex_Medium_{part}.csv.gz")
        print(f"sha256 {sha256(p)}  {os.path.basename(p)}")
        print(f"sha256 {sha256(d)}  {os.path.basename(d)}")
        pop.update(read(p, "PopTotal", set(ours)))
        deaths.update(read(d, "DeathTotal", set(ours)))

    # Sums per group; also check that every country has every age in every year it needs.
    jan1 = {}  # (iso, year, group) -> people on 1 January
    for (iso, year, age), v in pop.items():
        key = (iso, year, group_of(age))
        jan1[key] = jan1.get(key, 0) + v
    dg = {}
    for (iso, year, age), v in deaths.items():
        key = (iso, year, group_of(age))
        dg[key] = dg.get(key, 0) + v
    years_jan1 = sorted({y for (_, y, _) in pop})
    last = min(LAST, years_jan1[-1] - 1)  # the end of year Y needs 1 January of Y+1
    print(f"1 January data {years_jan1[0]}-{years_jan1[-1]}; the pack covers the end of 1949-{last}")

    columns = ["region", "year"]
    columns += [f"population_{g}" for g, _, _ in GROUPS]
    columns += [f"deaths_{g}" for g, _, _ in GROUPS]
    columns += [f"ageing_{a}" for a in BORDERS]
    os.makedirs(os.path.join(out, "un_wpp_2024_ages"), exist_ok=True)
    rows = 0
    with open(os.path.join(out, "un_wpp_2024_ages", "ages.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(columns)
        for iso in ours:
            # 1949: only the stock (start of the simulation); flows from 1950.
            for year in range(FIRST - 1, last + 1):
                row = [iso, year] + [jan1[(iso, year + 1, g)] for g, _, _ in GROUPS]
                if year < FIRST:
                    row += [""] * (len(GROUPS) + len(BORDERS))
                else:
                    row += [dg[(iso, year, g)] for g, _, _ in GROUPS]
                    for a in BORDERS:
                        twice = 2 * pop[(iso, year + 1, a)] + deaths[(iso, year, a)]
                        row.append(twice // 2 if twice % 2 == 0 else f"{twice // 2}.5")
                w.writerow(row)
                rows += 1
    print(f"{rows} rows for {len(ours)} countries")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
