"""Builds the small models on the globe (web/globe/models.glb) with Blender (docs/globe.md).

Six objects made of simple shapes, with plain colours and no textures: town, factory, wheat, water_tower, trees, tent.
Each stands on the origin, fits into a circle of radius 0.6 and is about 1 high. Own work, no outside assets.

    blender --background --factory-startup --python tools/make_globe_models.py [-- <picture.png>]

With a file name behind `--` it also renders the six models side by side, to look at.
Written for Blender 5.3; the page uses the file as it is, nobody needs Blender to build the page.
"""

import math
import os
import random
import sys

import bpy

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "web", "globe", "models.glb")

COLOURS = {
    "wall": (0.80, 0.74, 0.64),
    "roof": (0.62, 0.20, 0.13),
    "tower": (0.42, 0.52, 0.64),
    "concrete": (0.50, 0.51, 0.52),
    "smoke": (0.72, 0.72, 0.74),
    "brick": (0.45, 0.20, 0.14),
    "straw": (0.85, 0.60, 0.14),
    "stem": (0.55, 0.50, 0.13),
    "steel": (0.55, 0.62, 0.68),
    "water": (0.10, 0.40, 0.80),
    "leaf": (0.07, 0.32, 0.12),
    "leaf_light": (0.14, 0.44, 0.15),
    "trunk": (0.25, 0.14, 0.07),
    "canvas": (0.86, 0.86, 0.82),
    "dark": (0.10, 0.12, 0.14),
}
materials = {}


def material(name):
    if name not in materials:
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        shader = m.node_tree.nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = (*COLOURS[name], 1)
        shader.inputs["Roughness"].default_value = 0.85
        m.diffuse_color = (*COLOURS[name], 1)
        materials[name] = m
    return materials[name]


def finish(colour):
    """Gives the shape just made its colour."""
    o = bpy.context.object
    o.data.materials.append(material(colour))
    return o


def box(x, y, z, sx, sy, sz, colour, turn=0.0):
    """A box with its foot at height z."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=(x, y, z + sz / 2), rotation=(0, 0, turn))
    bpy.context.object.scale = (sx, sy, sz)
    return finish(colour)


def cone(x, y, z, r1, r2, h, colour, sides=8, turn=0.0):
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=r1, radius2=r2, depth=h, location=(x, y, z + h / 2), rotation=(0, 0, turn))
    return finish(colour)


def ball(x, y, z, r, colour):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=r, location=(x, y, z))
    return finish(colour)


def prism(x, y, z, sx, sy, h, colour):
    """A gable roof (or tent) along y with its foot at height z."""
    a, b = sx / 2, sy / 2
    points = [(-a, -b, 0), (a, -b, 0), (0, -b, h), (-a, b, 0), (a, b, 0), (0, b, h)]
    faces = [(0, 1, 2), (4, 3, 5), (1, 4, 5, 2), (3, 0, 2, 5), (0, 3, 4, 1)]
    mesh = bpy.data.meshes.new("prism")
    mesh.from_pydata(points, [], faces)
    o = bpy.data.objects.new("prism", mesh)
    bpy.context.collection.objects.link(o)
    o.location = (x, y, z)
    bpy.context.view_layer.objects.active = o
    return finish(colour)


def house(x, y, s):
    box(x, y, 0, 0.26 * s, 0.30 * s, 0.20 * s, "wall")
    prism(x, y, 0.20 * s, 0.32 * s, 0.34 * s, 0.16 * s, "roof")


def town():
    box(0.02, 0.05, 0, 0.24, 0.24, 1.0, "tower")
    box(-0.26, 0.20, 0, 0.20, 0.20, 0.66, "concrete")
    box(0.30, 0.22, 0, 0.18, 0.22, 0.50, "tower")
    for x, y, s in [(-0.32, -0.20, 1.0), (0.02, -0.34, 1.1), (0.34, -0.18, 1.0)]:
        house(x, y, s)


def factory():
    box(0.05, 0, 0, 0.80, 0.50, 0.30, "concrete")
    for x in (-0.20, 0.07, 0.34):
        prism(x, 0, 0.30, 0.26, 0.50, 0.14, "steel")
    for x, h in ((-0.42, 0.80), (-0.42, 0.64)):
        cone(x, 0.16 if h > 0.7 else -0.14, 0, 0.09, 0.06, h, "brick", 10)
    for x, y, z, r in ((-0.40, 0.16, 0.88, 0.08), (-0.32, 0.18, 0.99, 0.10), (-0.39, -0.14, 0.72, 0.07)):
        ball(x, y, z, r, "smoke")


def wheat():
    rnd = random.Random(3)
    for i in range(9):
        a = i * 2.4
        r = 0.13 * math.sqrt(i)
        x, y, h = r * math.cos(a), r * math.sin(a), 0.62 + 0.14 * rnd.random()
        cone(x, y, 0, 0.018, 0.014, h, "stem", 5)
        cone(x, y, h - 0.04, 0.045, 0.065, 0.14, "straw", 6)
        cone(x, y, h + 0.10, 0.065, 0.0, 0.18, "straw", 6)


def water_tower():
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        cone(0.24 * math.cos(a), 0.24 * math.sin(a), 0, 0.035, 0.035, 0.56, "steel", 6)
    cone(0, 0, 0, 0.05, 0.05, 0.56, "steel", 8)
    cone(0, 0, 0.54, 0.34, 0.36, 0.28, "water", 14)
    cone(0, 0, 0.82, 0.39, 0.0, 0.18, "steel", 14)


def trees():
    for x, y, s, c in ((0, 0.10, 1.0, "leaf"), (-0.30, -0.12, 0.78, "leaf_light"), (0.30, -0.10, 0.70, "leaf"), (0.02, -0.34, 0.55, "leaf_light")):
        cone(x, y, 0, 0.05 * s, 0.04 * s, 0.24 * s, "trunk", 6)
        for z, r, h in ((0.18, 0.27, 0.42), (0.40, 0.21, 0.36), (0.62, 0.15, 0.38)):
            cone(x, y, z * s, r * s, 0, h * s, c, 8)


def tent():
    prism(0, 0, 0, 0.90, 0.95, 0.72, "canvas")
    prism(0, -0.485, 0, 0.34, 0.02, 0.52, "dark")
    box(0, 0, 0, 0.03, 1.02, 0.02, "trunk")
    cone(0, 0.45, 0, 0.02, 0.02, 0.95, "trunk", 6)
    box(0.10, 0.45, 0.80, 0.20, 0.015, 0.13, "water")


def build(name, make):
    """Runs `make`, joins its shapes into one object at the origin and names it."""
    before = set(bpy.data.objects)
    make()
    parts = [o for o in bpy.data.objects if o not in before]
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    o = bpy.context.object
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    o.name = o.data.name = name
    bpy.ops.object.shade_flat()
    return o


def picture(path, objects):
    """Renders the models side by side (only to look at)."""
    scene = bpy.context.scene
    for i, o in enumerate(objects):
        o.location.x = (i - 2.5) * 1.35
    bpy.ops.object.light_add(type="SUN", rotation=(0.7, 0.2, 0.5))
    bpy.context.object.data.energy = 3
    bpy.ops.object.camera_add(location=(0, -9, 4.2), rotation=(math.radians(67), 0, 0))
    camera = bpy.context.object
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = 8.4
    scene.camera = camera
    scene.world = scene.world or bpy.data.worlds.new("World")
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 16
    scene.render.resolution_x, scene.render.resolution_y = 1200, 300
    scene.view_settings.view_transform = "Standard"
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


bpy.ops.wm.read_factory_settings(use_empty=True)
models = [build(f.__name__, f) for f in (town, factory, wheat, water_tower, trees, tent)]
bpy.ops.object.select_all(action="SELECT")
bpy.ops.export_scene.gltf(filepath=OUT, export_format="GLB", export_texcoords=False, export_animations=False, export_yup=True)
print("written:", OUT, os.path.getsize(OUT), "bytes,", sum(len(o.data.polygons) for o in models), "faces")
if "--" in sys.argv and sys.argv[sys.argv.index("--") + 1 :]:
    picture(os.path.abspath(sys.argv[sys.argv.index("--") + 1]), models)
