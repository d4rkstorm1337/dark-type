#!/usr/bin/env python3
"""Construit les modèles 3D de VOID LANCE dans Blender et les exporte en GLB.

Usage : blender -b --python tools/blender_build_assets.py
Sorties : assets/models/*.glb et assets/blender/void_lance_assets.blend
Coordonnées Blender : X = avant du vaisseau, Z = haut, -Y = face caméra.
(glTF convertit Z-up -> Y-up ; X reste X, -Y Blender devient +Z Bevy.)
"""
import bpy
import bmesh
import math
import os
import random
from math import radians, pi, sin, cos
from mathutils import Vector, Euler, noise

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TEX = os.path.join(ROOT, "assets", "textures")
OUT = os.path.join(ROOT, "assets", "models")
BLEND_DIR = os.path.join(ROOT, "assets", "blender")
os.makedirs(OUT, exist_ok=True)
os.makedirs(BLEND_DIR, exist_ok=True)

# ---------------------------------------------------------------------------
# Scène vide
# ---------------------------------------------------------------------------
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

MATS = {}
IMGS = {}


def img(name):
    if name not in IMGS:
        IMGS[name] = bpy.data.images.load(os.path.join(TEX, name), check_existing=True)
    return IMGS[name]


def make_mat(name, base=(1, 1, 1), metallic=0.3, roughness=0.35, tex=None, emission=None, strength=0.0):
    if name in MATS:
        return MATS[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*base, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if tex:
        node = m.node_tree.nodes.new("ShaderNodeTexImage")
        node.image = img(tex)
        node.location = (-420, 260)
        m.node_tree.links.new(node.outputs["Color"], bsdf.inputs["Base Color"])
    if emission is not None:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = strength
        bsdf.inputs["Base Color"].default_value = (emission[0] * 0.15, emission[1] * 0.15, emission[2] * 0.15, 1.0)
        if tex:
            for l in list(bsdf.inputs["Base Color"].links):
                m.node_tree.links.remove(l)
    MATS[name] = m
    return m


# Matériaux joueur
M_WHITE = make_mat("VL_HullWhite", tex="hull_white.png", metallic=0.35, roughness=0.30)
M_DARK = make_mat("VL_HullDark", tex="hull_dark.png", metallic=0.4, roughness=0.36)
M_RED = make_mat("VL_HullRed", tex="hull_red.png", metallic=0.32, roughness=0.32)
M_BLUE = make_mat("VL_Navy", base=(0.05, 0.14, 0.38), metallic=0.55, roughness=0.28)
M_GLASS = make_mat("VL_Glass", base=(0.015, 0.06, 0.16), metallic=0.65, roughness=0.04)
M_GOLD = make_mat("VL_Gold", tex="hull_gold.png", metallic=0.62, roughness=0.26)
# Matériaux ennemis / boss
M_EHULL = make_mat("VL_HullEnemy", tex="hull_enemy.png", metallic=0.38, roughness=0.34)
M_EDARK = make_mat("VL_EnemyDark", base=(0.045, 0.03, 0.085), metallic=0.45, roughness=0.42)
M_ETRIM = make_mat("VL_EnemyTrim", base=(0.5, 0.48, 0.64), metallic=0.62, roughness=0.25)
M_BOSS = make_mat("VL_HullBoss", tex="hull_boss.png", metallic=0.45, roughness=0.32)
M_BGOLD = make_mat("VL_BossGold", tex="hull_gold.png", metallic=0.66, roughness=0.24)
M_BDARK = make_mat("VL_BossDark", base=(0.035, 0.035, 0.05), metallic=0.5, roughness=0.38)
M_STEEL = make_mat("VL_Steel", base=(0.36, 0.38, 0.46), metallic=0.6, roughness=0.3)
M_ROCK = make_mat("VL_Rock", tex="rock.png", metallic=0.0, roughness=0.95)
# Émissifs (échelle glTF KHR_materials_emissive_strength)
M_CYAN = make_mat("VL_GlowCyan", emission=(0.12, 0.72, 1.0), strength=14.0)
M_BLUE = make_mat("VL_GlowBlue", emission=(0.08, 0.3, 1.0), strength=11.0)
M_ORANGE = make_mat("VL_GlowOrange", emission=(1.0, 0.32, 0.06), strength=15.0)
M_RED_G = make_mat("VL_GlowRed", emission=(1.0, 0.06, 0.05), strength=13.0)
M_GREEN = make_mat("VL_GlowGreen", emission=(0.12, 1.0, 0.3), strength=12.0)
M_MAGENTA = make_mat("VL_GlowMagenta", emission=(1.0, 0.1, 0.7), strength=12.0)
M_GLOW_GOLD = make_mat("VL_GlowGold", emission=(1.0, 0.68, 0.18), strength=13.0)
M_WHITE_G = make_mat("VL_GlowWhite", emission=(0.92, 0.96, 1.0), strength=12.0)


def rot_y(deg):
    return (0.0, radians(deg), 0.0)


def rot_x(deg):
    return (radians(deg), 0.0, 0.0)


def rot_z(deg):
    return (0.0, 0.0, radians(deg))


def rot_xyz(x=0, y=0, z=0):
    return (radians(x), radians(y), radians(z))


class Builder:
    def __init__(self):
        self.parts = []

    def _new_from_bm(self, bm, name, loc, mat, rot, scale, smooth=False):
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        if smooth:
            for p in me.polygons:
                p.use_smooth = True
        ob = bpy.data.objects.new(name, me)
        scene.collection.objects.link(ob)
        ob.location = loc
        ob.rotation_euler = Euler(rot, "XYZ")
        if isinstance(scale, (int, float)):
            scale = (scale, scale, scale)
        ob.scale = scale
        me.materials.append(mat)
        self.parts.append(ob)
        return ob

    def box(self, loc, size, mat, rot=(0, 0, 0), bevel=0.055):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        if bevel and bevel > 0:
            b = min(bevel, 0.42)
            bmesh.ops.bevel(bm, geom=list(bm.edges), offset=b, segments=2, profile=0.7, affect="EDGES")
        # size = dimensions pleines
        sx, sy, sz = size
        return self._new_from_bm(bm, "box", loc, mat, rot, (sx, sy, sz), smooth=False)

    def ell(self, loc, half, mat, rot=(0, 0, 0), seg=20, rings=12):
        bm = bmesh.new()
        bmesh.ops.create_uvsphere(bm, u_segments=seg, v_segments=rings, radius=1.0)
        return self._new_from_bm(bm, "ell", loc, mat, rot, half, smooth=True)

    def cyl(self, loc, radius, length, mat, rot=(0, 0, 0), radius2=None, seg=24, smooth=True):
        if isinstance(radius, (int, float)):
            radius = (radius, radius)
        if radius2 is None:
            radius2 = radius
        elif isinstance(radius2, (int, float)):
            radius2 = (radius2, radius2)
        bm = bmesh.new()
        bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            cap_tris=False,
            segments=seg,
            radius1=1.0,
            radius2=(radius2[0] / max(radius[0], 1e-5)),
            depth=1.0,
        )
        # Le rayon2 est mis à l'échelle par rx/ry : on crée plutôt un cône dédié via scale moyenne
        # Pour un cône à deux rayons distincts, on reconstruit le maillage.
        if radius2 != radius:
            bm.free()
            bm = bmesh.new()
            _make_cone_mesh(bm, radius[0], radius[1], radius2[0], radius2[1], length, seg)
            ob = self._new_from_bm(bm, "cone", loc, mat, rot, (1.0, 1.0, 1.0), smooth=smooth)
            return ob
        return self._new_from_bm(bm, "cyl", loc, mat, rot, (radius[0], radius[1], length), smooth=smooth)

    def cone(self, loc, radius, length, mat, rot=(0, 0, 0), radius2=0.012, seg=24):
        if isinstance(radius, (int, float)):
            radius = (radius, radius)
        if isinstance(radius2, (int, float)):
            radius2 = (radius2, radius2)
        bm = bmesh.new()
        _make_cone_mesh(bm, radius[0], radius[1], radius2[0], radius2[1], length, seg)
        return self._new_from_bm(bm, "cone", loc, mat, rot, (1.0, 1.0, 1.0), smooth=True)

    def torus(self, loc, major, minor, mat, rot=(0, 0, 0), scale=(1, 1, 1), major_seg=40, minor_seg=10, squash_z=1.0):
        verts = []
        faces = []
        for i in range(major_seg):
            a = 2 * pi * i / major_seg
            for j in range(minor_seg):
                b = 2 * pi * j / minor_seg
                r = major + minor * cos(b)
                verts.append((r * cos(a), r * sin(a), minor * sin(b) * squash_z))
        for i in range(major_seg):
            for j in range(minor_seg):
                i2 = (i + 1) % major_seg
                j2 = (j + 1) % minor_seg
                faces.append((i * minor_seg + j, i2 * minor_seg + j, i2 * minor_seg + j2, i * minor_seg + j2))
        me = bpy.data.meshes.new("torus")
        me.from_pydata(verts, [], faces)
        me.update()
        for p in me.polygons:
            p.use_smooth = True
        ob = bpy.data.objects.new("torus", me)
        scene.collection.objects.link(ob)
        ob.location = loc
        ob.rotation_euler = Euler(rot, "XYZ")
        ob.scale = scale
        me.materials.append(mat)
        self.parts.append(ob)
        return ob

    def poly(self, points_xz, thickness, mat, y=0.0, bevel=0.0):
        """Extrude un polygone du plan XZ sur l'épaisseur Y (centrée sur y)."""
        n = len(points_xz)
        t = thickness * 0.5
        verts = [(x, y - t, z) for (x, z) in points_xz] + [(x, y + t, z) for (x, z) in points_xz]
        faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
        for i in range(n):
            j = (i + 1) % n
            faces.append((i, j, n + j, n + i))
        me = bpy.data.meshes.new("poly")
        me.from_pydata(verts, [], faces)
        me.update()
        # UV simples par projection XZ
        uv = me.uv_layers.new(name="UVMap")
        for poly in me.polygons:
            for li in poly.loop_indices:
                vi = me.loops[li].vertex_index
                vx, vy, vz = me.vertices[vi].co
                uv.data[li].uv = (vx * 0.35 + 0.5, vz * 0.35 + 0.5)
        # normales cohérentes
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        bm.to_mesh(me)
        bm.free()
        me.materials.append(mat)
        ob = bpy.data.objects.new("poly", me)
        scene.collection.objects.link(ob)
        self.parts.append(ob)
        if bevel > 0:
            mod = ob.modifiers.new("bevel", "BEVEL")
            mod.width = bevel
            mod.segments = 2
            mod.limit_method = "ANGLE"
            mod.angle_limit = radians(40)
            bpy.context.view_layer.objects.active = ob
            bpy.ops.object.select_all(action="DESELECT")
            ob.select_set(True)
            bpy.ops.object.modifier_apply(modifier=mod.name)
        return ob

    def ico(self, loc, mat, subdiv=3, scale=(1, 1, 1), deform=0.0, seed=0, rot=(0, 0, 0), smooth=False, squash=None):
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=1.0)
        if deform > 0:
            rnd = random.Random(seed)
            off = Vector((rnd.uniform(-9, 9), rnd.uniform(-9, 9), rnd.uniform(-9, 9)))
            for v in bm.verts:
                p = v.co.normalized()
                n1 = noise.noise(p * 1.7 + off)
                n2 = noise.noise(p * 4.1 + off * 0.7)
                d = 1.0 + deform * (n1 * 0.75 + n2 * 0.35)
                v.co = p * d
        ob = self._new_from_bm(bm, "ico", loc, mat, rot, scale, smooth=smooth)
        return ob


def _make_cone_mesh(bm, rx1, ry1, rx2, ry2, length, seg):
    z0, z1 = -length * 0.5, length * 0.5
    ring0 = []
    ring1 = []
    for i in range(seg):
        a = 2 * pi * i / seg
        ring0.append(bm.verts.new((rx1 * cos(a), ry1 * sin(a), z0)))
        ring1.append(bm.verts.new((rx2 * cos(a), ry2 * sin(a), z1)))
    bm.verts.ensure_lookup_table()
    for i in range(seg):
        j = (i + 1) % seg
        bm.faces.new((ring0[i], ring0[j], ring1[j], ring1[i]))
    bm.faces.new(tuple(reversed(ring0)))
    if rx2 > 1e-4 and ry2 > 1e-4:
        bm.faces.new(tuple(ring1))
    else:
        tip = bm.verts.new((0, 0, z1))
        for i in range(seg):
            j = (i + 1) % seg
            bm.faces.new((ring0[i], ring0[j], tip))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))


# ---------------------------------------------------------------------------
# Export / mise en scène
# ---------------------------------------------------------------------------
SHOWCASE = []


def finish(builder, name):
    root_me = bpy.data.meshes.new(name)
    root = bpy.data.objects.new(name, root_me)
    scene.collection.objects.link(root)
    bpy.ops.object.select_all(action="DESELECT")
    for o in builder.parts:
        o.select_set(True)
    root.select_set(True)
    bpy.context.view_layer.objects.active = root
    bpy.ops.object.join()
    root = bpy.context.view_layer.objects.active
    root.name = name
    # UVs propres pour toutes les faces (nécessaire pour les textures de coque)
    bpy.ops.object.select_all(action="DESELECT")
    root.select_set(True)
    bpy.context.view_layer.objects.active = root
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=radians(66.0), island_margin=0.02)
    bpy.ops.object.mode_set(mode="OBJECT")
    # export propre, origine au centre
    bpy.ops.object.select_all(action="DESELECT")
    root.select_set(True)
    bpy.context.view_layer.objects.active = root
    path = os.path.join(OUT, name + ".glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_animations=False,
        export_cameras=False,
        export_lights=False,
    )
    print(f"[VL] exporté {name}.glb ({len(root.data.polygons)} faces, {len(root.data.materials)} matériaux)")
    SHOWCASE.append(root)
    return root


def layout_showcase():
    cols = 5
    for i, ob in enumerate(SHOWCASE):
        r = i // cols
        c = i % cols
        ob.location = ((c - 2) * 15.0, -(r * 13.0), 0.0)


# ---------------------------------------------------------------------------
# 1. Chasseur du joueur
# ---------------------------------------------------------------------------
def build_player():
    B = Builder()
    # Fuselage principal
    B.ell((-0.25, 0.0, 0.0), (1.62, 0.35, 0.31), M_WHITE, seg=28, rings=16)
    B.ell((-0.35, 0.05, 0.23), (1.22, 0.25, 0.14), M_DARK)
    B.ell((0.35, 0.0, -0.02), (0.95, 0.33, 0.27), M_WHITE)
    # Nez + pointe rouge
    B.cone((2.1, 0.0, 0.0), (0.26, 0.215), 1.45, M_WHITE, rot=rot_y(90), radius2=0.03)
    B.cone((2.62, 0.0, 0.0), (0.135, 0.115), 0.55, M_RED, rot=rot_y(90), radius2=0.01)
    B.cyl((1.42, 0.0, 0.0), (0.275, 0.225), 0.16, M_DARK, rot=rot_y(90))
    # Sonde de nez
    B.ell((2.82, -0.03, 0.0), (0.055, 0.045, 0.05), M_CYAN)
    B.cyl((1.9, -0.19, 0.0), (0.02, 0.02), 0.55, M_STEEL, rot=rot_y(90))
    # Cockpit
    B.ell((0.62, -0.17, 0.24), (0.5, 0.23, 0.18), M_GLASS, seg=24, rings=14)
    B.box((0.62, -0.14, 0.35), (0.86, 0.3, 0.055), M_DARK, rot=rot_z(0))
    B.box((0.28, -0.3, 0.14), (0.12, 0.14, 0.22), M_DARK, bevel=0.03)
    B.box((0.96, -0.3, 0.14), (0.12, 0.14, 0.2), M_DARK, bevel=0.03)
    B.ell((0.66, -0.32, 0.2), (0.22, 0.04, 0.05), M_CYAN)
    # Bandeaux / marquages côté caméra
    B.box((0.05, -0.34, -0.02), (1.45, 0.035, 0.085), M_RED, bevel=0.01)
    B.box((-1.02, -0.33, -0.02), (0.55, 0.035, 0.085), M_RED, bevel=0.01)
    B.box((-0.35, -0.35, 0.12), (0.45, 0.03, 0.05), M_BLUE, bevel=0.01)
    # Entrées d'air latérales
    for z, yy in [(-0.16, -0.25), (0.16, -0.25)]:
        B.box((0.18, yy, z), (0.42, 0.2, 0.1), M_DARK, bevel=0.04)
        B.box((0.1, yy - 0.1, z), (0.28, 0.04, 0.05), M_STEEL, bevel=0.01)
    # Aile supérieure (plan XZ)
    upper = [(-1.35, 0.24), (0.62, 0.24), (0.2, 0.5), (-0.92, 1.16), (-1.98, 1.16), (-1.5, 0.62)]
    B.poly(upper, 0.14, M_WHITE, y=0.0)
    B.poly([(-1.98, 1.11), (-0.92, 1.11), (-0.92, 1.17), (-1.98, 1.17)], 0.17, M_DARK, y=0.0)
    B.poly([(-1.82, 1.01), (-1.08, 1.01), (-1.08, 1.09), (-1.82, 1.09)], 0.045, M_RED, y=-0.078)
    B.poly([(-0.55, 0.74), (0.12, 0.4), (0.12, 0.5), (-0.55, 0.84)], 0.045, M_BLUE, y=-0.078)
    # Aile inférieure
    lower = [(-1.3, -0.24), (0.56, -0.24), (0.14, -0.47), (-0.88, -1.04), (-1.82, -1.04), (-1.4, -0.58)]
    B.poly(lower, 0.13, M_WHITE, y=0.0)
    B.poly([(-1.82, -1.0), (-0.88, -1.0), (-0.88, -1.05), (-1.82, -1.05)], 0.16, M_DARK, y=0.0)
    B.poly([(-1.68, -0.92), (-1.04, -0.92), (-1.04, -0.99), (-1.68, -0.99)], 0.04, M_RED, y=-0.072)
    # Pods d'extrémité d'aile
    for zs in (1, -1):
        zc = 1.06 * zs
        B.cyl((-1.55, 0.02, zc), (0.115, 0.105), 0.82, M_DARK, rot=rot_y(90))
        B.torus((-1.24, 0.02, zc), 0.115, 0.03, M_GOLD, rot=rot_y(90), major_seg=24, minor_seg=8)
        B.ell((-1.98, 0.02, zc), (0.11, 0.07, 0.065), M_CYAN)
        B.box((-1.5, 0.02, zc + 0.12 * zs), (0.62, 0.06, 0.045), M_RED, bevel=0.012)
        B.ell((-1.05, 0.02, zc + 0.1 * zs), (0.045, 0.05, 0.045), M_RED_G)
    # Dérive / aileron supérieur
    fin = [(-0.9, 0.27), (-1.72, 0.27), (-2.0, 0.86), (-1.6, 0.86), (-1.25, 0.48)]
    B.poly(fin, 0.09, M_RED, y=0.03)
    B.poly([(-1.72, 0.27), (-1.95, 0.8), (-1.86, 0.8), (-1.62, 0.27)], 0.11, M_DARK, y=0.03)
    # Canards avant
    for zs in (1, -1):
        B.poly([(0.82, 0.2 * zs), (1.42, 0.22 * zs), (1.14, 0.44 * zs), (0.72, 0.38 * zs)], 0.06, M_WHITE, y=-0.02)
        B.ell((1.34, -0.05, 0.32 * zs), (0.035, 0.04, 0.04), M_CYAN)
    # Nacelles moteurs (verticales ±Z) + moteur central
    for zs in (1, -1):
        zc = 0.42 * zs
        B.cyl((-1.12, 0.05, zc), (0.21, 0.2), 1.22, M_WHITE, rot=rot_y(90))
        B.cyl((-1.12, 0.05, zc), (0.225, 0.215), 0.28, M_DARK, rot=rot_y(90))
        B.torus((-0.56, 0.05, zc), 0.21, 0.045, M_GOLD, rot=rot_y(90), major_seg=26, minor_seg=8)
        B.cyl((-1.78, 0.05, zc), (0.175, 0.165), 0.14, M_DARK, rot=rot_y(90))
        B.cyl((-1.865, 0.05, zc), (0.15, 0.14), 0.08, M_CYAN, rot=rot_y(90))
        B.ell((-1.9, 0.05, zc), (0.065, 0.1, 0.095), M_WHITE_G)
        B.box((-1.02, -0.15, zc), (0.5, 0.08, 0.07), M_RED, bevel=0.02)
    B.cyl((-1.38, 0.1, 0.0), (0.26, 0.25), 1.18, M_DARK, rot=rot_y(90))
    B.cyl((-1.38, 0.1, 0.0), (0.275, 0.265), 0.22, M_STEEL, rot=rot_y(90))
    B.cyl((-2.0, 0.1, 0.0), (0.2, 0.19), 0.12, M_CYAN, rot=rot_y(90))
    B.ell((-2.04, 0.1, 0.0), (0.08, 0.12, 0.115), M_WHITE_G)
    for ang in range(0, 360, 60):
        a = radians(ang)
        B.box((-1.96, 0.1 + cos(a) * 0.2, sin(a) * 0.2), (0.16, 0.045, 0.05), M_DARK, rot=rot_xyz(0, 0, 0), bevel=0.015)
    # Missiles sous voilure (côté caméra)
    for zs in (0.86, -0.78):
        B.cyl((-0.7, -0.2, zs), (0.055, 0.055), 0.82, M_WHITE, rot=rot_y(90))
        B.cone((-0.2, -0.2, zs), (0.055, 0.055), 0.22, M_RED, rot=rot_y(90))
        B.cyl((-0.55, -0.2, zs), (0.065, 0.065), 0.08, M_DARK, rot=rot_y(90))
        B.poly([(-1.0, zs + 0.07), (-0.78, zs + 0.07), (-0.88, zs + 0.2)], 0.035, M_DARK, y=-0.2)
    # Greebles / panneaux
    for (x, z, sx, sz) in [(-0.75, 0.2, 0.28, 0.07), (-0.05, 0.2, 0.2, 0.06), (0.95, 0.19, 0.25, 0.06), (1.5, 0.14, 0.2, 0.05)]:
        B.box((x, -0.315, z), (sx, 0.045, sz), M_DARK, bevel=0.018)
        B.box((x, -0.34, z), (sx * 0.5, 0.02, sz * 0.38), M_GLOW_GOLD if x < 0 else M_CYAN, bevel=0.008)
    B.box((-1.55, -0.22, 0.0), (0.35, 0.12, 0.2), M_DARK, bevel=0.04)
    for k in range(4):
        B.box((-1.68 + k * 0.075, -0.29, 0.0), (0.035, 0.04, 0.14), M_STEEL, bevel=0.008)
    # Antennes
    B.cyl((-0.35, 0.18, 0.46), 0.015, 0.95, M_STEEL, rot=rot_xyz(-18, 25, 0), seg=8)
    B.cyl((-0.75, -0.1, 0.36), 0.012, 0.7, M_STEEL, rot=rot_xyz(12, 12, 0), seg=8)
    # Bouclier visuel : sphère vitreuse translucide autour du cockpit
    B.ell((0.62, -0.2, 0.26), (0.55, 0.27, 0.2), make_mat("VL_GlassGlow", base=(0.1, 0.5, 0.9), metallic=0.2, roughness=0.05, emission=(0.05, 0.4, 0.9), strength=1.2), seg=20, rings=12)
    finish(B, "player")


# ---------------------------------------------------------------------------
# 2. Ennemis
# ---------------------------------------------------------------------------
def build_drone():
    B = Builder()
    B.ell((0.05, 0, 0), (0.58, 0.34, 0.3), M_EHULL)
    B.ell((0.18, 0, 0.0), (0.42, 0.38, 0.34), M_EDARK)
    # Oeil / capteur
    B.cyl((-0.45, -0.05, 0.0), (0.24, 0.24), 0.16, M_ETRIM, rot=rot_y(90))
    B.ell((-0.55, -0.05, 0.0), (0.11, 0.2, 0.2), M_ORANGE)
    B.torus((-0.5, -0.05, 0.0), 0.24, 0.035, M_EDARK, rot=rot_y(90), major_seg=24, minor_seg=8)
    # Ailes en lame (XZ)
    for zs in (1, -1):
        wing = [(0.38, 0.26 * zs), (-0.35, 0.22 * zs), (-0.5, 0.62 * zs), (-0.08, 0.68 * zs), (0.48, 0.44 * zs)]
        B.poly(wing, 0.11, M_EHULL, y=0.0)
        B.poly([(-0.52, 0.62 * zs), (-0.02, 0.68 * zs), (0.02, 0.74 * zs), (-0.5, 0.7 * zs)], 0.13, M_EDARK, y=0.0)
        B.box((-0.2, -0.065, 0.55 * zs), (0.55, 0.04, 0.045), M_ORANGE, rot=rot_z(-18 * zs), bevel=0.008)
        B.ell((-0.44, -0.04, 0.66 * zs), (0.06, 0.05, 0.05), M_RED_G)
        B.box((0.38, 0.04, 0.34 * zs), (0.24, 0.3, 0.16), M_EDARK, bevel=0.05)
    # Moteurs arrière
    for zs in (0.16, -0.16):
        B.cyl((0.56, 0.04, zs), (0.1, 0.1), 0.22, M_EDARK, rot=rot_y(90))
        B.cyl((0.69, 0.04, zs), (0.075, 0.075), 0.08, M_ORANGE, rot=rot_y(90))
    # Greebles
    B.box((0.1, -0.3, 0.0), (0.3, 0.08, 0.16), M_ETRIM, bevel=0.03)
    B.box((0.1, -0.34, 0.0), (0.14, 0.03, 0.07), M_ORANGE, bevel=0.01)
    B.cyl((0.25, 0.0, 0.42), 0.015, 0.45, M_STEEL, rot=rot_xyz(0, 30, 0), seg=8)
    finish(B, "enemy_drone")


def build_interceptor():
    B = Builder()
    # Corps effilé pointant vers -X
    B.ell((0.35, 0.0, 0.0), (0.95, 0.3, 0.26), M_EHULL)
    B.cone((-0.68, 0.0, 0.0), (0.25, 0.21), 1.55, M_ETRIM, rot=rot_y(-90), radius2=0.02)
    B.cone((-1.42, 0.0, 0.0), (0.1, 0.085), 0.5, M_RED, rot=rot_y(-90))
    B.box((0.45, -0.02, 0.22), (0.8, 0.18, 0.08), M_EDARK, bevel=0.03)
    # Cockpit rouge
    B.ell((0.15, -0.22, 0.08), (0.34, 0.1, 0.12), M_RED_G)
    # Ailes en faux
    for zs in (1, -1):
        wing = [(0.65, 0.2 * zs), (0.05, 0.18 * zs), (-0.55, 0.86 * zs), (-1.28, 0.86 * zs), (-0.55, 0.42 * zs)]
        B.poly(wing, 0.11, M_EHULL, y=0.02)
        B.poly([(-1.28, 0.84 * zs), (-0.55, 0.84 * zs), (-0.5, 0.91 * zs), (-1.24, 0.91 * zs)], 0.13, M_EDARK, y=0.02)
        B.box((-0.62, -0.045, 0.63 * zs), (0.68, 0.035, 0.045), M_ORANGE, rot=rot_z(28 * zs), bevel=0.008)
        B.ell((-1.24, 0.02, 0.86 * zs), (0.07, 0.06, 0.055), M_ORANGE)
    # Dérive dorsale
    B.poly([(0.75, 0.24), (0.05, 0.24), (-0.15, 0.62), (0.35, 0.55)], 0.07, M_EDARK, y=0.0)
    B.box((0.4, -0.02, 0.46), (0.42, 0.06, 0.05), M_GOLD, bevel=0.015)
    # Réacteur
    B.cyl((1.08, 0.0, 0.0), (0.24, 0.23), 0.5, M_EDARK, rot=rot_y(90))
    B.cyl((1.35, 0.0, 0.0), (0.2, 0.19), 0.12, M_ORANGE, rot=rot_y(90))
    B.ell((1.42, 0.0, 0.0), (0.08, 0.13, 0.12), M_GLOW_GOLD)
    for zs in (0.22, -0.22):
        B.cyl((1.18, 0.05, zs), (0.09, 0.09), 0.34, M_EDARK, rot=rot_y(90))
        B.cyl((1.36, 0.05, zs), (0.07, 0.07), 0.08, M_ORANGE, rot=rot_y(90))
    # Greebles
    for (x, sx) in [(0.35, 0.28), (0.62, 0.2)]:
        B.box((x, -0.22, 0.0), (sx, 0.08, 0.16), M_ETRIM, bevel=0.025)
        B.box((x, -0.26, 0.0), (sx * 0.45, 0.03, 0.06), M_ORANGE, bevel=0.01)
    B.cyl((-0.15, 0.0, 0.36), 0.013, 0.55, M_STEEL, rot=rot_xyz(0, 35, 0), seg=8)
    finish(B, "enemy_interceptor")


def build_gunner():
    B = Builder()
    B.ell((0.1, 0.0, 0.0), (1.05, 0.48, 0.44), M_EHULL, seg=24, rings=14)
    B.box((0.05, 0.0, 0.34), (1.35, 0.72, 0.22), M_EDARK, bevel=0.08)
    B.box((0.05, 0.0, -0.34), (1.35, 0.72, 0.22), M_EDARK, bevel=0.08)
    B.box((0.1, -0.42, 0.0), (1.1, 0.12, 0.46), M_ETRIM, bevel=0.05)
    B.box((0.15, -0.49, 0.0), (0.5, 0.04, 0.2), M_ORANGE, bevel=0.02)
    # Canons jumeaux vers -X
    for zs in (0.3, -0.3):
        B.cyl((-0.95, -0.22, zs), (0.13, 0.13), 1.35, M_ETRIM, rot=rot_y(90))
        B.cyl((-1.2, -0.22, zs), (0.16, 0.16), 0.25, M_EDARK, rot=rot_y(90))
        B.cyl((-1.6, -0.22, zs), (0.105, 0.105), 0.2, M_EDARK, rot=rot_y(90))
        B.cyl((-1.7, -0.22, zs), (0.08, 0.08), 0.06, M_ORANGE, rot=rot_y(90))
        B.torus((-1.32, -0.22, zs), 0.16, 0.035, M_GOLD, rot=rot_y(90), major_seg=22, minor_seg=8)
    # Tourelle dorsale
    B.ell((0.3, 0.0, 0.56), (0.36, 0.32, 0.2), M_ETRIM)
    B.cyl((-0.15, -0.06, 0.58), (0.1, 0.1), 0.75, M_EDARK, rot=rot_y(90))
    B.cyl((-0.5, -0.06, 0.58), (0.07, 0.07), 0.1, M_ORANGE, rot=rot_y(90))
    B.box((0.3, -0.25, 0.62), (0.3, 0.1, 0.1), M_EDARK, bevel=0.03)
    # Moteurs arrière
    for zs in (0.22, -0.22):
        B.cyl((1.05, 0.0, zs), (0.18, 0.18), 0.45, M_EDARK, rot=rot_y(90))
        B.cyl((1.29, 0.0, zs), (0.155, 0.155), 0.1, M_ORANGE, rot=rot_y(90))
        B.ell((1.35, 0.0, zs), (0.055, 0.1, 0.1), M_GLOW_GOLD)
    B.cyl((1.02, 0.0, 0.0), (0.21, 0.21), 0.5, M_EHULL, rot=rot_y(90))
    B.cyl((1.29, 0.0, 0.0), (0.18, 0.18), 0.1, M_ORANGE, rot=rot_y(90))
    # Ailerons / plaques
    for zs in (1, -1):
        B.poly([(0.7, 0.42 * zs), (-0.35, 0.42 * zs), (-0.55, 0.86 * zs), (0.2, 0.78 * zs)], 0.1, M_EHULL, y=0.04)
        B.box((0.12, -0.09, 0.78 * zs), (0.52, 0.045, 0.045), M_ORANGE, rot=rot_z(8 * zs), bevel=0.01)
    # Greebles
    for (x, z, sx, sz) in [(-0.35, 0.05, 0.25, 0.08), (0.55, 0.08, 0.22, 0.07), (0.65, -0.1, 0.18, 0.06)]:
        B.box((x, -0.49, z), (sx, 0.035, sz), M_STEEL, bevel=0.015)
        B.box((x, -0.515, z), (sx * 0.4, 0.02, sz * 0.4), M_CYAN, bevel=0.008)
    B.cyl((0.1, 0.0, 0.68), 0.014, 0.55, M_STEEL, rot=rot_xyz(0, 25, 0), seg=8)
    finish(B, "enemy_gunner")


def build_bomber():
    B = Builder()
    # Coque massive
    B.ell((0.15, 0.0, 0.0), (1.65, 0.72, 0.68), M_EHULL, seg=28, rings=16)
    B.torus((0.15, 0.0, 0.0), 1.22, 0.14, M_EDARK, rot=rot_y(90), scale=(1.0, 1.0, 1.0), major_seg=40, minor_seg=12, squash_z=0.85)
    # Blindages
    for zs in (1, -1):
        B.box((0.2, 0.0, 0.62 * zs), (2.1, 1.05, 0.28), M_EDARK, bevel=0.1)
        B.box((0.25, -0.28, 0.76 * zs), (1.2, 0.6, 0.14), M_ETRIM, bevel=0.06)
        B.box((0.2, -0.56, 0.78 * zs), (0.7, 0.05, 0.07), M_ORANGE, bevel=0.02)
        # Ailes massives
        wing = [(1.25, 0.62 * zs), (0.15, 0.66 * zs), (-0.45, 1.2 * zs), (-1.55, 1.2 * zs), (-1.1, 0.85 * zs), (-1.3, 0.62 * zs)]
        B.poly(wing, 0.2, M_EHULL, y=0.05)
        B.poly([(-1.55, 1.16 * zs), (-0.45, 1.16 * zs), (-0.4, 1.26 * zs), (-1.5, 1.26 * zs)], 0.24, M_EDARK, y=0.05)
        B.ell((-1.35, -0.04, 1.0 * zs), (0.28, 0.22, 0.24), M_ETRIM)
        B.ell((-1.58, -0.04, 1.0 * zs), (0.12, 0.1, 0.1), M_ORANGE)
        # Canons latéraux
        B.cyl((-0.5, -0.45, 0.98 * zs), (0.13, 0.13), 1.3, M_ETRIM, rot=rot_y(90))
        B.cyl((-1.15, -0.45, 0.98 * zs), (0.16, 0.16), 0.22, M_EDARK, rot=rot_y(90))
        B.cyl((-1.25, -0.45, 0.98 * zs), (0.08, 0.08), 0.06, M_ORANGE, rot=rot_y(90))
    # Réacteur central exposé (face caméra)
    B.ell((0.15, -0.62, 0.0), (0.6, 0.3, 0.55), M_EDARK)
    B.ell((0.15, -0.78, 0.0), (0.4, 0.2, 0.38), M_ORANGE)
    B.torus((0.15, -0.78, 0.0), 0.5, 0.07, M_GOLD, rot=rot_x(90), major_seg=30, minor_seg=10)
    # Canon principal avant
    B.cyl((-1.15, -0.1, 0.0), (0.24, 0.24), 1.1, M_ETRIM, rot=rot_y(90))
    B.cyl((-1.75, -0.1, 0.0), (0.3, 0.3), 0.3, M_EDARK, rot=rot_y(90))
    B.cyl((-1.92, -0.1, 0.0), (0.2, 0.2), 0.08, M_ORANGE, rot=rot_y(90))
    # Moteurs arrière
    for zs in (0.5, 0.18, -0.18, -0.5):
        B.cyl((1.55, 0.0, zs), (0.19, 0.19), 0.6, M_EDARK, rot=rot_y(90))
        B.cyl((1.88, 0.0, zs), (0.16, 0.16), 0.1, M_ORANGE, rot=rot_y(90))
        B.ell((1.94, 0.0, zs), (0.055, 0.11, 0.11), M_GLOW_GOLD)
    # Tourelles / greebles
    for (x, z) in [(0.75, 0.55), (-0.5, 0.42), (0.75, -0.55), (-0.5, -0.42)]:
        B.ell((x, -0.68, z), (0.16, 0.12, 0.16), M_ETRIM)
        B.cyl((x - 0.25, -0.7, z), (0.05, 0.05), 0.35, M_EDARK, rot=rot_y(90))
    for (x, z) in [(0.7, 0.15), (0.5, -0.2), (-0.2, 0.1)]:
        B.box((x, -0.73, z), (0.3, 0.05, 0.1), M_STEEL, bevel=0.02)
        B.box((x, -0.765, z), (0.16, 0.025, 0.045), M_CYAN, bevel=0.008)
    B.cyl((0.45, 0.1, 0.82), 0.02, 0.7, M_STEEL, rot=rot_xyz(0, 15, 0), seg=8)
    finish(B, "enemy_bomber")


def build_splitter():
    B = Builder()
    B.ell((0.0, 0.0, 0.0), (0.88, 0.68, 0.66), M_EHULL, seg=26, rings=14)
    B.torus((0.0, 0.0, 0.0), 0.86, 0.1, M_ETRIM, rot=rot_x(90), major_seg=32, minor_seg=10)
    B.torus((0.0, 0.0, 0.0), 0.7, 0.075, M_EDARK, rot=rot_y(90), major_seg=32, minor_seg=10)
    # Trois nodules verts
    for i, ang in enumerate([35, 155, 275]):
        a = radians(ang)
        cx, cz = cos(a) * 0.62, sin(a) * 0.62
        B.ell((cx, -0.38, cz), (0.27, 0.26, 0.27), M_EDARK)
        B.ell((cx, -0.55, cz), (0.17, 0.14, 0.17), M_GREEN)
        B.torus((cx, -0.5, cz), 0.2, 0.038, M_ETRIM, rot=rot_x(90), major_seg=20, minor_seg=8)
    # Oeil central
    B.cyl((-0.58, -0.22, 0.0), (0.25, 0.25), 0.22, M_ETRIM, rot=rot_y(90))
    B.ell((-0.66, -0.22, 0.0), (0.11, 0.19, 0.19), M_GREEN)
    B.ell((-0.72, -0.22, 0.0), (0.06, 0.08, 0.08), M_WHITE_G)
    # Membres / pointes
    for zs in (1, -1):
        B.cone((-0.1, 0.0, 0.72 * zs), (0.22, 0.2), 0.95, M_EDARK, rot=rot_y(-55 * zs if zs > 0 else 55), radius2=0.02)
        B.cone((0.55, 0.0, 0.55 * zs), (0.16, 0.14), 0.7, M_EHULL, rot=rot_y(-35 * zs if zs > 0 else 35), radius2=0.015)
        B.ell((-0.75, -0.05, 0.42 * zs), (0.07, 0.06, 0.06), M_GREEN)
    B.cone((0.75, 0.0, 0.0), (0.24, 0.22), 0.75, M_EDARK, rot=rot_y(90), radius2=0.03)
    B.cyl((0.85, 0.0, 0.0), (0.15, 0.15), 0.1, M_ETRIM, rot=rot_y(90))
    for k in range(5):
        a = radians(k * 72 + 18)
        B.box((0.25, -0.55, 0.0), (0.05, 0.08, 0.32), M_ETRIM, rot=rot_xyz(0, 0, 0), bevel=0.015)
    # petits greebles
    for (x, z) in [(0.2, 0.3), (0.3, -0.28), (-0.2, 0.55)]:
        B.box((x, -0.62, z), (0.16, 0.06, 0.1), M_ETRIM, bevel=0.02)
    finish(B, "enemy_splitter")


def build_asteroid(name, seed, scale, emissive=False):
    B = Builder()
    B.ico((0, 0, 0), M_ROCK, subdiv=3, scale=(scale, scale * 0.86, scale * 0.92), deform=0.32, seed=seed, smooth=False)
    B.ico((-0.3 * scale, 0.15 * scale, 0.28 * scale), M_ROCK, subdiv=2, scale=(scale * 0.55, scale * 0.5, scale * 0.52), deform=0.3, seed=seed + 5, smooth=False)
    B.ico((0.38 * scale, -0.2 * scale, -0.25 * scale), M_ROCK, subdiv=2, scale=(scale * 0.48, scale * 0.45, scale * 0.44), deform=0.28, seed=seed + 9, smooth=False)
    if emissive:
        rng = random.Random(seed + 2)
        for _ in range(6):
            a = rng.uniform(0, 2 * pi)
            b = rng.uniform(-0.8, 0.8)
            p = (cos(a) * cos(b) * scale * 0.82, sin(a) * cos(b) * scale * 0.7, sin(b) * scale * 0.84)
            B.ell(p, (0.05 * scale, 0.04 * scale, 0.09 * scale), M_ORANGE, rot=rot_xyz(rng.uniform(0, 90), rng.uniform(0, 90), 0))
    finish(B, name)


def build_pod():
    B = Builder()
    B.ell((0.0, 0.0, 0.0), (0.52, 0.32, 0.28), M_WHITE)
    B.ell((-0.14, 0.02, 0.18), (0.38, 0.22, 0.12), M_DARK)
    B.ell((0.34, -0.22, 0.05), (0.16, 0.12, 0.14), M_GLOW_GOLD)
    B.torus((0.34, -0.22, 0.05), 0.17, 0.035, M_GOLD, rot=rot_x(90), major_seg=22, minor_seg=8)
    for zs in (1, -1):
        wing = [(0.25, 0.2 * zs), (-0.28, 0.18 * zs), (-0.52, 0.52 * zs), (-0.08, 0.48 * zs)]
        B.poly(wing, 0.09, M_GOLD, y=0.03)
        B.box((-0.2, -0.06, 0.38 * zs), (0.34, 0.03, 0.04), M_GLOW_GOLD, rot=rot_z(-25 * zs), bevel=0.008)
        B.cyl((-0.52, 0.03, 0.12 * zs), (0.09, 0.09), 0.28, M_DARK, rot=rot_y(90))
        B.cyl((-0.67, 0.03, 0.12 * zs), (0.07, 0.07), 0.07, M_CYAN, rot=rot_y(90))
    B.cone((-0.1, 0.0, 0.36), (0.06, 0.06), 0.36, M_STEEL, rot=rot_y(180), radius2=0.012)
    finish(B, "pod")


# ---------------------------------------------------------------------------
# 3. Boss
# ---------------------------------------------------------------------------
def build_boss_cruiser():
    B = Builder()
    # Coque principale (approche nez vers -X)
    hull_pts = [(-6.0, 0.0), (-4.6, 0.88), (-3.4, 0.62), (-2.2, 1.15), (2.6, 1.25), (4.7, 0.82), (5.0, 0.0)]
    hull_pts += [(x, -z) for (x, z) in reversed(hull_pts[1:-1])]
    B.poly(hull_pts, 2.1, M_BOSS, y=0.0, bevel=0.12)
    # Superstructures blindées
    B.ell((0.9, 0.0, 0.0), (3.6, 1.0, 1.0), M_BOSS, seg=28, rings=14)
    B.box((1.9, 0.0, 0.55), (2.6, 1.8, 0.5), M_BDARK, bevel=0.12)
    B.box((2.1, -0.5, 1.55), (2.1, 1.15, 1.2), M_BOSS, bevel=0.12)
    B.box((2.15, -1.08, 1.6), (1.35, 0.06, 0.14), M_CYAN, bevel=0.02)
    B.box((2.15, -1.08, 1.85), (1.0, 0.06, 0.09), M_CYAN, bevel=0.018)
    B.box((2.2, 0.0, 2.2), (1.2, 0.8, 0.25), M_BGOLD, bevel=0.08)
    B.cyl((2.25, 0.05, 2.6), 0.035, 1.5, M_STEEL, rot=rot_xyz(0, 0, 0), seg=8)
    B.ell((2.25, 0.05, 3.35), (0.07, 0.07, 0.07), M_RED_G)
    # Ailes / ponts blindés supérieurs et inférieurs
    for zs in (1, -1):
        wing = [(-2.3, 0.75 * zs), (2.9, 0.7 * zs), (3.6, 1.65 * zs), (3.15, 3.35 * zs), (1.6, 3.05 * zs), (0.35, 1.45 * zs), (-1.2, 1.3 * zs)]
        B.poly(wing, 1.5, M_BOSS, y=0.15, bevel=0.1)
        inner = [(-1.55, 1.25 * zs), (2.4, 1.1 * zs), (2.9, 1.6 * zs), (2.55, 2.85 * zs), (1.35, 2.6 * zs)]
        B.poly(inner, 0.45, M_BDARK, y=-0.55)
        # Bords dorés
        B.box((2.55, 0.15, 2.95 * zs), (3.0, 0.14, 0.28), M_BGOLD, rot=rot_y(-8 * zs), bevel=0.05)
        B.box((3.0, -0.45, 2.2 * zs), (0.25, 0.85, 1.9), M_BDARK, rot=rot_y(-24 * zs), bevel=0.06)
        # Ligne lumineuse
        B.box((1.0, -0.82, 2.35 * zs), (2.6, 0.08, 0.1), M_ORANGE, rot=rot_z(12 * zs), bevel=0.025)
        # Batteries secondaires
        for (x, z, s) in [(1.0, 2.0, 0.42), (-0.35, 1.75, 0.36), (2.1, 1.35, 0.36)]:
            B.ell((x, -0.88, z * zs), (s, s * 0.75, s), M_ETRIM)
            B.cyl((x - s * 0.8, -0.92, z * zs), (s * 0.28, s * 0.28), s * 1.5, M_BDARK, rot=rot_y(90))
            B.ell((x - s * 1.6, -0.92, z * zs), (0.08, 0.08, 0.08), M_ORANGE)
        # Réacteurs arrière
        for zr in (0.55, 1.45, 2.35):
            B.cyl((4.85, 0.15, zr * zs), (0.36, 0.36), 0.75, M_BDARK, rot=rot_y(90))
            B.cyl((5.28, 0.15, zr * zs), (0.29, 0.29), 0.16, M_ORANGE, rot=rot_y(90))
            B.ell((5.4, 0.15, zr * zs), (0.09, 0.18, 0.18), M_GLOW_GOLD)
    # Proue / bélier
    B.cone((-5.6, 0.0, 0.0), (0.85, 0.8), 3.2, M_BGOLD, rot=rot_y(-90), radius2=0.05)
    B.cone((-6.7, 0.0, 0.0), (0.3, 0.28), 1.2, M_BDARK, rot=rot_y(-90), radius2=0.02)
    for zs in (1, -1):
        B.poly([(-4.7, 0.65 * zs), (-3.3, 1.1 * zs), (-2.6, 0.75 * zs), (-4.0, 0.35 * zs)], 0.55, M_BDARK, y=-0.35)
    # Canons lourds jumeaux
    for zs in (1.29, -1.29):
        zc = zs * 1.18
        B.cyl((-2.6, -0.4, zc), (0.34, 0.34), 3.4, M_ETRIM, rot=rot_y(90))
        B.cyl((-3.0, -0.4, zc), (0.46, 0.46), 0.55, M_BDARK, rot=rot_y(90))
        B.cyl((-4.1, -0.4, zc), (0.42, 0.42), 0.4, M_BGOLD, rot=rot_y(90))
        B.cyl((-4.4, -0.4, zc), (0.26, 0.26), 0.22, M_ORANGE, rot=rot_y(90))
        B.torus((-3.7, -0.4, zc), 0.4, 0.08, M_BGOLD, rot=rot_y(90), major_seg=26, minor_seg=8)
        for k in range(4):
            B.box((-1.9 + k * 0.42, -0.72, zc), (0.16, 0.1, 0.5), M_BDARK, bevel=0.03)
    # Réacteur central / coeur
    B.torus((0.8, -1.35, 0.0), 1.5, 0.25, M_BDARK, rot=rot_x(90), major_seg=44, minor_seg=14)
    B.torus((0.8, -1.62, 0.0), 1.25, 0.14, M_BGOLD, rot=rot_x(90), major_seg=44, minor_seg=10)
    B.ell((0.8, -1.62, 0.0), (1.02, 0.55, 1.02), M_ORANGE, seg=26, rings=14)
    B.ell((0.8, -1.95, 0.0), (0.55, 0.28, 0.55), M_GLOW_GOLD)
    for i in range(8):
        a = radians(i * 45 + 22)
        B.box((0.8 + cos(a) * 1.36, -1.85, sin(a) * 1.36), (0.3, 0.2, 0.16), M_BDARK, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.04)
        B.box((0.8 + cos(a) * 1.53, -1.72, sin(a) * 1.53), (0.14, 0.12, 0.1), M_ORANGE, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.02)
    # Détails / greebles sur la coque côté caméra
    rng = random.Random(42)
    for _ in range(26):
        x = rng.uniform(-3.4, 3.9)
        z = rng.uniform(-0.75, 0.75)
        if abs(x - 0.8) < 1.8 and abs(z) < 1.4:
            continue
        sx = rng.uniform(0.22, 0.55)
        sz = rng.uniform(0.1, 0.22)
        mat = rng.choice([M_BDARK, M_ETRIM, M_BGOLD, M_BOSS])
        B.box((x, -1.08, z), (sx, 0.14, sz), mat, bevel=0.035)
    for (x, z) in [(-2.2, 0.0), (-1.0, 0.42), (-1.0, -0.42), (3.1, 0.0), (3.4, 0.4), (3.5, -0.4)]:
        B.box((x, -1.06, z), (0.3, 0.12, 0.14), M_CYAN if x < 2 else M_RED_G, bevel=0.03)
    # Antennes
    for (x, z, h) in [(-2.9, 2.9, 1.3), (3.0, 3.2, 1.5), (2.6, -3.0, 1.2)]:
        B.cyl((x, 0.1, z), 0.025, h, M_STEEL, rot=rot_z(0), seg=8)
        B.ell((x, 0.1, z + h * 0.5), (0.06, 0.06, 0.06), M_RED_G)
    finish(B, "boss_cruiser")


def build_boss_sentinel():
    B = Builder()
    # Noyau central blindé
    B.ell((0.0, 0.0, 0.0), (2.15, 1.7, 2.15), M_BOSS, seg=32, rings=18)
    B.ell((0.0, -0.45, 0.0), (1.75, 1.5, 1.75), M_BDARK)
    # Anneaux concentriques monumentaux (plan XZ face caméra)
    B.torus((0.0, 0.15, 0.0), 4.5, 0.36, M_BOSS, rot=rot_x(90), major_seg=64, minor_seg=14)
    B.torus((0.0, -0.28, 0.0), 4.5, 0.12, M_BGOLD, rot=rot_x(90), major_seg=64, minor_seg=8)
    B.torus((0.0, 0.05, 0.0), 3.45, 0.27, M_BDARK, rot=rot_x(90), major_seg=56, minor_seg=12)
    B.torus((0.0, -0.38, 0.0), 3.45, 0.1, M_ORANGE, rot=rot_x(90), major_seg=56, minor_seg=8)
    # Segments dorés / lumineux sur l'anneau
    for i in range(12):
        a = radians(i * 30 + 15)
        x, z = cos(a) * 4.5, sin(a) * 4.5
        B.box((x, -0.36, z), (0.7, 0.25, 0.3), M_BGOLD if i % 2 == 0 else M_ETRIM, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.05)
        if i % 3 == 0:
            B.box((x, -0.5, z), (0.34, 0.08, 0.12), M_ORANGE, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.02)
    # 6 bras radiaux avec pods
    for i in range(6):
        a = radians(i * 60 + 30)
        ca, sa = cos(a), sin(a)
        r = 2.6
        B.box((ca * r, 0.0, sa * r), (3.7, 0.95, 0.62), M_BOSS, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.1)
        B.box((ca * (r + 0.2), -0.45, sa * (r + 0.2)), (1.9, 0.22, 0.34), M_BDARK, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.06)
        B.ell((ca * 3.95, 0.0, sa * 3.95), (0.55, 0.5, 0.55), M_ETRIM)
        B.ell((ca * 4.32, -0.1, sa * 4.32), (0.24, 0.28, 0.24), M_ORANGE)
        B.torus((ca * 4.0, 0.0, sa * 4.0), 0.62, 0.09, M_BGOLD, rot=rot_xyz(0, -math.degrees(a), 0), major_seg=22, minor_seg=8)
        # Pods latéraux
        for s in (-1, 1):
            ang = a + s * 0.13
            x, z = cos(ang) * 2.35, sin(ang) * 2.35
            B.cyl((x, -0.55, z), (0.22, 0.22), 1.5, M_BDARK, rot=rot_xyz(0, -math.degrees(a), 0))
            B.ell((cos(ang) * 3.15, -0.55, sin(ang) * 3.15), (0.18, 0.18, 0.18), M_ORANGE)
    # Coeur exposé face caméra
    B.torus((0.0, -1.62, 0.0), 1.55, 0.3, M_BDARK, rot=rot_x(90), major_seg=44, minor_seg=14)
    B.torus((0.0, -1.9, 0.0), 1.25, 0.14, M_BGOLD, rot=rot_x(90), major_seg=44, minor_seg=10)
    B.ell((0.0, -1.95, 0.0), (1.08, 0.58, 1.08), M_ORANGE, seg=26, rings=14)
    B.ell((0.0, -2.28, 0.0), (0.58, 0.3, 0.58), M_GLOW_GOLD)
    for i in range(8):
        a = radians(i * 45)
        B.box((cos(a) * 1.42, -2.1, sin(a) * 1.42), (0.32, 0.22, 0.18), M_BDARK, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.04)
    # Canons / tourelles
    for (x, z) in [(-1.25, 1.25), (1.25, 1.25), (-1.25, -1.25), (1.25, -1.25)]:
        B.ell((x, -1.25, z), (0.42, 0.35, 0.42), M_ETRIM)
        B.cyl((x, -1.5, z), (0.16, 0.16), 0.7, M_BDARK, rot=rot_x(90))
        B.ell((x, -1.88, z), (0.11, 0.09, 0.11), M_ORANGE)
    # Plaques / greebles
    for i in range(18):
        a = radians(i * 20 + 10)
        x, z = cos(a) * 2.75, sin(a) * 2.75
        B.box((x, -1.25, z), (0.36, 0.16, 0.24), M_BDARK if i % 2 else M_BGOLD, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.04)
    # Pylônes / antennes
    for (x, z, h) in [(0, 4.5, 1.1), (0, -4.5, 1.1), (3.9, 3.0, 0.9), (-3.9, -3.0, 0.9)]:
        B.cyl((x, 0.1, z), 0.035, h, M_STEEL, seg=8)
        B.ell((x, 0.1, z + h * 0.55), (0.08, 0.08, 0.08), M_RED_G)
    # Modules cyan sur le noyau
    for i in range(6):
        a = radians(i * 60)
        B.box((cos(a) * 1.9, -0.55, sin(a) * 1.9), (0.28, 0.14, 0.14), M_CYAN, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.03)
    finish(B, "boss_sentinel")


def build_boss_tyrant():
    B = Builder()
    # Forteresse centrale
    B.box((0.4, 0.0, 0.0), (4.6, 2.4, 5.2), M_BOSS, bevel=0.18)
    B.box((0.6, -0.2, 0.0), (3.5, 2.2, 4.1), M_BDARK, bevel=0.16)
    B.ell((-1.55, 0.0, 0.0), (1.5, 1.35, 2.35), M_BOSS, seg=28, rings=14)
    B.box((0.9, 0.0, 0.0), (2.3, 2.7, 3.3), M_BOSS, bevel=0.14)
    # Ailes / plateformes latérales (haut/bas)
    for zs in (1, -1):
        wing = [(-3.5, 1.7 * zs), (2.1, 1.45 * zs), (3.9, 2.8 * zs), (3.5, 4.25 * zs), (1.3, 3.65 * zs), (-0.8, 2.55 * zs)]
        B.poly(wing, 1.3, M_BOSS, y=0.25, bevel=0.12)
        B.poly([(-2.4, 2.0 * zs), (1.8, 1.72 * zs), (2.8, 2.55 * zs), (2.5, 3.7 * zs), (1.2, 3.2 * zs)], 0.5, M_BDARK, y=-0.42)
        B.box((2.35, 0.2, 3.88 * zs), (3.2, 0.2, 0.32), M_BGOLD, rot=rot_y(-10 * zs), bevel=0.06)
        B.box((1.15, -0.72, 3.0 * zs), (2.7, 0.1, 0.13), M_ORANGE, rot=rot_z(9 * zs), bevel=0.03)
        # Tourelles de coin
        for (x, z, s) in [(1.9, 3.0, 0.68), (0.3, 2.35, 0.55), (3.0, 2.3, 0.5)]:
            B.ell((x, -0.85, z * zs), (s, s * 0.8, s), M_ETRIM)
            B.cyl((x - s * 0.9, -0.9, z * zs), (s * 0.28, s * 0.28), s * 1.8, M_BDARK, rot=rot_y(90))
            B.ell((x - s * 1.85, -0.9, z * zs), (0.11, 0.11, 0.11), M_ORANGE)
            B.torus((x, -0.82, z * zs), s * 0.85, 0.09, M_BGOLD, rot=rot_x(90), major_seg=22, minor_seg=8)
        # Moteurs arrière
        for zr in (1.0, 2.1, 3.1):
            B.cyl((3.9, 0.2, zr * zs), (0.42, 0.42), 0.8, M_BDARK, rot=rot_y(90))
            B.cyl((4.36, 0.2, zr * zs), (0.33, 0.33), 0.16, M_ORANGE, rot=rot_y(90))
            B.ell((4.5, 0.2, zr * zs), (0.1, 0.2, 0.2), M_GLOW_GOLD)
    # Avant : griffes / mâchoires
    for zs in (1, -1):
        B.poly([(-4.6, 0.7 * zs), (-3.05, 1.25 * zs), (-2.45, 0.55 * zs), (-3.6, 0.15 * zs), (-5.35, 0.35 * zs)], 1.15, M_BDARK, y=-0.3, bevel=0.1)
        B.box((-4.55, -0.4, 0.52 * zs), (1.6, 0.22, 0.2), M_BGOLD, rot=rot_z(-9 * zs), bevel=0.05)
        B.ell((-5.45, -0.35, 0.33 * zs), (0.24, 0.22, 0.2), M_ORANGE)
        B.box((-3.3, -0.82, 0.95 * zs), (0.5, 0.18, 0.25), M_ETRIM, bevel=0.05)
    # Coeur / réacteur exposé
    B.torus((0.35, -1.62, 0.0), 1.95, 0.34, M_BDARK, rot=rot_x(90), major_seg=48, minor_seg=14)
    B.torus((0.35, -1.95, 0.0), 1.55, 0.17, M_BGOLD, rot=rot_x(90), major_seg=44, minor_seg=10)
    B.ell((0.35, -2.0, 0.0), (1.38, 0.7, 1.38), M_ORANGE, seg=28, rings=16)
    B.ell((0.35, -2.38, 0.0), (0.76, 0.35, 0.76), M_GLOW_GOLD)
    for i in range(10):
        a = radians(i * 36)
        B.box((0.35 + cos(a) * 1.78, -2.15, sin(a) * 1.78), (0.36, 0.28, 0.24), M_BDARK, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.05)
        if i % 2 == 0:
            B.box((0.35 + cos(a) * 2.08, -2.0, sin(a) * 2.08), (0.18, 0.16, 0.12), M_RED_G, rot=rot_xyz(0, -math.degrees(a), 0), bevel=0.03)
    # Plaques / greebles sur la façade
    rng = random.Random(99)
    for _ in range(24):
        x = rng.uniform(-2.8, 3.3)
        z = rng.uniform(-2.2, 2.2)
        if (x - 0.35) ** 2 + z ** 2 < 2.3 ** 2:
            continue
        sx = rng.uniform(0.25, 0.6)
        sz = rng.uniform(0.12, 0.24)
        B.box((x, -1.3, z), (sx, 0.16, sz), rng.choice([M_BDARK, M_ETRIM, M_BGOLD, M_BOSS]), bevel=0.04)
    for (x, z) in [(-1.9, 0.0), (-1.55, 1.25), (-1.55, -1.25), (3.2, 0.8), (3.2, -0.8), (2.95, 0.0)]:
        B.box((x, -1.28, z), (0.3, 0.14, 0.15), M_CYAN if x < 0 else M_RED_G, bevel=0.03)
    # Piques / antennes
    for (x, z, h, rx, ry) in [(-1.2, 2.5, 1.7, -25, 20), (2.2, 2.4, 1.9, 20, -15), (2.0, -2.5, 1.6, 20, 15), (-1.4, -2.4, 1.5, -20, -20)]:
        B.cyl((x, 0.1, z), 0.05, h, M_STEEL, rot=rot_xyz(ry, rx, 0), seg=8)
        B.ell((x, 0.1, z + h * 0.45), (0.1, 0.1, 0.1), M_RED_G)
    finish(B, "boss_tyrant")


# ---------------------------------------------------------------------------
# Construction
# ---------------------------------------------------------------------------
build_player()
build_drone()
build_interceptor()
build_gunner()
build_bomber()
build_splitter()
build_asteroid("asteroid_a", 11, 1.05, emissive=False)
build_asteroid("asteroid_b", 23, 0.95, emissive=True)
build_asteroid("asteroid_c", 37, 1.1, emissive=False)
build_pod()
build_boss_cruiser()
build_boss_sentinel()
build_boss_tyrant()

layout_showcase()

# Ajoute un sol/arrière-plan simple dans le .blend pour visualiser
bpy.ops.wm.save_as_mainfile(filepath=os.path.join(BLEND_DIR, "void_lance_assets.blend"))
print("[VL] blend sauvegardé ->", os.path.join(BLEND_DIR, "void_lance_assets.blend"))
