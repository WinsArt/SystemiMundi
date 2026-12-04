# Builds data/natural_earth_map/shapes.csv: one simplified outline per unit of the region set
# `countries`, for the world map of the web page.
#
# Source: Natural Earth, 1:50m Cultural Vectors, Admin 0 – Countries, version 5.1.1 (public domain),
# retrieved 2026-12-04 from https://naciscdn.org/naturalearth/50m/cultural/ne_50m_admin_0_countries.zip
#   sha256 5fed433373581fa648920435f937d95f2d3c0200e067409c6478dcdf1b853139
# The download is not kept in the repository.
#
# Usage: python -I tools/make_map_pack.py <path to the zip> data
#
# Processing (all display only; no simulation number depends on the map):
# - Features are matched to our ids by ISO_A3_EH, with the exceptions in OVERRIDES.
# - Natural Earth draws some areas as part of another country, while the UN data counts them
#   separately: their rings are moved to their own unit by location (SPLITS).
# - Rings are simplified (Douglas-Peucker, tolerance TOLERANCE degrees), projected
#   equirectangularly (x = longitude, y = −latitude) and written in tenths of a degree as SVG paths.
import csv, os, struct, sys, zipfile

TOLERANCE = 0.06  # degrees

# Natural Earth feature (ADM0_A3) -> our unit, where ISO_A3_EH does not give it.
OVERRIDES = {
    "KOS": "XKX",  # Kosovo: separate unit in the UN data
    "SOL": "SOM",  # Somaliland: counted within Somalia by the UN
    "CYN": "CYP",  # Northern Cyprus: UN data refers to the whole of Cyprus
    "ALD": "FIN",  # Åland: UN data for Finland includes it
    "NFK": "AUS",  # Norfolk Island: UN data for Australia includes it
    "KAS": None,   # Siachen Glacier: disputed, no population unit; left out
}
# Rings of a feature that belong to another unit, chosen by the ring's centre (lon, lat box).
SPLITS = {
    "FRA": [
        ("GUF", (-55.0, -51.0, 1.5, 6.5)),    # French Guiana
        ("GLP", (-62.0, -60.8, 15.7, 16.6)),  # Guadeloupe
        ("MTQ", (-61.3, -60.7, 14.3, 15.0)),  # Martinique
        ("REU", (55.0, 56.0, -21.6, -20.7)),  # Réunion
        ("MYT", (44.9, 45.4, -13.1, -12.5)),  # Mayotte
    ],
    "NLD": [
        ("BES", (-68.5, -62.9, 11.9, 17.8)),  # Bonaire, Sint Eustatius and Saba
    ],
}


def read_dbf(data):
    n, hlen, rlen = struct.unpack("<IHH", data[4:12])
    fields, pos = [], 32
    while data[pos] != 0x0D:
        fields.append((data[pos:pos + 11].split(b"\0")[0].decode(), data[pos + 16]))
        pos += 32
    records = []
    for i in range(n):
        raw, off, rec = data[hlen + i * rlen + 1: hlen + (i + 1) * rlen], 0, {}
        for name, length in fields:
            rec[name] = raw[off:off + length].decode("utf-8", "replace").strip("\0 ")
            off += length
        records.append(rec)
    return records


def read_shp(data):
    """Polygons: list (per record) of rings, each a list of (lon, lat)."""
    shapes, pos = [], 100
    while pos < len(data):
        length = struct.unpack(">i", data[pos + 4:pos + 8])[0] * 2
        content = data[pos + 8: pos + 8 + length]
        pos += 8 + length
        if struct.unpack("<i", content[:4])[0] != 5:
            shapes.append([])
            continue
        nparts, npoints = struct.unpack("<ii", content[36:44])
        parts = list(struct.unpack(f"<{nparts}i", content[44:44 + 4 * nparts])) + [npoints]
        base = 44 + 4 * nparts
        pts = [struct.unpack("<dd", content[base + 16 * k: base + 16 * k + 16]) for k in range(npoints)]
        shapes.append([pts[parts[k]:parts[k + 1]] for k in range(nparts)])
    return shapes


def simplify(points, tol):
    """Douglas-Peucker, iterative. Keeps first and last point."""
    if len(points) < 4:
        return points
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        a, b = stack.pop()
        (x1, y1), (x2, y2) = points[a], points[b]
        dx, dy = x2 - x1, y2 - y1
        norm = (dx * dx + dy * dy) ** 0.5
        best, idx = -1.0, None
        for i in range(a + 1, b):
            x, y = points[i]
            d = abs(dy * (x - x1) - dx * (y - y1)) / norm if norm else ((x - x1) ** 2 + (y - y1) ** 2) ** 0.5
            if d > best:
                best, idx = d, i
        if idx is not None and best > tol:
            keep[idx] = True
            stack += [(a, idx), (idx, b)]
    return [p for p, k in zip(points, keep) if k]


def path(rings):
    out = []
    for ring in rings:
        simple = simplify(ring, TOLERANCE)
        if len(simple) < 4:  # tiny island: keep its bounding box corners so it stays visible
            xs, ys = [p[0] for p in ring], [p[1] for p in ring]
            simple = [(min(xs), min(ys)), (max(xs), min(ys)), (max(xs), max(ys)), (min(xs), max(ys))]
        pts = []
        for lon, lat in simple:
            p = (round(lon * 10), round(-lat * 10))
            if not pts or pts[-1] != p:
                pts.append(p)
        if len(pts) >= 3:
            out.append("M" + "L".join(f"{x} {y}" for x, y in pts) + "Z")
    return "".join(out)


def centre(ring):
    xs, ys = [p[0] for p in ring], [p[1] for p in ring]
    return (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2


def main(zip_path, out):
    z = zipfile.ZipFile(zip_path)
    records = read_dbf(z.read("ne_50m_admin_0_countries.dbf"))
    shapes = read_shp(z.read("ne_50m_admin_0_countries.shp"))
    with open(os.path.join(out, "countries", "regions.csv"), encoding="utf-8", newline="") as f:
        ours = [row["id"] for row in csv.DictReader(f)]
    rings = {}  # unit -> rings
    for rec, shape in zip(records, shapes):
        a3 = rec["ADM0_A3"]
        unit = OVERRIDES[a3] if a3 in OVERRIDES else rec["ISO_A3_EH"]
        if unit is None or unit not in ours:
            continue  # e.g. Antarctica, uninhabited territories: no population unit
        for ring in shape:
            target = unit
            for other, (x0, x1, y0, y1) in SPLITS.get(a3, []):
                cx, cy = centre(ring)
                if x0 <= cx <= x1 and y0 <= cy <= y1:
                    target = other
            rings.setdefault(target, []).append(ring)
    missing = [u for u in ours if u not in rings]
    with open(os.path.join(out, "natural_earth_map", "shapes.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["id", "path"])
        for unit in ours:
            if unit in rings:
                w.writerow([unit, path(rings[unit])])
    print(len(rings), "units with a shape; without:", " ".join(missing))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
