"""Generate sculpted 3D Tux Hats, Arena Props, and 5-Biome World Vista .glb models."""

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
    add_cylinder,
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
    m_frame = make_pbr_mat("ShadeFrame", (0.04, 0.05, 0.08, 1.0), metallic=0.85, roughness=0.18)
    m_lens = make_pbr_mat("ShadeLens", (0.08, 0.78, 1.0, 1.0), metallic=0.92, roughness=0.08, emission_rgba=(0.08, 0.78, 1.0, 1.0), emission_strength=0.9)
    objs = [
        add_beveled_box("Bridge", (0, -0.28, 0.02), (0.14, 0.03, 0.03), m_frame, bevel_width=0.008),
        add_beveled_box("LensL", (-0.12, -0.28, 0.0), (0.17, 0.045, 0.11), m_lens, bevel_width=0.014),
        add_beveled_box("LensR", (0.12, -0.28, 0.0), (0.17, 0.045, 0.11), m_lens, bevel_width=0.014),
        add_beveled_box("RimL", (-0.24, -0.14, 0.01), (0.03, 0.30, 0.03), m_frame, bevel_width=0.006),
        add_beveled_box("RimR", (0.24, -0.14, 0.01), (0.03, 0.30, 0.03), m_frame, bevel_width=0.006),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_sunglasses.glb"), [join_static_parts("HatSunglasses", objs)], has_animations=False)


def build_hat_wizard():
    reset_scene()
    m_cloth = make_pbr_mat("WizIndigo", (0.26, 0.12, 0.68, 1.0), roughness=0.52)
    m_star = make_pbr_mat("WizGold", (1.0, 0.84, 0.22, 1.0), metallic=0.82, roughness=0.20, emission_rgba=(1.0, 0.84, 0.22, 1.0), emission_strength=1.1)
    objs = [
        add_torus("Brim", (0, 0, 0.0), 0.36, 0.045, m_cloth, scale=(1, 1, 0.45)),
        add_cone("Cone", (0, 0.04, 0.34), 0.26, 0.02, 0.68, m_cloth, rot=(0.18, 0, 0)),
        add_torus("Band", (0, 0.0, 0.06), 0.25, 0.03, m_star),
        add_sphere("Star", (0, -0.22, 0.24), (0.065, 0.035, 0.065), m_star, 10, 8),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_wizard.glb"), [join_static_parts("HatWizard", objs)], has_animations=False)


def build_hat_viking():
    reset_scene()
    m_iron = make_pbr_mat("VikingIron", (0.48, 0.54, 0.62, 1.0), metallic=0.88, roughness=0.28)
    m_horn = make_pbr_mat("VikingHorn", (0.96, 0.92, 0.80, 1.0), roughness=0.38)
    m_gold = make_pbr_mat("VikingGold", (0.98, 0.78, 0.22, 1.0), metallic=0.86, roughness=0.24)
    objs = [
        add_sphere("Dome", (0, 0, 0.02), (0.31, 0.29, 0.22), m_iron),
        add_torus("Rim", (0, 0, -0.02), 0.31, 0.035, m_gold),
        add_cone("HornL", (-0.36, 0, 0.14), 0.075, 0.015, 0.36, m_horn, rot=(0, -0.95, 0)),
        add_cone("HornR", (0.36, 0, 0.14), 0.075, 0.015, 0.36, m_horn, rot=(0, 0.95, 0)),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_viking.glb"), [join_static_parts("HatViking", objs)], has_animations=False)


def build_hat_jetpack():
    reset_scene()
    m_metal = make_pbr_mat("JetMetal", (0.28, 0.34, 0.44, 1.0), metallic=0.86, roughness=0.26)
    m_red = make_pbr_mat("JetRed", (0.98, 0.24, 0.18, 1.0), roughness=0.32, coat=0.4)
    m_glow = make_pbr_mat("JetFlame", (1.0, 0.68, 0.14, 1.0), emission_rgba=(1.0, 0.68, 0.14, 1.0), emission_strength=3.0)
    objs = [
        add_cylinder("TankL", (-0.15, 0.0, 0.0), 0.095, 0.46, m_metal),
        add_cylinder("TankR", (0.15, 0.0, 0.0), 0.095, 0.46, m_metal),
        add_sphere("CapL", (-0.15, 0.0, 0.23), (0.095, 0.095, 0.095), m_red, 12, 8),
        add_sphere("CapR", (0.15, 0.0, 0.23), (0.095, 0.095, 0.095), m_red, 12, 8),
        add_beveled_box("Bridge", (0, -0.02, 0.02), (0.26, 0.12, 0.18), m_red, bevel_width=0.025),
        add_cone("FlameL", (-0.15, 0.0, -0.34), 0.075, 0.01, 0.26, m_glow, rot=(math.pi, 0, 0)),
        add_cone("FlameR", (0.15, 0.0, -0.34), 0.075, 0.01, 0.26, m_glow, rot=(math.pi, 0, 0)),
    ]
    export_glb(os.path.join(PROPS_DIR, "hat_jetpack.glb"), [join_static_parts("HatJetpack", objs)], has_animations=False)


def build_hat_crown():
    reset_scene()
    m_gold = make_pbr_mat("RoyalGold", (1.0, 0.84, 0.18, 1.0), metallic=0.92, roughness=0.16, emission_rgba=(1.0, 0.78, 0.14, 1.0), emission_strength=0.45)
    m_gem = make_pbr_mat("RubyGem", (1.0, 0.14, 0.30, 1.0), emission_rgba=(1.0, 0.14, 0.30, 1.0), emission_strength=2.2)
    objs = [
        add_torus("Base", (0, 0, 0.0), 0.24, 0.05, m_gold),
    ]
    for i in range(6):
        ang = i * (math.tau / 6.0)
        x = math.cos(ang) * 0.22
        y = math.sin(ang) * 0.22
        objs.append(add_cone(f"Pt{i}", (x, y, 0.15), 0.065, 0.018, 0.24, m_gold))
        objs.append(add_sphere(f"Gem{i}", (x * 1.12, y * 1.12, 0.02), (0.042, 0.042, 0.042), m_gem, 10, 8))
    export_glb(os.path.join(PROPS_DIR, "hat_crown.glb"), [join_static_parts("HatCrown", objs)], has_animations=False)


# ---- Arena Interactive Props ----
def build_explosive_barrel():
    reset_scene()
    m_red = make_pbr_mat("BarrelRed", (0.94, 0.14, 0.12, 1.0), metallic=0.35, roughness=0.32, coat=0.4)
    m_band = make_pbr_mat("BarrelBand", (1.0, 0.82, 0.18, 1.0), metallic=0.75, roughness=0.28)
    m_top = make_pbr_mat("BarrelIron", (0.14, 0.14, 0.18, 1.0), metallic=0.82, roughness=0.35)
    objs = [
        add_cylinder("Drum", (0, 0, 0.56), 0.44, 1.06, m_red, verts=18, bevel_width=0.04),
        add_torus("Band1", (0, 0, 0.84), 0.44, 0.045, m_band),
        add_torus("Band2", (0, 0, 0.28), 0.44, 0.045, m_band),
        add_cylinder("Cap", (0, 0, 1.08), 0.40, 0.08, m_top, verts=18),
    ]
    export_glb(os.path.join(PROPS_DIR, "explosive_barrel.glb"), [join_static_parts("ExplosiveBarrel", objs)], has_animations=False)


def build_golden_loot_bug():
    reset_scene()
    m_gold = make_pbr_mat("LootGold", (1.0, 0.82, 0.16, 1.0), metallic=0.88, roughness=0.16, emission_rgba=(1.0, 0.78, 0.14, 1.0), emission_strength=0.95)
    m_wing = make_pbr_mat("LootWing", (0.85, 0.98, 1.0, 0.82), emission_rgba=(0.70, 0.95, 1.0, 1.0), emission_strength=1.4, alpha=0.82)
    m_dark = make_pbr_mat("BugDark", (0.18, 0.14, 0.06, 1.0), metallic=0.65, roughness=0.30)

    arm = create_armature(
        "GoldenLootBug",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.52), None),
            ("wing_l", (-0.24, 0.05, 0.48), (-0.68, 0.18, 0.62), "body"),
            ("wing_r", (0.24, 0.05, 0.48), (0.68, 0.18, 0.62), "body"),
        ],
    )
    parts = [
        (add_sphere("Shell", (0, 0, 0.34), (0.34, 0.46, 0.24), m_gold), "body"),
        (add_sphere("Head", (0, -0.44, 0.30), (0.19, 0.19, 0.16), m_dark, 14, 10), "body"),
        (add_beveled_box("WingL", (-0.48, 0.08, 0.50), (0.48, 0.28, 0.04), m_wing, rot=(0.2, 0, 0.32), bevel_width=0.01), "wing_l"),
        (add_beveled_box("WingR", (0.48, 0.08, 0.50), (0.48, 0.28, 0.04), m_wing, rot=(0.2, 0, -0.32), bevel_width=0.01), "wing_r"),
    ]
    for side in (-1.0, 1.0):
        for y in (-0.22, 0.0, 0.22):
            parts.append((add_capsule(f"Leg_{side}_{y}", (side * 0.36, y, 0.16), 0.045, 0.18, m_dark, rot=(0, side * 0.65, 0)), "body"))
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
    m_iron = make_pbr_mat("BombIron", (0.10, 0.10, 0.14, 1.0), metallic=0.84, roughness=0.28)
    m_spike = make_pbr_mat("BombGlow", (1.0, 0.24, 0.12, 1.0), emission_rgba=(1.0, 0.24, 0.12, 1.0), emission_strength=2.8)
    objs = [add_sphere("Core", (0, 0, 0.58), (0.54, 0.54, 0.54), m_iron, 18, 12)]
    for d in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]:
        p = (d[0] * 0.58, d[1] * 0.58, 0.58 + d[2] * 0.58)
        rot = (
            -math.pi * 0.5 if d[1] == 1 else (math.pi * 0.5 if d[1] == -1 else (math.pi if d[2] == -1 else 0)),
            math.pi * 0.5 if d[0] == 1 else (-math.pi * 0.5 if d[0] == -1 else 0),
            0,
        )
        objs.append(add_cone(f"Sp_{d}", p, 0.14, 0.02, 0.28, m_spike, rot=rot))
    export_glb(os.path.join(PROPS_DIR, "rolling_bomb.glb"), [join_static_parts("RollingBomb", objs)], has_animations=False)


def build_firewall_barricade():
    reset_scene()
    m_steel = make_pbr_mat("WallSteel", (0.20, 0.22, 0.28, 1.0), metallic=0.78, roughness=0.34)
    m_warn = make_pbr_mat("WallWarn", (1.0, 0.50, 0.08, 1.0), emission_rgba=(1.0, 0.45, 0.05, 1.0), emission_strength=1.1)
    objs = [
        add_beveled_box("Slab", (0, 0, 0.62), (2.4, 0.62, 1.18), m_steel, bevel_width=0.06),
        add_beveled_box("StripeTop", (0, -0.30, 0.92), (2.3, 0.08, 0.20), m_warn, bevel_width=0.02),
        add_beveled_box("StripeBot", (0, -0.30, 0.34), (2.3, 0.08, 0.20), m_warn, bevel_width=0.02),
        add_beveled_box("PillarL", (-1.18, 0, 0.72), (0.28, 0.72, 1.44), m_steel, bevel_width=0.05),
        add_beveled_box("PillarR", (1.18, 0, 0.72), (0.28, 0.72, 1.44), m_steel, bevel_width=0.05),
    ]
    export_glb(os.path.join(PROPS_DIR, "firewall_barricade.glb"), [join_static_parts("FirewallBarricade", objs)], has_animations=False)


# ---- Modular 3D Highway Segment + 5-Biome Scenic Vistas ----
def build_highway_segment():
    reset_scene()
    m_deck = make_pbr_mat("DeckMetal", (0.11, 0.15, 0.24, 1.0), metallic=0.68, roughness=0.38)
    m_rail = make_pbr_mat("RailSteel", (0.22, 0.28, 0.40, 1.0), metallic=0.84, roughness=0.26)
    m_neon = make_pbr_mat("RailNeon", (0.18, 0.86, 1.0, 1.0), emission_rgba=(0.18, 0.86, 1.0, 1.0), emission_strength=2.2)
    objs = [
        add_beveled_box("Road", (0, 0, -0.18), (14.4, 8.0, 0.32), m_deck, bevel_width=0.04),
        # Raised left & right cyber guardrails with glowing energy strips
        add_beveled_box("CurbL", (-7.35, 0, 0.38), (0.62, 8.0, 0.92), m_rail, bevel_width=0.07),
        add_beveled_box("CurbR", (7.35, 0, 0.38), (0.62, 8.0, 0.92), m_rail, bevel_width=0.07),
        add_beveled_box("NeonL", (-7.02, 0, 0.54), (0.12, 7.9, 0.16), m_neon, bevel_width=0.02),
        add_beveled_box("NeonR", (7.02, 0, 0.54), (0.12, 7.9, 0.16), m_neon, bevel_width=0.02),
        # Crossway recessed energy strip
        add_beveled_box("Chev1", (0, -2.0, 0.01), (13.6, 0.22, 0.03), m_neon, bevel_width=0.008),
    ]
    export_glb(os.path.join(WORLD_DIR, "highway_segment.glb"), [join_static_parts("HighwaySegment", objs)], has_animations=False)


def build_vista_valley_tower():
    reset_scene()
    m_glass = make_pbr_mat("ValleyGlass", (0.16, 0.42, 0.68, 1.0), metallic=0.62, roughness=0.18, coat=0.6)
    m_leaf = make_pbr_mat("ValleyPine", (0.12, 0.56, 0.26, 1.0), roughness=0.58)
    m_trim = make_pbr_mat("ValleyCyan", (0.28, 0.92, 1.0, 1.0), emission_rgba=(0.28, 0.92, 1.0, 1.0), emission_strength=1.8)
    objs = [
        add_beveled_box("TowerMain", (0, 0, 4.2), (2.8, 2.8, 8.4), m_glass, bevel_width=0.18),
        add_beveled_box("Crown", (0, 0, 8.6), (3.1, 3.1, 0.36), m_trim, bevel_width=0.05),
        add_cone("Pine1", (-2.2, 1.4, 2.4), 1.35, 0.05, 4.4, m_leaf, verts=10),
        add_cone("Pine2", (2.1, -1.2, 1.9), 1.10, 0.05, 3.5, m_leaf, verts=10),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_valley_tower.glb"), [join_static_parts("VistaValley", objs)], has_animations=False)


def build_vista_cloud_island():
    reset_scene()
    m_cloud = make_pbr_mat("CloudWhite", (0.92, 0.95, 1.0, 1.0), roughness=0.62)
    m_gold = make_pbr_mat("CloudGold", (1.0, 0.78, 0.26, 1.0), emission_rgba=(1.0, 0.78, 0.26, 1.0), emission_strength=1.6)
    m_rack = make_pbr_mat("ServerBlue", (0.20, 0.34, 0.56, 1.0), metallic=0.72, roughness=0.28)
    objs = [
        add_sphere("Puff1", (0, 0, 2.2), (2.8, 2.4, 1.2), m_cloud, 14, 10),
        add_sphere("Puff2", (-1.8, 0.8, 1.8), (1.7, 1.5, 0.95), m_cloud, 12, 8),
        add_beveled_box("Rack1", (0, 0, 4.9), (1.8, 1.6, 3.8), m_rack, bevel_width=0.10),
        add_torus("Halo", (0, 0, 7.2), 1.15, 0.14, m_gold),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_cloud_island.glb"), [join_static_parts("VistaCloud", objs)], has_animations=False)


def build_vista_foundry_gantry():
    reset_scene()
    m_steel = make_pbr_mat("FoundrySteel", (0.18, 0.16, 0.19, 1.0), metallic=0.84, roughness=0.32)
    m_lava = make_pbr_mat("FoundryLava", (1.0, 0.38, 0.06, 1.0), emission_rgba=(1.0, 0.38, 0.06, 1.0), emission_strength=2.8)
    objs = [
        add_beveled_box("Pillar", (0, 0, 4.8), (2.6, 2.2, 9.6), m_steel, bevel_width=0.12),
        add_cylinder("Pipe", (-1.6, 0, 4.2), 0.55, 8.2, m_steel),
        add_beveled_box("CoreStrip", (0, -1.12, 4.6), (0.65, 0.14, 7.4), m_lava, bevel_width=0.03),
        add_torus("Turbine", (0, 0, 8.4), 1.9, 0.24, m_lava, rot=(0, math.pi * 0.5, 0)),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_foundry_gantry.glb"), [join_static_parts("VistaFoundry", objs)], has_animations=False)


def build_vista_abyss_pylon():
    reset_scene()
    m_dark = make_pbr_mat("AbyssObs", (0.06, 0.12, 0.16, 1.0), metallic=0.72, roughness=0.22)
    m_teal = make_pbr_mat("AbyssTeal", (0.12, 0.96, 0.78, 1.0), emission_rgba=(0.12, 0.96, 0.78, 1.0), emission_strength=2.6)
    objs = [
        add_cone("Pylon", (0, 0, 4.6), 2.1, 0.35, 9.2, m_dark, verts=6),
        add_torus("Ring1", (0, 0, 3.2), 2.0, 0.14, m_teal),
        add_torus("Ring2", (0, 0, 6.2), 1.4, 0.12, m_teal),
        add_sphere("Orb", (0, 0, 9.8), (0.72, 0.72, 0.72), m_teal, 14, 10),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_abyss_pylon.glb"), [join_static_parts("VistaAbyss", objs)], has_animations=False)


def build_vista_citadel_spire():
    reset_scene()
    m_obs = make_pbr_mat("CitadelObs", (0.09, 0.06, 0.16, 1.0), metallic=0.76, roughness=0.22)
    m_mag = make_pbr_mat("CitadelMag", (0.94, 0.22, 0.96, 1.0), emission_rgba=(0.94, 0.22, 0.96, 1.0), emission_strength=2.8)
    objs = [
        add_beveled_box("Base", (0, 0, 2.2), (3.4, 3.4, 4.4), m_obs, bevel_width=0.16),
        add_cone("Spire", (0, 0, 7.8), 1.65, 0.08, 7.4, m_obs, verts=4),
        add_torus("Halo", (0, 0, 6.8), 2.2, 0.16, m_mag, rot=(0.35, 0, 0)),
        add_beveled_box("NeonEdge", (0, -1.72, 2.4), (0.35, 0.14, 4.2), m_mag, bevel_width=0.02),
    ]
    export_glb(os.path.join(WORLD_DIR, "vista_citadel_spire.glb"), [join_static_parts("VistaCitadel", objs)], has_animations=False)


if __name__ == "__main__":
    print("==> Generating 3D Hats, Arena Props & 5-Biome World Vista .glb models...")
    build_hat_sunglasses()
    build_hat_wizard()
    build_hat_viking()
    build_hat_jetpack()
    build_hat_crown()
    build_explosive_barrel()
    build_golden_loot_bug()
    build_rolling_bomb()
    build_firewall_barricade()
    build_highway_segment()
    build_vista_valley_tower()
    build_vista_cloud_island()
    build_vista_foundry_gantry()
    build_vista_abyss_pylon()
    build_vista_citadel_spire()
