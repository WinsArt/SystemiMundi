"""Builds data/world_estimates: replacement values for the world model (docs/assumptions/world_estimates.md).

The world model (scenarios/world_model.toml) learns its start values from data packs. This tool lists every value that
a country lacks there and fills it, in this order:

1. published: the same series over fewer or earlier years (at most 15 years back), the World Bank's water shares,
   the poverty share of the World Bank, GDP of the Penn World Table or of the Maddison Project;
2. similar: the median of the 9 countries with complete data whose GDP per person is closest;
3. set: a few values set by hand (no harvest in city states, no irrigated land published).

Every value is one line of values.csv with its method and what it was made from. Countries: at least 1 million people
in 2024, except Kosovo (no education projection) and Puerto Rico (its emissions are counted in the USA).

    python tools/make_world_estimates_pack.py <folder>

<folder> holds, downloaded on 29 December 2026 (see data/world_estimates/README.md):
  maddison.csv             Maddison Project Database 2023, GDP per person (Our World in Data's copy)
  water_<indicator>.json   World Bank API, ER.H2O.FWST.ZS, FWAG, FWIN, FWDM for Ukraine, Israel and Palestine
"""

import collections
import csv
import json
import math
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PACK = os.path.join(ROOT, "data", "world_estimates")
folder = sys.argv[1]
START = 2025
LAST = START - 1
NEAREST = 9
LEFT_OUT = {"XKX", "PRI"}


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def rows(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


# ---- What the world model learns: the learned values of the scenario and of the model files it includes ------------

scenario = read("scenarios", "world_model.toml")
SPEC = re.compile(r"^(\w+) = \{ (pack = [^\n]*) \}$", re.M)


def section(text, head):
    m = re.search(r"^\[" + re.escape(head) + r"\]\n(.*?)(?=^\[|\Z)", text, re.S | re.M)
    return m[1] if m else ""


def learned_of(model):
    """Every learned value of a model of the scenario: name -> text of its line."""
    head = "modules.stock_flow." + model
    out = {}
    for name in re.findall(r'"(\w+)"', re.search(r"^include = \[(.*?)\]", section(scenario, head), re.M)[1]):
        out.update(SPEC.findall(section(read("models", name + ".toml"), "learned")))
    out.update(SPEC.findall(section(scenario, head + ".learned")))
    return out


tables = {}


def series(pack, name):
    """(region, year) -> value, and the unit."""
    if (pack, name) not in tables:
        meta = section(read("data", pack, "series.toml"), name)
        get = lambda key, default=None: (re.search(r'^' + key + r' = "(.*?)"', meta, re.M) or [None, default])[1]
        column = get("column", "value")
        values = {(r["region"], int(r["year"])): float(r[column]) for r in rows("data", pack, get("file")) if r[column] != ""}
        tables[pack, name] = values
    return tables[pack, name]


class Learned:
    def __init__(self, model, name, line):
        self.model, self.name = model, name
        get = lambda key: (re.search(r'\b' + key + r' = "?([\w./%]+)"?', re.sub(r"per = \{.*?\}", "", line)) or [None, None])[1]
        per = re.search(r'per = \{ pack = "(\w+)", series = "(\w+)" \}', line)
        self.source, self.per = (get("pack"), get("series")), per and (per[1], per[2])
        self.unit, self.method = get("unit"), get("method")
        self.end = min(int(get("until") or LAST), LAST)
        self.years = int(get("years") or 1)
        self.missing = get("missing")

    def points(self, c, first):
        """(year, value) of country c from `first` on, where both series have a value."""
        a, b = series(*self.source), self.per and series(*self.per)
        return [(y, a[c, y] / b[c, y] if b else a[c, y]) for y in range(first, self.end + 1)
                if (c, y) in a and (not b or b.get((c, y)))]

    def value(self, points):
        """The learned value of the points, as the engine learns it (modules/stock_flow/src/lib.rs)."""
        ys = [v for _, v in points]
        if self.method == "last":
            return ys[-1]
        if self.method == "mean":
            return sum(ys) / len(ys)
        if self.method == "median":
            s = sorted(ys)
            return (s[(len(s) - 1) // 2] + s[len(s) // 2]) / 2
        x0, y0 = sum(x for x, _ in points) / len(points), sum(ys) / len(ys)
        slope = sum((x - x0) * (y - y0) for x, y in points) / sum((x - x0) ** 2 for x, _ in points)
        # The end of a steeply falling line is not below 0 (these are amounts).
        return slope if self.method == "slope" else max(0.0, y0 + slope * (self.end - x0))

    def known(self, c):
        p = self.points(c, self.end - self.years + 1)
        return self.value(p) if len(p) == self.years else None


MODELS = ["economy", "economy_reference", "co2", "freshwater", "cereals", "poverty", "health", "finance"]
learned = {(m, n): Learned(m, n, line) for m in MODELS for n, line in learned_of(m).items()}

# ---- GDP of the countries the World Bank gives none for -----------------------------------------------------------

people = series("un_wpp_2024_population", "population")
gdp = series("wdi_gdp_2026", "gdp")
gdp_note = {}
countries = sorted(c for c in {c for c, _ in people} if people[c, LAST] >= 1e6 and c not in LEFT_OUT)


def median(values):
    s = sorted(values)
    return (s[(len(s) - 1) // 2] + s[len(s) // 2]) / 2


pwt = series("pwt_11_0", "gdp_national")
with open(os.path.join(folder, "maddison.csv"), encoding="utf-8", newline="") as f:
    maddison = {(r["code"], int(r["year"])): float(r["gdp_per_capita"]) for r in csv.DictReader(f) if r["code"]}
both = [c for c in countries if (c, 2022) in gdp and (c, 2022) in maddison]
prices = median([gdp[c, 2022] / people[c, 2022] / maddison[c, 2022] for c in both])
both = [c for c in countries if (c, 2022) in gdp and (c, 2022) in pwt]
print("World Bank / Penn World Table 2022, median:", median([gdp[c, 2022] / pwt[c, 2022] for c in both]))
print("World Bank / Maddison per person 2022, median:", prices)
from_pwt = set()
for c in countries:
    if any((c, y) in gdp for y in range(2020, LAST + 1)):
        continue
    # Venezuela: the Penn World Table gives $180 per person (converted with a broken exchange rate), Maddison $7200.
    broken = (c, 2022) in pwt and (c, 2022) in maddison and maddison[c, 2022] * prices * people[c, 2022] > 5 * pwt[c, 2022]
    if (c, 2022) in pwt and not broken:
        from_pwt.add(c)
        gdp.update({(c, y): pwt[c, y] for y in range(2005, 2024) if (c, y) in pwt})
        gdp_note[c] = "GDP of the Penn World Table 11.0 to 2023"
    elif (c, 2022) in maddison:
        gdp.update({(c, y): maddison[c, y] * prices * people[c, y] for y in range(2005, 2023)})
        gdp_note[c] = f"GDP per person of the Maddison Project 2023 to 2022 x {prices:.3f} (to 2021 international dollars)"
    else:
        assert c == "ERI", c
        gdp.update({(c, y): gdp["ETH", y] / people["ETH", y] * people[c, y] for y in range(2005, LAST + 1)})
        gdp_note[c] = "no GDP published for these years: GDP per person of the neighbour Ethiopia"
GDP_SERIES = ("wdi_gdp_2026", "gdp")


def income(c):
    y = max(y for y in range(2005, LAST + 1) if (c, y) in gdp)
    return gdp[c, y] / people[c, y]


# ---- What is missing ----------------------------------------------------------------------------------------------

found = {}  # (country, model, value name) -> (number, method, basis)
holes = collections.defaultdict(list)
for key, l in learned.items():
    for c in countries:
        uses_gdp = GDP_SERIES in (l.source, l.per)
        if l.missing and not (uses_gdp and c in gdp_note and c not in from_pwt):
            continue  # this value has a fallback of its own
        if l.known(c) is None or (uses_gdp and c in gdp_note):
            holes[c].append(key)
complete = [c for c in countries if not holes[c]]


def similar(c):
    x = math.log(income(c))
    return sorted(complete, key=lambda k: (abs(math.log(income(k)) - x), k))[:NEAREST]


def put(c, key, value, method, basis):
    assert math.isfinite(value), (c, key)
    found[(c, *key)] = (value, method, basis)


water = {}
for key, code in {"stress": "FWST", "agriculture_share": "FWAG", "industry_share": "FWIN", "domestic_share": "FWDM"}.items():
    with open(os.path.join(folder, f"water_ER.H2O.{code}.ZS.json"), encoding="utf-8") as f:
        for r in json.load(f)[1]:
            if r["value"] is not None:
                water.setdefault((r["countryiso3code"], key), {})[int(r["date"])] = r["value"]


def normal_point(p):
    lo, hi = -10.0, 10.0
    for _ in range(200):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if 0.5 * math.erfc(-mid / math.sqrt(2)) < p else (lo, mid)
    return (lo + hi) / 2


def published(c, l):
    """A value of the same or another free source, or None."""
    if l.source[0] == "wdi_water_sectors_2026":
        name = "stress" if l.name == "stress_start" else l.name
        values = {y: v for y, v in water.get((c, name), {}).items() if y <= 2022}
        # All four are needed from the same year.
        if values and all((c, k) in water for k in ("stress", "agriculture_share", "industry_share", "domestic_share")):
            return values[max(values)], f"World Bank WDI, {max(values)}"
        return None
    if l.name == "poverty_line":
        pip = {k: series("wb_pip_2026", k).get((c, 2023)) for k in ("poverty_3", "median_income", "income_spread")}
        if None in pip.values():
            return None
        share = min(max(pip["poverty_3"] / 100, 0.001), 0.999)
        line = pip["median_income"] * math.exp(pip["income_spread"] * normal_point(share))
        return line, "World Bank PIP 2023: line that gives the published share, as tools/make_wb_pip_pack.py"
    points = l.points(c, l.end - 14)
    need = {"last": 1, "mean": 3, "median": 3}.get(l.method, 5)
    if len(points) < need:
        return None
    if l.method != "last":
        points = points[-l.years:]
    note = gdp_note.get(c, "") if GDP_SERIES in (l.source, l.per) else ""
    years = f"{points[0][0]}-{points[-1][0]}" if len(points) > 1 and l.method != "last" else str(points[-1][0])
    return l.value(points), (note + "; " if note else f"pack {l.source[0]}, ") + "years " + years


# Tonnes, hectares and gases depend on the size of the country: compared per person.
PER_PERSON = {"ch4_end", "ch4_slope", "n2o_end", "n2o_slope", "fgases_end", "fgases_slope", "so2_last", "so2_mean", "so2_slope"}
BALANCE = ["balance_production_mean", "imports_mean", "exports_mean", "supply_mean", "food_mean", "feed_mean"]
HARVEST = ["harvest_mean", "area", "yield_start", "yield_gain", "wheat_share", "rice_share", "maize_share"]

for c in countries:
    near = similar(c)
    basis = "median of " + " ".join(sorted(near))
    middle = lambda key, per=lambda k: 1.0: median([learned[key].known(k) / per(k) for k in near])
    for key in holes[c]:
        l = learned[key]
        got = published(c, l)
        if got:
            put(c, key, got[0], "published", got[1])
        elif l.name in ("luc_blue", "luc_oscar", "luc_luce"):
            put(c, key, 0.0, "set", "no land-use emissions published, taken as 0")
        elif l.name in ("equipped", "cropland"):
            put(c, key, 0.0 if l.name == "equipped" else 1.0, "set", "FAO publishes no area: no irrigated cropland")
        elif l.name in HARVEST:
            tiny = {"harvest_mean": 1.0, "area": 1.0, "yield_start": 1.0}
            put(c, key, tiny.get(l.name, 0.0), "set", "FAO publishes no cereal harvest, taken as 1 t")
        elif l.name in BALANCE:
            pass  # below: the balance has to close
        elif l.name in PER_PERSON:
            put(c, key, middle(key, lambda k: people[k, 2023]) * people[c, 2023], "similar", basis + ", per person")
        else:
            put(c, key, middle(key), "similar", basis)
    known = lambda name: found[c, "cereals", name][0] if (c, "cereals", name) in found else learned["cereals", name].known(c)
    wanted = [k for k in holes[c] if k[1] in BALANCE and (c, *k) not in found]
    if wanted:
        # Own harvest plus the net imports per person of similar countries; the uses as in those countries.
        production = known("harvest_mean")
        if len(wanted) == 1:
            numbers = {"balance_production_mean": production}
        else:
            of = lambda name, k: learned["cereals", name].known(k)
            ratio = lambda a, b: median([of(a, k) / of(b, k) for k in near])
            trade = median([(of("imports_mean", k) - of("exports_mean", k)) / of("people_mean", k) for k in near]) * of("people_mean", c)
            supply = max(production + trade, 0.0)
            food = supply * ratio("food_mean", "supply_mean")
            numbers = {"balance_production_mean": production, "imports_mean": max(0.0, trade), "exports_mean": max(0.0, -trade),
                       "supply_mean": supply, "food_mean": food, "feed_mean": supply * ratio("feed_mean", "supply_mean")}
            kg = food * 1000 / of("people_mean", c)
            kcal = kg * ratio("food_kcal_mean", "food_kg_mean")
            text = basis + ": own harvest, net imports per person and uses as in these countries"
            put(c, ("cereals", "food_kg_mean"), kg, "similar", text)
            put(c, ("cereals", "food_kcal_mean"), kcal, "similar", text)
            assert supply > 0 and kcal < known("all_kcal_mean"), (c, supply, kcal)
        # Either the whole balance is missing or only the own production.
        assert len(wanted) == len(BALANCE) or wanted == [("cereals", "balance_production_mean")], (c, wanted)
        for key in wanted:
            put(c, key, numbers[key[1]], *(("similar", text) if len(wanted) > 1
                               else ("set", "the harvest of the country")))

# ---- The pack -----------------------------------------------------------------------------------------------------

os.makedirs(PACK, exist_ok=True)
names = sorted({(m, n) for _, m, n in found})
filled = sorted({c for c, _, _ in found})
number = lambda x: format(x, ".6g")


def write(name, head, lines):
    with open(os.path.join(PACK, name), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(head)
        w.writerows(lines)


write("values.csv", ["region", "model", "value_name", "value", "unit", "method", "basis"],
      [[c, m, n, number(v), learned[m, n].unit, how, basis] for (c, m, n), (v, how, basis) in sorted(found.items())])
write("estimates.csv", ["region", "year"] + [f"{m}.{n}" for m, n in names],
      [[c, LAST] + [number(found[c, m, n][0]) if (c, m, n) in found else "" for m, n in names] for c in filled])
write("regions.csv", ["id"], [[c] for c in countries])
with open(os.path.join(PACK, "series.toml"), "w", encoding="utf-8", newline="\n") as f:
    f.write("# Replacement values of the world model, <model>.<learned value> (docs/assumptions/world_estimates.md).\n")
    for m, n in names:
        f.write(f'\n["{m}.{n}"]\nfile = "estimates.csv"\ncolumn = "{m}.{n}"\nunit = "{learned[m, n].unit}"\n'
                f'description = "Replacement for `{n}` of the model `{m}` where the source has a gap (values.csv)"\n')

count = collections.Counter(how for _, how, _ in found.values())
world = sum(v for (c, y), v in people.items() if y == LAST)
print(len(countries), "countries,", round(100 * sum(people[c, LAST] for c in countries) / world, 1), "% of the people;",
      len(complete), "complete;", len(filled), "with replacements:", dict(count), "of", len(learned) * len(countries))
guessed = {c: sum(1 for (k, _, _), v in found.items() if k == c and v[1] != "published") for c in filled}
print("most guessed:", sorted(guessed.items(), key=lambda x: -x[1])[:16])
print("only published:", [c for c in filled if not guessed[c]])
