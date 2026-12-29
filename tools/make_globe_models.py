"""Builds the small models on the globe (web/globe/models.glb) with Blender (docs/globe.md).

Six objects made of simple shapes, with plain colours and baked shade, no pictures: town, factory, wheat, water_tower, trees, tent.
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

# Colour, roughness and metalness. The fine structure (bricks, tiles, windows ...) is added by the page
# (web/globe/surfaces.mjs) by the name of the material.
COLOURS = {
    "wall": ((0.80, 0.70, 0.56), 0.9, 0.0),
    "roof": ((0.62, 0.17, 0.09), 0.7, 0.0),
    "tower": ((0.55, 0.64, 0.74), 0.25, 0.35),
    "concrete": ((0.50, 0.51, 0.52), 0.9, 0.0),
    "smoke": ((0.80, 0.80, 0.82), 1.0, 0.0),
    "brick": ((0.50, 0.19, 0.12), 0.9, 0.0),
    "straw": ((0.90, 0.58, 0.10), 0.7, 0.0),
    "stem": ((0.50, 0.50, 0.12), 0.8, 0.0),
    "steel": ((0.62, 0.67, 0.72), 0.35, 0.8),
    "water": ((0.05, 0.32, 0.75), 0.15, 0.1),
    "leaf": ((0.05, 0.27, 0.09), 0.85, 0.0),
    "leaf_light": ((0.12, 0.40, 0.11), 0.85, 0.0),
    "trunk": ((0.25, 0.13, 0.06), 0.95, 0.0),
    "canvas": ((0.88, 0.85, 0.76), 0.95, 0.0),
    "earth": ((0.26, 0.17, 0.09), 1.0, 0.0),
    "grass": ((0.16, 0.34, 0.09), 1.0, 0.0),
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


def ball(x, y, z, r, colour):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=r, location=(x, y, z))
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


def ground(colour, r=0.56):
    """A thin round plate under a model, so it stands on something."""
    cone(0, 0, -0.03, r, r * 0.94, 0.045, colour, 24)


def house(x, y, s, turn=0.0):
    box(x, y, 0, 0.24 * s, 0.28 * s, 0.18 * s, "wall")
    prism(x, y, 0.18 * s, 0.32 * s, 0.34 * s, 0.16 * s, "roof")
    box(x + 0.07 * s, y + 0.06 * s, 0.22 * s, 0.04 * s, 0.04 * s, 0.16 * s, "brick", edge=0)
    box(x, y - 0.141 * s, 0, 0.055 * s, 0.01, 0.11 * s, "dark", edge=0)


def small_tree(x, y, s):
    cone(x, y, 0, 0.022 * s, 0.016 * s, 0.10 * s, "trunk", 6)
    ball(x, y, 0.15 * s, 0.075 * s, "leaf_light")


def town():
    ground("grass")
    for x, y, w, h in [(0.02, 0.06, 0.21, 0.98), (-0.24, 0.20, 0.17, 0.64), (0.27, 0.22, 0.17, 0.78), (0.03, 0.34, 0.15, 0.50)]:
        box(x, y, 0, w, w, h, "tower")
        box(x, y, h, w * 0.6, w * 0.6, 0.035, "concrete", edge=0)
    cone(0.02, 0.06, 1.0, 0.008, 0.002, 0.16, "steel", 5)
    for x, y, s in [(-0.33, -0.10, 0.9), (-0.10, -0.24, 1.0), (0.18, -0.22, 0.95), (0.40, -0.06, 0.8), (0.04, -0.44, 0.7)]:
        house(x, y, s)
    for x, y, s in [(-0.28, -0.32, 1.0), (0.32, -0.34, 1.1), (-0.44, 0.08, 0.9), (0.44, 0.16, 0.9), (-0.12, 0.42, 0.9)]:
        small_tree(x, y, s)


def factory():
    ground("concrete", 0.60)
    box(0.09, 0.02, 0, 0.78, 0.48, 0.26, "brick")
    for x in (-0.17, 0.09, 0.35):
        prism(x, 0.02, 0.26, 0.255, 0.48, 0.15, "steel")
    for x in (-0.20, 0.02, 0.24):
        box(x + 0.07, -0.225, 0.09, 0.13, 0.012, 0.10, "tower", edge=0)
    for y, h in ((0.17, 0.82), (-0.13, 0.66)):
        cone(-0.41, y, 0, 0.085, 0.055, h, "brick", 16)
        cone(-0.41, y, h - 0.07, 0.066, 0.064, 0.05, "wall", 16)
    cone(0.30, -0.36, 0, 0.10, 0.10, 0.20, "steel", 18)
    cone(0.30, -0.36, 0.20, 0.10, 0.0, 0.05, "steel", 18)
    for x, y, z, r in ((-0.40, 0.17, 0.90, 0.07), (-0.33, 0.19, 1.00, 0.09), (-0.22, 0.22, 1.09, 0.11), (-0.38, -0.13, 0.74, 0.06), (-0.30, -0.12, 0.83, 0.08)):
        ball(x, y, z, r, "smoke")


def wheat():
    ground("earth", 0.50)
    rnd = random.Random(3)
    for i in range(17):
        a = i * 2.4
        r = 0.105 * math.sqrt(i)
        x, y, h = r * math.cos(a), r * math.sin(a), 0.56 + 0.18 * rnd.random()
        cone(x, y, 0, 0.014, 0.010, h, "stem", 5)
        for k in range(4):  # the grains in rings, narrower towards the tip
            cone(x, y, h - 0.03 + k * 0.062, 0.050 - k * 0.009, 0.026 - k * 0.005, 0.075, "straw", 6, turn=k * 0.5)
        cone(x, y, h + 0.20, 0.008, 0.0, 0.12, "straw", 4)


def water_tower():
    ground("grass", 0.46)
    for k in range(6):
        a = k * math.pi / 3
        cone(0.24 * math.cos(a), 0.24 * math.sin(a), 0, 0.026, 0.022, 0.58, "steel", 8)
    for z in (0.18, 0.38):
        bpy.ops.mesh.primitive_torus_add(major_segments=24, minor_segments=5, major_radius=0.24, minor_radius=0.011, location=(0, 0, z))
        finish("steel")
    cone(0, 0, 0, 0.045, 0.045, 0.58, "steel", 10)
    cone(0, 0, 0.52, 0.20, 0.36, 0.08, "steel", 28)
    cone(0, 0, 0.60, 0.36, 0.36, 0.23, "water", 28)
    for z in (0.60, 0.81):
        cone(0, 0, z, 0.372, 0.372, 0.022, "steel", 28)
    cone(0, 0, 0.832, 0.39, 0.03, 0.15, "steel", 28)
    ball(0, 0, 0.99, 0.03, "steel")


def trees():
    ground("grass")
    rnd = random.Random(5)
    for x, y, s, c in (
        (0, 0.08, 1.0, "leaf"), (-0.31, -0.06, 0.74, "leaf_light"), (0.31, -0.02, 0.78, "leaf"), (0.05, -0.32, 0.56, "leaf_light"),
        (-0.20, 0.33, 0.66, "leaf"), (0.24, 0.34, 0.60, "leaf_light"), (-0.26, -0.34, 0.46, "leaf"),
    ):
        cone(x, y, 0, 0.045 * s, 0.032 * s, 0.24 * s, "trunk", 8)
        for k in range(5):
            r, z = 0.25 - k * 0.042, 0.15 + k * 0.155
            o = cone(x, y, z * s, r * s, 0.015 * s, 0.25 * s, c, 11, turn=rnd.random())
            for v in o.data.vertices:  # ragged lower edge
                if v.co.z < 0:
                    f = 0.82 + 0.3 * rnd.random()
                    v.co.x, v.co.y, v.co.z = v.co.x * f, v.co.y * f, v.co.z - 0.03 * s * rnd.random()


def tent():
    ground("earth", 0.62)
    prism(0, 0, 0.015, 0.84, 0.86, 0.66, "canvas")
    prism(0, -0.435, 0.015, 0.34, 0.02, 0.50, "dark")
    for sign in (-1, 1):  # the open flaps of the entrance
        prism(sign * 0.20, -0.46, 0.015, 0.10, 0.03, 0.42, "canvas")
        for y in (-0.36, 0, 0.36):
            cone(sign * 0.50, y, 0, 0.014, 0.010, 0.07, "trunk", 5)
    cone(0, 0.43, 0, 0.018, 0.014, 0.96, "trunk", 8)
    cone(0, -0.43, 0, 0.018, 0.014, 0.72, "trunk", 8)
    box(0.11, 0.43, 0.80, 0.20, 0.012, 0.13, "water", edge=0)
    box(-0.44, -0.30, 0, 0.12, 0.10, 0.09, "wall")
    box(-0.42, -0.42, 0, 0.09, 0.08, 0.07, "trunk")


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
    # Pictures are laid on from six sides, 0.5 units wide; tree tops and grain stay flat like cut paper.
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.cube_project(cube_size=0.5, scale_to_bounds=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.shade_smooth_by_angle(angle=math.radians(35))
    shade(o)
    o.hide_render = True  # not in the way of the next one
    return o


def picture(path, objects):
    """Renders the models side by side (only to look at)."""
    scene = bpy.context.scene
    for i, o in enumerate(objects):
        o.location.x = (i - 2.5) * 1.35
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
models = [build(f.__name__, f) for f in (town, factory, wheat, water_tower, trees, tent)]
bpy.ops.object.select_all(action="SELECT")
bpy.ops.export_scene.gltf(filepath=OUT, export_format="GLB", export_animations=False, export_yup=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False)
print("written:", OUT, os.path.getsize(OUT), "bytes,", sum(len(o.data.polygons) for o in models), "faces")
if "--" in sys.argv and sys.argv[sys.argv.index("--") + 1 :]:
    picture(os.path.abspath(sys.argv[sys.argv.index("--") + 1]), models)
