# Fits the two constants of models/sea_level.toml (docs/sea_level.md, docs/formulas/sea_level.md) to measured
# data, as in the semi-empirical model of Rahmstorf (2007): the global mean sea level rises the faster, the
# warmer the world is above a temperature `t0` at which it would stay still:
#   rate of rise = sensitivity x (warming - t0)
# Summed up from 1993: level(y) = c + sensitivity x S(y) - sensitivity x t0 x (y - 1993), with S(y) the sum of
# the warming of the years 1993..y. The tool finds c, sensitivity and sensitivity x t0 by least squares.
#
# Data (read only, not kept in the repository; both are publications of the U.S. government, NOAA):
# - global mean sea level from satellite altimetry, NOAA Laboratory for Satellite Altimetry, retrieved
#   2026-12-07 from https://www.star.nesdis.noaa.gov/socd/lsa/SeaLevelRise/slr/slr_sla_gbl_free_ref_90.csv
#   (mm, seasonal signals removed, no correction for glacial isostatic adjustment); the yearly level is the
#   mean of all values of the year over the missions TOPEX/Poseidon, Jason-1, -2, -3 and Sentinel-6MF.
#   "Altimetry data are provided by NOAA Laboratory for Satellite Altimetry."
#   gmsl.csv  sha256 539ecde7a3e90e2a2f07c9a5a0a52e3ff34396fa57436d44375516a677c355a7
# - global surface temperature, NOAA NCEI NOAAGlobalTemp (Climate at a Glance, land and ocean, January-December,
#   departure from 1901-2000), retrieved 2026-12-07 from
#   https://www.ncei.noaa.gov/access/monitoring/climate-at-a-glance/global/time-series/globe/tavg/land_ocean/12/12/1850-2025/data.csv
#   data.csv  sha256 13c1d7999938768cc309846bf1b09670f90b8f287532fec1fc10559e573c88d3
#   The warming relative to 1850-1900 is the departure minus the mean departure of 1850-1900.
#
# Usage: python -I tools/fit_sea_level.py <gmsl.csv> <temperature.csv>
import hashlib, sys

gmsl_path, temp_path = sys.argv[1], sys.argv[2]
FIRST, LAST = 1993, 2024

for p in (gmsl_path, temp_path):
    with open(p, 'rb') as f:
        print(p, 'sha256', hashlib.sha256(f.read()).hexdigest())

sums, counts = {}, {}
with open(gmsl_path, encoding='utf-8') as f:
    for line in f:
        if line.startswith('#') or line.startswith('year'):
            continue
        parts = line.strip().split(',')
        values = [float(x) for x in parts[1:] if x]
        if values:
            y = int(float(parts[0]))
            sums[y] = sums.get(y, 0.0) + sum(values) / len(values)
            counts[y] = counts.get(y, 0) + 1
level = {y: sums[y] / counts[y] / 1000 for y in sums if FIRST <= y <= LAST}  # metres

departure = {}
with open(temp_path, encoding='utf-8') as f:
    for line in f:
        parts = line.strip().split(',')
        if parts[0].isdigit():
            departure[int(parts[0])] = float(parts[1])
offset = sum(departure[y] for y in range(1850, 1901)) / 51
warming = {y: departure[y] - offset for y in departure}

# Least squares for level = c + a * S - b * (y - FIRST), with a = sensitivity and b = a * t0.
rows, total = [], 0.0
for y in range(FIRST, LAST + 1):
    total += warming[y]
    rows.append(([1.0, total, -(y - FIRST)], level[y]))
n = 3
A = [[sum(x[i] * x[j] for x, _ in rows) for j in range(n)] + [sum(x[i] * v for x, v in rows)] for i in range(n)]
for i in range(n):
    pivot = A[i][i]
    A[i] = [v / pivot for v in A[i]]
    for k in range(n):
        if k != i:
            factor = A[k][i]
            A[k] = [vk - factor * vi for vk, vi in zip(A[k], A[i])]
c, a, b = (A[i][n] for i in range(n))
t0 = b / a
print(f'warming offset (mean departure 1850-1900): {offset:.4f} K')
print(f'sensitivity = {a:.6f} m/year/K ({a * 1000:.2f} mm/year per K)')
print(f't0 = {t0:.4f} K (warming relative to 1850-1900 at which the level would stay still)')
print(f'level {LAST} - level {FIRST} = {level[LAST] - level[FIRST]:.4f} m')
print(f'rise {LAST - 10}-{LAST}: {(level[LAST] - level[LAST - 10]) / 10 * 1000:.2f} mm/year; '
      f'{FIRST}-{FIRST + 10}: {(level[FIRST + 10] - level[FIRST]) / 10 * 1000:.2f} mm/year')
print(f'mean warming {LAST - 9}-{LAST}: {sum(warming[y] for y in range(LAST - 9, LAST + 1)) / 10:.4f} K')
