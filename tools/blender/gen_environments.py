"""Generate 18 high-detail sculpted & animated 3D world environment .glb models for TuxFighter:
3 open-center side borders, 3 animated overhead arches, and 12 landmarks/vehicles/trees/sky life.
"""

import math
import os
import sys

import bpy
import bmesh

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from common import (
    add_beveled_box,
    add_cone,
    add_curved_tube,
    add_cylinder,
    add_extruded_plate,
    add_faceted_crystal,
    add_lathe,
    add_organic_blob,
    add_pose_action,
    add_sphere,
    add_torus,
    apply_box_uvs,
    bind_parts_to_bones,
    create_armature,
    export_glb,
    join_static_parts,
    make_pbr_mat,
    reset_scene,
)

WORLD_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/world"))


def _add_continuous_snowbank(
    name,
    x_inner,
    x_outer,
    z_base,
    peak_h,
    mat,
    side,
    y_len=8.0,
    y_segs=20,
    x_segs=8,
    phase=0.0,
):
    """Create a smoothly contoured, seamlessly-tiling snowbank ribbon along Y in [-y_len/2, y_len/2].
    Cross-section height tapers flush to z_base at inner/outer edges and undulates strictly periodically
    so adjacent 8m tiles weld with zero seams and zero discrete bulbous hills.
    """
    mesh = bpy.data.meshes.new(name)
    bm = bmesh.new()
    verts = []
    half_y = y_len * 0.5
    for iy in range(y_segs + 1):
        t = iy / float(y_segs)
        y = -half_y + t * y_len
        # Strictly periodic along y (value & slope match identically at t=0 and t=1)
        mod = (
            1.0
            + 0.16 * math.cos(t * math.tau + phase)
            + 0.08 * math.sin(t * math.tau * 2.0 - phase * 0.5)
        )
        edge_shift = 0.08 * math.sin(t * math.tau + phase * 1.3)
        row = []
        for ix in range(x_segs + 1):
            u = ix / float(x_segs)
            x_mag = x_inner + (x_outer - x_inner) * u
            if 0 < ix < x_segs:
                x_mag += edge_shift * math.sin(math.pi * u)
            arch = math.sin(math.pi * u) ** 1.35
            z = z_base + peak_h * mod * arch
            row.append(bm.verts.new((side * x_mag, y, z)))
        verts.append(row)

    for iy in range(y_segs):
        for ix in range(x_segs):
            v00 = verts[iy][ix]
            v10 = verts[iy][ix + 1]
            v11 = verts[iy + 1][ix + 1]
            v01 = verts[iy + 1][ix]
            if side > 0:
                bm.faces.new((v00, v10, v11, v01))
            else:
                bm.faces.new((v00, v01, v11, v10))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.data.materials.append(mat)
    apply_box_uvs(obj, scale=0.45)
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.shade_smooth()
    obj.select_set(False)
    return obj


# ---- 3 Open-Center Modular Side Border Segments (|x| >= 7.15, y in [-4.0, 4.0]) ----

def build_border_snow_street():
    """Granite sidewalks, seamless continuous snowbanks, Victorian streetlamps, hedges & hydrants."""
    reset_scene()
    m_curb = make_pbr_mat(
        "SnowCurb", (0.34, 0.37, 0.43, 1.0), roughness=0.68,
        surface="concrete_hazard", normal_strength=0.55, uv_scale=1.6,
    )
    m_snow = make_pbr_mat(
        "SnowDrift", (0.91, 0.94, 0.99, 1.0), roughness=0.78,
        surface="snow_drift", normal_strength=0.28, uv_scale=0.6,
    )
    m_iron = make_pbr_mat("LampIron", (0.10, 0.12, 0.16, 1.0), metallic=0.82, roughness=0.30)
    m_lamp = make_pbr_mat(
        "LampGlow", (1.0, 0.82, 0.42, 1.0),
        emission_rgba=(1.0, 0.82, 0.42, 1.0), emission_strength=3.0,
    )
    m_hedge = make_pbr_mat(
        "SnowHedge", (0.11, 0.34, 0.19, 1.0), roughness=0.70,
        surface="foliage_bark", normal_strength=0.50, uv_scale=2.0,
    )
    m_red = make_pbr_mat("HydrantRed", (0.86, 0.16, 0.14, 1.0), metallic=0.30, roughness=0.32, coat=0.4)
    objs = []
    for side in (-1.0, 1.0):
        side_phase = 0.0 if side > 0 else 1.8
        # Beveled granite curb & wide sidewalk slab
        objs.append(add_beveled_box(f"Curb{side}", (side * 7.36, 0, 0.10), (0.42, 8.0, 0.32), m_curb, bevel_width=0.04))
        objs.append(add_beveled_box(f"Walk{side}", (side * 8.65, 0, 0.04), (2.25, 8.0, 0.24), m_curb, bevel_width=0.03))
        # Two smooth, seamlessly-tiling continuous snowbank ribbons per side
        objs.append(_add_continuous_snowbank(
            f"CurbDrift_{side}", 7.48, 8.30, 0.14, 0.28, m_snow, side, phase=side_phase,
        ))
        objs.append(_add_continuous_snowbank(
            f"OuterDrift_{side}", 8.65, 11.40, -0.12, 0.52, m_snow, side, phase=side_phase + 0.9,
        ))
        # Snow-dusted trimmed hedge bush with smooth beveled snow cap
        objs.append(add_beveled_box(f"Hedge_{side}", (side * 9.15, -2.0, 0.56), (0.68, 2.2, 0.74), m_hedge, bevel_width=0.12))
        objs.append(add_beveled_box(
            f"HedgeSnow_{side}", (side * 9.15, -2.0, 0.93), (0.76, 2.28, 0.24), m_snow, bevel_width=0.09,
        ))
        # Victorian cast-iron streetlamp post with warm glowing glass lantern
        objs.append(add_cylinder(f"LampBase_{side}", (side * 7.95, 2.2, 0.42), 0.16, 0.62, m_iron, verts=8, bevel_width=0.02))
        objs.append(add_cylinder(f"LampPost_{side}", (side * 7.95, 2.2, 2.05), 0.08, 2.85, m_iron, verts=8))
        objs.append(add_torus(f"LampCollar_{side}", (side * 7.95, 2.2, 3.25), 0.13, 0.025, m_iron, major_seg=10, minor_seg=6))
        objs.append(add_cylinder(f"LampGlass_{side}", (side * 7.95, 2.2, 3.55), 0.18, 0.42, m_lamp, verts=6))
        objs.append(add_cone(f"LampCap_{side}", (side * 7.95, 2.2, 3.88), 0.28, 0.05, 0.26, m_iron, verts=6))
        # Classic red fire hydrant on one side
        if side < 0:
            objs.append(add_cylinder("HydBody", (side * 7.72, -0.4, 0.46), 0.14, 0.56, m_red, verts=10))
            objs.append(add_sphere("HydCap", (side * 7.72, -0.4, 0.76), (0.15, 0.15, 0.11), m_red, 10, 6))
            objs.append(add_cylinder("HydNoz", (side * 7.72, -0.4, 0.56), 0.06, 0.36, m_red, verts=8, rot=(0, math.pi * 0.5, 0)))
    export_glb(os.path.join(WORLD_DIR, "border_snow_street.glb"), [join_static_parts("BorderSnowStreet", objs)], has_animations=False)


def build_border_forest_trail():
    """Timber split-rail fences, mossy woodland boulders, lush fern tufts, mileposts & brass lanterns."""
    reset_scene()
    m_wood = make_pbr_mat(
        "TrailWood", (0.34, 0.21, 0.11, 1.0), roughness=0.76,
        surface="wood_planks", normal_strength=0.65, uv_scale=1.8,
    )
    m_moss = make_pbr_mat(
        "TrailMoss", (0.16, 0.44, 0.17, 1.0), roughness=0.72,
        surface="foliage_bark", normal_strength=0.60, uv_scale=1.8,
    )
    m_rock = make_pbr_mat("TrailRock", (0.34, 0.35, 0.32, 1.0), roughness=0.80)
    m_fern = make_pbr_mat("TrailFern", (0.20, 0.58, 0.20, 1.0), roughness=0.62)
    m_brass = make_pbr_mat("TrailBrass", (0.68, 0.52, 0.22, 1.0), metallic=0.82, roughness=0.28)
    m_glow = make_pbr_mat(
        "TrailLantern", (1.0, 0.80, 0.36, 1.0),
        emission_rgba=(1.0, 0.80, 0.36, 1.0), emission_strength=3.0,
    )
    objs = []
    for side in (-1.0, 1.0):
        # Soft mossy grass shoulder
        objs.append(add_beveled_box(f"EdgeSoil{side}", (side * 8.15, 0, -0.02), (1.95, 8.0, 0.22), m_moss, bevel_width=0.06))
        # Split-rail wooden fence posts & dual rails
        for py in (-3.2, -1.0, 1.2, 3.2):
            objs.append(add_cylinder(f"Post_{side}_{py}", (side * 7.55, py, 0.52), 0.12, 1.12, m_wood, verts=8, rot=(0.03 * side, -0.03, py * 0.2)))
        objs.append(add_cylinder(f"RailTop_{side}", (side * 7.55, 0, 0.88), 0.065, 7.9, m_wood, verts=8, rot=(math.pi * 0.5, 0, 0)))
        objs.append(add_cylinder(f"RailBot_{side}", (side * 7.55, 0, 0.44), 0.065, 7.9, m_wood, verts=8, rot=(math.pi * 0.5, 0, 0)))
        # Mossy boulders along the outer shoulder
        for by, sc, seed in ((-2.4, 0.65, 3), (0.2, 0.82, 9), (2.5, 0.58, 15)):
            objs.append(add_organic_blob(
                f"Rock_{side}_{by}", (side * 8.55, by, 0.28 * sc), (0.72 * sc, 0.88 * sc, 0.48 * sc),
                m_rock, bumps=5, seed=seed + (0 if side > 0 else 7), segs=10, rings=7, amp=0.22,
            ))
            # Fern leaf fan sprouting near each boulder
            for f_i in range(3):
                ang = -0.6 + f_i * 0.6
                objs.append(add_beveled_box(
                    f"Fern_{side}_{by}_{f_i}", (side * 8.05, by + 0.42 + f_i * 0.16, 0.22),
                    (0.55, 0.14, 0.06), m_fern, rot=(0.25, side * -0.45, ang), bevel_width=0.015,
                ))
        # Tall woodland trail lantern post
        objs.append(add_cylinder(f"LPost_{side}", (side * 7.95, 1.2, 1.32), 0.10, 2.4, m_wood, verts=8))
        objs.append(add_beveled_box(f"LArm_{side}", (side * 7.62, 1.2, 2.42), (0.72, 0.12, 0.12), m_wood, bevel_width=0.02))
        objs.append(add_cylinder(f"LCore_{side}", (side * 7.36, 1.2, 2.15), 0.13, 0.28, m_glow, verts=6))
        objs.append(add_cone(f"LCap_{side}", (side * 7.36, 1.2, 2.34), 0.22, 0.04, 0.16, m_brass, verts=6))
    export_glb(os.path.join(WORLD_DIR, "border_forest_trail.glb"), [join_static_parts("BorderForestTrail", objs)], has_animations=False)


def build_border_warehouse_aisle():
    """Yellow/charcoal steel guardrails, strapped wooden pallets & crates, I-beam stanchions & bollards."""
    reset_scene()
    m_steel = make_pbr_mat(
        "WhSteel", (0.19, 0.21, 0.25, 1.0), metallic=0.84, roughness=0.34,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.6,
    )
    m_yellow = make_pbr_mat("WhYellow", (0.96, 0.72, 0.10, 1.0), metallic=0.32, roughness=0.34)
    m_wood = make_pbr_mat(
        "WhPallet", (0.60, 0.44, 0.24, 1.0), roughness=0.72,
        surface="wood_planks", normal_strength=0.58, uv_scale=1.8,
    )
    m_card = make_pbr_mat("WhCardboard", (0.70, 0.56, 0.36, 1.0), roughness=0.78)
    m_blue = make_pbr_mat("WhDrumBlue", (0.14, 0.42, 0.78, 1.0), metallic=0.45, roughness=0.30, coat=0.35)
    m_amber = make_pbr_mat(
        "WhAmber", (1.0, 0.62, 0.10, 1.0),
        emission_rgba=(1.0, 0.62, 0.10, 1.0), emission_strength=2.4,
    )
    objs = []
    for side in (-1.0, 1.0):
        # Industrial safety curb & corrugated yellow guardrail
        objs.append(add_beveled_box(f"Curb{side}", (side * 7.45, 0, 0.08), (0.62, 8.0, 0.22), m_steel, bevel_width=0.03))
        objs.append(add_beveled_box(f"Guard{side}", (side * 7.42, 0, 0.58), (0.14, 8.0, 0.26), m_yellow, bevel_width=0.02))
        for py in (-3.0, -1.0, 1.0, 3.0):
            objs.append(add_beveled_box(f"GPost{side}_{py}", (side * 7.48, py, 0.36), (0.16, 0.16, 0.68), m_steel, bevel_width=0.02))
        # Safety bollards flanking the cargo bay
        for by in (-3.6, 3.6):
            objs.append(add_cylinder(f"Bollard{side}_{by}", (side * 7.36, by, 0.48), 0.11, 0.88, m_yellow, verts=10))
            objs.append(add_cylinder(f"BolCap{side}_{by}", (side * 7.36, by, 0.90), 0.115, 0.09, m_amber, verts=10))
        # Structural warehouse I-beam stanchion column
        objs.append(add_beveled_box(f"IBeamWeb{side}", (side * 9.15, 0.0, 2.2), (0.24, 0.46, 4.4), m_steel, bevel_width=0.02))
        objs.append(add_beveled_box(f"IBeamF1{side}", (side * 8.95, 0.0, 2.2), (0.14, 0.68, 4.4), m_steel, bevel_width=0.02))
        objs.append(add_beveled_box(f"IBeamF2{side}", (side * 9.35, 0.0, 2.2), (0.14, 0.68, 4.4), m_steel, bevel_width=0.02))
        # Wooden shipping pallet + stacked crates & blue chemical drum
        objs.append(add_beveled_box(f"Pallet{side}", (side * 8.38, -2.1, 0.08), (1.15, 1.25, 0.14), m_wood, bevel_width=0.02))
        objs.append(add_beveled_box(f"CrateA{side}", (side * 8.36, -2.1, 0.56), (0.94, 1.02, 0.82), m_wood, bevel_width=0.04))
        objs.append(add_beveled_box(f"BoxB{side}", (side * 8.38, -2.05, 1.24), (0.68, 0.72, 0.54), m_card, rot=(0, 0, 0.18 * side), bevel_width=0.03))
        objs.append(add_cylinder(f"Drum{side}", (side * 8.42, 2.25, 0.56), 0.36, 1.02, m_blue, verts=12, bevel_width=0.02))
        objs.append(add_torus(f"DrumRib{side}", (side * 8.42, 2.25, 0.60), 0.37, 0.025, m_steel, major_seg=14, minor_seg=6))
        # Conduit pipes along outer rail
        objs.append(add_cylinder(f"Pipe{side}", (side * 8.95, 0.0, 3.65), 0.09, 8.0, m_yellow, verts=8, rot=(math.pi * 0.5, 0, 0)))
    export_glb(os.path.join(WORLD_DIR, "border_warehouse_aisle.glb"), [join_static_parts("BorderWarehouseAisle", objs)], has_animations=False)


# ---- 3 Animated Overhead Corridor Arches (x in [-8.6, 8.6], clearance z >= 6.5) ----

def build_env_street_arch():
    """Twin cast-iron lamp pillars with swaying catenary festoon light strings & central wreath."""
    reset_scene()
    m_iron = make_pbr_mat(
        "ArchIron", (0.10, 0.12, 0.16, 1.0), metallic=0.84, roughness=0.28,
        surface="brushed_metal", normal_strength=0.45, uv_scale=1.6,
    )
    m_pine = make_pbr_mat(
        "ArchPine", (0.10, 0.38, 0.18, 1.0), roughness=0.66,
        surface="foliage_bark", normal_strength=0.50, uv_scale=2.0,
    )
    m_gold = make_pbr_mat("ArchGold", (1.0, 0.82, 0.28, 1.0), emission_rgba=(1.0, 0.82, 0.28, 1.0), emission_strength=3.0)
    m_ruby = make_pbr_mat("ArchRuby", (1.0, 0.20, 0.26, 1.0), emission_rgba=(1.0, 0.20, 0.26, 1.0), emission_strength=3.0)
    m_cyan = make_pbr_mat("ArchCyan", (0.24, 0.92, 1.0, 1.0), emission_rgba=(0.24, 0.92, 1.0, 1.0), emission_strength=2.8)

    arm = create_armature(
        "EnvStreetArch",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("strand", (0, 0, 7.6), (0, 0, 6.2), "root"),
        ],
    )
    parts = []
    for side in (-1.0, 1.0):
        parts.append((add_cylinder(f"Base{side}", (side * 8.45, 0, 0.45), 0.56, 0.9, m_iron, verts=8, bevel_width=0.04), "root"))
        parts.append((add_cylinder(f"Pillar{side}", (side * 8.45, 0, 4.1), 0.26, 6.8, m_iron, verts=10), "root"))
        parts.append((add_curved_tube(
            f"Scroll{side}",
            [(side * 8.45, 0, 6.8), (side * 8.05, 0, 7.7), (side * 6.9, 0, 7.85)],
            [0.20, 0.16, 0.12], m_iron, verts=8,
        ), "root"))
        parts.append((add_sphere(f"Finial{side}", (side * 8.45, 0, 7.78), (0.34, 0.34, 0.34), m_gold, 10, 8), "root"))

    # Swaying catenary festoon light string & festive central wreath
    cable_pts = []
    for i in range(13):
        t = (i / 12.0) * 2.0 - 1.0
        x = t * 7.8
        z = 7.65 - (1.0 - t * t) * 0.85
        cable_pts.append((x, 0.0, z))
    parts.append((add_curved_tube("Festoon", cable_pts, [0.06] * len(cable_pts), m_iron, verts=6), "strand"))
    bulbs = [m_gold, m_ruby, m_cyan]
    for i, (x, y, z) in enumerate(cable_pts[1:-1]):
        parts.append((add_sphere(f"Bulb_{i}", (x, y, z - 0.18), (0.14, 0.14, 0.18), bulbs[i % 3], 8, 6), "strand"))
    parts.append((add_torus("Wreath", (0, -0.05, 6.85), 0.62, 0.20, m_pine, major_seg=14, minor_seg=7, rot=(math.pi * 0.5, 0, 0)), "strand"))
    parts.append((add_sphere("Bow", (0, -0.22, 6.32), (0.20, 0.12, 0.18), m_ruby, 8, 6), "strand"))

    mesh = bind_parts_to_bones(arm, parts)

    def sway(_pb, t):
        return {"strand": ((0, 0, 0), (0.10 * math.sin(t * math.tau), 0, 0.02 * math.sin(t * math.tau * 2.0)), None)}

    add_pose_action(arm, "Sway", 24, 48, sway)
    export_glb(os.path.join(WORLD_DIR, "env_street_arch.glb"), [arm, mesh])


def build_env_forest_arch():
    """Mossy stone trail pillars supporting a curved timber log arch with swaying brass lanterns."""
    reset_scene()
    m_stone = make_pbr_mat(
        "FArchStone", (0.36, 0.37, 0.34, 1.0), roughness=0.80,
        surface="brick_stucco", normal_strength=0.65, uv_scale=1.6,
    )
    m_wood = make_pbr_mat(
        "FArchWood", (0.32, 0.19, 0.10, 1.0), roughness=0.76,
        surface="foliage_bark", normal_strength=0.68, uv_scale=1.8,
    )
    m_ivy = make_pbr_mat("FArchIvy", (0.16, 0.52, 0.20, 1.0), roughness=0.64)
    m_glow = make_pbr_mat(
        "FArchGlow", (1.0, 0.80, 0.36, 1.0),
        emission_rgba=(1.0, 0.80, 0.36, 1.0), emission_strength=3.0,
    )
    arm = create_armature(
        "EnvForestArch",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("lantern_l", (-4.4, 0, 7.2), (-4.4, 0, 5.9), "root"),
            ("lantern_r", (4.4, 0, 7.2), (4.4, 0, 5.9), "root"),
        ],
    )
    parts = []
    for side in (-1.0, 1.0):
        parts.append((add_beveled_box(f"Base{side}", (side * 8.45, 0, 1.15), (1.35, 1.45, 2.3), m_stone, bevel_width=0.08), "root"))
        parts.append((add_beveled_box(f"Cap{side}", (side * 8.45, 0, 2.40), (1.55, 1.62, 0.28), m_stone, bevel_width=0.05), "root"))
        parts.append((add_cylinder(f"LogCol{side}", (side * 8.45, 0, 4.9), 0.36, 5.0, m_wood, verts=10), "root"))
    arch_pts = []
    for i in range(11):
        t = (i / 10.0) * 2.0 - 1.0
        arch_pts.append((t * 8.45, 0.0, 7.0 + (1.0 - t * t) * 1.4))
    parts.append((add_curved_tube("ArchLog", arch_pts, [0.38] * len(arch_pts), m_wood, verts=10), "root"))
    for ix, iy, iz in ((-6.8, -0.35, 7.3), (-2.2, 0.32, 8.2), (2.4, -0.34, 8.2), (6.8, 0.28, 7.3)):
        parts.append((add_organic_blob(f"Ivy_{ix}", (ix, iy, iz), (1.15, 0.55, 0.45), m_ivy, bumps=4, seed=int(abs(ix * 5)), segs=10, rings=6, amp=0.20), "root"))
    for bone, lx in (("lantern_l", -4.4), ("lantern_r", 4.4)):
        parts.append((add_cylinder(f"Rope_{bone}", (lx, 0, 6.95), 0.04, 0.85, m_wood, verts=6), bone))
        parts.append((add_cylinder(f"LGlow_{bone}", (lx, 0, 6.45), 0.19, 0.38, m_glow, verts=6), bone))
        parts.append((add_cone(f"LCap_{bone}", (lx, 0, 6.68), 0.28, 0.05, 0.18, m_stone, verts=6), bone))

    mesh = bind_parts_to_bones(arm, parts)

    def sway(_pb, t):
        a = 0.16 * math.sin(t * math.tau)
        return {
            "lantern_l": ((0, 0, 0), (a * 0.5, a, 0), None),
            "lantern_r": ((0, 0, 0), (-a * 0.4, a * 0.9, 0), None),
        }

    add_pose_action(arm, "Sway", 24, 48, sway)
    export_glb(os.path.join(WORLD_DIR, "env_forest_arch.glb"), [arm, mesh])


def build_env_warehouse_crane():
    """Yellow industrial I-beam overhead gantry crane with animated rolling trolley & swinging crate."""
    reset_scene()
    m_yellow = make_pbr_mat(
        "CraneYellow", (0.94, 0.68, 0.08, 1.0), metallic=0.58, roughness=0.32,
        surface="armor_panel", normal_strength=0.55, uv_scale=1.6,
    )
    m_dark = make_pbr_mat("CraneDark", (0.14, 0.16, 0.20, 1.0), metallic=0.84, roughness=0.34)
    m_wood = make_pbr_mat(
        "CraneCrate", (0.64, 0.48, 0.26, 1.0), roughness=0.72,
        surface="wood_planks", normal_strength=0.55, uv_scale=1.6,
    )
    m_lamp = make_pbr_mat(
        "CraneLamp", (1.0, 0.90, 0.65, 1.0),
        emission_rgba=(1.0, 0.90, 0.65, 1.0), emission_strength=3.0,
    )
    arm = create_armature(
        "EnvWarehouseCrane",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("trolley", (0, 0, 7.35), (0, 0, 6.75), "root"),
            ("load", (0, 0, 6.85), (0, 0, 5.45), "trolley"),
        ],
    )
    parts = [
        (add_beveled_box("BeamMain", (0, 0, 7.85), (18.0, 0.85, 0.68), m_yellow, bevel_width=0.05), "root"),
        (add_beveled_box("BeamRail", (0, 0, 7.42), (17.2, 0.42, 0.20), m_dark, bevel_width=0.02), "root"),
    ]
    for side in (-1.0, 1.0):
        parts.append((add_beveled_box(f"Col{side}", (side * 8.45, 0, 3.85), (0.86, 1.12, 7.7), m_dark, bevel_width=0.05), "root"))
        parts.append((add_beveled_box(f"Brace{side}", (side * 7.85, 0, 6.45), (0.38, 0.72, 1.85), m_yellow, rot=(0, side * 0.65, 0), bevel_width=0.03), "root"))
        parts.append((add_cone(f"Shade{side}", (side * 5.2, -0.58, 7.22), 0.42, 0.14, 0.26, m_dark, verts=10), "root"))
        parts.append((add_sphere(f"Bulb{side}", (side * 5.2, -0.58, 7.08), (0.20, 0.20, 0.14), m_lamp, 8, 6), "root"))
    parts.append((add_beveled_box("TrolleyCar", (0, 0, 7.24), (1.45, 0.95, 0.46), m_dark, bevel_width=0.04), "trolley"))
    parts.append((add_cylinder("CableL", (-0.36, 0, 6.52), 0.04, 1.15, m_dark, verts=6), "load"))
    parts.append((add_cylinder("CableR", (0.36, 0, 6.52), 0.04, 1.15, m_dark, verts=6), "load"))
    parts.append((add_beveled_box("Cargo", (0, 0, 5.65), (1.25, 0.95, 0.78), m_wood, bevel_width=0.04), "load"))

    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        s = math.sin(t * math.tau)
        return {
            "trolley": ((2.8 * s, 0, 0), (0, 0, 0), None),
            "load": ((0, 0, 0), (0, 0.12 * math.cos(t * math.tau), 0), None),
        }

    add_pose_action(arm, "Idle", 24, 96, idle)
    export_glb(os.path.join(WORLD_DIR, "env_warehouse_crane.glb"), [arm, mesh])


# ---- 12 Sculpted, Animated Landmarks, Vehicles, Trees & Sky Life ----

def build_env_snow_house():
    """Cozy snow-covered alpine/suburban house with dormer, porch lantern, warm windows & animated chimney smoke."""
    reset_scene()
    m_wall = make_pbr_mat(
        "HouseWood", (0.64, 0.38, 0.26, 1.0), roughness=0.72,
        surface="wood_planks", normal_strength=0.60, uv_scale=1.8,
    )
    m_stone = make_pbr_mat(
        "HouseStone", (0.36, 0.37, 0.41, 1.0), roughness=0.80,
        surface="brick_stucco", normal_strength=0.62, uv_scale=1.6,
    )
    m_roof = make_pbr_mat("HouseRoof", (0.48, 0.16, 0.14, 1.0), roughness=0.60)
    m_snow = make_pbr_mat(
        "HouseSnow", (0.92, 0.95, 1.0, 1.0), roughness=0.78,
        surface="snow_drift", normal_strength=0.26, uv_scale=0.6,
    )
    m_win = make_pbr_mat(
        "HouseWin", (1.0, 0.80, 0.36, 1.0),
        emission_rgba=(1.0, 0.80, 0.36, 1.0), emission_strength=2.6,
    )
    m_trim = make_pbr_mat("HouseTrim", (0.22, 0.14, 0.09, 1.0), roughness=0.70)

    arm = create_armature(
        "EnvSnowHouse",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("smoke1", (1.25, 0.4, 5.2), (1.25, 0.4, 5.8), "root"),
            ("smoke2", (1.25, 0.4, 5.9), (1.25, 0.4, 6.5), "root"),
        ],
    )
    roof_profile = [(-2.35, 0.0), (0.0, 2.15), (2.35, 0.0), (2.10, -0.18), (0.0, 1.72), (-2.10, -0.18)]
    parts = [
        (add_beveled_box("Plinth", (0, 0, 0.32), (4.2, 3.6, 0.64), m_stone, bevel_width=0.06), "root"),
        (add_beveled_box("Body", (0, 0, 1.92), (3.85, 3.25, 2.65), m_wall, bevel_width=0.06), "root"),
        # Corner timber beams
        (add_beveled_box("BeamFL", (-1.92, -1.62, 1.92), (0.22, 0.22, 2.7), m_trim, bevel_width=0.02), "root"),
        (add_beveled_box("BeamFR", (1.92, -1.62, 1.92), (0.22, 0.22, 2.7), m_trim, bevel_width=0.02), "root"),
        (add_beveled_box("BeamBL", (-1.92, 1.62, 1.92), (0.22, 0.22, 2.7), m_trim, bevel_width=0.02), "root"),
        (add_beveled_box("BeamBR", (1.92, 1.62, 1.92), (0.22, 0.22, 2.7), m_trim, bevel_width=0.02), "root"),
        # Gable roof + drooping thick snow blanket
        (add_extruded_plate("Roof", (0, 0, 3.12), roof_profile, 3.85, m_roof, rot=(math.pi * 0.5, 0, 0), bevel_width=0.04), "root"),
        (add_beveled_box("SnowL", (-1.18, 0, 4.22), (2.55, 4.05, 0.34), m_snow, rot=(0, -0.74, 0), bevel_width=0.10), "root"),
        (add_beveled_box("SnowR", (1.18, 0, 4.22), (2.55, 4.05, 0.34), m_snow, rot=(0, 0.74, 0), bevel_width=0.10), "root"),
        # Dormer & chimney
        (add_beveled_box("Dormer", (-0.65, -1.15, 4.18), (1.05, 1.15, 0.95), m_wall, bevel_width=0.04), "root"),
        (add_beveled_box("DormWin", (-0.65, -1.73, 4.18), (0.58, 0.08, 0.56), m_win, bevel_width=0.01), "root"),
        (add_beveled_box("DormRoof", (-0.65, -1.18, 4.74), (1.28, 1.38, 0.22), m_snow, bevel_width=0.06), "root"),
        (add_beveled_box("Chimney", (1.25, 0.4, 4.55), (0.68, 0.68, 1.65), m_stone, bevel_width=0.04), "root"),
        (add_beveled_box("ChimCap", (1.25, 0.4, 5.40), (0.82, 0.82, 0.16), m_snow, bevel_width=0.04), "root"),
        # Porch overhang, wooden door & warm recessed glowing windows with mullions
        (add_beveled_box("Door", (0, -1.64, 1.38), (0.82, 0.12, 1.56), m_trim, bevel_width=0.02), "root"),
        (add_beveled_box("Porch", (0, -2.02, 2.34), (1.68, 0.88, 0.18), m_snow, rot=(0.24, 0, 0), bevel_width=0.05), "root"),
        (add_sphere("PorchLamp", (0.68, -1.86, 2.08), (0.12, 0.12, 0.15), m_win, 8, 6), "root"),
    ]
    for wx, wy, wz, rotz in ((-1.15, -1.64, 1.85, 0.0), (1.15, -1.64, 1.85, 0.0), (-1.94, 0.0, 1.85, math.pi * 0.5), (1.94, 0.0, 1.85, math.pi * 0.5)):
        parts.append((add_beveled_box(f"Win_{wx}_{wy}", (wx, wy, wz), (0.82, 0.10, 0.86), m_win, rot=(0, 0, rotz), bevel_width=0.01), "root"))
        parts.append((add_beveled_box(f"WinFrame_{wx}_{wy}", (wx, wy, wz), (0.94, 0.14, 0.10), m_trim, rot=(0, 0, rotz), bevel_width=0.01), "root"))
        parts.append((add_beveled_box(f"WinBar_{wx}_{wy}", (wx, wy, wz), (0.08, 0.14, 0.90), m_trim, rot=(0, 0, rotz), bevel_width=0.01), "root"))

    parts.append((add_organic_blob("Smoke1", (1.25, 0.4, 5.65), (0.34, 0.34, 0.28), m_snow, bumps=4, seed=3, segs=10, rings=7, amp=0.16), "smoke1"))
    parts.append((add_organic_blob("Smoke2", (1.32, 0.45, 6.25), (0.48, 0.48, 0.38), m_snow, bumps=4, seed=7, segs=10, rings=7, amp=0.18), "smoke2"))

    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        s1 = t
        s2 = (t + 0.5) % 1.0
        return {
            "smoke1": ((0.18 * math.sin(s1 * math.tau), 0, 1.05 * s1), (0, 0, s1 * 0.8), (0.6 + 0.7 * s1,) * 3),
            "smoke2": ((0.28 * math.cos(s2 * math.tau), 0, 1.25 * s2), (0, 0, -s2 * 0.6), (0.5 + 0.8 * s2,) * 3),
        }

    add_pose_action(arm, "Idle", 24, 60, idle)
    export_glb(os.path.join(WORLD_DIR, "env_snow_house.glb"), [arm, mesh])


def build_env_town_house():
    """Colorful 2-story European townhouse with terracotta roof, striped awning, balcony & swaying shop sign."""
    reset_scene()
    m_plaster = make_pbr_mat(
        "TownOchre", (0.86, 0.62, 0.36, 1.0), roughness=0.72,
        surface="brick_stucco", normal_strength=0.60, uv_scale=1.8,
    )
    m_stone = make_pbr_mat(
        "TownStone", (0.46, 0.44, 0.40, 1.0), roughness=0.78,
        surface="brick_stucco", normal_strength=0.55, uv_scale=1.6,
    )
    m_roof = make_pbr_mat("TownTerra", (0.76, 0.28, 0.16, 1.0), roughness=0.58)
    m_wood = make_pbr_mat("TownWood", (0.30, 0.18, 0.10, 1.0), roughness=0.70)
    m_teal = make_pbr_mat("TownTeal", (0.14, 0.56, 0.58, 1.0), roughness=0.55)
    m_win = make_pbr_mat(
        "TownWin", (1.0, 0.84, 0.44, 1.0),
        emission_rgba=(1.0, 0.84, 0.44, 1.0), emission_strength=2.2,
    )
    arm = create_armature(
        "EnvTownHouse",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("sign", (1.25, -2.05, 2.55), (1.25, -2.05, 1.95), "root"),
        ],
    )
    roof_prof = [(-2.05, 0.0), (0.0, 1.65), (2.05, 0.0), (1.82, -0.18), (0.0, 1.32), (-1.82, -0.18)]
    parts = [
        (add_beveled_box("GroundFloor", (0, 0, 1.35), (3.65, 3.35, 2.7), m_stone, bevel_width=0.06), "root"),
        (add_beveled_box("UpperFloor", (0, 0, 3.85), (3.72, 3.42, 2.45), m_plaster, bevel_width=0.06), "root"),
        (add_beveled_box("BeltTrim", (0, 0, 2.68), (3.92, 3.60, 0.22), m_stone, bevel_width=0.03), "root"),
        (add_extruded_plate("Roof", (0, 0, 5.02), roof_prof, 3.72, m_roof, rot=(math.pi * 0.5, 0, 0), bevel_width=0.04), "root"),
        (add_beveled_box("Door", (-0.55, -1.70, 1.08), (0.92, 0.14, 1.88), m_wood, bevel_width=0.03), "root"),
        # Striped shop awning
        (add_beveled_box("Awning", (-0.55, -2.08, 2.22), (1.95, 0.88, 0.14), m_teal, rot=(0.35, 0, 0), bevel_width=0.03), "root"),
        (add_beveled_box("AwningBand", (-0.55, -2.08, 2.24), (0.65, 0.90, 0.15), m_roof, rot=(0.35, 0, 0), bevel_width=0.02), "root"),
        # Balcony with flower box
        (add_beveled_box("Balcony", (0.0, -1.96, 3.12), (2.25, 0.56, 0.14), m_stone, bevel_width=0.03), "root"),
        (add_beveled_box("BalRail", (0.0, -2.18, 3.55), (2.22, 0.08, 0.72), m_wood, bevel_width=0.02), "root"),
        (add_beveled_box("SignBracket", (1.25, -1.88, 2.55), (0.10, 0.62, 0.10), m_wood, bevel_width=0.015), "root"),
        (add_beveled_box("SignBoard", (1.25, -2.08, 2.15), (0.08, 0.68, 0.54), m_teal, bevel_width=0.02), "sign"),
    ]
    for wx in (-0.98, 0.0, 0.98):
        parts.append((add_beveled_box(f"UpWin_{wx}", (wx, -1.73, 4.02), (0.62, 0.10, 0.92), m_win, bevel_width=0.015), "root"))
    parts.append((add_beveled_box("ShopWin", (0.95, -1.70, 1.32), (1.12, 0.10, 1.18), m_win, bevel_width=0.015), "root"))

    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {"sign": ((0, 0, 0), (0, 0.18 * math.sin(t * math.tau), 0), None)}

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WORLD_DIR, "env_town_house.glb"), [arm, mesh])


def build_env_city_car():
    """Sleek stylized sedan/hatchback facing -Y with curved cabin, glowing lights, roof gift & 4 spinning wheels."""
    reset_scene()
    m_paint = make_pbr_mat(
        "CarPaint", (0.16, 0.52, 0.88, 1.0), metallic=0.62, roughness=0.22, coat=0.80,
        surface="brushed_metal", normal_strength=0.25, uv_scale=1.8,
    )
    m_glass = make_pbr_mat("CarGlass", (0.12, 0.18, 0.28, 1.0), metallic=0.86, roughness=0.08, coat=0.90)
    m_tire = make_pbr_mat("CarTire", (0.08, 0.08, 0.10, 1.0), roughness=0.84)
    m_chrome = make_pbr_mat("CarChrome", (0.86, 0.89, 0.94, 1.0), metallic=0.94, roughness=0.14)
    m_head = make_pbr_mat("CarHead", (1.0, 0.95, 0.72, 1.0), emission_rgba=(1.0, 0.95, 0.72, 1.0), emission_strength=3.6)
    m_tail = make_pbr_mat("CarTail", (1.0, 0.14, 0.16, 1.0), emission_rgba=(1.0, 0.14, 0.16, 1.0), emission_strength=3.2)
    m_gift = make_pbr_mat("CarGift", (0.94, 0.22, 0.24, 1.0), roughness=0.40)

    wheel_specs = [
        ("wheel_fl", (-0.82, -1.08, 0.36)),
        ("wheel_fr", (0.82, -1.08, 0.36)),
        ("wheel_bl", (-0.82, 1.06, 0.36)),
        ("wheel_br", (0.82, 1.06, 0.36)),
    ]
    bones = [("body", (0, 0, 0.45), (0, 0, 1.15), None)] + [
        (n, p, (p[0] + 0.2, p[1], p[2]), "body") for n, p in wheel_specs
    ]
    arm = create_armature("EnvCityCar", bones)

    parts = [
        # Lower sculpted chassis, curved hood, bumpers & fenders
        (add_beveled_box("Chassis", (0, 0, 0.62), (1.68, 3.62, 0.62), m_paint, bevel_width=0.16), "body"),
        (add_beveled_box("Cabin", (0, 0.22, 1.14), (1.42, 1.98, 0.64), m_paint, bevel_width=0.18), "body"),
        (add_beveled_box("Windshield", (0, -0.74, 1.12), (1.28, 0.36, 0.50), m_glass, rot=(0.48, 0, 0), bevel_width=0.04), "body"),
        (add_beveled_box("RearGlass", (0, 1.14, 1.12), (1.26, 0.32, 0.48), m_glass, rot=(-0.44, 0, 0), bevel_width=0.04), "body"),
        (add_beveled_box("SideGlass", (0, 0.20, 1.14), (1.46, 1.48, 0.42), m_glass, bevel_width=0.04), "body"),
        (add_beveled_box("BumperF", (0, -1.82, 0.40), (1.66, 0.22, 0.20), m_chrome, bevel_width=0.05), "body"),
        (add_beveled_box("BumperB", (0, 1.82, 0.40), (1.66, 0.22, 0.20), m_chrome, bevel_width=0.05), "body"),
        (add_beveled_box("Grille", (0, -1.82, 0.58), (0.78, 0.12, 0.20), m_chrome, bevel_width=0.02), "body"),
        # Roof rack + strapped cargo box
        (add_beveled_box("RackL", (-0.52, 0.28, 1.50), (0.06, 1.32, 0.06), m_chrome, bevel_width=0.01), "body"),
        (add_beveled_box("RackR", (0.52, 0.28, 1.50), (0.06, 1.32, 0.06), m_chrome, bevel_width=0.01), "body"),
        (add_beveled_box("Luggage", (0, 0.32, 1.66), (0.76, 0.68, 0.30), m_gift, bevel_width=0.04), "body"),
    ]
    for side in (-1.0, 1.0):
        parts.append((add_beveled_box(f"HeadL{side}", (side * 0.58, -1.80, 0.68), (0.34, 0.12, 0.18), m_head, bevel_width=0.03), "body"))
        parts.append((add_beveled_box(f"TailL{side}", (side * 0.58, 1.80, 0.68), (0.34, 0.12, 0.18), m_tail, bevel_width=0.03), "body"))
    for wname, (wx, wy, wz) in wheel_specs:
        parts.append((add_cylinder(f"Tire_{wname}", (wx, wy, wz), 0.36, 0.28, m_tire, verts=14, rot=(0, math.pi * 0.5, 0)), wname))
        parts.append((add_cylinder(f"Rim_{wname}", (wx + (0.04 if wx > 0 else -0.04), wy, wz), 0.20, 0.26, m_chrome, verts=10, rot=(0, math.pi * 0.5, 0)), wname))

    mesh = bind_parts_to_bones(arm, parts)

    def drive(_pb, t):
        spin = t * math.tau * 2.0
        pose = {"body": ((0, 0, 0.035 * abs(math.sin(t * math.tau * 2.0))), (0, 0, 0), None)}
        for wname, _ in wheel_specs:
            pose[wname] = ((0, 0, 0), (-spin, 0, 0), None)
        return pose

    add_pose_action(arm, "Drive", 24, 24, drive)
    export_glb(os.path.join(WORLD_DIR, "env_city_car.glb"), [arm, mesh])


def build_env_forest_tree():
    """Sculpted woodland pine & oak tree cluster with flared roots, curved bark trunk & organic wind sway."""
    reset_scene()
    m_bark = make_pbr_mat(
        "TreeBark", (0.32, 0.20, 0.11, 1.0), roughness=0.80,
        surface="foliage_bark", normal_strength=0.72, uv_scale=1.8,
    )
    m_oak = make_pbr_mat(
        "TreeOak", (0.16, 0.50, 0.20, 1.0), roughness=0.66,
        surface="foliage_bark", normal_strength=0.55, uv_scale=2.2,
    )
    m_pine = make_pbr_mat("TreePine", (0.09, 0.36, 0.18, 1.0), roughness=0.64)
    m_rock = make_pbr_mat("TreeRock", (0.38, 0.38, 0.36, 1.0), roughness=0.80)
    m_mush = make_pbr_mat("TreeMush", (0.90, 0.22, 0.16, 1.0), roughness=0.38)

    arm = create_armature(
        "EnvForestTree",
        [
            ("root", (0, 0, 0), (0, 0, 1.8), None),
            ("crown", (0, 0, 2.2), (0, 0, 5.2), "root"),
        ],
    )
    parts = [
        (add_organic_blob("BaseRock", (-1.15, 0.65, 0.32), (0.85, 0.72, 0.45), m_rock, bumps=5, seed=11, segs=10, rings=7, amp=0.20), "root"),
        (add_curved_tube("Trunk", [(0, 0, 0.0), (0.14, 0.06, 1.6), (-0.08, 0.10, 3.2), (0.06, 0.0, 4.6)], [0.58, 0.38, 0.28, 0.18], m_bark, verts=10), "root"),
        # Secondary side pine companion
        (add_cylinder("SubTrunk", (1.65, -0.85, 1.25), 0.24, 2.5, m_bark, verts=8), "root"),
        (add_cone("SubP1", (1.65, -0.85, 2.45), 1.35, 0.25, 1.9, m_pine, verts=10), "crown"),
        (add_cone("SubP2", (1.65, -0.85, 3.65), 1.05, 0.18, 1.7, m_pine, verts=10), "crown"),
        (add_cone("SubP3", (1.65, -0.85, 4.75), 0.72, 0.06, 1.4, m_pine, verts=10), "crown"),
        # Multi-lobe organic oak canopy cluster
        (add_organic_blob("LeafC", (0.0, 0.0, 5.15), (1.85, 1.72, 1.35), m_oak, bumps=6, seed=5, segs=12, rings=8, amp=0.18), "crown"),
        (add_organic_blob("LeafL", (-1.25, 0.42, 4.55), (1.28, 1.15, 1.02), m_oak, bumps=5, seed=9, segs=10, rings=7, amp=0.18), "crown"),
        (add_organic_blob("LeafR", (1.05, 0.55, 4.72), (1.18, 1.12, 0.96), m_oak, bumps=5, seed=13, segs=10, rings=7, amp=0.18), "crown"),
        (add_organic_blob("LeafTop", (-0.25, -0.25, 6.25), (1.15, 1.08, 0.92), m_oak, bumps=5, seed=17, segs=10, rings=7, amp=0.16), "crown"),
        # Cute red woodland mushroom pair
        (add_cylinder("MushStem1", (-0.75, -0.65, 0.16), 0.08, 0.30, m_rock, verts=8), "root"),
        (add_sphere("MushCap1", (-0.75, -0.65, 0.32), (0.24, 0.24, 0.14), m_mush, 10, 6), "root"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def sway(_pb, t):
        return {"crown": ((0, 0, 0), (0.05 * math.sin(t * math.tau), 0.06 * math.cos(t * math.tau), 0), None)}

    add_pose_action(arm, "Sway", 24, 48, sway)
    export_glb(os.path.join(WORLD_DIR, "env_forest_tree.glb"), [arm, mesh])


def build_env_snow_pine():
    """Festive snow-laden Christmas evergreen with ornament baubles, golden star topper & breeze sway."""
    reset_scene()
    m_spruce = make_pbr_mat(
        "SpruceGreen", (0.07, 0.34, 0.18, 1.0), roughness=0.68,
        surface="foliage_bark", normal_strength=0.52, uv_scale=2.2,
    )
    m_snow = make_pbr_mat(
        "PineSnow", (0.94, 0.96, 1.0, 1.0), roughness=0.78,
        surface="snow_drift", normal_strength=0.26, uv_scale=0.6,
    )
    m_bark = make_pbr_mat("PineBark", (0.30, 0.18, 0.10, 1.0), roughness=0.78)
    m_gold = make_pbr_mat("OrbGold", (1.0, 0.84, 0.22, 1.0), emission_rgba=(1.0, 0.84, 0.22, 1.0), emission_strength=3.0)
    m_red = make_pbr_mat("OrbRed", (1.0, 0.18, 0.22, 1.0), emission_rgba=(1.0, 0.18, 0.22, 1.0), emission_strength=2.8)
    m_cyan = make_pbr_mat("OrbCyan", (0.24, 0.92, 1.0, 1.0), emission_rgba=(0.24, 0.92, 1.0, 1.0), emission_strength=2.8)

    arm = create_armature(
        "EnvSnowPine",
        [
            ("root", (0, 0, 0), (0, 0, 1.2), None),
            ("tree", (0, 0, 1.3), (0, 0, 6.2), "root"),
        ],
    )
    snow_skirt_profile = [
        (0.28, 0.34),
        (0.58, 0.30),
        (0.95, 0.21),
        (1.38, 0.11),
        (1.78, 0.04),
        (2.05, 0.0),
    ]
    parts = [
        (add_cylinder("Trunk", (0, 0, 0.85), 0.34, 1.7, m_bark, verts=8), "root"),
        (add_lathe("SnowBase", (0, 0, 0.0), snow_skirt_profile, m_snow, verts=20), "root"),
    ]
    tiers = [(2.1, 2.05, 2.0), (3.4, 1.62, 1.9), (4.6, 1.20, 1.7), (5.65, 0.78, 1.4)]
    orbs = [m_red, m_gold, m_cyan]
    for idx, (tz, r, h) in enumerate(tiers):
        parts.append((add_cone(f"Spruce_{idx}", (0, 0, tz), r, r * 0.20, h, m_spruce, verts=12), "tree"))
        parts.append((add_cone(f"SnowCap_{idx}", (0, 0, tz + 0.18), r * 0.92, r * 0.22, h * 0.72, m_snow, verts=12), "tree"))
        for k in range(3):
            a = idx * 1.1 + k * (math.tau / 3.0)
            parts.append((add_sphere(
                f"Bauble_{idx}_{k}", (math.cos(a) * r * 0.88, math.sin(a) * r * 0.88, tz - h * 0.22),
                (0.16, 0.16, 0.16), orbs[(idx + k) % 3], 8, 6,
            ), "tree"))
    parts.append((add_faceted_crystal("Star", (0, 0, 6.55), 0.34, 0.72, m_gold, sides=5), "tree"))
    mesh = bind_parts_to_bones(arm, parts)

    def sway(_pb, t):
        return {"tree": ((0, 0, 0), (0.04 * math.sin(t * math.tau), 0.05 * math.cos(t * math.tau), 0), None)}

    add_pose_action(arm, "Sway", 24, 48, sway)
    export_glb(os.path.join(WORLD_DIR, "env_snow_pine.glb"), [arm, mesh])


def build_env_warehouse_rack():
    """Tall blue/orange steel pallet shelving rack loaded with crates, drums & spinning exhaust fan."""
    reset_scene()
    m_blue = make_pbr_mat(
        "RackBlue", (0.12, 0.34, 0.68, 1.0), metallic=0.72, roughness=0.30,
        surface="armor_panel", normal_strength=0.50, uv_scale=1.6,
    )
    m_orange = make_pbr_mat("RackOrange", (0.96, 0.44, 0.08, 1.0), metallic=0.52, roughness=0.34)
    m_wood = make_pbr_mat(
        "RackWood", (0.62, 0.46, 0.26, 1.0), roughness=0.74,
        surface="wood_planks", normal_strength=0.52, uv_scale=1.6,
    )
    m_card = make_pbr_mat("RackCard", (0.72, 0.58, 0.38, 1.0), roughness=0.78)
    m_dark = make_pbr_mat("RackDark", (0.14, 0.16, 0.20, 1.0), metallic=0.84, roughness=0.32)
    m_amber = make_pbr_mat("RackAmber", (1.0, 0.68, 0.10, 1.0), emission_rgba=(1.0, 0.68, 0.10, 1.0), emission_strength=3.0)

    arm = create_armature(
        "EnvWarehouseRack",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("fan", (0, -0.92, 6.45), (0, -1.25, 6.45), "root"),
        ],
    )
    parts = []
    for side_x in (-1.9, 1.9):
        for side_y in (-0.85, 0.85):
            parts.append((add_beveled_box(f"Up_{side_x}_{side_y}", (side_x, side_y, 3.0), (0.18, 0.18, 6.0), m_blue, bevel_width=0.02), "root"))
    for sz in (0.35, 2.15, 3.95, 5.75):
        parts.append((add_beveled_box(f"BeamF_{sz}", (0, -0.85, sz), (3.95, 0.16, 0.20), m_orange, bevel_width=0.02), "root"))
        parts.append((add_beveled_box(f"BeamB_{sz}", (0, 0.85, sz), (3.95, 0.16, 0.20), m_orange, bevel_width=0.02), "root"))
    # Stocked cargo crates, cardboard boxes & steel drums across 3 shelves
    cargo = [
        (-1.05, 1.05, 1.35, 1.25, 1.18, m_wood),
        (0.95, 0.92, 1.18, 1.25, 0.92, m_card),
        (-0.85, 2.90, 1.15, 1.22, 1.26, m_card),
        (1.05, 2.85, 1.05, 1.20, 1.14, m_wood),
        (-0.2, 4.72, 1.45, 1.25, 1.32, m_wood),
        (1.22, 4.58, 0.82, 1.18, 1.04, m_card),
    ]
    for i, (cx, cz, w, d, h, mat) in enumerate(cargo):
        parts.append((add_beveled_box(f"Cargo_{i}", (cx, 0, cz), (w, d, h), mat, bevel_width=0.04), "root"))
    parts.append((add_cylinder("FanHousing", (0, -0.86, 6.45), 0.72, 0.28, m_dark, verts=14, rot=(math.pi * 0.5, 0, 0)), "root"))
    parts.append((add_sphere("Beacon", (1.85, -0.82, 6.18), (0.16, 0.16, 0.16), m_amber, 8, 6), "root"))
    for i in range(4):
        a = i * (math.pi * 0.5)
        parts.append((add_beveled_box(f"Blade_{i}", (math.cos(a) * 0.34, -0.96, 6.45 + math.sin(a) * 0.34), (0.58, 0.04, 0.18), m_orange, rot=(0, -a, 0), bevel_width=0.01), "fan"))
    parts.append((add_cylinder("FanHub", (0, -0.98, 6.45), 0.14, 0.12, m_dark, verts=8, rot=(math.pi * 0.5, 0, 0)), "fan"))

    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {"fan": ((0, 0, 0), (0, t * math.tau * 2.0, 0), None)}

    add_pose_action(arm, "Idle", 24, 24, idle)
    export_glb(os.path.join(WORLD_DIR, "env_warehouse_rack.glb"), [arm, mesh])


def build_env_forklift():
    """Yellow/charcoal industrial forklift facing -Y with raising/lowering cargo forks & spinning wheels."""
    reset_scene()
    m_yellow = make_pbr_mat(
        "FkYellow", (0.96, 0.72, 0.08, 1.0), metallic=0.45, roughness=0.28, coat=0.55,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_dark = make_pbr_mat("FkDark", (0.11, 0.12, 0.16, 1.0), metallic=0.82, roughness=0.36)
    m_wood = make_pbr_mat("FkWood", (0.66, 0.48, 0.26, 1.0), roughness=0.72)
    m_amber = make_pbr_mat("FkAmber", (1.0, 0.64, 0.08, 1.0), emission_rgba=(1.0, 0.64, 0.08, 1.0), emission_strength=3.4)

    wheels = [("wf_l", (-0.66, -0.68, 0.34)), ("wf_r", (0.66, -0.68, 0.34)), ("wb_l", (-0.62, 0.72, 0.28)), ("wb_r", (0.62, 0.72, 0.28))]
    bones = [("root", (0, 0, 0.35), (0, 0, 1.0), None), ("forks", (0, -1.05, 0.45), (0, -1.05, 1.05), "root")] + [
        (n, p, (p[0] + 0.15, p[1], p[2]), "root") for n, p in wheels
    ]
    arm = create_armature("EnvForklift", bones)
    parts = [
        (add_beveled_box("Body", (0, 0.12, 0.68), (1.18, 1.72, 0.66), m_yellow, bevel_width=0.10), "root"),
        (add_beveled_box("CounterW", (0, 0.96, 0.72), (1.20, 0.56, 0.78), m_dark, bevel_width=0.08), "root"),
        (add_beveled_box("Seat", (0, 0.24, 1.15), (0.62, 0.54, 0.28), m_dark, bevel_width=0.04), "root"),
        (add_beveled_box("CageTop", (0, 0.12, 2.02), (1.08, 1.24, 0.10), m_dark, bevel_width=0.02), "root"),
        (add_beveled_box("MastL", (-0.42, -0.82, 1.28), (0.14, 0.16, 2.25), m_dark, bevel_width=0.02), "root"),
        (add_beveled_box("MastR", (0.42, -0.82, 1.28), (0.14, 0.16, 2.25), m_dark, bevel_width=0.02), "root"),
        (add_sphere("Beacon", (0, 0.16, 2.18), (0.13, 0.13, 0.15), m_amber, 8, 6), "root"),
        (add_beveled_box("BackRest", (0, -0.96, 0.68), (0.98, 0.10, 0.62), m_dark, bevel_width=0.02), "forks"),
        (add_beveled_box("ForkL", (-0.32, -1.48, 0.26), (0.16, 1.05, 0.08), m_dark, bevel_width=0.01), "forks"),
        (add_beveled_box("ForkR", (0.32, -1.48, 0.26), (0.16, 1.05, 0.08), m_dark, bevel_width=0.01), "forks"),
        (add_beveled_box("Crate", (0, -1.48, 0.72), (0.92, 0.88, 0.78), m_wood, bevel_width=0.04), "forks"),
    ]
    for sx in (-0.50, 0.50):
        for sy in (-0.44, 0.68):
            parts.append((add_cylinder(f"Post_{sx}_{sy}", (sx, sy, 1.48), 0.05, 1.08, m_dark, verts=6), "root"))
    for wname, (wx, wy, wz) in wheels:
        r = 0.34 if "wf" in wname else 0.28
        parts.append((add_cylinder(f"Wh_{wname}", (wx, wy, wz), r, 0.24, m_dark, verts=12, rot=(0, math.pi * 0.5, 0)), wname))

    mesh = bind_parts_to_bones(arm, parts)

    def drive(_pb, t):
        s = math.sin(t * math.tau)
        spin = t * math.tau * 2.0
        pose = {
            "root": ((0, 0, 0.025 * abs(s)), (0, 0, 0), None),
            "forks": ((0, 0, 0.38 * (s * 0.5 + 0.5)), (0, 0, 0), None),
        }
        for wname, _ in wheels:
            pose[wname] = ((0, 0, 0), (-spin, 0, 0), None)
        return pose

    add_pose_action(arm, "Drive", 24, 48, drive)
    export_glb(os.path.join(WORLD_DIR, "env_forklift.glb"), [arm, mesh])


def build_env_desert_turbine():
    """Red-rock sandstone mesa topped with a spinning 3-blade white wind turbine & solar panel array."""
    reset_scene()
    m_mesa = make_pbr_mat(
        "MesaRed", (0.72, 0.34, 0.20, 1.0), roughness=0.82,
        surface="brick_stucco", normal_strength=0.68, uv_scale=1.2,
    )
    m_white = make_pbr_mat("TurbWhite", (0.94, 0.96, 0.99, 1.0), metallic=0.28, roughness=0.26, coat=0.45)
    m_solar = make_pbr_mat("SolarBlue", (0.10, 0.26, 0.62, 1.0), metallic=0.86, roughness=0.14)
    m_gold = make_pbr_mat("SolarGold", (0.98, 0.80, 0.24, 1.0), metallic=0.90, roughness=0.20)

    arm = create_armature(
        "EnvDesertTurbine",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("rotor", (0, -0.55, 8.65), (0, -1.15, 8.65), "root"),
        ],
    )
    parts = [
        (add_cylinder("Mesa1", (0, 0, 1.15), 3.4, 2.3, m_mesa, verts=7, bevel_width=0.18), "root"),
        (add_cylinder("Mesa2", (-0.35, 0.2, 2.65), 2.35, 1.2, m_mesa, verts=7, bevel_width=0.14), "root"),
        (add_cone("Tower", (0, 0, 5.95), 0.42, 0.22, 5.6, m_white, verts=12), "root"),
        (add_beveled_box("Nacelle", (0, 0.05, 8.65), (0.62, 1.18, 0.56), m_white, bevel_width=0.10), "root"),
        (add_sphere("Hub", (0, -0.58, 8.65), (0.28, 0.34, 0.28), m_gold, 10, 8), "rotor"),
        # Angled solar panel array on the mesa shelf
        (add_beveled_box("SolarPost", (1.65, -0.85, 2.55), (0.16, 0.16, 1.2), m_white, bevel_width=0.02), "root"),
        (add_beveled_box("SolarPanel", (1.65, -0.85, 3.18), (1.75, 1.05, 0.08), m_solar, rot=(0.52, 0, 0.22), bevel_width=0.02), "root"),
    ]
    for i in range(3):
        a = i * (math.tau / 3.0)
        parts.append((add_beveled_box(
            f"Blade_{i}", (math.cos(a) * 1.48, -0.56, 8.65 + math.sin(a) * 1.48),
            (2.85, 0.08, 0.28), m_white, rot=(0.18, -a, 0), bevel_width=0.03,
        ), "rotor"))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {"rotor": ((0, 0, 0), (0, t * math.tau, 0), None)}

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WORLD_DIR, "env_desert_turbine.glb"), [arm, mesh])


def build_env_port_crane():
    """Stacked corrugated shipping containers under a harbor gantry crane with gliding cargo trolley."""
    reset_scene()
    m_red = make_pbr_mat("PortRed", (0.78, 0.18, 0.16, 1.0), metallic=0.45, roughness=0.40, surface="armor_panel", normal_strength=0.60, uv_scale=1.8)
    m_blue = make_pbr_mat("PortBlue", (0.14, 0.36, 0.68, 1.0), metallic=0.45, roughness=0.40)
    m_teal = make_pbr_mat("PortTeal", (0.12, 0.56, 0.52, 1.0), metallic=0.45, roughness=0.40)
    m_steel = make_pbr_mat("PortSteel", (0.90, 0.42, 0.12, 1.0), metallic=0.68, roughness=0.34)
    m_dark = make_pbr_mat("PortDark", (0.14, 0.16, 0.20, 1.0), metallic=0.84, roughness=0.34)
    m_warn = make_pbr_mat("PortWarn", (1.0, 0.72, 0.14, 1.0), emission_rgba=(1.0, 0.72, 0.14, 1.0), emission_strength=3.0)

    arm = create_armature(
        "EnvPortCrane",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("trolley", (0, -0.6, 6.8), (0, -0.6, 5.2), "root"),
        ],
    )
    parts = [
        (add_beveled_box("Cont1", (-1.1, 0, 0.95), (2.2, 4.2, 1.85), m_red, bevel_width=0.06), "root"),
        (add_beveled_box("Cont2", (-1.1, 0.2, 2.82), (2.2, 4.0, 1.85), m_blue, bevel_width=0.06), "root"),
        (add_beveled_box("Cont3", (1.35, -0.2, 0.95), (2.2, 4.0, 1.85), m_teal, bevel_width=0.06), "root"),
        (add_beveled_box("LegL", (-2.2, 0, 3.8), (0.48, 0.58, 7.6), m_steel, bevel_width=0.04), "root"),
        (add_beveled_box("LegR", (2.4, 0, 3.8), (0.48, 0.58, 7.6), m_steel, bevel_width=0.04), "root"),
        (add_beveled_box("Boom", (0.4, 0, 7.45), (7.6, 0.92, 0.58), m_steel, bevel_width=0.05), "root"),
        (add_sphere("Beacon", (-2.2, 0, 7.92), (0.18, 0.18, 0.18), m_warn, 8, 6), "root"),
        (add_beveled_box("Cable", (0, -0.4, 6.35), (0.10, 0.10, 1.55), m_dark, bevel_width=0.01), "trolley"),
        (add_beveled_box("LiftCont", (0, -0.4, 5.05), (1.75, 2.45, 1.05), m_blue, bevel_width=0.04), "trolley"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {"trolley": ((1.65 * math.sin(t * math.tau), 0, 0), (0, 0, 0), None)}

    add_pose_action(arm, "Idle", 24, 96, idle)
    export_glb(os.path.join(WORLD_DIR, "env_port_crane.glb"), [arm, mesh])


def build_env_halloween_decor():
    """Gnarled haunted tree with glowing carved pumpkins, swaying iron lantern & bobbing violet wisp."""
    reset_scene()
    m_bark = make_pbr_mat(
        "SpookBark", (0.16, 0.11, 0.14, 1.0), roughness=0.84,
        surface="foliage_bark", normal_strength=0.78, uv_scale=1.8,
    )
    m_pump = make_pbr_mat("Pumpkin", (0.96, 0.42, 0.06, 1.0), roughness=0.45)
    m_glow = make_pbr_mat("PumpGlow", (1.0, 0.78, 0.14, 1.0), emission_rgba=(1.0, 0.78, 0.14, 1.0), emission_strength=3.6)
    m_wisp = make_pbr_mat("WispViolet", (0.76, 0.28, 1.0, 1.0), emission_rgba=(0.76, 0.28, 1.0, 1.0), emission_strength=3.4)
    m_stem = make_pbr_mat("PumpStem", (0.14, 0.30, 0.12, 1.0), roughness=0.72)

    arm = create_armature(
        "EnvHalloweenDecor",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("lantern", (-1.55, -0.35, 3.85), (-1.55, -0.35, 2.95), "root"),
            ("wisp", (1.45, -0.45, 2.85), (1.45, -0.45, 3.45), "root"),
        ],
    )
    parts = [
        (add_curved_tube("Trunk", [(0, 0, 0), (0.28, 0.12, 1.8), (-0.22, -0.10, 3.6), (0.18, 0.14, 5.2)], [0.68, 0.42, 0.28, 0.14], m_bark, verts=10), "root"),
        (add_curved_tube("BranchL", [(-0.15, -0.08, 3.2), (-0.95, -0.22, 3.85), (-1.68, -0.35, 3.92)], [0.22, 0.14, 0.08], m_bark, verts=8), "root"),
        (add_curved_tube("BranchR", [(0.12, 0.06, 3.5), (1.15, 0.18, 4.45), (1.85, 0.10, 4.95)], [0.20, 0.12, 0.06], m_bark, verts=8), "root"),
        (add_curved_tube("BranchHi", [(0.08, 0.10, 4.4), (-0.85, 0.32, 5.55), (-1.45, 0.45, 6.1)], [0.16, 0.09, 0.05], m_bark, verts=8), "root"),
        # Hanging lantern
        (add_cylinder("Chain", (-1.55, -0.35, 3.58), 0.035, 0.65, m_bark, verts=6), "lantern"),
        (add_cylinder("LCore", (-1.55, -0.35, 3.16), 0.18, 0.34, m_glow, verts=6), "lantern"),
        # Floating eerie violet wisp
        (add_sphere("WispOrb", (1.45, -0.45, 2.95), (0.26, 0.26, 0.28), m_wisp, 10, 8), "wisp"),
    ]
    for px, py, sc in ((-0.92, -0.82, 0.85), (0.78, -0.88, 1.05), (0.05, -1.08, 0.68)):
        parts.append((add_sphere(f"P_{px}", (px, py, 0.46 * sc), (0.56 * sc, 0.56 * sc, 0.44 * sc), m_pump, 12, 8), "root"))
        parts.append((add_cylinder(f"St_{px}", (px, py, 0.92 * sc), 0.08 * sc, 0.24 * sc, m_stem, verts=6), "root"))
        parts.append((add_sphere(f"EyeL_{px}", (px - 0.16 * sc, py - 0.48 * sc, 0.54 * sc), (0.09 * sc, 0.06 * sc, 0.09 * sc), m_glow, 6, 5), "root"))
        parts.append((add_sphere(f"EyeR_{px}", (px + 0.16 * sc, py - 0.48 * sc, 0.54 * sc), (0.09 * sc, 0.06 * sc, 0.09 * sc), m_glow, 6, 5), "root"))

    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {
            "lantern": ((0, 0, 0), (0, 0.22 * math.sin(t * math.tau), 0), None),
            "wisp": ((0.22 * math.cos(t * math.tau), 0, 0.45 * math.sin(t * math.tau)), (0, 0, 0), None),
        }

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WORLD_DIR, "env_halloween_decor.glb"), [arm, mesh])


def build_env_easter_windmill():
    """Pastoral stone-and-timber windmill with rotating lattice sails, blossom tree & painted giant Easter eggs."""
    reset_scene()
    m_stone = make_pbr_mat(
        "MillStone", (0.82, 0.78, 0.70, 1.0), roughness=0.76,
        surface="brick_stucco", normal_strength=0.55, uv_scale=1.6,
    )
    m_wood = make_pbr_mat("MillWood", (0.42, 0.26, 0.14, 1.0), roughness=0.72)
    m_sail = make_pbr_mat("MillSail", (0.98, 0.94, 0.84, 1.0), roughness=0.62)
    m_pink = make_pbr_mat("MillBlossom", (1.0, 0.62, 0.78, 1.0), roughness=0.62)
    m_egg1 = make_pbr_mat("EggGold", (1.0, 0.82, 0.24, 1.0), roughness=0.22, coat=0.65)
    m_egg2 = make_pbr_mat("EggCyan", (0.36, 0.88, 1.0, 1.0), roughness=0.22, coat=0.65)

    arm = create_armature(
        "EnvEasterWindmill",
        [
            ("root", (0, 0, 0), (0, 0, 1.0), None),
            ("sails", (0, -1.65, 4.95), (0, -2.25, 4.95), "root"),
        ],
    )
    parts = [
        (add_cone("Tower", (0, 0, 2.75), 1.95, 1.18, 5.5, m_stone, verts=12), "root"),
        (add_cone("Cap", (0, 0, 5.88), 1.38, 0.12, 1.15, m_wood, verts=12), "root"),
        (add_beveled_box("Door", (0, -1.78, 0.88), (0.76, 0.16, 1.38), m_wood, bevel_width=0.03), "root"),
        (add_cylinder("Hub", (0, -1.60, 4.95), 0.24, 0.45, m_wood, verts=10, rot=(math.pi * 0.5, 0, 0)), "sails"),
        # Blooming cherry blossom tree beside windmill
        (add_cylinder("BlossomTrunk", (2.35, 0.4, 1.15), 0.22, 2.2, m_wood, verts=8), "root"),
        (add_organic_blob("BlossomCrown", (2.35, 0.4, 2.65), (1.28, 1.15, 0.96), m_pink, bumps=5, seed=12, segs=10, rings=7, amp=0.18), "root"),
        # Painted glossy Easter eggs nestled at the base
        (add_sphere("Egg1", (-1.95, -0.85, 0.52), (0.42, 0.42, 0.56), m_egg1, 12, 8), "root"),
        (add_sphere("Egg2", (-1.32, -1.35, 0.40), (0.32, 0.32, 0.44), m_egg2, 12, 8), "root"),
    ]
    for i in range(4):
        a = i * (math.pi * 0.5)
        ca, sa = math.cos(a), math.sin(a)
        parts.append((add_beveled_box(f"Spar_{i}", (ca * 1.65, -1.72, 4.95 + sa * 1.65), (3.1, 0.10, 0.12), m_wood, rot=(0, -a, 0), bevel_width=0.015), "sails"))
        parts.append((add_beveled_box(f"Sail_{i}", (ca * 1.85 - sa * 0.28, -1.76, 4.95 + sa * 1.85 + ca * 0.28), (2.25, 0.04, 0.52), m_sail, rot=(0, -a, 0), bevel_width=0.01), "sails"))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(_pb, t):
        return {"sails": ((0, 0, 0), (0, t * math.tau, 0), None)}

    add_pose_action(arm, "Idle", 24, 60, idle)
    export_glb(os.path.join(WORLD_DIR, "env_easter_windmill.glb"), [arm, mesh])


def build_env_sky_flier():
    """Graceful stylized soaring bird/owl/bat with articulated flapping left & right wings."""
    reset_scene()
    m_body = make_pbr_mat("FlierBody", (0.18, 0.22, 0.30, 1.0), roughness=0.52)
    m_wing = make_pbr_mat("FlierWing", (0.30, 0.38, 0.50, 1.0), roughness=0.48)
    m_beak = make_pbr_mat("FlierBeak", (0.98, 0.72, 0.16, 1.0), roughness=0.32)

    arm = create_armature(
        "EnvSkyFlier",
        [
            ("body", (0, 0, 0), (0, -0.6, 0), None),
            ("wing_l", (-0.18, 0, 0.04), (-1.2, 0.2, 0.04), "body"),
            ("wing_r", (0.18, 0, 0.04), (1.2, 0.2, 0.04), "body"),
        ],
    )
    wing_outline = [(0.0, 0.26), (0.55, 0.34), (1.28, -0.02), (0.92, -0.32), (0.28, -0.22), (0.0, -0.14)]
    parts = [
        (add_sphere("Torso", (0, 0, 0), (0.22, 0.52, 0.16), m_body, 10, 7), "body"),
        (add_cone("Beak", (0, -0.58, 0.0), 0.10, 0.02, 0.26, m_beak, verts=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_beveled_box("Tail", (0, 0.56, 0.0), (0.38, 0.32, 0.04), m_wing, bevel_width=0.01), "body"),
        (add_extruded_plate("WingL", (-0.16, 0.0, 0.04), wing_outline, 0.04, m_wing, rot=(0, 0, math.pi), bevel_width=0.008), "wing_l"),
        (add_extruded_plate("WingR", (0.16, 0.0, 0.04), wing_outline, 0.04, m_wing, bevel_width=0.008), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def fly(_pb, t):
        s = math.sin(t * math.tau)
        return {
            "body": ((0, 0, 0.08 * s), (0, 0, 0), None),
            "wing_l": ((0, 0, 0), (0, -0.62 * s, 0), None),
            "wing_r": ((0, 0, 0), (0, 0.62 * s, 0), None),
        }

    add_pose_action(arm, "Fly", 24, 24, fly)
    export_glb(os.path.join(WORLD_DIR, "env_sky_flier.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 18 sculpted & animated 3D world environment .glb models...")
    build_border_snow_street()
    build_border_forest_trail()
    build_border_warehouse_aisle()
    build_env_street_arch()
    build_env_forest_arch()
    build_env_warehouse_crane()
    build_env_snow_house()
    build_env_town_house()
    build_env_city_car()
    build_env_forest_tree()
    build_env_snow_pine()
    build_env_warehouse_rack()
    build_env_forklift()
    build_env_desert_turbine()
    build_env_port_crane()
    build_env_halloween_decor()
    build_env_easter_windmill()
    build_env_sky_flier()
