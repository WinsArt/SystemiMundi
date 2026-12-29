// SystemiMundi web page: the 3D globe (three.js).
//
// Display only: it gets the outlines of the countries and, for the shown year, a colour and a height per country
// (web/world.js, from the engine's results). web/build.mjs bundles this file with three.js into one plain
// script that sets `SystemiGlobe`; the page loads it only when the topic "World" is opened (docs/globe.md).
import {
  AdditiveBlending, BackSide, BufferGeometry, Color, DirectionalLight, Float32BufferAttribute, FrontSide, Group, HemisphereLight,
  InstancedMesh, LineBasicMaterial, LineSegments, Matrix4, Mesh, MeshStandardMaterial, NeutralToneMapping, PCFShadowMap, PerspectiveCamera,
  PMREMGenerator, Points, Quaternion, Raycaster, Scene, ShaderMaterial, ShapeUtils, SphereGeometry, Vector2, Vector3,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { hatching, landNormals, seaColours, seaNormals } from "./surfaces.mjs";
import modelBytes from "./models.glb"; // small models made with Blender (tools/make_globe_models.py), built in as bytes

const RAD = Math.PI / 180;
const MAX_EDGE = 5; // degrees; longer edges are split, so land follows the curve of the globe
const LAND = 1.004; // land without height lies just above the sea (radius 1)
const WALL = 0.86; // foot of the side walls, always inside the sea
const ITEM_SIZE = 0.085; // a model (1 high in the file) at most, in radii of the globe
const ITEM_ROOM = 1.75; // its height in distances to the next one
const SLOTS_LEAST = 14, SLOTS_MOST = 150; // places for models that show a share of the land or of the people
const SLOT_AREA = 7; // square degrees for such a place, where that gives a number between the two
const RAISE = 0.08; // height of a country at height 1

/** Point on the sphere of radius `r` at longitude and latitude in degrees. */
function onSphere(lon, lat, r) {
  const c = Math.cos(lat * RAD);
  return [r * c * Math.sin(lon * RAD), r * Math.sin(lat * RAD), r * c * Math.cos(lon * RAD)];
}

/** The rings of an outline of the pack natural_earth_map: "M x yL x y...Z", tenths of a degree, y down. */
function ringsOf(path) {
  return path
    .split("Z")
    .filter(Boolean)
    .map((ring) => {
      const n = ring.match(/-?\d+(\.\d+)?/g).map(Number);
      const points = [];
      for (let i = 0; i < n.length; i += 2) {
        const p = new Vector2(n[i] / 10, -n[i + 1] / 10);
        if (!points.length || !p.equals(points[points.length - 1])) points.push(p);
      }
      if (points.length > 1 && points[0].equals(points[points.length - 1])) points.pop();
      return points;
    })
    .filter((points) => points.length > 2);
}

function inside(p, ring) {
  let yes = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[i], b = ring[j];
    if (a.y > p.y !== b.y > p.y && p.x < ((b.x - a.x) * (p.y - a.y)) / (b.y - a.y) + a.x) yes = !yes;
  }
  return yes;
}

/** Outer rings with their holes (a ring inside an odd number of others is a hole, e.g. Lesotho in South Africa). */
function polygonsOf(rings) {
  const around = rings.map((r, i) => rings.filter((o, k) => k !== i && inside(r[0], o)));
  const outer = [];
  rings.forEach((ring, i) => {
    if (around[i].length % 2 === 0) outer.push({ ring, holes: [] });
  });
  rings.forEach((ring, i) => {
    if (around[i].length % 2 === 0) return;
    const home = outer.filter((o) => around[i].includes(o.ring)).sort((a, b) => Math.abs(ShapeUtils.area(a.ring)) - Math.abs(ShapeUtils.area(b.ring)))[0];
    if (home) home.holes.push(ring);
  });
  return outer;
}

const middle = (a, b) => new Vector2((a.x + b.x) / 2, (a.y + b.y) / 2);

// Splits the longest edge until none is longer than MAX_EDGE. An edge is always split in its middle, so two
// neighbouring triangles get the same points and no gap opens between them.
function splitTriangle(a, b, c, out) {
  const ab = a.distanceTo(b), bc = b.distanceTo(c), ca = c.distanceTo(a);
  const longest = Math.max(ab, bc, ca);
  if (longest <= MAX_EDGE) return out.push(a, b, c);
  if (longest === ab) {
    const m = middle(a, b);
    splitTriangle(a, m, c, out);
    splitTriangle(m, b, c, out);
  } else if (longest === bc) {
    const m = middle(b, c);
    splitTriangle(a, b, m, out);
    splitTriangle(a, m, c, out);
  } else {
    const m = middle(c, a);
    splitTriangle(a, b, m, out);
    splitTriangle(m, b, c, out);
  }
}

function splitEdge(a, b, out) {
  if (a.distanceTo(b) <= MAX_EDGE) return out.push(a, b);
  const m = middle(a, b);
  splitEdge(a, m, out);
  splitEdge(m, b, out);
}

/** Land surface, side walls and coast of one country. `uv` lays the relief of surfaces.mjs over the land. */
function countryGeometry(path) {
  const position = [], normal = [], shade = [], uv = [], line = [];
  const rings = ringsOf(path);
  // One width for the whole country, so the relief is not squeezed towards the poles.
  const narrow = Math.cos((rings.flat().reduce((sum, p) => sum + p.y, 0) / rings.flat().length) * RAD);
  const relief = 0.16;
  const add = (xyz, n, light, u, v) => {
    position.push(...xyz);
    normal.push(...n);
    shade.push(light, light, light);
    uv.push(u, v);
  };
  for (const { ring, holes } of polygonsOf(rings)) {
    const all = [ring, ...holes].flat();
    for (const t of ShapeUtils.triangulateShape(ring, holes)) {
      const [a, b, c] = t.map((k) => all[k]);
      const left = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) > 0; // seen from outside: anticlockwise
      const flat = [];
      splitTriangle(a, left ? b : c, left ? c : b, flat);
      for (const p of flat) add(onSphere(p.x, p.y, LAND), onSphere(p.x, p.y, 1), 1, p.x * narrow * relief, p.y * relief);
    }
    for (const r of [ring, ...holes]) {
      // Which side of the line from point to point is the sea: right of an anticlockwise outer ring.
      const right = ShapeUtils.area(r) > 0 === (r === ring);
      const coast = [];
      r.forEach((p, i) => splitEdge(p, r[(i + 1) % r.length], coast));
      let way = 0;
      for (let i = 0; i < coast.length; i += 2) {
        const a = right ? coast[i] : coast[i + 1], b = right ? coast[i + 1] : coast[i];
        const [a1, b1, a0, b0] = [onSphere(a.x, a.y, LAND), onSphere(b.x, b.y, LAND), onSphere(a.x, a.y, WALL), onSphere(b.x, b.y, WALL)];
        const n = new Vector3(...b1).sub(new Vector3(...a1)).cross(new Vector3(...a1)).normalize().toArray();
        const next = way + a.distanceTo(b) * relief, deep = (LAND - WALL) * 57 * relief;
        for (const [q, u, v, light] of [[a1, way, 0, 0.8], [b0, next, deep, 0.35], [b1, next, 0, 0.8], [a1, way, 0, 0.8], [a0, way, deep, 0.35], [b0, next, deep, 0.35]]) add(q, n, light, u, v);
        way = next;
        const high = LAND * 1.0008;
        line.push(...onSphere(a.x, a.y, high), ...onSphere(b.x, b.y, high));
      }
    }
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(position, 3));
  geometry.setAttribute("normal", new Float32BufferAttribute(normal, 3));
  geometry.setAttribute("color", new Float32BufferAttribute(shade, 3));
  geometry.setAttribute("uv", new Float32BufferAttribute(uv, 2));
  const border = new BufferGeometry();
  border.setAttribute("position", new Float32BufferAttribute(line, 3));
  return { geometry, border };
}

/**
 * A point well inside the largest ring: the point of a grid farthest from the coast. The camera looks there when the
 * country is chosen, and its model stands there. The middle of the box would be in the sea for e.g. Viet Nam.
 */
function centreOf(path) {
  const ring = ringsOf(path).sort((a, b) => Math.abs(ShapeUtils.area(b)) - Math.abs(ShapeUtils.area(a)))[0];
  const box = ring.reduce((m, p) => [Math.min(m[0], p.x), Math.max(m[1], p.x), Math.min(m[2], p.y), Math.max(m[3], p.y)], [180, -180, 90, -90]);
  const best = { lon: (box[0] + box[1]) / 2, lat: (box[2] + box[3]) / 2, room: 0 };
  const N = 14;
  for (let i = 1; i < N; i++) {
    for (let j = 1; j < N; j++) {
      const p = new Vector2(box[0] + ((box[1] - box[0]) * i) / N, box[2] + ((box[3] - box[2]) * j) / N);
      if (!inside(p, ring)) continue;
      const narrow = Math.cos(p.y * RAD); // a degree of longitude is shorter away from the equator
      let room = Infinity;
      for (const q of ring) room = Math.min(room, ((p.x - q.x) * narrow) ** 2 + (p.y - q.y) ** 2);
      if (room > best.room) Object.assign(best, { lon: p.x, lat: p.y, room });
    }
  }
  return best;
}

const layouts = new Map();
/**
 * At least `count` places spread evenly over a country, the nearest to its centre first, as [lon, lat] in degrees, and the
 * distance between them. The same for every visit: the pattern is fixed. An area of n places covers n / count of the land.
 */
function layout(id, path, centre, count) {
  const key = `${id} ${count}`;
  if (layouts.has(key)) return layouts.get(key);
  const areas = polygonsOf(ringsOf(path));
  const boxes = areas.map(({ ring }) => ring.reduce((m, p) => [Math.min(m[0], p.x), Math.max(m[1], p.x), Math.min(m[2], p.y), Math.max(m[3], p.y)], [180, -180, 90, -90]));
  const grid = (gap) => {
    const out = [];
    areas.forEach(({ ring, holes }, k) => {
      const [west, east, south, north] = boxes[k];
      for (let j = Math.ceil(south / gap / 0.866); j * gap * 0.866 <= north; j++) {
        const y = j * gap * 0.866, wide = gap / Math.max(0.15, Math.cos(y * RAD)); // rows of a honeycomb, equal areas everywhere
        for (let i = Math.ceil(west / wide - 0.5 * (j & 1)); (i + 0.5 * (j & 1)) * wide <= east; i++) {
          const p = new Vector2((i + 0.5 * (j & 1)) * wide, y);
          if (inside(p, ring) && !holes.some((h) => inside(p, h))) out.push(p);
        }
      }
    });
    return out;
  };
  let gap = Math.sqrt(areaOf(path) / count) * 1.05, points = grid(gap);
  for (let i = 0; i < 40 && points.length < count; i++) points = grid((gap *= 0.94));
  if (!points.length) points = [new Vector2(centre.lon, centre.lat)];
  const far = (p) => Math.hypot((p.x - centre.lon) * Math.cos(p.y * RAD), p.y - centre.lat);
  const places = points.map((p) => [far(p), p.x, p.y]).sort((a, b) => a[0] - b[0]).map((p) => [p[1], p[2]]);
  const result = { places, gap };
  layouts.set(key, result);
  return result;
}

/** Area of the outline in square degrees of the equator. */
function areaOf(path) {
  return polygonsOf(ringsOf(path)).reduce((sum, { ring, holes }) => {
    const y = ring.reduce((m, p) => m + p.y, 0) / ring.length;
    return sum + (Math.abs(ShapeUtils.area(ring)) - holes.reduce((m, h) => m + Math.abs(ShapeUtils.area(h)), 0)) * Math.cos(y * RAD);
  }, 0);
}

/** Light in the air: a halo around the globe (`inner` false) and a thin haze over its edge (`inner` true), which fades
 * out before the edge of its own sphere. */
function atmosphere(inner) {
  return new Mesh(
    new SphereGeometry(inner ? 1.1 : 1.22, 96, 64),
    new ShaderMaterial({
      vertexShader: "varying vec3 n; varying vec3 v; void main() { n = normalize(normalMatrix * normal); vec4 p = modelViewMatrix * vec4(position, 1.0); v = normalize(-p.xyz); gl_Position = projectionMatrix * p; }",
      // The side towards the sun (upper left) is brighter.
      fragmentShader: `varying vec3 n; varying vec3 v; void main() {
        float sun = 0.55 + 0.45 * dot(n, normalize(vec3(-0.6, 0.6, 0.5)));
        ${inner ? "float d = clamp(dot(n, v), 0.0, 1.0); float glow = smoothstep(0.0, 0.45, d) * pow(1.0 - d, 3.0) * 0.9;" : "float glow = pow(clamp(dot(-n, v), 0.0, 1.0), 3.2) * 3.4;"}
        gl_FragColor = vec4(vec3(0.28, 0.62, 1.0) * glow * sun, 1.0); }`,
      side: inner ? FrontSide : BackSide,
      blending: AdditiveBlending,
      transparent: true,
      depthWrite: false,
    }),
  );
}

/** Stars of different size and colour at fixed pseudo-random places (decoration only). */
function stars() {
  let s = 7;
  const next = () => (s = (s * 16807) % 2147483647) / 2147483647;
  const points = [], sizes = [], colours = [];
  while (sizes.length < 1500) {
    const v = new Vector3(next() * 2 - 1, next() * 2 - 1, next() * 2 - 1);
    if (v.length() < 0.1 || v.length() > 1) continue;
    points.push(...v.normalize().multiplyScalar(30).toArray());
    const bright = next() ** 5;
    sizes.push(1.1 + bright * 3.2);
    const warm = next(), light = 0.35 + bright * 0.65;
    colours.push((0.75 + 0.25 * warm) * light, 0.86 * light, (1 - 0.25 * warm) * light);
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(points, 3));
  geometry.setAttribute("size", new Float32BufferAttribute(sizes, 1));
  geometry.setAttribute("tint", new Float32BufferAttribute(colours, 3));
  return new Points(
    geometry,
    new ShaderMaterial({
      uniforms: { ratio: { value: Math.min(2, window.devicePixelRatio || 1) } },
      vertexShader: "attribute float size; attribute vec3 tint; uniform float ratio; varying vec3 c; void main() { c = tint; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); gl_PointSize = size * ratio; }",
      fragmentShader: "varying vec3 c; void main() { float d = length(gl_PointCoord - 0.5) * 2.0; gl_FragColor = vec4(c * smoothstep(1.0, 0.0, d), 1.0); }",
      blending: AdditiveBlending,
      depthWrite: false,
    }),
  );
}

/**
 * Builds the globe in `box`. Throws when the browser has no WebGL.
 * @param {HTMLElement} box
 * @param {[string, string][]} shapes country id and outline
 * @param {{ onPick: (id: string) => void, onHover: (id: string | null, x: number, y: number) => void, onTouch: () => void, calm: boolean }} options
 */
export function createGlobe(box, shapes, options) {
  box.querySelector("canvas")?.remove();
  const renderer = new WebGLRenderer({ antialias: true, powerPreference: "high-performance" });
  renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
  const canvas = renderer.domElement;
  box.append(canvas);
  const scene = new Scene();
  scene.background = new Color(0x070d12);
  const camera = new PerspectiveCamera(38, 1, 0.1, 100);
  camera.position.set(0.9, 1.0, 3.05);
  const controls = new OrbitControls(camera, canvas);
  Object.assign(controls, { enablePan: false, enableDamping: !options.calm, dampingFactor: 0.08, minDistance: 1.35, maxDistance: 5, rotateSpeed: 0.55 });
  // One finger up or down still scrolls the page; sideways turns the globe, two fingers zoom.
  canvas.style.touchAction = "pan-y";
  controls.autoRotate = !options.calm;
  controls.autoRotateSpeed = 0.45;

  // Neutral tone mapping keeps the colours of the countries close to those of the legend.
  renderer.toneMapping = NeutralToneMapping;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = PCFShadowMap;
  // Soft light from all sides, with something to mirror in the water and in metal.
  const light = new PMREMGenerator(renderer);
  scene.environment = light.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.3;
  light.dispose();
  // The sun moves with the camera, so the side looked at is always lit. It throws the shadows.
  const sun = new DirectionalLight(0xfff6ea, 1.9);
  sun.position.set(-2.6, 2.6, 1.2);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -1.3, right: 1.3, top: 1.3, bottom: -1.3, near: 1, far: 9 });
  sun.shadow.normalBias = 0.006;
  sun.shadow.radius = 3;
  camera.add(sun);
  const waves = seaNormals();
  waves.repeat.set(36, 18);
  const sea = new Mesh(
    new SphereGeometry(1, 128, 96),
    new MeshStandardMaterial({ map: seaColours(shapes), normalMap: waves, normalScale: new Vector2(0.35, 0.35), roughness: 0.42, metalness: 0.1 }),
  );
  sea.rotation.y = -Math.PI / 2; // the picture starts at 180 degrees west
  sea.receiveShadow = true;
  scene.add(camera, sun.target, new HemisphereLight(0xe4eeff, 0x39434c, 0.7), sea, atmosphere(false), atmosphere(true), stars());

  /** @type {Map<string, any>} */
  const countries = new Map();
  const land = new Group();
  const reliefMap = landNormals();
  const { plain, hatched } = hatching();
  const borderMaterial = new LineBasicMaterial({ color: 0x0a141b, transparent: true, opacity: 0.55 });
  const chosenMaterial = new LineBasicMaterial({ color: 0xffffff });
  for (const [id, path] of shapes) {
    if (!ringsOf(path).length) continue; // a dot at this scale (tiny islands); the lists still have it
    const { geometry, border } = countryGeometry(path);
    const material = new MeshStandardMaterial({ color: 0x3b464d, vertexColors: true, map: plain, normalMap: reliefMap, normalScale: new Vector2(0.5, 0.5), roughness: 0.82 });
    const mesh = new Mesh(geometry, material);
    mesh.userData.id = id;
    mesh.castShadow = mesh.receiveShadow = true;
    const line = new LineSegments(border, borderMaterial);
    mesh.add(line);
    land.add(mesh);
    countries.set(id, { mesh, material, line, path, area: areaOf(path), centre: centreOf(path), items: null, height: 0, toHeight: 0, colour: new Color(0x3b464d), toColour: new Color(0x3b464d) });
  }
  scene.add(land);

  // Many small models stand on every country: their number shows the value. They are placed when the file is read.
  const standing = new Group();
  scene.add(standing);
  /** @type {Record<string, { geometry: any, material: any }[]>} */
  let kinds = {};
  /** The layout that stands on the globe now, as text. @type {string | null} */
  let shown = null;
  /** @type {{ show: any, values: Map<string, any>, only: number } | null} */
  let asked = null;
  /** @type {{ meshes: any[], fill: (matrix: any, i: number) => void }[]} */
  let crowds = [];
  const UP = new Vector3(0, 1, 0), NORTH = new Vector3();
  const hidden = new Matrix4().makeScale(0, 0, 0);
  const matrix = new Matrix4(), at3 = new Vector3(), size3 = new Vector3();

  /** Models of one kind, one instanced mesh for each of its materials. */
  function crowd(kind, colour, count) {
    const meshes = kinds[kind].map(({ geometry, material }) => {
      const own = material.clone();
      if (colour && (material.name === "figure" || material.name === "coin" || material.name === "water")) own.color.set(colour);
      const mesh = new InstancedMesh(geometry, own, count);
      mesh.castShadow = mesh.receiveShadow = true;
      mesh.frustumCulled = false;
      standing.add(mesh);
      return mesh;
    });
    return { meshes, fill: (m, i) => meshes.forEach((mesh) => mesh.setMatrixAt(i, m)) };
  }

  /** Lays out the places of all countries for the view `asked`; only when the view or the needed number changes. */
  function placeModels() {
    if (!asked || (asked.show && !kinds[asked.show.groups[0].kind])) return;
    const { show, values, only } = asked;
    const plan = new Map();
    for (const [id, v] of show ? values : []) {
      const c = countries.get(id);
      if (!c) continue;
      const starts = [0]; // every group begins behind the most places the one before ever needs
      for (const g of v.groups || []) starts.push(starts.at(-1) + Math.ceil(g.most));
      const count = v.share === undefined ? Math.max(4, starts.at(-1)) : Math.round(Math.min(SLOTS_MOST, Math.max(SLOTS_LEAST, c.area / SLOT_AREA)));
      plan.set(id, [count, ...starts]);
    }
    const key = JSON.stringify([show, [...plan]]);
    if (key !== shown) {
      const first = shown === null || JSON.stringify(JSON.parse(shown)[0]) !== JSON.stringify(show);
      shown = key;
      for (const old of crowds) for (const mesh of old.meshes) mesh.material.dispose(), mesh.dispose();
      standing.clear();
      crowds = [];
      let from = 0;
      for (const [id, c] of countries) {
        const before = c.items;
        c.items = null;
        if (!plan.has(id)) continue;
        const { places, gap } = layout(id, c.path, c.centre, plan.get(id)[0]);
        c.items = {
          from, size: Math.min(ITEM_SIZE, gap * RAD * ITEM_ROOM), starts: plan.get(id).slice(1), now: !first && before ? before.now : show.groups.map(() => 0), to: show.groups.map(() => 0),
          places: places.map(([lon, lat]) => {
            // Seen from the front the models would show only their tops. So they lean to the north, as on a picture map.
            const up = new Vector3(...onSphere(lon, lat, 1));
            NORTH.copy(UP).addScaledVector(up, -up.y).normalize();
            const lean = Math.max(30, Math.min(50, 60 - lat)) * RAD;
            const axis = up.clone().multiplyScalar(Math.cos(lean)).addScaledVector(NORTH, Math.sin(lean)).normalize();
            const right = new Vector3().crossVectors(UP, up).normalize();
            const turn = new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(right, axis, new Vector3().crossVectors(right, axis)));
            return { up, turn };
          }),
        };
        from += places.length;
      }
      if (show && from) {
        for (const g of show.groups) crowds.push(crowd(g.kind, g.colour, from));
      }
    }
    for (const [id, c] of countries) {
      const v = values.get(id);
      if (c.items && v) c.items.to = v.share === undefined ? v.groups.map((g) => g.count) : [Math.max(0, Math.min(1, v.share)) * c.items.places.length, 0];
    }
    crowds.forEach((one, n) => one.meshes.forEach((mesh) => (mesh.visible = only < 0 || only === n)));
    moving = 0.9;
  }
  new GLTFLoader().parse(
    modelBytes.buffer.slice(modelBytes.byteOffset, modelBytes.byteOffset + modelBytes.byteLength),
    "",
    (file) => {
      const read = {};
      for (const o of file.scene.children) {
        read[o.name] = [];
        o.traverse((part) => {
          if (!part.isMesh) return;
          if (part.material.name === "flame") part.material.emissive.set(0xff7a18);
          read[o.name].push({ geometry: part.geometry, material: part.material });
        });
      }
      kinds = read;
      placeModels();
    },
    (e) => console.warn("globe models:", e),
  );

  let wanted = true; // something changed, draw the next frame
  // The graphics driver prepares the materials in the background (seconds on some computers); the page stays usable.
  let ready = false;
  const start = () => (ready = true);
  renderer.compileAsync(scene, camera).then(start, start);
  let active = false;
  let moving = 0; // frames of colour and height still to go
  /** @type {{ from: Vector3, to: Vector3, k: number } | null} */
  let flight = null;
  let last = 0;

  function resize() {
    const w = box.clientWidth, h = box.clientHeight;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // Narrow screens: a wider view, so the whole globe stays visible.
    camera.fov = w < h ? 38 * Math.min(1.5, h / w) : 38;
    camera.updateProjectionMatrix();
    wanted = true;
  }
  new ResizeObserver(resize).observe(box);

  /**
   * A country at its height, with its models on top. Every group has its `now` models from its start on; the last of
   * them is only partly there, and then its picture has that part of the size (so 0.3 of a model looks like 0.3). With a
   * share there is one group for it, and the second fills what is left of all places.
   */
  function place(c) {
    const k = 1 + RAISE * c.height;
    c.mesh.scale.setScalar(k);
    if (!c.items || !crowds.length) return;
    const { from, places, size, now, starts } = c.items;
    const shares = starts.length === 1;
    const part = (/** @type {number} */ n, /** @type {number} */ i) => {
      const k = i - (starts[n] || 0); // before its start a group has nothing
      return k < 0 ? 0 : Math.max(0, Math.min(1, now[n] - k));
    };
    places.forEach(({ up, turn }, i) => {
      crowds.forEach((one, n) => {
        const s = size * Math.sqrt(shares && n === 1 ? 1 - part(0, i) : part(n, i));
        if (s < 1e-4) return one.fill(hidden, from + i);
        one.fill(matrix.compose(at3.copy(up).multiplyScalar(LAND * k), turn, size3.setScalar(s)), from + i);
      });
    });
  }
  const step = (/** @type {number} */ now) => {
    if (!active) return;
    requestAnimationFrame(step);
    if (!ready) return void (last = now);
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    if (moving > 0) {
      moving = Math.max(0, moving - dt);
      const k = moving === 0 || options.calm ? 1 : 1 - Math.exp(-dt * 7);
      for (const c of countries.values()) {
        c.height += (c.toHeight - c.height) * k;
        c.colour.lerp(c.toColour, k);
        c.material.color.copy(c.colour);
        if (c.items) c.items.now = c.items.now.map((x, n) => x + (c.items.to[n] - x) * k);
        place(c);
      }
      for (const one of crowds) for (const mesh of one.meshes) mesh.instanceMatrix.needsUpdate = true;
      wanted = true;
    }
    if (flight) {
      flight.k = options.calm ? 1 : Math.min(1, flight.k + dt / 0.9);
      const e = flight.k * flight.k * (3 - 2 * flight.k);
      const distance = camera.position.length();
      // Along the great circle; opposite points have no single one, a small nudge picks one.
      const angle = flight.from.angleTo(flight.to);
      const p = angle < 1e-4 ? flight.to.clone() : flight.from.clone().multiplyScalar(Math.sin((1 - e) * angle)).addScaledVector(flight.to, Math.sin(e * angle)).normalize();
      camera.position.copy(p.multiplyScalar(distance));
      if (flight.k === 1) flight = null;
      wanted = true;
    }
    if (controls.update(dt)) wanted = true;
    if (!wanted) return;
    wanted = false;
    if (!options.calm) waves.offset.set(now * 4e-6, now * 2.5e-6); // the water moves only while something else does
    renderer.render(scene, camera);
  };
  controls.addEventListener("change", () => (wanted = true));
  controls.addEventListener("start", () => {
    options.onTouch();
    controls.autoRotate = false;
    flight = null;
  });

  const ray = new Raycaster();
  function at(/** @type {PointerEvent} */ e) {
    const b = canvas.getBoundingClientRect();
    ray.setFromCamera(new Vector2(((e.clientX - b.left) / b.width) * 2 - 1, 1 - ((e.clientY - b.top) / b.height) * 2), camera);
    const hit = ray.intersectObjects([sea, ...land.children], false)[0];
    return hit && hit.object !== sea ? hit.object.userData.id : null;
  }
  let down = [0, 0];
  let hoverFrame = 0;
  canvas.addEventListener("pointerdown", (e) => (down = [e.clientX, e.clientY]));
  canvas.addEventListener("pointerup", (e) => {
    if (Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 6) return; // turned, not clicked
    const id = at(e);
    if (id) options.onPick(id);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (hoverFrame || e.buttons) return;
    hoverFrame = requestAnimationFrame(() => {
      hoverFrame = 0;
      const id = at(e);
      canvas.style.cursor = id ? "pointer" : "grab";
      options.onHover(id, e.offsetX, e.offsetY);
    });
  });
  canvas.addEventListener("pointerleave", () => options.onHover(null, 0, 0));

  /** @type {string | null} */
  let chosen = null;
  resize();
  return {
    canvas,
    /** Colour ("#rrggbb"), height (0-1) and hatching of every country; one that is missing gets `none` and height 0. */
    setValues(/** @type {Map<string, { colour: string, height: number, hatched: boolean }>} */ values, /** @type {string} */ none) {
      for (const [id, c] of countries) {
        const v = values.get(id);
        c.toColour.set(v ? v.colour : none);
        c.toHeight = v ? v.height : 0;
        c.material.map = v && v.hatched ? hatched : plain;
      }
      moving = 0.9;
    },
    /**
     * Puts models on the countries, in one or more groups (null for none). A country has `groups` with the number of its
     * models (`count`, in no year above `most`), or a `share` (0-1) of its places for the first group and the rest for
     * the second. `only` shows just one group, -1 all.
     * @param {{ groups: { kind: string, colour?: string }[] } | null} show
     * @param {Map<string, { groups?: { count: number, most: number }[], share?: number }>} values
     * @param {number} only
     */
    setModels(show, values, only) {
      asked = { show, values, only };
      placeModels();
    },
    /** Marks country `id` and, with `fly`, turns the globe to it. */
    select(/** @type {string} */ id, /** @type {boolean} */ fly) {
      if (chosen && countries.has(chosen)) countries.get(chosen).line.material = borderMaterial;
      chosen = id;
      const c = countries.get(id);
      wanted = true;
      if (!c) return;
      c.line.material = chosenMaterial;
      if (!fly) return;
      controls.autoRotate = false;
      flight = { from: camera.position.clone().normalize(), to: new Vector3(...onSphere(c.centre.lon, Math.max(-60, Math.min(60, c.centre.lat)), 1)), k: 0 };
    },
    /** Lets the globe turn on its own, from the distance that shows all of it; not for people who want less motion. */
    spin() {
      flight = null;
      controls.autoRotate = !options.calm;
      const p = camera.position;
      p.set(...onSphere(Math.atan2(p.x, p.z) / RAD, 18, 3.3));
      wanted = true;
    },
    /** Turns the globe by degrees (arrow keys) or moves closer (`zoom` < 1). */
    turn(/** @type {number} */ lon, /** @type {number} */ lat, zoom = 1) {
      controls.autoRotate = false;
      flight = null;
      const p = camera.position, r = Math.min(controls.maxDistance, Math.max(controls.minDistance, p.length() * zoom));
      const a = Math.atan2(p.x, p.z) / RAD + lon;
      const b = Math.max(-85, Math.min(85, Math.asin(p.y / p.length()) / RAD + lat));
      p.set(...onSphere(a, b, r));
      wanted = true;
    },
    /** Draws only while the topic is open and the page is visible. */
    setActive(/** @type {boolean} */ on) {
      if (on === active) return;
      active = on;
      if (!on) return;
      last = performance.now();
      wanted = true;
      resize();
      requestAnimationFrame(step);
    },
  };
}
