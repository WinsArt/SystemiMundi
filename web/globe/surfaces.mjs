// SystemiMundi web page: the surfaces of the globe (land, sea, hatching) as small pictures.
//
// Everything is calculated here when the globe starts: no picture files, nothing to download, no licences, and the
// page's content security policy allows no other images anyway. Decoration only, fixed pseudo-random patterns.
import { CanvasTexture, DataTexture, LinearFilter, LinearMipmapLinearFilter, RepeatWrapping, RGBAFormat, SRGBColorSpace } from "three";

/** Pseudo-random numbers 0-1 from a seed. */
function numbers(seed) {
  let s = seed;
  return () => (s = (s * 16807) % 2147483647) / 2147483647;
}

/** Smooth noise 0-1 that repeats after `cells` cells, on a picture of n x n points. */
function noise(n, cells, seed) {
  const next = numbers(seed);
  const grid = Float32Array.from({ length: cells * cells }, next);
  const out = new Float32Array(n * n);
  const ease = (t) => t * t * (3 - 2 * t);
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const gx = (x * cells) / n, gy = (y * cells) / n;
      const x0 = Math.floor(gx), y0 = Math.floor(gy), x1 = (x0 + 1) % cells, y1 = (y0 + 1) % cells;
      const u = ease(gx - x0), v = ease(gy - y0);
      const top = grid[y0 * cells + x0] * (1 - u) + grid[y0 * cells + x1] * u;
      const bottom = grid[y1 * cells + x0] * (1 - u) + grid[y1 * cells + x1] * u;
      out[y * n + x] = top * (1 - v) + bottom * v;
    }
  }
  return out;
}

/** Several noises on top of each other, each finer and weaker than the one before. */
function layers(n, cells, seed, count) {
  const out = new Float32Array(n * n);
  let weight = 0.5;
  for (let k = 0; k < count; k++) {
    noise(n, cells * 2 ** k, seed + k).forEach((v, i) => (out[i] += v * weight));
    weight /= 2;
  }
  return out;
}

function picture(n, data) {
  const t = new DataTexture(data, n, n, RGBAFormat);
  t.wrapS = t.wrapT = RepeatWrapping;
  t.magFilter = LinearFilter;
  t.minFilter = LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 4;
  t.needsUpdate = true;
  return t;
}

/** Normal map of a height field: how the surface leans at every point. */
function normalMap(n, heights, strength) {
  const data = new Uint8Array(n * n * 4);
  const at = (x, y) => heights[((y + n) % n) * n + ((x + n) % n)];
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const dx = (at(x - 1, y) - at(x + 1, y)) * strength, dy = (at(x, y - 1) - at(x, y + 1)) * strength;
      const l = Math.hypot(dx, dy, 1), i = (y * n + x) * 4;
      data[i] = ((dx / l) * 0.5 + 0.5) * 255;
      data[i + 1] = ((dy / l) * 0.5 + 0.5) * 255;
      data[i + 2] = ((1 / l) * 0.5 + 0.5) * 255;
      data[i + 3] = 255;
    }
  }
  return picture(n, data);
}

function heights(n, f) {
  const out = new Float32Array(n * n);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) out[y * n + x] = f(x / n, y / n);
  return out;
}

export const landNormals = () => normalMap(256, layers(256, 6, 11, 5), 9);
export const seaNormals = () => normalMap(256, layers(256, 9, 5, 4), 6);

/** Two pictures for the land: white, and diagonal stripes for countries whose value rests on estimates. */
export function hatching() {
  const n = 64;
  const paint = (/** @type {(x: number, y: number) => number} */ f) => {
    const data = new Uint8Array(n * n * 4);
    for (let i = 0; i < n * n; i++) {
      const v = f(i % n, Math.floor(i / n));
      data.set([v, v, v, 255], i * 4);
    }
    const t = picture(n, data);
    t.repeat.set(2.2, 2.2);
    return t;
  };
  return { plain: paint(() => 255), hatched: paint((x, y) => ((x + y) % 32 < 11 ? 120 : 255)) };
}

/**
 * The colour of the sea: deep blue, lighter towards every coast. Drawn from the outlines of the countries, which are
 * in tenths of a degree; not a depth chart.
 */
export function seaColours(shapes) {
  const canvas = document.createElement("canvas");
  canvas.width = 2048;
  canvas.height = 1024;
  const g = canvas.getContext("2d");
  const deep = g.createLinearGradient(0, 0, 0, 1024);
  deep.addColorStop(0, "#1b4a66");
  deep.addColorStop(0.5, "#0b2c47");
  deep.addColorStop(1, "#1b4a66");
  g.fillStyle = deep;
  g.fillRect(0, 0, 2048, 1024);
  g.setTransform(2048 / 3600, 0, 0, 1024 / 1800, 1024, 512);
  g.lineJoin = "round";
  // Only land of some size: around small islands the edge would be a round spot in the open sea.
  const large = shapes.flatMap(([, path]) => path.split("M").filter((ring) => {
    const xy = (ring.match(/-?[\d.]+/g) || []).map(Number);
    const x = xy.filter((_, i) => i % 2 === 0), y = xy.filter((_, i) => i % 2 === 1);
    return Math.max(...x) - Math.min(...x) + Math.max(...y) - Math.min(...y) > 60;
  }));
  const coast = new Path2D(large.map((ring) => "M" + ring).join(""));
  // Wide and faint to narrow and clear: together a soft edge.
  for (let k = 0; k < 9; k++) {
    g.lineWidth = 105 - k * 11.5;
    g.strokeStyle = `rgba(52, 152, 178, ${0.03 + k * 0.009})`;
    g.stroke(coast);
  }
  const t = new CanvasTexture(canvas);
  t.colorSpace = SRGBColorSpace;
  t.anisotropy = 4;
  t.wrapS = RepeatWrapping;
  return t;
}
