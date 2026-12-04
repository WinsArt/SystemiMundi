# Builds data/cshapes_2_0/states.csv: the states and dependencies of the years 1950–1989 with simplified
# outlines, and for each the present-day units (region set `countries`) whose area lies mostly inside it.
# The web page draws them for years before 1990; values are summed over the members.
#
# Source: CShapes 2.0 (Schvitz, Girardin, Rüegger, Weidmann, Cederman, Gleditsch 2022), licence
# CC BY-NC-SA 4.0, retrieved 2026-12-04 from https://icr.ethz.ch/data/cshapes/CShapes-2.0.zip
#   sha256 7048e08742648c8ed5a99454bba17de845746e90035c23d5efcf6d1751f3deb6
# Present-day units: the Natural Earth zip used by tools/make_map_pack.py.
# Neither download is kept in the repository.
#
# Usage: python -I tools/make_cshapes_pack.py <CShapes zip> <Natural Earth zip> data
# Needs numpy (point-in-polygon tests only).
#
# Processing (all display only; no simulation number depends on it):
# - A record is shown for year Y when it exists at the end of Y (31 Dec), as in historical_states.
#   Records that exist at the end of at least one year 1950–1989 are kept.
# - Members: each present-day unit is sampled with grid points (0.5°, finer for small units, the mean
#   of its outline as a last resort). A unit is a member of a record when at least half of its points
#   lie inside the record's outline, and a part of it when at least PART_SHARE but less than half do
#   (e.g. Germany in the GDR). A record with parts has no separate data of its own for those areas.
# - exact = every member lies at least 95 % inside, and the members cover at least 95 % of the
#   record's area. All memberships are generated, not checked by hand.
# - Outlines: same simplification and projection as the Natural Earth map (make_map_pack.py).
import csv, math, os, sys, zipfile

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))  # -I leaves the script folder out
from make_map_pack import OVERRIDES, SPLITS, centre, path, read_dbf, read_shp

FIRST, LAST = 1950, 1989
MEMBER_SHARE = 0.5
PART_SHARE = 0.1
EXACT_SHARE = 0.95
GRIDS = [0.5, 0.1, 0.02]  # degrees; the next finer grid is used while a unit has fewer than MIN_POINTS
MIN_POINTS = 20
KM_PER_DEGREE = 111.32


def ne_units(zip_path, ours):
    """Present-day unit -> rings, exactly as the Natural Earth map pack assigns them."""
    z = zipfile.ZipFile(zip_path)
    records = read_dbf(z.read("ne_50m_admin_0_countries.dbf"))
    shapes = read_shp(z.read("ne_50m_admin_0_countries.shp"))
    rings = {}
    for rec, shape in zip(records, shapes):
        a3 = rec["ADM0_A3"]
        unit = OVERRIDES[a3] if a3 in OVERRIDES else rec["ISO_A3_EH"]
        if unit is None or unit not in ours:
            continue
        for ring in shape:
            target = unit
            for other, (x0, x1, y0, y1) in SPLITS.get(a3, []):
                cx, cy = centre(ring)
                if x0 <= cx <= x1 and y0 <= cy <= y1:
                    target = other
            rings.setdefault(target, []).append(ring)
    return rings


def to_arrays(rings):
    return [np.array(r, dtype=float) for r in rings if len(r) >= 3]


def inside(px, py, rings):
    """Even-odd rule over all rings (holes included). px, py: arrays of points."""
    result = np.zeros(len(px), dtype=bool)
    for ring in rings:
        x0, y0 = ring[:, 0].min(), ring[:, 1].min()
        x1, y1 = ring[:, 0].max(), ring[:, 1].max()
        sel = np.nonzero((px >= x0) & (px <= x1) & (py >= y0) & (py <= y1))[0]
        if len(sel) == 0:
            continue
        qx, qy = px[sel], py[sel]
        ax, ay = ring[:-1, 0], ring[:-1, 1]
        bx, by = ring[1:, 0], ring[1:, 1]
        crossings = np.zeros(len(sel), dtype=np.int64)
        for start in range(0, len(ax), 2000):  # chunks keep memory small
            a_x, a_y = ax[start:start + 2000], ay[start:start + 2000]
            b_x, b_y = bx[start:start + 2000], by[start:start + 2000]
            straddle = (a_y[None, :] > qy[:, None]) != (b_y[None, :] > qy[:, None])
            with np.errstate(divide="ignore", invalid="ignore"):
                xcross = a_x[None, :] + (qy[:, None] - a_y[None, :]) * (b_x - a_x)[None, :] / (b_y - a_y)[None, :]
            crossings += np.count_nonzero(straddle & (qx[:, None] < xcross), axis=1)
        result[sel] ^= (crossings % 2) == 1
    return result


def grid_points(rings, step):
    xs = np.concatenate([r[:, 0] for r in rings])
    ys = np.concatenate([r[:, 1] for r in rings])
    gx = np.arange(math.floor(xs.min() / step) * step + step / 2, xs.max(), step)
    gy = np.arange(math.floor(ys.min() / step) * step + step / 2, ys.max(), step)
    if len(gx) == 0 or len(gy) == 0:
        return np.zeros(0), np.zeros(0)
    px, py = np.meshgrid(gx, gy)
    px, py = px.ravel(), py.ravel()
    keep = inside(px, py, rings)
    return px[keep], py[keep]


def samples(rings):
    """Sample points of a unit and the area (km²) each one stands for."""
    for step in GRIDS:
        px, py = grid_points(rings, step)
        if len(px) >= MIN_POINTS:
            break
    if len(px) == 0:  # very small unit: the mean of its largest outline
        big = max(rings, key=len)
        px, py = np.array([big[:, 0].mean()]), np.array([big[:, 1].mean()])
        step = 0.0
    area = (step * KM_PER_DEGREE) ** 2 * np.cos(np.radians(py))
    return px, py, area


def end_of_year_span(rec):
    """First and last year at whose end the record exists."""
    start, end = int(rec["gwsyear"]), int(rec["gweyear"])
    if (int(rec["gwemonth"]), int(rec["gweday"])) != (12, 31):
        end -= 1
    return start, end


def main(cshapes_zip, ne_zip, out):
    with open(os.path.join(out, "countries", "regions.csv"), encoding="utf-8", newline="") as f:
        ours = [row["id"] for row in csv.DictReader(f)]
    units = {u: to_arrays(r) for u, r in ne_units(ne_zip, ours).items()}
    points = {u: samples(r) for u, r in units.items()}

    z = zipfile.ZipFile(cshapes_zip)
    records = read_dbf(z.read("CShapes-2.0.dbf"))
    shapes = read_shp(z.read("CShapes-2.0.shp"))

    rows = []
    for rec, shape in zip(records, shapes):
        start, end = end_of_year_span(rec)
        if end < start or end < FIRST or start > LAST or not shape:
            continue
        rings = to_arrays(shape)
        xs = np.concatenate([r[:, 0] for r in rings])
        ys = np.concatenate([r[:, 1] for r in rings])
        members, parts, exact, covered = [], [], True, 0.0
        for unit in ours:
            if unit not in points:
                continue
            px, py, area = points[unit]
            near = (px >= xs.min()) & (px <= xs.max()) & (py >= ys.min()) & (py <= ys.max())
            if not near.any():
                continue
            hit = np.zeros(len(px), dtype=bool)
            hit[near] = inside(px[near], py[near], rings)
            share = hit.mean()
            if PART_SHARE <= share < MEMBER_SHARE:
                parts.append(unit)
                exact = False
            if share >= MEMBER_SHARE:
                members.append(unit)
                covered += area[hit].sum()
                if share < EXACT_SHARE:
                    exact = False
        record_area = float(rec["area"])
        if not members or record_area <= 0 or covered / record_area < EXACT_SHARE:
            exact = False
        ident = f"GW{rec['gwcode']}_{rec['gwsdate']}"
        rows.append([ident, rec["gwcode"], rec["cntry_name"], start, end, " ".join(members),
                     " ".join(parts), "true" if exact else "false", path(shape)])

    # Present-day units that no record contains at the end of a year: drawn with their own outline.
    gaps, twice = {}, set()
    for year in range(FIRST, LAST + 1):
        members, seen = set(), set()
        for row in rows:
            if row[3] <= year <= row[4]:
                for unit in row[5].split():
                    if unit in members:
                        twice.add((unit, year))
                    members.add(unit)
                seen.update(row[5].split() + row[6].split())
        for unit in ours:
            if unit in points and unit not in seen:
                gaps.setdefault(unit, []).append(year)
    os.makedirs(os.path.join(out, "cshapes_2_0"), exist_ok=True)
    with open(os.path.join(out, "cshapes_2_0", "states.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["id", "gwcode", "name", "from", "to", "members", "parts", "exact", "path"])
        w.writerows(rows)
    with open(os.path.join(out, "cshapes_2_0", "coverage.toml"), "w", encoding="utf-8", newline="") as f:
        f.write("# Years the pack covers completely (end-of-year rule).\n")
        f.write(f"first_year = {FIRST}\nlast_year = {LAST}\n")
    print(len(rows), "records;", sum(r[7] == "true" for r in rows), "exact")
    if twice:
        sys.exit(f"a unit is a member of two records in the same year: {sorted(twice)[:10]}")
    print("units not inside any record in some years:")
    for unit, years in gaps.items():
        print(f"  {unit}: {years[0]}-{years[-1]} ({len(years)} years)")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
