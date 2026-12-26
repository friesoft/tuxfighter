"""Generate high-detail sculpted 3D Hats, Arena Props, open-center Highway Viaduct,
5-Biome Scenic Vistas, and 7 new World/Prop .glb models for TuxFighter.
"""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from common import (
    add_beveled_box,
    add_capsule,
    add_cone,
    add_curved_tube,
    add_cylinder,
    add_extruded_plate,
    add_faceted_crystal,
    add_gear,
    add_lathe,
    add_organic_blob,
    add_pose_action,
    add_sphere,
    add_torus,
    bind_parts_to_bones,
    create_armature,
    export_glb,
    join_static_parts,
    make_pbr_mat,
    reset_scene,
)

PROPS_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/props"))
WORLD_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/world"))


# ---- 5 Unlockable 3D Tux Hats ----
def build_hat_sunglasses():
    reset_scene()
    m_frame = make_pbr_mat(
        "ShadeFrame", (0.04, 0.05, 0.08, 1.0), metallic=0.88, roughness=0.16,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.0,
    )
    m_lens = make_pbr_mat(
        "ShadeLens", (0.08, 0.80, 1.0, 1.0), metallic=0.92, roughness=0.06,
        emission_rgba=(0.08, 0.80, 1.0, 1.0), emission_strength=1.1,
    )
    m_gold = make_pbr_mat("ShadeGold", (0.98, 0.80, 0.24, 1.0), metallic=0.90, roughness=0.18)
    objs = [
        add_curved_tube("BrowBar", [(-0.23, -0.26, 0.055), (0.0, -0.30, 0.062), (0.23, -0.26, 0.055)], [0.016, 0.018, 0.016], m_gold, verts=8),
        add_beveled_box("Bridge", (0, -0.295, 0.02), (0.10, 0.026, 0.026), m_frame, bevel_width=0.006),
        add_sphere("NoseL", (-0.042, -0.27, -0.015), (0.014, 0.018, 0.022), m_gold, 8, 6),
        add_sphere("NoseR", (0.042, -0.27, -0.015), (0.014, 0.018, 0.022), m_gold, 8, 6),
        add_beveled_box("LensL", (-0.125, -0.28, 0.0), (0.18, 0.042, 0.115), m_lens, rot=(0, 0, -0.10), bevel_width=0.016),
        add_beveled_box("LensR", (0.125, -0.28, 0.0), (0.18, 0.042, 0.115), m_lens, rot=(0, 0, 0.10), bevel_width=0.016),
        add_beveled_box("RimOutL", (-0.125, -0.268, 0.0), (0.20, 0.028, 0.132), m_frame, rot=(0, 0, -0.10), bevel_width=0.012),
        add_beveled_box("RimOutR", (0.125, -0.268, 0.0), (0.20, 0.028, 0.132), m_frame, rot=(0, 0, 0.10), bevel_width=0.012),
        add_curved_tube("ArmL", [(-0.22, -0.25, 0.03), (-0.25, -0.08, 0.025), (-0.24, 0.05, -0.015)], [0.016, 0.014, 0.012], m_frame, verts=8),
        add_curved_tube("ArmR", [(0.22, -0.25, 0.03), (0.25, -0.08, 0.025), (0.24, 0.05, -0.015)], [0.016, 0.014, 0.012], m_frame, verts=8),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_sunglasses.glb"), [join_static_parts("HatSunglasses", objs)], has_animations=False)


def build_hat_wizard():
    reset_scene()
    m_cloth = make_pbr_mat(
        "WizIndigo", (0.26, 0.12, 0.68, 1.0), roughness=0.56,
        surface="organic_feather", normal_strength=0.45, uv_scale=2.2,
    )
    m_star = make_pbr_mat(
        "WizGold", (1.0, 0.84, 0.22, 1.0), metallic=0.86, roughness=0.18,
        emission_rgba=(1.0, 0.84, 0.22, 1.0), emission_strength=1.3,
    )
    m_moon = make_pbr_mat(
        "WizCyan", (0.32, 0.94, 1.0, 1.0),
        emission_rgba=(0.32, 0.94, 1.0, 1.0), emission_strength=2.0,
    )
    objs = [
        add_torus("Brim", (0, 0, 0.0), 0.36, 0.055, m_cloth, major_seg=26, minor_seg=10, scale=(1.02, 1.02, 0.38)),
        # Bent curved-tip wizard spire
        add_curved_tube(
            "Spire",
            [(0, 0, 0.02), (0, 0.02, 0.24), (0.04, 0.10, 0.46), (0.14, 0.22, 0.62), (0.26, 0.34, 0.56)],
            [0.26, 0.19, 0.12, 0.058, 0.015], m_cloth, verts=16,
        ),
        add_torus("Band", (0, 0.0, 0.065), 0.255, 0.032, m_star, major_seg=24, minor_seg=8),
        add_beveled_box("Buckle", (0, -0.265, 0.07), (0.11, 0.04, 0.095), m_star, bevel_width=0.012),
        add_faceted_crystal("StarMain", (0, -0.20, 0.26), 0.055, 0.12, m_star, sides=5, rot=(math.pi * 0.5, 0, 0)),
        add_faceted_crystal("OrbitStar1", (-0.30, -0.10, 0.34), 0.034, 0.08, m_moon, sides=4),
        add_faceted_crystal("OrbitStar2", (0.28, 0.16, 0.48), 0.032, 0.075, m_star, sides=4),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_wizard.glb"), [join_static_parts("HatWizard", objs)], has_animations=False)


def build_hat_viking():
    reset_scene()
    m_iron = make_pbr_mat(
        "VikingIron", (0.48, 0.54, 0.62, 1.0), metallic=0.88, roughness=0.28,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_horn = make_pbr_mat("VikingHorn", (0.96, 0.92, 0.80, 1.0), roughness=0.38)
    m_gold = make_pbr_mat(
        "VikingGold", (0.98, 0.78, 0.22, 1.0), metallic=0.90, roughness=0.22,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )
    objs = [
        add_sphere("Dome", (0, 0, 0.03), (0.31, 0.29, 0.23), m_iron, 20, 12),
        add_torus("Rim", (0, 0, -0.02), 0.31, 0.038, m_gold, major_seg=24, minor_seg=8),
        add_beveled_box("Crest", (0, 0, 0.25), (0.06, 0.52, 0.06), m_gold, bevel_width=0.015),
        add_beveled_box("NasalGuard", (0, -0.30, -0.08), (0.065, 0.045, 0.18), m_gold, bevel_width=0.01),
        add_cylinder("CuffL", (-0.29, 0, 0.09), 0.082, 0.07, m_gold, verts=12, rot=(0, 1.15, 0)),
        add_cylinder("CuffR", (0.29, 0, 0.09), 0.082, 0.07, m_gold, verts=12, rot=(0, -1.15, 0)),
        add_curved_tube("HornL", [(-0.30, 0, 0.09), (-0.48, 0.02, 0.18), (-0.54, 0.06, 0.36), (-0.46, 0.08, 0.48)], [0.072, 0.056, 0.036, 0.010], m_horn, verts=10),
        add_curved_tube("HornR", [(0.30, 0, 0.09), (0.48, 0.02, 0.18), (0.54, 0.06, 0.36), (0.46, 0.08, 0.48)], [0.072, 0.056, 0.036, 0.010], m_horn, verts=10),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_viking.glb"), [join_static_parts("HatViking", objs)], has_animations=False)


def build_hat_jetpack():
    reset_scene()
    m_metal = make_pbr_mat(
        "JetMetal", (0.28, 0.34, 0.44, 1.0), metallic=0.86, roughness=0.26,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.2,
    )
    m_red = make_pbr_mat(
        "JetRed", (0.98, 0.24, 0.18, 1.0), roughness=0.30, coat=0.45,
        surface="armor_panel", normal_strength=0.45, uv_scale=2.0,
    )
    m_gold = make_pbr_mat("JetGold", (0.98, 0.80, 0.22, 1.0), metallic=0.90, roughness=0.22)
    m_glow = make_pbr_mat(
        "JetFlame", (1.0, 0.68, 0.14, 1.0),
        emission_rgba=(1.0, 0.68, 0.14, 1.0), emission_strength=3.4,
    )
    objs = [
        add_cylinder("TankL", (-0.155, 0.0, 0.0), 0.098, 0.46, m_metal, verts=16, bevel_width=0.012),
        add_cylinder("TankR", (0.155, 0.0, 0.0), 0.098, 0.46, m_metal, verts=16, bevel_width=0.012),
        add_torus("BandL1", (-0.155, 0.0, 0.12), 0.102, 0.016, m_gold, major_seg=16, minor_seg=6),
        add_torus("BandR1", (0.155, 0.0, 0.12), 0.102, 0.016, m_gold, major_seg=16, minor_seg=6),
        add_torus("BandL2", (-0.155, 0.0, -0.10), 0.102, 0.016, m_gold, major_seg=16, minor_seg=6),
        add_torus("BandR2", (0.155, 0.0, -0.10), 0.102, 0.016, m_gold, major_seg=16, minor_seg=6),
        add_sphere("CapL", (-0.155, 0.0, 0.23), (0.098, 0.098, 0.098), m_red, 14, 10),
        add_sphere("CapR", (0.155, 0.0, 0.23), (0.098, 0.098, 0.098), m_red, 14, 10),
        add_cylinder("Manifold", (0, 0.02, 0.14), 0.036, 0.24, m_gold, verts=10, rot=(0, math.pi * 0.5, 0)),
        add_beveled_box("Bridge", (0, -0.02, 0.02), (0.28, 0.12, 0.20), m_red, bevel_width=0.024),
        add_beveled_box("FinL", (-0.28, 0.04, 0.02), (0.12, 0.18, 0.26), m_red, rot=(0, 0, -0.25), bevel_width=0.012),
        add_beveled_box("FinR", (0.28, 0.04, 0.02), (0.12, 0.18, 0.26), m_red, rot=(0, 0, 0.25), bevel_width=0.012),
        add_cone("NozL", (-0.155, 0.0, -0.24), 0.092, 0.056, 0.10, m_metal, verts=14),
        add_cone("NozR", (0.155, 0.0, -0.24), 0.092, 0.056, 0.10, m_metal, verts=14),
        add_cone("FlameL", (-0.155, 0.0, -0.38), 0.075, 0.01, 0.26, m_glow, rot=(math.pi, 0, 0)),
        add_cone("FlameR", (0.155, 0.0, -0.38), 0.075, 0.01, 0.26, m_glow, rot=(math.pi, 0, 0)),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_jetpack.glb"), [join_static_parts("HatJetpack", objs)], has_animations=False)


def build_hat_crown():
    reset_scene()
    m_gold = make_pbr_mat(
        "RoyalGold", (1.0, 0.84, 0.18, 1.0), metallic=0.92, roughness=0.16,
        emission_rgba=(1.0, 0.78, 0.14, 1.0), emission_strength=0.45,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.0,
    )
    m_velvet = make_pbr_mat("RoyalVelvet", (0.64, 0.08, 0.18, 1.0), roughness=0.72)
    m_ruby = make_pbr_mat("RubyGem", (1.0, 0.14, 0.30, 1.0), emission_rgba=(1.0, 0.14, 0.30, 1.0), emission_strength=2.5)
    m_cyan = make_pbr_mat("SapphireGem", (0.18, 0.88, 1.0, 1.0), emission_rgba=(0.18, 0.88, 1.0, 1.0), emission_strength=2.2)
    objs = [
        add_sphere("VelvetCap", (0, 0, 0.08), (0.21, 0.21, 0.14), m_velvet, 16, 10),
        add_torus("Base", (0, 0, 0.0), 0.24, 0.052, m_gold, major_seg=24, minor_seg=10),
        add_torus("UpperFiligree", (0, 0, 0.09), 0.24, 0.022, m_gold, major_seg=24, minor_seg=8),
    ]
    for i in range(8):
        ang = i * (math.tau / 8.0)
        x = math.cos(ang) * 0.225
        y = math.sin(ang) * 0.225
        objs.append(add_cone(f"Pt{i}", (x, y, 0.17), 0.058, 0.015, 0.25, m_gold, verts=8))
        objs.append(add_sphere(f"Tip{i}", (x, y, 0.29), (0.028, 0.028, 0.028), m_gold, 8, 6))
        gem_mat = m_ruby if i % 2 == 0 else m_cyan
        objs.append(add_faceted_crystal(f"Gem{i}", (x * 1.15, y * 1.15, 0.02), 0.036, 0.075, gem_mat, sides=5))
    export_glb(os.path.join(PROPS_DIR, "hat_crown.glb"), [join_static_parts("HatCrown", objs)], has_animations=False)


# ---- 4 Upgraded Arena Interactive Props ----
def build_explosive_barrel():
    reset_scene()
    m_red = make_pbr_mat(
        "BarrelRed", (0.94, 0.14, 0.12, 1.0), metallic=0.38, roughness=0.32, coat=0.45,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.2,
    )
    m_band = make_pbr_mat(
        "BarrelBand", (1.0, 0.82, 0.18, 1.0), metallic=0.78, roughness=0.26,
        surface="brushed_metal", normal_strength=0.4, uv_scale=2.0,
    )
    m_top = make_pbr_mat(
        "BarrelIron", (0.14, 0.15, 0.20, 1.0), metallic=0.84, roughness=0.34,
        surface="concrete_hazard", normal_strength=0.5, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "BarrelGlow", (1.0, 0.56, 0.10, 1.0),
        emission_rgba=(1.0, 0.56, 0.10, 1.0), emission_strength=3.2,
    )
    drum_profile = [
        (0.42, 0.0), (0.45, 0.06), (0.43, 0.24), (0.465, 0.29), (0.43, 0.34),
        (0.43, 0.54), (0.465, 0.58), (0.43, 0.62), (0.43, 0.82), (0.465, 0.87),
        (0.43, 0.92), (0.45, 1.06), (0.41, 1.10),
    ]
    objs = [
        add_lathe("Drum", (0, 0, 0.0), drum_profile, m_red, verts=22),
        add_torus("Band1", (0, 0, 0.87), 0.462, 0.036, m_band, major_seg=22, minor_seg=8),
        add_torus("BandGlow", (0, 0, 0.58), 0.458, 0.028, m_glow, major_seg=22, minor_seg=8),
        add_torus("Band2", (0, 0, 0.29), 0.462, 0.036, m_band, major_seg=22, minor_seg=8),
        add_cylinder("Cap", (0, 0, 1.10), 0.39, 0.06, m_top, verts=20),
        add_cylinder("Bung", (0.18, -0.10, 1.15), 0.065, 0.08, m_band, verts=12),
        add_torus("ValveWheel", (-0.16, 0.08, 1.17), 0.095, 0.018, m_glow, major_seg=14, minor_seg=6),
    ]
    export_glb(os.path.join(PROPS_DIR, "explosive_barrel.glb"), [join_static_parts("ExplosiveBarrel", objs)], has_animations=False)


def build_golden_loot_bug():
    reset_scene()
    m_gold = make_pbr_mat(
        "LootGold", (1.0, 0.82, 0.16, 1.0), metallic=0.90, roughness=0.14,
        emission_rgba=(1.0, 0.78, 0.14, 1.0), emission_strength=0.95,
        surface="chitin_scale", normal_strength=0.55, uv_scale=2.4,
    )
    m_wing = make_pbr_mat(
        "LootWing", (0.82, 0.98, 1.0, 0.84),
        emission_rgba=(0.68, 0.96, 1.0, 1.0), emission_strength=1.6, alpha=0.84,
    )
    m_emerald = make_pbr_mat(
        "LootEye", (0.18, 1.0, 0.56, 1.0),
        emission_rgba=(0.18, 1.0, 0.56, 1.0), emission_strength=2.6,
    )
    m_dark = make_pbr_mat("BugDark", (0.18, 0.14, 0.06, 1.0), metallic=0.72, roughness=0.28)

    arm = create_armature(
        "GoldenLootBug",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.52), None),
            ("wing_l", (-0.24, 0.05, 0.48), (-0.72, 0.18, 0.64), "body"),
            ("wing_r", (0.24, 0.05, 0.48), (0.72, 0.18, 0.64), "body"),
        ],
    )
    wing_outline = [
        (0.0, 0.10), (0.28, 0.20), (0.58, 0.06), (0.48, -0.14), (0.14, -0.16), (0.0, -0.06),
    ]
    parts = [
        (add_sphere("ElytraL", (-0.12, 0.06, 0.36), (0.24, 0.46, 0.23), m_gold, 16, 12, rot=(0, 0, 0.14)), "body"),
        (add_sphere("ElytraR", (0.12, 0.06, 0.36), (0.24, 0.46, 0.23), m_gold, 16, 12, rot=(0, 0, -0.14)), "body"),
        (add_sphere("Head", (0, -0.44, 0.30), (0.20, 0.19, 0.16), m_dark, 14, 10), "body"),
        (add_sphere("EyeL", (-0.13, -0.56, 0.34), (0.058, 0.05, 0.058), m_emerald, 10, 8), "body"),
        (add_sphere("EyeR", (0.13, -0.56, 0.34), (0.058, 0.05, 0.058), m_emerald, 10, 8), "body"),
        (add_curved_tube("AntL", [(-0.08, -0.56, 0.38), (-0.18, -0.74, 0.48), (-0.28, -0.82, 0.44)], [0.022, 0.015, 0.008], m_gold, verts=8), "body"),
        (add_curved_tube("AntR", [(0.08, -0.56, 0.38), (0.18, -0.74, 0.48), (0.28, -0.82, 0.44)], [0.022, 0.015, 0.008], m_gold, verts=8), "body"),
        (add_extruded_plate("WingL", (-0.22, 0.06, 0.50), wing_outline, 0.03, m_wing, rot=(0.22, 0, math.pi - 0.28), bevel_width=0.008), "wing_l"),
        (add_extruded_plate("WingR", (0.22, 0.06, 0.50), wing_outline, 0.03, m_wing, rot=(0.22, 0, 0.28), bevel_width=0.008), "wing_r"),
    ]
    for side in (-1.0, 1.0):
        for y in (-0.22, 0.0, 0.22):
            pts = [(side * 0.28, y, 0.26), (side * 0.46, y * 1.1, 0.30), (side * 0.54, y * 1.2, 0.05)]
            parts.append((add_curved_tube(f"Leg_{side}_{y}", pts, [0.04, 0.035, 0.018], m_dark, verts=8), "body"))
    mesh = bind_parts_to_bones(arm, parts)

    def move(_pb, t):
        s = math.sin(t * math.tau)
        return {
            "body": ((0, 0, 0.08 * abs(s)), (0.08, 0, 0.12 * math.cos(t * math.tau)), None),
            "wing_l": ((0, 0, 0), (0, 0, 0.55 * s), None),
            "wing_r": ((0, 0, 0), (0, 0, -0.55 * s), None),
        }

    add_pose_action(arm, "Move", 24, 13, move)
    export_glb(os.path.join(PROPS_DIR, "golden_loot_bug.glb"), [arm, mesh])


def build_rolling_bomb():
    reset_scene()
    m_iron = make_pbr_mat(
        "BombIron", (0.10, 0.10, 0.15, 1.0), metallic=0.86, roughness=0.28,
        surface="brushed_metal", normal_strength=0.65, uv_scale=2.2,
    )
    m_spike = make_pbr_mat(
        "BombGlow", (1.0, 0.24, 0.12, 1.0),
        emission_rgba=(1.0, 0.24, 0.12, 1.0), emission_strength=3.4,
    )
    m_seam = make_pbr_mat(
        "BombSeam", (1.0, 0.42, 0.08, 1.0),
        emission_rgba=(1.0, 0.42, 0.08, 1.0), emission_strength=2.2,
    )
    objs = [
        add_sphere("Core", (0, 0, 0.58), (0.54, 0.54, 0.54), m_iron, 20, 14),
        add_torus("EqBand", (0, 0, 0.58), 0.545, 0.036, m_seam, major_seg=24, minor_seg=8),
        add_torus("MerBand", (0, 0, 0.58), 0.545, 0.032, m_iron, major_seg=24, minor_seg=8, rot=(math.pi * 0.5, 0, 0)),
    ]
    # 12 flanged detonator horns around the naval mine
    dirs = [
        (1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1),
        (0.71, 0.71, 0), (-0.71, 0.71, 0), (0.71, -0.71, 0), (-0.71, -0.71, 0),
        (0.71, 0, 0.71), (-0.71, 0, 0.71),
    ]
    from mathutils import Vector
    for idx, d in enumerate(dirs):
        dv = Vector(d).normalized()
        rot_q = Vector((0, 0, 1)).rotation_difference(dv)
        eu = rot_q.to_euler()
        base_p = Vector((0, 0, 0.58)) + dv * 0.54
        tip_p = Vector((0, 0, 0.58)) + dv * 0.67
        objs.append(add_cylinder(f"Flange{idx}", tuple(base_p), 0.13, 0.08, m_iron, verts=10, rot=tuple(eu)))
        objs.append(add_cone(f"Sp_{idx}", tuple(tip_p), 0.105, 0.022, 0.24, m_spike, verts=10, rot=tuple(eu)))
    export_glb(os.path.join(PROPS_DIR, "rolling_bomb.glb"), [join_static_parts("RollingBomb", objs)], has_animations=False)


def build_firewall_barricade():
    reset_scene()
    m_steel = make_pbr_mat(
        "WallSteel", (0.19, 0.21, 0.28, 1.0), metallic=0.80, roughness=0.34,
        surface="concrete_hazard", normal_strength=0.72, uv_scale=2.0,
    )
    m_dark = make_pbr_mat(
        "WallDark", (0.10, 0.12, 0.16, 1.0), metallic=0.84, roughness=0.36,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_warn = make_pbr_mat(
        "WallWarn", (1.0, 0.50, 0.08, 1.0),
        emission_rgba=(1.0, 0.45, 0.05, 1.0), emission_strength=1.8,
    )
    # Angled Jersey-style armored blast barrier profile extruded cleanly
    objs = [
        add_beveled_box("BaseFoot", (0, 0, 0.14), (2.56, 0.96, 0.28), m_dark, bevel_width=0.05),
        add_beveled_box("Slab", (0, 0, 0.68), (2.36, 0.58, 1.04), m_steel, bevel_width=0.06),
        add_beveled_box("TopCap", (0, 0, 1.24), (2.44, 0.44, 0.16), m_dark, bevel_width=0.04),
        add_beveled_box("StripeTop", (0, -0.30, 0.94), (2.22, 0.08, 0.16), m_warn, bevel_width=0.018),
        add_beveled_box("StripeBot", (0, -0.30, 0.42), (2.22, 0.08, 0.16), m_warn, bevel_width=0.018),
        add_beveled_box("PillarL", (-1.18, 0, 0.72), (0.30, 0.80, 1.44), m_dark, bevel_width=0.05),
        add_beveled_box("PillarR", (1.18, 0, 0.72), (0.30, 0.80, 1.44), m_dark, bevel_width=0.05),
        add_beveled_box("StrutL", (-0.62, 0.36, 0.48), (0.14, 0.32, 0.74), m_dark, rot=(-0.38, 0, 0), bevel_width=0.02),
        add_beveled_box("StrutR", (0.62, 0.36, 0.48), (0.14, 0.32, 0.74), m_dark, rot=(-0.38, 0, 0), bevel_width=0.02),
        add_sphere("BeaconL", (-1.18, 0, 1.50), (0.09, 0.09, 0.09), m_warn, 10, 8),
        add_sphere("BeaconR", (1.18, 0, 1.50), (0.09, 0.09, 0.09), m_warn, 10, 8),
    ]
    export_glb(os.path.join(PROPS_DIR, "firewall_barricade.glb"), [join_static_parts("FirewallBarricade", objs)], has_animations=False)


def build_gate_pylon():
    reset_scene()
    m_steel = make_pbr_mat(
        "PylonSteel", (0.24, 0.29, 0.39, 1.0), metallic=0.86, roughness=0.26,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.0,
    )
    m_dark = make_pbr_mat("PylonDark", (0.10, 0.12, 0.18, 1.0), metallic=0.82, roughness=0.34)
    m_glow = make_pbr_mat(
        "PylonGlow", (0.24, 0.90, 1.0, 1.0),
        emission_rgba=(0.24, 0.90, 1.0, 1.0), emission_strength=2.4,
    )
    objs = [
        add_cylinder("Plinth", (0, 0, 0.14), 0.32, 0.28, m_dark, verts=8, bevel_width=0.028),
        add_cylinder("Collar", (0, 0, 0.34), 0.23, 0.14, m_steel, verts=8, bevel_width=0.02),
        add_cylinder("Spine", (0, 0, 1.24), 0.145, 1.82, m_steel, verts=12, bevel_width=0.02),
        add_torus("Rib1", (0, 0, 0.78), 0.175, 0.030, m_glow, major_seg=16, minor_seg=8),
        add_torus("Rib2", (0, 0, 1.44), 0.175, 0.030, m_glow, major_seg=16, minor_seg=8),
        add_beveled_box("FinL", (-0.18, 0, 1.18), (0.06, 0.26, 1.24), m_dark, bevel_width=0.012),
        add_beveled_box("FinR", (0.18, 0, 1.18), (0.06, 0.26, 1.24), m_dark, bevel_width=0.012),
        add_cylinder("Crown", (0, 0, 2.22), 0.22, 0.18, m_dark, verts=8, bevel_width=0.02),
        add_sphere("Emitter", (0, 0, 2.38), (0.14, 0.14, 0.12), m_glow, 14, 10),
    ]
    export_glb(os.path.join(PROPS_DIR, "gate_pylon.glb"), [join_static_parts("GatePylon", objs)], has_animations=False)


def build_capture_relay():
    reset_scene()
    m_steel = make_pbr_mat(
        "RelaySteel", (0.18, 0.22, 0.30, 1.0), metallic=0.84, roughness=0.28,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.0,
    )
    m_dark = make_pbr_mat("RelayDark", (0.09, 0.11, 0.16, 1.0), metallic=0.80, roughness=0.35)
    m_trim = make_pbr_mat("RelayTrim", (0.62, 0.72, 0.88, 1.0), metallic=0.90, roughness=0.20)
    col_profile = [(0.52, 0.0), (0.46, 0.25), (0.34, 0.85), (0.42, 1.25), (0.30, 1.85), (0.48, 2.15), (0.42, 2.28)]
    objs = [
        add_cylinder("BasePad", (0, 0, 0.12), 0.96, 0.24, m_dark, verts=8, bevel_width=0.03),
        add_lathe("Column", (0, 0, 0.12), col_profile, m_steel, verts=16),
        add_torus("Fin1", (0, 0, 1.22), 0.46, 0.045, m_trim, major_seg=18, minor_seg=8),
        add_torus("Fin2", (0, 0, 1.56), 0.42, 0.040, m_trim, major_seg=18, minor_seg=8),
    ]
    for i in range(3):
        ang = i * (math.tau / 3.0)
        ca, sa = math.cos(ang), math.sin(ang)
        objs.append(add_curved_tube(
            f"Leg{i}", [(ca * 0.90, sa * 0.90, 0.08), (ca * 0.56, sa * 0.56, 0.68), (ca * 0.34, sa * 0.34, 1.18)],
            [0.10, 0.08, 0.06], m_dark, verts=8,
        ))
        objs.append(add_curved_tube(
            f"Prong{i}", [(ca * 0.38, sa * 0.38, 2.08), (ca * 0.62, sa * 0.62, 2.42), (ca * 0.48, sa * 0.48, 2.74)],
            [0.065, 0.052, 0.025], m_trim, verts=8,
        ))
    export_glb(os.path.join(PROPS_DIR, "capture_relay.glb"), [join_static_parts("CaptureRelay", objs)], has_animations=False)


def build_cron_gear():
    reset_scene()
    m_metal = make_pbr_mat(
        "GearSteel", (0.72, 0.80, 0.92, 1.0), metallic=0.90, roughness=0.20,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.0,
    )
    m_dark = make_pbr_mat("GearDark", (0.18, 0.24, 0.34, 1.0), metallic=0.84, roughness=0.28)
    m_glow = make_pbr_mat(
        "GearCyan", (0.20, 0.88, 1.0, 1.0),
        emission_rgba=(0.20, 0.88, 1.0, 1.0), emission_strength=2.4,
    )
    objs = [
        add_gear("OuterGear", (0, 0, 0.0), 1.0, 0.56, 12, 0.36, m_metal, bevel_width=0.022),
        add_cylinder("Hub", (0, 0, 0.0), 0.34, 0.46, m_dark, verts=16, bevel_width=0.022),
        add_torus("CoreRing", (0, 0, 0.0), 0.46, 0.055, m_glow, major_seg=22, minor_seg=8),
    ]
    for i in range(4):
        ang = i * (math.tau / 4.0)
        objs.append(add_beveled_box(
            f"Spoke{i}", (math.cos(ang) * 0.42, math.sin(ang) * 0.42, 0.0),
            (0.32, 0.14, 0.28), m_dark, rot=(0, 0, ang), bevel_width=0.016,
        ))
    export_glb(os.path.join(PROPS_DIR, "cron_gear.glb"), [join_static_parts("CronGear", objs)], has_animations=False)


# ---- Open-Center Modular Highway Viaduct + Overhead Gantry + Horizon + Showroom + 5 Biome Vistas ----
def build_highway_segment():
    """Open-center System Defense Bus Conduit frame: aluminum heatsink fins, fiber-optic cable ducts,
    capacitor towers & illuminated data status bars (zero road curbs/streetlamps!)."""
    reset_scene()
    m_rail = make_pbr_mat(
        "BusAluminum", (0.20, 0.25, 0.34, 1.0), metallic=0.86, roughness=0.26,
        surface="brushed_metal", normal_strength=0.60, uv_scale=1.8,
    )
    m_dark = make_pbr_mat(
        "ConduitDark", (0.09, 0.12, 0.18, 1.0), metallic=0.82, roughness=0.34,
        surface="armor_panel", normal_strength=0.65, uv_scale=1.6,
    )
    m_pcb = make_pbr_mat(
        "SidePcb", (0.08, 0.20, 0.24, 1.0), metallic=0.58, roughness=0.30,
        surface="circuit_glass", normal_strength=0.70, uv_scale=2.0,
    )
    m_neon = make_pbr_mat(
        "BusNeon", (0.16, 0.90, 1.0, 1.0),
        emission_rgba=(0.16, 0.90, 1.0, 1.0), emission_strength=2.6,
    )
    m_gold = make_pbr_mat(
        "BusGold", (0.98, 0.78, 0.24, 1.0), metallic=0.92, roughness=0.20,
    )
    objs = []
    for side in (-1.0, 1.0):
        # Armored PCB bus rails & braided fiber-optic conduit channels (outside x = ±7.05)
        objs.append(add_beveled_box(f"BusRail{side}", (side * 7.42, 0, 0.24), (0.64, 8.0, 0.54), m_dark, bevel_width=0.05))
        objs.append(add_beveled_box(f"BusDeck{side}", (side * 8.15, 0, -0.10), (0.86, 8.0, 0.26), m_pcb, bevel_width=0.04))
        objs.append(add_beveled_box(f"DataStrip{side}", (side * 7.08, 0, 0.40), (0.10, 7.9, 0.10), m_neon, bevel_width=0.014))
        # Dual fiber-optic cable ducts running parallel down the conduit
        objs.append(add_cylinder(f"FiberA{side}", (side * 7.92, 0, 0.18), 0.10, 8.0, m_rail, verts=10, rot=(math.pi * 0.5, 0, 0)))
        objs.append(add_cylinder(f"FiberB{side}", (side * 8.20, 0, 0.12), 0.08, 8.0, m_gold, verts=10, rot=(math.pi * 0.5, 0, 0)))
        # Extruded aluminum heatsink fin arrays along each side
        for fy in (-3.2, -2.0, -0.8, 0.8, 2.0, 3.2):
            objs.append(add_beveled_box(f"Fin_{side}_{fy}", (side * 7.52, fy, 0.72), (0.44, 0.16, 0.56), m_rail, bevel_width=0.02))
        # Tall server capacitor cylinders & illuminated LED status bars (replacing streetlamps!)
        for cy in (-2.6, 2.6):
            objs.append(add_cylinder(f"Cap_{side}_{cy}", (side * 7.82, cy, 1.18), 0.26, 2.05, m_dark, verts=12, bevel_width=0.03))
            objs.append(add_torus(f"CapRingA_{side}_{cy}", (side * 7.82, cy, 1.56), 0.275, 0.028, m_gold, major_seg=14, minor_seg=6))
            objs.append(add_torus(f"CapRingB_{side}_{cy}", (side * 7.82, cy, 1.98), 0.275, 0.030, m_neon, major_seg=14, minor_seg=6))
            objs.append(add_beveled_box(f"UnderStrut_{side}_{cy}", (side * 7.65, cy, -1.65), (0.48, 0.56, 2.8), m_dark, bevel_width=0.04))
            objs.append(add_beveled_box(f"Diag_{side}_{cy}", (side * 6.95, cy, -1.35), (0.28, 0.34, 2.2), m_rail, rot=(0, side * 0.52, 0), bevel_width=0.02))
        objs.append(add_beveled_box(f"StatusBar{side}", (side * 7.12, 0.0, 0.14), (0.08, 2.6, 0.12), m_gold, bevel_width=0.015))
    # Deep under-bus longitudinal power girders (below Bevy deck slab)
    objs.append(add_beveled_box("UnderGirderL", (-5.2, 0, -0.95), (0.68, 8.0, 0.72), m_dark, bevel_width=0.04))
    objs.append(add_beveled_box("UnderGirderR", (5.2, 0, -0.95), (0.68, 8.0, 0.72), m_dark, bevel_width=0.04))
    export_glb(os.path.join(WORLD_DIR, "highway_segment.glb"), [join_static_parts("HighwaySegment", objs)], has_animations=False)


def build_highway_gantry():
    """Overhead Data-Spine Signal Bridge Arch spanning x in [-8.6, 8.6], center clearance >= 6.2."""
    reset_scene()
    m_steel = make_pbr_mat(
        "SpineSteel", (0.16, 0.20, 0.29, 1.0), metallic=0.86, roughness=0.26,
        surface="brushed_metal", normal_strength=0.65, uv_scale=1.6,
    )
    m_dark = make_pbr_mat(
        "SpineDark", (0.09, 0.11, 0.16, 1.0), metallic=0.82, roughness=0.34,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.5,
    )
    m_neon = make_pbr_mat(
        "SpineNeon", (0.18, 0.90, 1.0, 1.0),
        emission_rgba=(0.18, 0.90, 1.0, 1.0), emission_strength=2.8,
    )
    m_gold = make_pbr_mat("SpineGold", (0.98, 0.78, 0.22, 1.0), metallic=0.92, roughness=0.20)
    objs = [
        add_beveled_box("SpanTop", (0, 0, 7.28), (17.8, 1.02, 0.56), m_steel, bevel_width=0.06),
        add_beveled_box("SpanBot", (0, 0, 6.50), (17.2, 0.78, 0.36), m_dark, bevel_width=0.05),
        add_beveled_box("SpanGlow", (0, -0.42, 6.46), (14.4, 0.10, 0.14), m_neon, bevel_width=0.02),
        add_beveled_box("SpanGlowBack", (0, 0.42, 6.46), (14.4, 0.10, 0.14), m_neon, bevel_width=0.02),
        add_beveled_box("BusCore", (0, 0, 7.72), (10.5, 0.48, 0.26), m_gold, bevel_width=0.04),
    ]
    for x in range(-6, 7, 2):
        objs.append(add_beveled_box(f"HeatRib{x}", (float(x), 0, 6.88), (0.18, 0.92, 0.58), m_steel, bevel_width=0.02))
    for side in (-1.0, 1.0):
        objs.append(add_beveled_box(f"LegMain{side}", (side * 8.45, 0, 3.15), (0.98, 1.32, 7.9), m_dark, bevel_width=0.08))
        objs.append(add_beveled_box(f"LegTrim{side}", (side * 7.92, 0, 3.25), (0.18, 0.62, 5.2), m_neon, bevel_width=0.02))
        objs.append(add_beveled_box(f"LegBrace{side}", (side * 7.85, 0, 5.75), (0.48, 0.85, 1.8), m_steel, rot=(0, side * 0.62, 0), bevel_width=0.04))
        objs.append(add_cylinder(f"Capacitor{side}", (side * 8.45, 0, 8.55), 0.36, 1.9, m_steel, verts=12, bevel_width=0.03))
        objs.append(add_torus(f"CapGlow{side}", (side * 8.45, 0, 9.25), 0.38, 0.04, m_neon, major_seg=16, minor_seg=6))
    export_glb(os.path.join(WORLD_DIR, "highway_gantry.glb"), [join_static_parts("HighwayGantry", objs)], has_animations=False)


def build_enemy_monolith():
    """Sculpted octagonal dark server-citadel bastion with 4 buttresses & crown cradle at z=4.85."""
    reset_scene()
    m_base = make_pbr_mat(
        "MonoDark", (0.12, 0.13, 0.21, 1.0), metallic=0.80, roughness=0.28,
        surface="armor_panel", normal_strength=0.72, uv_scale=1.6,
    )
    m_glass = make_pbr_mat(
        "MonoServer", (0.18, 0.14, 0.28, 1.0), metallic=0.76, roughness=0.22,
        surface="circuit_glass", normal_strength=0.75, uv_scale=1.8,
    )
    m_trim = make_pbr_mat(
        "MonoTrim", (0.86, 0.20, 0.32, 1.0),
        emission_rgba=(0.98, 0.18, 0.30, 1.0), emission_strength=2.8,
    )
    objs = [
        add_cylinder("Plinth1", (0, 0, 0.42), 3.35, 0.84, m_base, verts=8, bevel_width=0.08),
        add_cylinder("Plinth2", (0, 0, 1.02), 2.75, 0.46, m_glass, verts=8, bevel_width=0.06),
        add_cylinder("TowerCore", (0, 0, 2.75), 2.05, 3.25, m_glass, verts=8, bevel_width=0.06),
        add_torus("RingLo", (0, 0, 1.85), 2.15, 0.12, m_trim, major_seg=24, minor_seg=8),
        add_torus("RingHi", (0, 0, 3.65), 2.10, 0.12, m_trim, major_seg=24, minor_seg=8),
        add_cylinder("CrownCollar", (0, 0, 4.42), 2.25, 0.38, m_base, verts=8, bevel_width=0.05),
    ]
    for i in range(4):
        ang = i * (math.tau / 4.0) + math.pi * 0.25
        ca, sa = math.cos(ang), math.sin(ang)
        objs.append(add_beveled_box(
            f"Buttress{i}", (ca * 2.35, sa * 2.35, 2.05), (0.68, 1.25, 3.55), m_base,
            rot=(0.18 * sa, -0.18 * ca, ang), bevel_width=0.06,
        ))
        objs.append(add_curved_tube(
            f"Pipe{i}",
            [(ca * 2.75, sa * 2.75, 0.65), (ca * 2.40, sa * 2.40, 2.4), (ca * 1.92, sa * 1.92, 4.15)],
            [0.14, 0.12, 0.10], m_base, verts=8,
        ))
        objs.append(add_curved_tube(
            f"Prong{i}",
            [(ca * 1.65, sa * 1.65, 4.42), (ca * 2.15, sa * 2.15, 5.10), (ca * 1.60, sa * 1.60, 5.80)],
            [0.20, 0.15, 0.06], m_base, verts=8,
        ))
        objs.append(add_sphere(f"ProngGlow{i}", (ca * 1.60, sa * 1.60, 5.84), (0.14, 0.14, 0.14), m_trim, 10, 8))
    export_glb(os.path.join(WORLD_DIR, "enemy_monolith.glb"), [join_static_parts("EnemyMonolith", objs)], has_animations=False)


def build_horizon_ridge():
    """Sweeping distant megastructure mountain skyline backdrop framing the horizon."""
    reset_scene()
    m_ridge = make_pbr_mat(
        "RidgeDark", (0.07, 0.10, 0.18, 1.0), metallic=0.62, roughness=0.45,
        surface="concrete_hazard", normal_strength=0.60, uv_scale=0.6,
    )
    m_tower = make_pbr_mat(
        "RidgeGlass", (0.11, 0.16, 0.28, 1.0), metallic=0.72, roughness=0.28,
        surface="circuit_glass", normal_strength=0.65, uv_scale=0.8,
    )
    m_glow = make_pbr_mat(
        "RidgeBeacon", (0.24, 0.88, 1.0, 1.0),
        emission_rgba=(0.24, 0.88, 1.0, 1.0), emission_strength=2.2,
    )
    objs = []
    # Layered stepped dark ridge peaks
    peaks = [
        (-16.0, 0.0, 10.5, 6.2, 4.2), (-10.5, 1.2, 13.8, 5.8, 4.8), (-4.5, 2.0, 9.2, 6.5, 4.0),
        (2.5, 2.2, 8.6, 6.8, 4.2), (9.8, 1.2, 13.2, 5.6, 4.6), (16.2, 0.0, 11.2, 6.4, 4.4),
    ]
    for idx, (x, y, h, r, d) in enumerate(peaks):
        objs.append(add_cone(f"Peak{idx}", (x, y, h * 0.45), r, r * 0.22, h, m_ridge, verts=6, rot=(0, 0, idx * 0.4)))
        objs.append(add_beveled_box(f"Citadel{idx}", (x, y - 0.8, h * 0.48), (r * 0.55, d * 0.55, h * 0.72), m_tower, bevel_width=0.14))
    # Twin tall flanking skyline beacon spires
    for side in (-1.0, 1.0):
        objs.append(add_cone(f"SkySpire{side}", (side * 12.8, -0.5, 9.5), 1.35, 0.14, 15.0, m_tower, verts=6))
        objs.append(add_sphere(f"SkyGlow{side}", (side * 12.8, -0.5, 17.2), (0.45, 0.45, 0.45), m_glow, 12, 8))
    export_glb(os.path.join(WORLD_DIR, "horizon_ridge.glb"), [join_static_parts("HorizonRidge", objs)], has_animations=False)


def build_showroom_pedestal():
    """Multi-tier octagonal sci-fi turntable dais with top flush at z = 0.0."""
    reset_scene()
    m_base = make_pbr_mat(
        "PedSteel", (0.14, 0.18, 0.26, 1.0), metallic=0.84, roughness=0.28,
        surface="armor_panel", normal_strength=0.65, uv_scale=1.6,
    )
    m_deck = make_pbr_mat(
        "PedDeck", (0.20, 0.26, 0.36, 1.0), metallic=0.88, roughness=0.22,
        surface="brushed_metal", normal_strength=0.50, uv_scale=1.8,
    )
    m_glow = make_pbr_mat(
        "PedCyan", (0.18, 0.90, 1.0, 1.0),
        emission_rgba=(0.18, 0.90, 1.0, 1.0), emission_strength=2.8,
    )
    objs = [
        add_cylinder("Tier1", (0, 0, -0.44), 2.72, 0.42, m_base, verts=8, bevel_width=0.05),
        add_cylinder("Tier2", (0, 0, -0.14), 2.28, 0.28, m_deck, verts=16, bevel_width=0.04),
        add_torus("GlowRim", (0, 0, -0.02), 2.26, 0.045, m_glow, major_seg=28, minor_seg=8),
        add_torus("InnerGlow", (0, 0, -0.01), 1.48, 0.028, m_glow, major_seg=24, minor_seg=8),
    ]
    for i in range(4):
        ang = i * (math.tau / 4.0) + math.pi * 0.25
        ca, sa = math.cos(ang), math.sin(ang)
        objs.append(add_beveled_box(f"Pod{i}", (ca * 2.52, sa * 2.52, -0.12), (0.48, 0.48, 0.34), m_base, rot=(0, 0, ang), bevel_width=0.04))
        objs.append(add_sphere(f"PodEye{i}", (ca * 2.52, sa * 2.52, 0.08), (0.10, 0.10, 0.08), m_glow, 10, 8))
    export_glb(os.path.join(WORLD_DIR, "showroom_pedestal.glb"), [join_static_parts("ShowroomPedestal", objs)], has_animations=False)


# ---- 5 Massively Upgraded Biome Scenic Vistas ----
def build_vista_valley_tower():
    reset_scene()
    m_glass = make_pbr_mat(
        "ValleyGlass", (0.16, 0.42, 0.68, 1.0), metallic=0.66, roughness=0.18, coat=0.65,
        surface="circuit_glass", normal_strength=0.72, uv_scale=1.6,
    )
    m_steel = make_pbr_mat(
        "ValleySteel", (0.20, 0.26, 0.36, 1.0), metallic=0.80, roughness=0.30,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.6,
    )
    m_rock = make_pbr_mat(
        "ValleyRock", (0.18, 0.22, 0.28, 1.0), roughness=0.72,
        surface="concrete_hazard", normal_strength=0.65, uv_scale=1.2,
    )
    m_leaf = make_pbr_mat("ValleyPine", (0.11, 0.56, 0.26, 1.0), roughness=0.58)
    m_bark = make_pbr_mat("ValleyBark", (0.28, 0.18, 0.11, 1.0), roughness=0.78)
    m_trim = make_pbr_mat(
        "ValleyCyan", (0.28, 0.92, 1.0, 1.0),
        emission_rgba=(0.28, 0.92, 1.0, 1.0), emission_strength=2.2,
    )
    objs = [
        add_organic_blob("BaseRock", (0, 0, 0.3), (3.8, 3.4, 0.9), m_rock, bumps=6, seed=3, amp=0.18),
        # Main stepped skyscraper + illuminated window bands + rooftop comms spire
        add_beveled_box("TowerMain", (0, 0, 4.4), (2.7, 2.7, 8.2), m_glass, bevel_width=0.14),
        add_beveled_box("TowerUpper", (0, 0, 9.2), (1.9, 1.9, 2.2), m_steel, bevel_width=0.10),
        add_beveled_box("Crown", (0, 0, 8.4), (3.05, 3.05, 0.32), m_trim, bevel_width=0.04),
        add_cylinder("Spire", (0, 0, 11.4), 0.14, 2.4, m_steel, verts=8),
        add_sphere("SpireTip", (0, 0, 12.7), (0.22, 0.22, 0.22), m_trim, 10, 8),
        # Annex data wing + skybridge
        add_beveled_box("Annex", (2.4, -0.4, 2.6), (1.8, 1.8, 4.8), m_steel, bevel_width=0.10),
        add_beveled_box("Bridge", (1.2, -0.2, 3.6), (1.6, 0.72, 0.65), m_glass, bevel_width=0.05),
    ]
    # Sculpted 3-tier alpine pine trees with bark trunks
    for tx, ty, sc in ((-2.2, 1.3, 1.0), (1.9, -1.6, 0.80), (-1.4, -2.0, 0.72)):
        objs.append(add_cylinder(f"Trunk_{tx}", (tx, ty, 1.1 * sc), 0.22 * sc, 1.6 * sc, m_bark, verts=8))
        objs.append(add_cone(f"P1_{tx}", (tx, ty, 2.1 * sc), 1.25 * sc, 0.15 * sc, 2.2 * sc, m_leaf, verts=10))
        objs.append(add_cone(f"P2_{tx}", (tx, ty, 3.3 * sc), 0.98 * sc, 0.12 * sc, 1.9 * sc, m_leaf, verts=10))
        objs.append(add_cone(f"P3_{tx}", (tx, ty, 4.3 * sc), 0.68 * sc, 0.04 * sc, 1.5 * sc, m_leaf, verts=10))
    export_glb(os.path.join(WORLD_DIR, "vista_valley_tower.glb"), [join_static_parts("VistaValley", objs)], has_animations=False)


def build_vista_cloud_island():
    reset_scene()
    m_rock = make_pbr_mat(
        "IslandRock", (0.26, 0.30, 0.40, 1.0), roughness=0.72,
        surface="concrete_hazard", normal_strength=0.68, uv_scale=1.2,
    )
    m_cloud = make_pbr_mat("CloudWhite", (0.90, 0.94, 1.0, 1.0), roughness=0.65)
    m_gold = make_pbr_mat(
        "CloudGold", (1.0, 0.78, 0.26, 1.0),
        emission_rgba=(1.0, 0.78, 0.26, 1.0), emission_strength=2.0,
    )
    m_rack = make_pbr_mat(
        "ServerBlue", (0.18, 0.32, 0.56, 1.0), metallic=0.76, roughness=0.26,
        surface="circuit_glass", normal_strength=0.70, uv_scale=1.6,
    )
    objs = [
        add_organic_blob("RockBase", (0, 0, 1.6), (2.7, 2.3, 1.6), m_rock, bumps=7, seed=11, amp=0.22),
        add_organic_blob("Cloud1", (-1.8, 0.9, 2.4), (1.8, 1.4, 0.95), m_cloud, bumps=5, seed=21, amp=0.18),
        add_organic_blob("Cloud2", (1.7, -0.7, 2.1), (1.5, 1.3, 0.85), m_cloud, bumps=5, seed=31, amp=0.18),
        add_beveled_box("Rack1", (0, 0, 4.9), (1.9, 1.7, 4.0), m_rack, bevel_width=0.10),
        add_beveled_box("Rack2", (0, 0, 7.2), (1.25, 1.15, 1.4), m_rack, bevel_width=0.08),
        add_torus("Halo", (0, 0, 8.2), 1.35, 0.14, m_gold, major_seg=24, minor_seg=8, rot=(0.22, 0, 0)),
        add_faceted_crystal("Tether1", (-1.1, 0.4, -0.4), 0.34, 1.8, m_gold, sides=5),
        add_faceted_crystal("Tether2", (0.9, -0.5, -0.6), 0.28, 1.5, m_gold, sides=5),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_cloud_island.glb"), [join_static_parts("VistaCloud", objs)], has_animations=False)


def build_vista_foundry_gantry():
    reset_scene()
    m_steel = make_pbr_mat(
        "FoundrySteel", (0.17, 0.15, 0.19, 1.0), metallic=0.84, roughness=0.34,
        surface="concrete_hazard", normal_strength=0.72, uv_scale=1.4,
    )
    m_trim = make_pbr_mat(
        "FoundryTrim", (0.28, 0.22, 0.24, 1.0), metallic=0.80, roughness=0.28,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.6,
    )
    m_lava = make_pbr_mat(
        "FoundryLava", (1.0, 0.38, 0.06, 1.0),
        emission_rgba=(1.0, 0.38, 0.06, 1.0), emission_strength=3.2,
    )
    objs = [
        add_beveled_box("Plinth", (0, 0, 0.6), (3.8, 3.2, 1.2), m_steel, bevel_width=0.10),
        add_beveled_box("Pillar", (0, 0, 5.2), (2.5, 2.1, 8.8), m_steel, bevel_width=0.12),
        add_beveled_box("CraneArm", (1.8, 0, 9.2), (4.2, 0.95, 0.72), m_trim, bevel_width=0.06),
        add_cylinder("Cable", (3.2, 0, 7.6), 0.09, 2.8, m_trim, verts=8),
        add_cylinder("Bucket", (3.2, 0, 5.9), 0.65, 1.1, m_lava, verts=12),
        add_curved_tube("LavaPipe", [(-1.8, -0.6, 0.8), (-2.2, -0.4, 4.4), (-1.2, 0, 6.8)], [0.44, 0.38, 0.34], m_trim, verts=10),
        add_cylinder("Stack1", (-0.8, 0.9, 10.6), 0.42, 3.4, m_steel, verts=12),
        add_torus("StackCollar", (-0.8, 0.9, 11.9), 0.45, 0.09, m_lava, major_seg=16, minor_seg=6),
        add_beveled_box("CoreStrip", (0, -1.08, 4.8), (0.68, 0.16, 7.2), m_lava, bevel_width=0.03),
        add_torus("Turbine", (0, 0, 8.4), 1.95, 0.24, m_lava, major_seg=24, minor_seg=8, rot=(0, math.pi * 0.5, 0)),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_foundry_gantry.glb"), [join_static_parts("VistaFoundry", objs)], has_animations=False)


def build_vista_abyss_pylon():
    reset_scene()
    m_dark = make_pbr_mat(
        "AbyssObs", (0.06, 0.12, 0.16, 1.0), metallic=0.76, roughness=0.22,
        surface="crystal_facet", normal_strength=0.78, uv_scale=1.6,
    )
    m_teal = make_pbr_mat(
        "AbyssTeal", (0.12, 0.96, 0.78, 1.0),
        emission_rgba=(0.12, 0.96, 0.78, 1.0), emission_strength=3.0,
    )
    objs = [
        add_faceted_crystal("Pylon", (0, 0, 4.8), 2.15, 9.6, m_dark, sides=6, double_ended=False),
        add_faceted_crystal("Shard1", (-2.1, 0.8, 2.6), 0.82, 5.2, m_dark, sides=5, rot=(0.22, -0.32, 0), double_ended=False),
        add_faceted_crystal("Shard2", (2.0, -0.7, 2.2), 0.72, 4.6, m_teal, sides=5, rot=(-0.18, 0.28, 0), double_ended=False),
        add_faceted_crystal("Shard3", (0.6, 1.8, 1.8), 0.64, 3.8, m_dark, sides=5, rot=(0.25, 0.18, 0), double_ended=False),
        add_torus("Ring1", (0, 0, 3.4), 2.05, 0.14, m_teal, major_seg=22, minor_seg=8),
        add_torus("Ring2", (0, 0, 6.4), 1.45, 0.12, m_teal, major_seg=20, minor_seg=8),
        add_faceted_crystal("Orb", (0, 0, 10.4), 0.78, 1.7, m_teal, sides=6, double_ended=True),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_abyss_pylon.glb"), [join_static_parts("VistaAbyss", objs)], has_animations=False)


def build_vista_citadel_spire():
    reset_scene()
    m_obs = make_pbr_mat(
        "CitadelObs", (0.09, 0.06, 0.16, 1.0), metallic=0.78, roughness=0.22,
        surface="circuit_glass", normal_strength=0.75, uv_scale=1.6,
    )
    m_gold = make_pbr_mat(
        "CitadelGold", (0.98, 0.80, 0.24, 1.0), metallic=0.90, roughness=0.18,
        surface="brushed_metal", normal_strength=0.45, uv_scale=1.8,
    )
    m_mag = make_pbr_mat(
        "CitadelMag", (0.94, 0.22, 0.96, 1.0),
        emission_rgba=(0.94, 0.22, 0.96, 1.0), emission_strength=3.0,
    )
    spire_profile = [(1.75, 4.2), (1.35, 6.4), (0.88, 8.8), (0.42, 11.2), (0.08, 12.8)]
    objs = [
        add_beveled_box("Base", (0, 0, 2.2), (3.6, 3.6, 4.4), m_obs, bevel_width=0.16),
        add_beveled_box("GoldBand", (0, 0, 4.3), (3.85, 3.85, 0.34), m_gold, bevel_width=0.05),
        add_lathe("Spire", (0, 0, 0.0), spire_profile, m_obs, verts=8),
        add_torus("Halo", (0, 0, 7.2), 2.35, 0.16, m_mag, major_seg=24, minor_seg=8, rot=(0.35, 0, 0)),
        add_torus("GoldHalo", (0, 0, 9.2), 1.45, 0.10, m_gold, major_seg=22, minor_seg=8, rot=(-0.25, 0.35, 0)),
        add_beveled_box("NeonEdgeF", (0, -1.82, 2.3), (0.36, 0.16, 3.9), m_mag, bevel_width=0.02),
    ]
    for i in range(4):
        ang = i * (math.tau / 4.0) + math.pi * 0.25
        ca, sa = math.cos(ang), math.sin(ang)
        objs.append(add_curved_tube(
            f"FlyingButtress{i}",
            [(ca * 2.5, sa * 2.5, 0.6), (ca * 2.3, sa * 2.3, 4.6), (ca * 1.25, sa * 1.25, 6.8)],
            [0.32, 0.22, 0.14], m_gold, verts=8,
        ))
    export_glb(os.path.join(WORLD_DIR, "vista_citadel_spire.glb"), [join_static_parts("VistaCitadel", objs)], has_animations=False)


# ---- 4 Stage-Specific Destructible Obstacle Models ----
def build_obstacle_cryo_rack():
    """Frosted liquid-nitrogen server cooler rack with glowing ice-blue cryo tubes."""
    reset_scene()
    m_frost = make_pbr_mat(
        "CryoSteel", (0.28, 0.42, 0.56, 1.0), metallic=0.80, roughness=0.28, coat=0.55,
        surface="brushed_metal", normal_strength=0.60, uv_scale=2.0,
    )
    m_dark = make_pbr_mat("CryoFrame", (0.12, 0.19, 0.28, 1.0), metallic=0.84, roughness=0.34)
    m_ice = make_pbr_mat(
        "CryoGlow", (0.36, 0.94, 1.0, 1.0),
        emission_rgba=(0.36, 0.94, 1.0, 1.0), emission_strength=2.8,
    )
    objs = [
        add_beveled_box("Base", (0, 0, 0.14), (2.56, 0.94, 0.28), m_dark, bevel_width=0.05),
        add_beveled_box("Frame", (0, 0, 0.72), (2.38, 0.56, 1.06), m_frost, bevel_width=0.06),
        add_beveled_box("TopCap", (0, 0, 1.30), (2.48, 0.62, 0.18), m_dark, bevel_width=0.04),
        add_beveled_box("PillarL", (-1.18, 0, 0.72), (0.28, 0.76, 1.38), m_dark, bevel_width=0.04),
        add_beveled_box("PillarR", (1.18, 0, 0.72), (0.28, 0.76, 1.38), m_dark, bevel_width=0.04),
    ]
    for x in (-0.72, -0.24, 0.24, 0.72):
        objs.append(add_cylinder(f"Tube_{x}", (x, -0.18, 0.74), 0.12, 0.92, m_ice, verts=12))
        objs.append(add_torus(f"Collar_{x}", (x, -0.18, 0.74), 0.14, 0.024, m_dark, major_seg=14, minor_seg=6))
    objs.append(add_beveled_box("VentTop", (0, -0.30, 1.30), (1.85, 0.08, 0.08), m_ice, bevel_width=0.015))
    export_glb(os.path.join(PROPS_DIR, "obstacle_cryo_rack.glb"), [join_static_parts("ObstacleCryoRack", objs)], has_animations=False)


def build_obstacle_laser_prism():
    """Faceted magenta-cyan optical prism emitter wall on a dark steel base."""
    reset_scene()
    m_base = make_pbr_mat(
        "PrismBase", (0.12, 0.10, 0.22, 1.0), metallic=0.84, roughness=0.28,
        surface="armor_panel", normal_strength=0.62, uv_scale=2.0,
    )
    m_mag = make_pbr_mat(
        "PrismMag", (0.98, 0.22, 0.92, 1.0),
        emission_rgba=(0.98, 0.22, 0.92, 1.0), emission_strength=2.9,
    )
    m_cyan = make_pbr_mat(
        "PrismCyan", (0.18, 0.94, 1.0, 1.0),
        emission_rgba=(0.18, 0.94, 1.0, 1.0), emission_strength=2.6,
    )
    objs = [
        add_beveled_box("Plinth", (0, 0, 0.18), (2.56, 0.88, 0.36), m_base, bevel_width=0.05),
        add_beveled_box("TopRail", (0, 0, 1.32), (2.42, 0.42, 0.16), m_base, bevel_width=0.04),
        add_beveled_box("BeamLine", (0, 0, 0.78), (2.18, 0.10, 0.12), m_cyan, bevel_width=0.015),
        add_faceted_crystal("PrismC", (0, 0, 0.80), 0.36, 1.08, m_mag, sides=6),
        add_faceted_crystal("PrismL", (-0.74, 0, 0.74), 0.26, 0.92, m_cyan, sides=5),
        add_faceted_crystal("PrismR", (0.74, 0, 0.74), 0.26, 0.92, m_cyan, sides=5),
        add_beveled_box("ClampL", (-1.18, 0, 0.76), (0.28, 0.68, 1.32), m_base, bevel_width=0.04),
        add_beveled_box("ClampR", (1.18, 0, 0.76), (0.28, 0.68, 1.32), m_base, bevel_width=0.04),
    ]
    export_glb(os.path.join(PROPS_DIR, "obstacle_laser_prism.glb"), [join_static_parts("ObstacleLaserPrism", objs)], has_animations=False)


def build_obstacle_container_pod():
    """Ribbed industrial amber-orange shipping container bulkhead with hazard locks."""
    reset_scene()
    m_orange = make_pbr_mat(
        "PodOrange", (0.86, 0.42, 0.12, 1.0), metallic=0.45, roughness=0.40,
        surface="armor_panel", normal_strength=0.68, uv_scale=2.0,
    )
    m_dark = make_pbr_mat(
        "PodSteel", (0.14, 0.16, 0.20, 1.0), metallic=0.84, roughness=0.34,
        surface="concrete_hazard", normal_strength=0.58, uv_scale=2.0,
    )
    m_warn = make_pbr_mat(
        "PodWarn", (1.0, 0.78, 0.16, 1.0),
        emission_rgba=(1.0, 0.74, 0.14, 1.0), emission_strength=2.2,
    )
    objs = [
        add_beveled_box("PodBody", (0, 0, 0.68), (2.48, 0.86, 1.24), m_orange, bevel_width=0.06),
        add_beveled_box("BaseSkid", (0, 0, 0.10), (2.60, 0.96, 0.20), m_dark, bevel_width=0.03),
        add_beveled_box("RoofCap", (0, 0, 1.32), (2.56, 0.92, 0.14), m_dark, bevel_width=0.03),
        add_beveled_box("HazardStrip", (0, -0.45, 0.34), (2.28, 0.06, 0.16), m_warn, bevel_width=0.014),
    ]
    for x in (-0.92, -0.46, 0.0, 0.46, 0.92):
        objs.append(add_beveled_box(f"Rib_{x}", (x, -0.44, 0.78), (0.12, 0.08, 0.92), m_dark, bevel_width=0.015))
    for side in (-1.0, 1.0):
        objs.append(add_beveled_box(f"LockBar_{side}", (side * 1.18, 0, 0.72), (0.24, 0.94, 1.32), m_dark, bevel_width=0.04))
        objs.append(add_sphere(f"CornerLight_{side}", (side * 1.16, -0.44, 1.38), (0.08, 0.08, 0.08), m_warn, 8, 6))
    export_glb(os.path.join(PROPS_DIR, "obstacle_container_pod.glb"), [join_static_parts("ObstacleContainerPod", objs)], has_animations=False)


def build_obstacle_quantum_pylon():
    """Emerald-gold octagonal quantum encryption monolith with floating crystal core."""
    reset_scene()
    m_obs = make_pbr_mat(
        "QObs", (0.08, 0.14, 0.16, 1.0), metallic=0.80, roughness=0.22,
        surface="circuit_glass", normal_strength=0.72, uv_scale=1.8,
    )
    m_gold = make_pbr_mat(
        "QGold", (0.98, 0.80, 0.24, 1.0), metallic=0.92, roughness=0.18,
    )
    m_em = make_pbr_mat(
        "QEmerald", (0.14, 0.98, 0.68, 1.0),
        emission_rgba=(0.14, 0.98, 0.68, 1.0), emission_strength=3.0,
    )
    objs = [
        add_beveled_box("Plinth", (0, 0, 0.16), (2.52, 0.86, 0.32), m_obs, bevel_width=0.05),
        add_cylinder("PylonL", (-0.88, 0, 0.78), 0.32, 1.24, m_obs, verts=8, bevel_width=0.04),
        add_cylinder("PylonR", (0.88, 0, 0.78), 0.32, 1.24, m_obs, verts=8, bevel_width=0.04),
        add_torus("RingL", (-0.88, 0, 0.86), 0.35, 0.036, m_gold, major_seg=16, minor_seg=6),
        add_torus("RingR", (0.88, 0, 0.86), 0.35, 0.036, m_gold, major_seg=16, minor_seg=6),
        add_beveled_box("WallPane", (0, 0, 0.74), (1.36, 0.36, 0.86), m_obs, bevel_width=0.05),
        add_faceted_crystal("Core", (0, 0, 0.96), 0.28, 0.72, m_em, sides=6),
        add_torus("CoreHalo", (0, 0, 0.96), 0.44, 0.032, m_gold, major_seg=20, minor_seg=6, rot=(0.42, 0, 0)),
    ]
    export_glb(os.path.join(PROPS_DIR, "obstacle_quantum_pylon.glb"), [join_static_parts("ObstacleQuantumPylon", objs)], has_animations=False)


def build_vista_quantum_core():
    """6th-biome scenic landmark: emerald-gold crystalline quantum processor tower with bus rings."""
    reset_scene()
    m_obs = make_pbr_mat(
        "QCoreObs", (0.06, 0.14, 0.16, 1.0), metallic=0.80, roughness=0.22,
        surface="circuit_glass", normal_strength=0.72, uv_scale=1.6,
    )
    m_gold = make_pbr_mat(
        "QCoreGold", (0.98, 0.82, 0.24, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.45, uv_scale=1.8,
    )
    m_em = make_pbr_mat(
        "QCoreEmerald", (0.14, 1.0, 0.68, 1.0),
        emission_rgba=(0.14, 1.0, 0.68, 1.0), emission_strength=3.2,
    )
    objs = [
        add_cylinder("Base", (0, 0, 1.4), 3.4, 2.8, m_obs, verts=8, bevel_width=0.14),
        add_cylinder("Mid", (0, 0, 4.6), 2.2, 3.8, m_obs, verts=8, bevel_width=0.10),
        add_faceted_crystal("SpireCore", (0, 0, 9.2), 1.65, 7.6, m_em, sides=6),
        add_torus("RingLo", (0, 0, 5.4), 3.1, 0.18, m_gold, major_seg=24, minor_seg=8, rot=(0.24, 0.18, 0)),
        add_torus("RingHi", (0, 0, 8.8), 2.35, 0.14, m_gold, major_seg=24, minor_seg=8, rot=(-0.28, -0.22, 0)),
        add_torus("DataRing", (0, 0, 7.1), 2.75, 0.10, m_em, major_seg=24, minor_seg=6),
    ]
    for i in range(4):
        a = i * math.tau / 4.0 + math.pi * 0.25
        ca, sa = math.cos(a), math.sin(a)
        objs.append(add_beveled_box(f"Fin{i}", (ca * 2.55, sa * 2.55, 3.8), (0.65, 1.2, 5.8), m_obs, rot=(0, 0, a), bevel_width=0.06))
        objs.append(add_faceted_crystal(f"Shard{i}", (ca * 3.15, sa * 3.15, 7.4), 0.34, 2.2, m_em, sides=5))
    export_glb(os.path.join(WORLD_DIR, "vista_quantum_core.glb"), [join_static_parts("VistaQuantumCore", objs)], has_animations=False)


if __name__ == "__main__":
    print("==> Generating high-detail Hats, Props, Bus Conduit, Signal Arch, Monolith, Horizon, Pedestal, 4 Obstacles & 6 Biome Vistas...")
    build_hat_sunglasses()
    build_hat_wizard()
    build_hat_viking()
    build_hat_jetpack()
    build_hat_crown()
    build_explosive_barrel()
    build_golden_loot_bug()
    build_rolling_bomb()
    build_firewall_barricade()
    build_obstacle_cryo_rack()
    build_obstacle_laser_prism()
    build_obstacle_container_pod()
    build_obstacle_quantum_pylon()
    build_gate_pylon()
    build_capture_relay()
    build_cron_gear()
    build_highway_segment()
    build_highway_gantry()
    build_enemy_monolith()
    build_horizon_ridge()
    build_showroom_pedestal()
    build_vista_valley_tower()
    build_vista_cloud_island()
    build_vista_foundry_gantry()
    build_vista_abyss_pylon()
    build_vista_citadel_spire()
    build_vista_quantum_core()
