"""Builds the small models on the globe (web/globe/models.glb) with Blender (docs/globe.md).

Eight objects made of few simple shapes, with plain colours and baked shade, no pictures: person, tree, chimney, sheaf,
drop, coins, candle, tent. The page puts hundreds of each on the globe, so none has more than about 250 faces.
Each stands on the origin and is about 1 high; its front looks to -y. Own work, no outside assets.

    blender --background --factory-startup --python tools/make_globe_models.py [-- <picture.png>]

With a file name behind `--` it also renders the eight models side by side, to look at.
Written for Blender 5.3; the page uses the file as it is, nobody needs Blender to build the page.
"""

import math
import os
import sys

import bpy

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "web", "globe", "models.glb")

# Colour, roughness and metalness.
COLOURS = {
    "figure": ((0.90, 0.88, 0.84), 0.6, 0.0),
    "leaf": ((0.05, 0.27, 0.09), 0.85, 0.0),
    "leaf_light": ((0.12, 0.40, 0.11), 0.85, 0.0),
    "trunk": ((0.25, 0.13, 0.06), 0.95, 0.0),
    "brick": ((0.50, 0.19, 0.12), 0.9, 0.0),
    "concrete": ((0.50, 0.51, 0.52), 0.9, 0.0),
    "smoke": ((0.80, 0.80, 0.82), 1.0, 0.0),
    "straw": ((0.90, 0.58, 0.10), 0.7, 0.0),
    "stem": ((0.50, 0.50, 0.12), 0.8, 0.0),
    "water": ((0.05, 0.32, 0.75), 0.15, 0.1),
    "coin": ((0.95, 0.93, 0.90), 0.35, 0.3),
    "sign": ((0.10, 0.09, 0.08), 0.7, 0.0),
    "flame": ((1.00, 0.55, 0.08), 0.6, 0.0),
    "canvas": ((0.95, 0.42, 0.12), 0.95, 0.0),
    "dark": ((0.06, 0.07, 0.08), 0.9, 0.0),
}
materials = {}


def material(name):
    if name not in materials:
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        shader = m.node_tree.nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = (*COLOURS[name][0], 1)
        shader.inputs["Roughness"].default_value = COLOURS[name][1]
        shader.inputs["Metallic"].default_value = COLOURS[name][2]
        m.diffuse_color = (*COLOURS[name][0], 1)
        materials[name] = m
    return materials[name]


def finish(colour):
    """Gives the shape just made its colour."""
    o = bpy.context.object
    o.data.materials.append(material(colour))
    return o


def box(x, y, z, sx, sy, sz, colour, turn=0.0, edge=0.012):
    """A box with its foot at height z; its edges are cut a little so they catch the light."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=(x, y, z + sz / 2), rotation=(0, 0, turn))
    o = bpy.context.object
    o.scale = (sx, sy, sz)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    if edge and min(sx, sy, sz) > 3 * edge:
        bevel = o.modifiers.new("bevel", "BEVEL")
        bevel.width, bevel.segments = edge, 1
        bpy.ops.object.modifier_apply(modifier="bevel")
    return finish(colour)


def cone(x, y, z, r1, r2, h, colour, sides=8, turn=0.0):
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=r1, radius2=r2, depth=h, location=(x, y, z + h / 2), rotation=(0, 0, turn))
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


def person():
    """The page gives the figure its colour, so it is light here."""
    cone(0, 0, 0, 0.17, 0.11, 0.62, "figure", 8)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=8, ring_count=5, radius=0.16, location=(0, 0, 0.80))
    finish("figure")


def tree():
    cone(0, 0, 0, 0.06, 0.05, 0.22, "trunk", 5)
    for k, (z, r, h) in enumerate(((0.16, 0.34, 0.42), (0.40, 0.27, 0.36), (0.63, 0.19, 0.37))):
        cone(0, 0, z, r, 0.0, h, "leaf" if k % 2 == 0 else "leaf_light", 7, turn=k * 0.4)


def chimney():
    box(0.14, 0, 0, 0.42, 0.34, 0.26, "brick", edge=0)
    prism(0.14, 0, 0.26, 0.42, 0.34, 0.12, "concrete")
    cone(-0.18, 0, 0, 0.10, 0.065, 0.68, "brick", 8)
    for x, z, r in ((-0.17, 0.76, 0.08), (-0.10, 0.88, 0.11)):
        bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=r, location=(x, 0, z))
        finish("smoke")


def sheaf():
    cone(0, 0, 0, 0.20, 0.09, 0.42, "stem", 7)
    cone(0, 0, 0.38, 0.10, 0.10, 0.06, "trunk", 7)
    cone(0, 0, 0.42, 0.09, 0.22, 0.24, "straw", 7)
    for k in range(5):
        a = k * 2 * math.pi / 5
        cone(0.13 * math.cos(a), 0.13 * math.sin(a), 0.62, 0.075, 0.0, 0.34, "straw", 5)
    cone(0, 0, 0.62, 0.08, 0.0, 0.40, "straw", 5)


def drop():
    bpy.ops.mesh.primitive_uv_sphere_add(segments=12, ring_count=9, radius=0.30, location=(0, 0, 0.30))
    o = finish("water")
    for v in o.data.vertices:  # the upper half is drawn out to a tip
        if v.co.z > 0:
            f = v.co.z / 0.30
            v.co.z = 0.70 * f
            v.co.x, v.co.y = v.co.x * (1 - 0.35 * f), v.co.y * (1 - 0.35 * f)


def coins():
    """A stack of coins and one that stands on it with a dollar sign. The page gives them their colour."""
    for k in range(3):
        cone(0.02 * (k % 2), 0, 0.09 * k, 0.33, 0.33, 0.075, "coin", 14)
    bpy.ops.mesh.primitive_cylinder_add(vertices=18, radius=0.36, depth=0.09, location=(0, 0, 0.64), rotation=(math.pi / 2, 0, 0))
    finish("coin")
    for x, z, w, h in ((0, 0.82, 0.26, 0.05), (0, 0.64, 0.26, 0.05), (0, 0.46, 0.26, 0.05), (-0.105, 0.73, 0.05, 0.18), (0.105, 0.55, 0.05, 0.18), (0, 0.64, 0.045, 0.54)):
        for side in (-0.05, 0.05):
            box(x if side < 0 else -x, side, z - h / 2, w, 0.02, h, "sign", edge=0)


def candle():
    cone(0, 0, 0, 0.17, 0.15, 0.55, "figure", 10)
    cone(0, 0, 0.55, 0.012, 0.010, 0.08, "dark", 4)
    cone(0, 0, 0.60, 0.05, 0.09, 0.10, "flame", 7)
    cone(0, 0, 0.70, 0.09, 0.0, 0.28, "flame", 7)


def tent():
    prism(0, 0, 0, 0.72, 0.76, 0.62, "canvas")
    prism(0, -0.385, 0, 0.30, 0.02, 0.44, "dark")
    cone(0, -0.38, 0, 0.018, 0.014, 0.74, "trunk", 4)


def shade(o):
    """Bakes how much of the sky each corner sees into its colour: dark in the corners, bright outside."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 64
    scene.world = scene.world or bpy.data.worlds.new("World")
    scene.world.light_settings.distance = 0.35
    colours = o.data.color_attributes.new("Color", "BYTE_COLOR", "CORNER")
    o.data.color_attributes.active_color = colours
    scene.render.bake.target = "VERTEX_COLORS"
    bpy.ops.object.bake(type="AO")
    for c in colours.data:
        g = 0.35 + 0.65 * c.color[0]
        c.color = (g, g, g, 1)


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
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(35))
    shade(o)
    o.hide_render = True  # not in the way of the next one
    return o


def picture(path, objects):
    """Renders the models side by side (only to look at)."""
    scene = bpy.context.scene
    for i, o in enumerate(objects):
        o.location.x = (i - 3.5) * 1.0
        o.hide_render = False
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
models = [build(f.__name__, f) for f in (person, tree, chimney, sheaf, drop, coins, candle, tent)]
bpy.ops.object.select_all(action="SELECT")
bpy.ops.export_scene.gltf(filepath=OUT, export_format="GLB", export_animations=False, export_yup=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False)
print("written:", OUT, os.path.getsize(OUT), "bytes,", sum(len(o.data.polygons) for o in models), "faces")
if "--" in sys.argv and sys.argv[sys.argv.index("--") + 1 :]:
    picture(os.path.abspath(sys.argv[sys.argv.index("--") + 1]), models)
