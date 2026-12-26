"""Generate 6 high-detail sculpted, textured, rigged, animated Open-Source Hero .glb models.

Each hero faces -Y in Blender (-Z in glTF/Bevy, up the highway) and exports 4 named skeletal
animation clips: Idle, Run, Attack, Victory.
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
    add_gear,
    add_lathe,
    add_pose_action,
    add_sphere,
    add_torus,
    bind_parts_to_bones,
    create_armature,
    export_glb,
    make_pbr_mat,
    reset_scene,
)

OUT_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/heroes"))


def add_standard_hero_anims(arm, wing_mode=False):
    tau = math.tau

    def idle(_pb, t):
        s = math.sin(t * tau)
        c = math.cos(t * tau)
        arm_swing = 0.14 * s if not wing_mode else 0.24 * s
        return {
            "body": ((0, 0, 0.025 * s), (0.04 * c, 0, 0.03 * s), (1, 1 + 0.02 * s, 1)),
            "head": ((0, 0, 0), (0.03 * s, 0.06 * c, 0), None),
            "arm_l": ((0, 0, 0), (0.05 * s, 0, -arm_swing), None),
            "arm_r": ((0, 0, 0), (-0.05 * s, 0, arm_swing), None),
        }

    def run(_pb, t):
        s = math.sin(t * tau)
        c = math.cos(t * tau)
        bob = abs(s) * 0.10
        flap = 0.48 * s if wing_mode else 0.36 * s
        return {
            "body": ((0, 0, bob), (0.14, 0, 0.09 * c), None),
            "head": ((0, 0, 0), (-0.08 + 0.04 * abs(s), 0, -0.05 * c), None),
            "leg_l": ((0, -0.09 * s, 0.06 * max(0.0, s)), (0.58 * s, 0, 0), None),
            "leg_r": ((0, 0.09 * s, 0.06 * max(0.0, -s)), (-0.58 * s, 0, 0), None),
            "arm_l": ((0, 0, 0), (-0.42 * s, 0, -0.18 - flap * 0.55), None),
            "arm_r": ((0, 0, 0), (0.42 * s, 0, 0.18 + flap * 0.55), None),
        }

    def attack(_pb, t):
        p = math.sin(t * math.pi)
        return {
            "body": ((0, -0.16 * p, 0.12 * p), (0.28 * p, 0, 0), (1, 1 + 0.06 * p, 1)),
            "head": ((0, 0, 0), (-0.16 * p, 0, 0), None),
            "arm_l": ((0, 0, 0), (-0.85 * p, 0, -0.35 * p), None),
            "arm_r": ((0, -0.10 * p, 0), (-1.15 * p, 0, 0.18 * p), None),
            "leg_l": ((0, 0, 0), (-0.30 * p, 0, 0), None),
            "leg_r": ((0, 0, 0), (0.35 * p, 0, 0), None),
        }

    def victory(_pb, t):
        hop = abs(math.sin(t * tau)) * 0.34
        return {
            "body": ((0, 0, hop), (0, t * tau, 0), None),
            "arm_l": ((0, 0, 0), (-0.25, 0, -1.25 - 0.20 * math.sin(t * tau * 2)), None),
            "arm_r": ((0, 0, 0), (-0.25, 0, 1.25 + 0.20 * math.sin(t * tau * 2)), None),
            "leg_l": ((0, 0, 0), (0.28 * math.sin(t * tau), 0, 0), None),
            "leg_r": ((0, 0, 0), (-0.28 * math.sin(t * tau), 0, 0), None),
        }

    add_pose_action(arm, "Idle", 24, 25, idle)
    add_pose_action(arm, "Run", 24, 17, run)
    add_pose_action(arm, "Attack", 24, 13, attack)
    add_pose_action(arm, "Victory", 24, 25, victory)


def build_cute_tux():
    reset_scene()
    m_black = make_pbr_mat(
        "TuxBlack", (0.045, 0.055, 0.09, 1.0), metallic=0.06, roughness=0.34, coat=0.35,
        surface="organic_feather", normal_strength=0.45, uv_scale=2.2,
    )
    m_belly = make_pbr_mat(
        "TuxBelly", (0.95, 0.96, 0.99, 1.0), roughness=0.52,
        surface="organic_feather", normal_strength=0.32, uv_scale=2.4,
    )
    m_orange = make_pbr_mat("TuxOrange", (1.0, 0.48, 0.05, 1.0), roughness=0.34, coat=0.30)
    m_cheek = make_pbr_mat("TuxCheek", (1.0, 0.46, 0.56, 1.0), roughness=0.55)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.12, coat=0.7)
    m_iris = make_pbr_mat("TuxIris", (0.12, 0.58, 0.96, 1.0), roughness=0.10, coat=0.85)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.025, 0.04, 1.0), roughness=0.06, coat=0.95)
    m_scarf = make_pbr_mat(
        "TuxScarf", (0.10, 0.84, 1.0, 1.0), roughness=0.42,
        emission_rgba=(0.10, 0.84, 1.0, 1.0), emission_strength=0.48,
    )
    m_belt = make_pbr_mat(
        "TuxBelt", (0.16, 0.19, 0.26, 1.0), metallic=0.68, roughness=0.32,
        surface="armor_panel", normal_strength=0.5, uv_scale=2.4,
    )
    m_gold = make_pbr_mat(
        "TuxBadgeGold", (1.0, 0.82, 0.20, 1.0), metallic=0.90, roughness=0.20,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.0,
    )
    m_metal = make_pbr_mat(
        "BlasterMetal", (0.26, 0.32, 0.44, 1.0), metallic=0.85, roughness=0.26,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.5,
    )
    m_glow = make_pbr_mat(
        "BlasterGlow", (0.24, 0.96, 1.0, 1.0),
        emission_rgba=(0.24, 0.96, 1.0, 1.0), emission_strength=2.9,
    )

    arm = create_armature(
        "CuteTux",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.15), "body"),
            ("arm_l", (-0.34, 0, 0.62), (-0.58, 0, 0.34), "body"),
            ("arm_r", (0.34, 0, 0.62), (0.58, 0, 0.34), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.10, 0.04), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.10, 0.04), "body"),
        ],
    )

    # Lathe-sculpted plump penguin pear torso
    torso_profile = [
        (0.08, 0.08), (0.26, 0.13), (0.37, 0.24), (0.41, 0.38),
        (0.39, 0.54), (0.32, 0.68), (0.23, 0.78), (0.12, 0.82),
    ]
    # Contoured belly shield
    belly_profile = [
        (0.06, 0.13), (0.22, 0.19), (0.30, 0.32), (0.31, 0.46),
        (0.26, 0.60), (0.17, 0.70), (0.07, 0.73),
    ]
    # Sculpted flipper outline
    flipper_outline = [
        (0.0, 0.16), (0.09, 0.11), (0.12, -0.02), (0.09, -0.18),
        (0.02, -0.26), (-0.06, -0.18), (-0.09, -0.02), (-0.07, 0.12),
    ]
    # 3-toed webbed foot outline
    foot_outline = [
        (-0.08, 0.08), (0.08, 0.08), (0.13, -0.06), (0.11, -0.16),
        (0.05, -0.13), (0.0, -0.19), (-0.05, -0.13), (-0.11, -0.16), (-0.13, -0.06),
    ]

    parts = [
        (add_lathe("TuxTorso", (0, 0.02, 0.0), torso_profile, m_black, verts=22, scale=(1.0, 0.94, 1.0)), "body"),
        (add_lathe("TuxBelly", (0, -0.13, 0.0), belly_profile, m_belly, verts=20, scale=(0.98, 0.82, 1.0)), "body"),
        # Shoulder plumage ridge + feathered tail tuft
        (add_cone("TuxTail", (0, 0.37, 0.27), 0.14, 0.03, 0.24, m_black, verts=12, rot=(-1.12, 0, 0)), "body"),
        (add_cone("TuxTailSubL", (-0.07, 0.34, 0.24), 0.08, 0.02, 0.18, m_black, verts=10, rot=(-1.18, -0.25, 0)), "body"),
        (add_cone("TuxTailSubR", (0.07, 0.34, 0.24), 0.08, 0.02, 0.18, m_black, verts=10, rot=(-1.18, 0.25, 0)), "body"),
        # Tactical kernel utility belt + gold buckle + glowing badge
        (add_torus("UtilityBelt", (0, 0.0, 0.33), 0.365, 0.042, m_belt, major_seg=26, minor_seg=10, scale=(1.03, 0.95, 1.0)), "body"),
        (add_beveled_box("BeltBuckle", (0, -0.35, 0.33), (0.14, 0.06, 0.10), m_gold, bevel_width=0.014), "body"),
        (add_cylinder("KernelBadge", (-0.16, -0.31, 0.57), 0.055, 0.03, m_gold, verts=12, rot=(math.pi * 0.5 - 0.25, 0, -0.3)), "body"),
        (add_sphere("BadgeCore", (-0.165, -0.328, 0.573), (0.028, 0.016, 0.028), m_glow, 10, 8), "body"),
        # Flowing curved-tube cyber-scarf + knot + twin fluttering tails
        (add_torus("ScarfCollar", (0, 0.0, 0.74), 0.275, 0.068, m_scarf, major_seg=24, minor_seg=12), "body"),
        (add_sphere("ScarfKnot", (0.14, 0.18, 0.70), (0.085, 0.075, 0.07), m_scarf, 12, 8), "body"),
        (add_curved_tube(
            "ScarfTail1",
            [(0.14, 0.20, 0.69), (0.20, 0.32, 0.60), (0.28, 0.44, 0.52), (0.34, 0.54, 0.50)],
            [0.055, 0.062, 0.052, 0.028], m_scarf, verts=10,
        ), "body"),
        (add_curved_tube(
            "ScarfTail2",
            [(0.12, 0.21, 0.67), (0.10, 0.33, 0.54), (0.14, 0.44, 0.42), (0.12, 0.52, 0.36)],
            [0.048, 0.052, 0.042, 0.024], m_scarf, verts=10,
        ), "body"),
        # Expressive head + brow ridge + rosy cheeks + layered eyes + curved beak
        (add_sphere("TuxHead", (0, -0.02, 0.96), (0.315, 0.295, 0.285), m_black, 24, 16), "head"),
        (add_sphere("TuxFace", (0, -0.15, 0.93), (0.235, 0.185, 0.205), m_belly, 20, 14), "head"),
        (add_sphere("HeadTuft", (0, 0.02, 1.24), (0.07, 0.10, 0.06), m_black, 10, 8, rot=(-0.4, 0, 0)), "head"),
        (add_sphere("CheekL", (-0.175, -0.235, 0.90), (0.052, 0.028, 0.036), m_cheek, 10, 8), "head"),
        (add_sphere("CheekR", (0.175, -0.235, 0.90), (0.052, 0.028, 0.036), m_cheek, 10, 8), "head"),
        # Sculpted upper & lower beak halves + nostril ridges
        (add_sphere("BeakTop", (0, -0.35, 0.895), (0.125, 0.15, 0.062), m_orange, 16, 12, rot=(0.08, 0, 0)), "head"),
        (add_sphere("BeakBot", (0, -0.315, 0.848), (0.098, 0.115, 0.044), m_orange, 14, 10), "head"),
        (add_sphere("NostrilL", (-0.035, -0.415, 0.922), (0.015, 0.015, 0.012), m_black, 8, 6), "head"),
        (add_sphere("NostrilR", (0.035, -0.415, 0.922), (0.015, 0.015, 0.012), m_black, 8, 6), "head"),
        # Layered eyes (sclera + blue iris + dark pupil + specular catchlight + heroic brows)
        (add_sphere("EyeL", (-0.11, -0.24, 1.005), (0.076, 0.058, 0.088), m_eye, 16, 12), "head"),
        (add_sphere("EyeR", (0.11, -0.24, 1.005), (0.076, 0.058, 0.088), m_eye, 16, 12), "head"),
        (add_sphere("IrisL", (-0.11, -0.278, 1.005), (0.052, 0.032, 0.064), m_iris, 12, 8), "head"),
        (add_sphere("IrisR", (0.11, -0.278, 1.005), (0.052, 0.032, 0.064), m_iris, 12, 8), "head"),
        (add_sphere("PupilL", (-0.11, -0.292, 1.005), (0.036, 0.024, 0.046), m_pupil, 10, 8), "head"),
        (add_sphere("PupilR", (0.11, -0.292, 1.005), (0.036, 0.024, 0.046), m_pupil, 10, 8), "head"),
        (add_sphere("EyeShineL", (-0.090, -0.312, 1.032), (0.016, 0.012, 0.018), m_eye, 8, 6), "head"),
        (add_sphere("EyeShineR", (0.130, -0.312, 1.032), (0.016, 0.012, 0.018), m_eye, 8, 6), "head"),
        (add_beveled_box("BrowL", (-0.115, -0.275, 1.095), (0.11, 0.036, 0.028), m_black, rot=(0, -0.22, 0), bevel_width=0.008), "head"),
        (add_beveled_box("BrowR", (0.115, -0.275, 1.095), (0.11, 0.036, 0.028), m_black, rot=(0, 0.22, 0), bevel_width=0.008), "head"),
        # Contoured flippers
        (add_extruded_plate("FlipperL", (-0.43, 0.0, 0.45), flipper_outline, 0.09, m_black, rot=(1.35, -0.95, 0.18), bevel_width=0.028), "arm_l"),
        (add_extruded_plate("FlipperR", (0.43, 0.0, 0.45), flipper_outline, 0.09, m_black, rot=(1.35, 0.95, -0.18), bevel_width=0.028), "arm_r"),
        # Detailed multi-part cyber-blaster on right flipper
        (add_beveled_box("BlasterBody", (0.50, -0.21, 0.43), (0.125, 0.34, 0.145), m_metal, bevel_width=0.022), "arm_r"),
        (add_beveled_box("BlasterGrip", (0.50, -0.10, 0.32), (0.075, 0.09, 0.14), m_belt, rot=(0.25, 0, 0), bevel_width=0.014), "arm_r"),
        (add_beveled_box("BlasterSight", (0.50, -0.21, 0.53), (0.075, 0.11, 0.055), m_gold, bevel_width=0.01), "arm_r"),
        (add_cylinder("BlasterCell", (0.50, -0.20, 0.43), 0.068, 0.15, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "arm_r"),
        (add_cylinder("BlasterBarrel", (0.50, -0.43, 0.435), 0.048, 0.16, m_metal, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_torus("BlasterMuzzle", (0.50, -0.50, 0.435), 0.052, 0.016, m_glow, major_seg=14, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        # 3-toed webbed orange feet
        (add_extruded_plate("FootL", (-0.17, -0.10, 0.055), foot_outline, 0.075, m_orange, bevel_width=0.022), "leg_l"),
        (add_extruded_plate("FootR", (0.17, -0.10, 0.055), foot_outline, 0.075, m_orange, bevel_width=0.022), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "cute_tux.glb"), [arm, mesh])


def build_ferris():
    reset_scene()
    m_shell = make_pbr_mat(
        "FerrisOrange", (0.98, 0.34, 0.06, 1.0), metallic=0.14, roughness=0.28, coat=0.60,
        surface="chitin_scale", normal_strength=0.60, uv_scale=2.2,
    )
    m_dark = make_pbr_mat(
        "FerrisDark", (0.58, 0.14, 0.03, 1.0), roughness=0.38,
        surface="chitin_scale", normal_strength=0.50, uv_scale=2.4,
    )
    m_gear = make_pbr_mat(
        "FerrisGearMetal", (0.36, 0.28, 0.22, 1.0), metallic=0.86, roughness=0.28,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_eye = make_pbr_mat("EyePupil", (0.03, 0.03, 0.04, 1.0), roughness=0.06, coat=0.95)
    m_white = make_pbr_mat("EyeWhite", (1, 1, 1, 1), roughness=0.10, emission_rgba=(1, 1, 1, 1), emission_strength=0.25)

    arm = create_armature(
        "Ferris",
        [
            ("body", (0, 0, 0.22), (0, 0, 0.62), None),
            ("head", (0, -0.12, 0.52), (0, -0.12, 0.78), "body"),
            ("arm_l", (-0.42, -0.05, 0.42), (-0.68, -0.36, 0.48), "body"),
            ("arm_r", (0.42, -0.05, 0.42), (0.68, -0.36, 0.48), "body"),
            ("leg_l", (-0.34, 0.05, 0.22), (-0.58, 0.05, 0.02), "body"),
            ("leg_r", (0.34, 0.05, 0.22), (0.58, 0.05, 0.02), "body"),
        ],
    )

    carapace_profile = [
        (0.18, 0.17), (0.42, 0.24), (0.50, 0.36), (0.47, 0.49), (0.34, 0.60), (0.14, 0.65),
    ]
    parts = [
        (add_lathe("Carapace", (0, 0.04, 0.0), carapace_profile, m_shell, verts=22, scale=(1.04, 0.78, 1.0)), "body"),
        # Layered back armor plate + recessed Rust-gear emblem
        (add_torus("ShellRim", (0, 0.04, 0.36), 0.44, 0.045, m_dark, major_seg=24, minor_seg=10, scale=(1.08, 0.80, 0.85)), "body"),
        (add_gear("BackGear", (0, 0.06, 0.65), 0.22, 0.09, 10, 0.055, m_gear, bevel_width=0.01), "body"),
        # Dorsal spines along shell
        (add_cone("Spk1", (-0.28, 0.26, 0.50), 0.085, 0.018, 0.22, m_dark, rot=(0.68, -0.46, 0)), "body"),
        (add_cone("Spk2", (0.28, 0.26, 0.50), 0.085, 0.018, 0.22, m_dark, rot=(0.68, 0.46, 0)), "body"),
        (add_cone("Spk3", (-0.12, 0.33, 0.48), 0.065, 0.015, 0.18, m_dark, rot=(0.82, -0.20, 0)), "body"),
        (add_cone("Spk4", (0.12, 0.33, 0.48), 0.065, 0.015, 0.18, m_dark, rot=(0.82, 0.20, 0)), "body"),
        # Cheeky smile ridge + curved whiskers/antennae + eyestalk sockets
        (add_curved_tube("Smile", [(-0.14, -0.34, 0.36), (-0.06, -0.37, 0.33), (0.06, -0.37, 0.33), (0.14, -0.34, 0.36)], [0.025, 0.028, 0.028, 0.025], m_dark, verts=8), "head"),
        (add_curved_tube("WhiskerL", [(-0.22, -0.27, 0.48), (-0.34, -0.38, 0.58), (-0.42, -0.44, 0.72)], [0.020, 0.014, 0.006], m_dark, verts=8), "head"),
        (add_curved_tube("WhiskerR", [(0.22, -0.27, 0.48), (0.34, -0.38, 0.58), (0.42, -0.44, 0.72)], [0.020, 0.014, 0.006], m_dark, verts=8), "head"),
        (add_torus("SocketL", (-0.17, -0.16, 0.58), 0.065, 0.022, m_dark, major_seg=14, minor_seg=8), "head"),
        (add_torus("SocketR", (0.17, -0.16, 0.58), 0.065, 0.022, m_dark, major_seg=14, minor_seg=8), "head"),
        (add_cylinder("StalkL", (-0.17, -0.16, 0.65), 0.046, 0.16, m_shell), "head"),
        (add_cylinder("StalkR", (0.17, -0.16, 0.65), 0.046, 0.16, m_shell), "head"),
        (add_sphere("EyeL", (-0.17, -0.19, 0.75), (0.098, 0.084, 0.098), m_eye, 16, 12), "head"),
        (add_sphere("EyeR", (0.17, -0.19, 0.75), (0.098, 0.084, 0.098), m_eye, 16, 12), "head"),
        (add_sphere("ShineL", (-0.142, -0.258, 0.78), (0.026, 0.016, 0.026), m_white, 8, 6), "head"),
        (add_sphere("ShineR", (0.198, -0.258, 0.78), (0.026, 0.016, 0.026), m_white, 8, 6), "head"),
        # Hinged two-part serrated snapping claws + wrist joints
        (add_sphere("WristL", (-0.46, -0.14, 0.40), (0.085, 0.085, 0.085), m_dark, 12, 8), "arm_l"),
        (add_sphere("ClawL", (-0.56, -0.30, 0.44), (0.165, 0.21, 0.13), m_shell, 16, 12, rot=(0, 0, -0.28)), "arm_l"),
        (add_curved_tube("PincerLUp", [(-0.56, -0.44, 0.49), (-0.52, -0.58, 0.54), (-0.44, -0.66, 0.50)], [0.068, 0.052, 0.016], m_shell, verts=10), "arm_l"),
        (add_curved_tube("PincerLLo", [(-0.55, -0.44, 0.39), (-0.50, -0.56, 0.36), (-0.45, -0.62, 0.40)], [0.056, 0.042, 0.014], m_dark, verts=10), "arm_l"),
        (add_sphere("WristR", (0.46, -0.14, 0.40), (0.085, 0.085, 0.085), m_dark, 12, 8), "arm_r"),
        (add_sphere("ClawR", (0.56, -0.30, 0.44), (0.165, 0.21, 0.13), m_shell, 16, 12, rot=(0, 0, 0.28)), "arm_r"),
        (add_curved_tube("PincerRUp", [(0.56, -0.44, 0.49), (0.52, -0.58, 0.54), (0.44, -0.66, 0.50)], [0.068, 0.052, 0.016], m_shell, verts=10), "arm_r"),
        (add_curved_tube("PincerRLo", [(0.55, -0.44, 0.39), (0.50, -0.56, 0.36), (0.45, -0.62, 0.40)], [0.056, 0.042, 0.014], m_dark, verts=10), "arm_r"),
    ]
    # 3 jointed 2-segment crab legs per side
    for i, y_off in enumerate((-0.14, 0.04, 0.22)):
        for side, bname in ((-1.0, "leg_l"), (1.0, "leg_r")):
            pts = [
                (side * 0.36, y_off, 0.26),
                (side * 0.54, y_off * 1.15, 0.31),
                (side * 0.64, y_off * 1.25, 0.04),
            ]
            parts.append((add_curved_tube(f"Leg_{bname}_{i}", pts, [0.052, 0.046, 0.022], m_dark, verts=8), bname))
            parts.append((add_sphere(f"Knee_{bname}_{i}", pts[1], (0.052, 0.052, 0.052), m_shell, 8, 6), bname))

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "ferris.glb"), [arm, mesh])


def build_konqi():
    reset_scene()
    m_green = make_pbr_mat(
        "KonqiGreen", (0.14, 0.78, 0.32, 1.0), roughness=0.34, coat=0.35,
        surface="chitin_scale", normal_strength=0.55, uv_scale=2.4,
    )
    m_belly = make_pbr_mat(
        "KonqiBelly", (0.95, 0.88, 0.56, 1.0), roughness=0.46,
        surface="armor_panel", normal_strength=0.35, uv_scale=2.6,
    )
    m_horn = make_pbr_mat(
        "KonqiHorn", (0.98, 0.78, 0.20, 1.0), roughness=0.30, metallic=0.18,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )
    m_wing = make_pbr_mat(
        "KonqiWing", (0.09, 0.54, 0.26, 1.0), roughness=0.42,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.0,
    )
    m_visor = make_pbr_mat(
        "TechVisor", (0.16, 0.90, 1.0, 1.0),
        emission_rgba=(0.16, 0.90, 1.0, 1.0), emission_strength=2.5,
    )
    m_metal = make_pbr_mat(
        "KonqiMetal", (0.20, 0.24, 0.32, 1.0), metallic=0.84, roughness=0.28,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )

    arm = create_armature(
        "Konqi",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.15), "body"),
            ("arm_l", (-0.30, 0.16, 0.62), (-0.78, 0.34, 0.82), "body"),
            ("arm_r", (0.30, 0.16, 0.62), (0.78, 0.34, 0.82), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.06, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.06, 0.03), "body"),
        ],
    )

    torso_profile = [
        (0.10, 0.10), (0.27, 0.18), (0.35, 0.36), (0.33, 0.56), (0.25, 0.72), (0.16, 0.80),
    ]
    wing_outline = [
        (0.0, 0.18), (0.24, 0.26), (0.58, 0.18), (0.48, -0.02),
        (0.56, -0.22), (0.32, -0.14), (0.18, -0.26), (0.04, -0.12),
    ]
    parts = [
        (add_lathe("Torso", (0, 0.02, 0.0), torso_profile, m_green, verts=20, scale=(1.0, 0.92, 1.0)), "body"),
        # Segmented golden belly plates
        (add_beveled_box("BellyPlate1", (0, -0.24, 0.26), (0.32, 0.12, 0.10), m_belly, bevel_width=0.025), "body"),
        (add_beveled_box("BellyPlate2", (0, -0.28, 0.38), (0.38, 0.12, 0.11), m_belly, bevel_width=0.025), "body"),
        (add_beveled_box("BellyPlate3", (0, -0.27, 0.50), (0.36, 0.12, 0.11), m_belly, bevel_width=0.025), "body"),
        (add_beveled_box("BellyPlate4", (0, -0.23, 0.62), (0.28, 0.10, 0.09), m_belly, bevel_width=0.022), "body"),
        # Curved tapering dragon tail with spade tip + dorsal spikes
        (add_curved_tube(
            "Tail",
            [(0, 0.26, 0.28), (0, 0.48, 0.22), (0, 0.68, 0.28), (0, 0.84, 0.40)],
            [0.16, 0.11, 0.068, 0.026], m_green, verts=12,
        ), "body"),
        (add_cone("TailSpade", (0, 0.89, 0.45), 0.10, 0.015, 0.22, m_horn, verts=6, rot=(-0.85, 0, 0)), "body"),
        (add_cone("BackSpike1", (0, 0.30, 0.64), 0.06, 0.012, 0.18, m_horn, rot=(0.9, 0, 0)), "body"),
        (add_cone("BackSpike2", (0, 0.35, 0.46), 0.055, 0.012, 0.16, m_horn, rot=(1.05, 0, 0)), "body"),
        # Expressive dragon head + snout + nostrils + fang grin + curved horns + cyber-visor
        (add_sphere("Head", (0, -0.04, 0.94), (0.30, 0.31, 0.27), m_green, 20, 14), "head"),
        (add_sphere("Snout", (0, -0.29, 0.88), (0.20, 0.24, 0.14), m_green, 16, 12), "head"),
        (add_sphere("NostL", (-0.075, -0.46, 0.93), (0.028, 0.025, 0.022), m_metal, 8, 6), "head"),
        (add_sphere("NostR", (0.075, -0.46, 0.93), (0.028, 0.025, 0.022), m_metal, 8, 6), "head"),
        (add_cone("FangL", (-0.11, -0.43, 0.81), 0.025, 0.005, 0.08, m_belly, rot=(math.pi, 0, 0)), "head"),
        (add_cone("FangR", (0.11, -0.43, 0.81), 0.025, 0.005, 0.08, m_belly, rot=(math.pi, 0, 0)), "head"),
        (add_beveled_box("VisorFrame", (0, -0.20, 0.99), (0.48, 0.16, 0.115), m_metal, bevel_width=0.022), "head"),
        (add_beveled_box("Visor", (0, -0.24, 0.99), (0.42, 0.10, 0.075), m_visor, bevel_width=0.015), "head"),
        (add_cylinder("EarPodL", (-0.28, -0.08, 0.99), 0.075, 0.07, m_metal, verts=12, rot=(0, math.pi * 0.5, 0)), "head"),
        (add_cylinder("EarPodR", (0.28, -0.08, 0.99), 0.075, 0.07, m_metal, verts=12, rot=(0, math.pi * 0.5, 0)), "head"),
        (add_curved_tube(
            "HornL",
            [(-0.14, 0.0, 1.12), (-0.22, 0.10, 1.24), (-0.28, 0.24, 1.32)],
            [0.068, 0.048, 0.014], m_horn, verts=10,
        ), "head"),
        (add_curved_tube(
            "HornR",
            [(0.14, 0.0, 1.12), (0.22, 0.10, 1.24), (0.28, 0.24, 1.32)],
            [0.068, 0.048, 0.014], m_horn, verts=10,
        ), "head"),
        # Real scalloped dragon wings with curved leading-edge spars + thumb claws
        (add_curved_tube(
            "WingSparL",
            [(-0.22, 0.16, 0.62), (-0.48, 0.26, 0.84), (-0.86, 0.36, 0.78)],
            [0.055, 0.044, 0.020], m_green, verts=8,
        ), "arm_l"),
        (add_cone("WingClawL", (-0.48, 0.24, 0.91), 0.036, 0.008, 0.14, m_horn, rot=(-0.4, -0.3, 0)), "arm_l"),
        (add_extruded_plate("WingMemL", (-0.26, 0.26, 0.64), wing_outline, 0.045, m_wing, rot=(1.25, 0.0, math.pi - 0.18), bevel_width=0.015), "arm_l"),
        (add_curved_tube(
            "WingSparR",
            [(0.22, 0.16, 0.62), (0.48, 0.26, 0.84), (0.86, 0.36, 0.78)],
            [0.055, 0.044, 0.020], m_green, verts=8,
        ), "arm_r"),
        (add_cone("WingClawR", (0.48, 0.24, 0.91), 0.036, 0.008, 0.14, m_horn, rot=(-0.4, 0.3, 0)), "arm_r"),
        (add_extruded_plate("WingMemR", (0.26, 0.26, 0.64), wing_outline, 0.045, m_wing, rot=(1.25, 0.0, 0.18), bevel_width=0.015), "arm_r"),
        # 3-toed clawed dragon feet
        (add_capsule("FootL", (-0.18, -0.06, 0.08), 0.095, 0.15, m_green, rot=(1.57, 0, 0)), "leg_l"),
        (add_cone("ClawL1", (-0.24, -0.21, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, -0.15)), "leg_l"),
        (add_cone("ClawL2", (-0.18, -0.22, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, 0.0)), "leg_l"),
        (add_cone("ClawL3", (-0.12, -0.21, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, 0.15)), "leg_l"),
        (add_capsule("FootR", (0.18, -0.06, 0.08), 0.095, 0.15, m_green, rot=(1.57, 0, 0)), "leg_r"),
        (add_cone("ClawR1", (0.12, -0.21, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, -0.15)), "leg_r"),
        (add_cone("ClawR2", (0.18, -0.22, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, 0.0)), "leg_r"),
        (add_cone("ClawR3", (0.24, -0.21, 0.05), 0.028, 0.006, 0.09, m_horn, rot=(-1.55, 0, 0.15)), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=True)
    export_glb(os.path.join(OUT_DIR, "konqi.glb"), [arm, mesh])


def build_gopher():
    reset_scene()
    m_cyan = make_pbr_mat(
        "GopherCyan", (0.08, 0.72, 0.90, 1.0), roughness=0.38, coat=0.25,
        surface="organic_feather", normal_strength=0.40, uv_scale=2.4,
    )
    m_tan = make_pbr_mat("GopherTan", (0.94, 0.80, 0.62, 1.0), roughness=0.52)
    m_pink = make_pbr_mat("GopherPink", (0.96, 0.56, 0.66, 1.0), roughness=0.55)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.12, coat=0.7)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.03, 0.05, 1.0), roughness=0.06, coat=0.95)
    m_metal = make_pbr_mat(
        "PackMetal", (0.28, 0.34, 0.45, 1.0), metallic=0.86, roughness=0.26,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.5,
    )
    m_strap = make_pbr_mat(
        "HarnessDark", (0.14, 0.16, 0.22, 1.0), metallic=0.30, roughness=0.50,
        surface="armor_panel", normal_strength=0.4, uv_scale=2.5,
    )
    m_glow = make_pbr_mat(
        "JetGlow", (0.20, 0.96, 1.0, 1.0),
        emission_rgba=(0.20, 0.96, 1.0, 1.0), emission_strength=2.8,
    )

    arm = create_armature(
        "Gopher",
        [
            ("body", (0, 0, 0.16), (0, 0, 0.74), None),
            ("head", (0, 0, 0.74), (0, 0, 1.12), "body"),
            ("arm_l", (-0.34, 0, 0.56), (-0.54, -0.15, 0.42), "body"),
            ("arm_r", (0.34, 0, 0.56), (0.54, -0.15, 0.42), "body"),
            ("leg_l", (-0.17, 0, 0.16), (-0.17, -0.05, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.16), (0.17, -0.05, 0.03), "body"),
        ],
    )
    body_profile = [
        (0.12, 0.10), (0.30, 0.18), (0.35, 0.36), (0.35, 0.68), (0.32, 0.92), (0.24, 1.06), (0.12, 1.11),
    ]
    parts = [
        (add_lathe("Body", (0, 0.0, 0.0), body_profile, m_cyan, verts=22), "body"),
        # Tactical harness straps + belt
        (add_torus("Belt", (0, 0.0, 0.42), 0.355, 0.038, m_strap, major_seg=24, minor_seg=8), "body"),
        (add_beveled_box("StrapL", (-0.16, -0.22, 0.64), (0.07, 0.24, 0.42), m_strap, rot=(0.2, 0, 0.12), bevel_width=0.014), "body"),
        (add_beveled_box("StrapR", (0.16, -0.22, 0.64), (0.07, 0.24, 0.42), m_strap, rot=(0.2, 0, -0.12), bevel_width=0.014), "body"),
        # Rounded ears with inner pink cups
        (add_sphere("EarL", (-0.29, 0.02, 1.02), (0.105, 0.08, 0.105), m_cyan, 14, 10), "head"),
        (add_sphere("EarInL", (-0.29, -0.03, 1.02), (0.062, 0.04, 0.065), m_pink, 10, 8), "head"),
        (add_sphere("EarR", (0.29, 0.02, 1.02), (0.105, 0.08, 0.105), m_cyan, 14, 10), "head"),
        (add_sphere("EarInR", (0.29, -0.03, 1.02), (0.062, 0.04, 0.065), m_pink, 10, 8), "head"),
        # Big expressive googly eyes with dark rim rings + puffy cheeks + split buck teeth
        (add_torus("EyeRimL", (-0.14, -0.26, 0.88), 0.118, 0.018, m_metal, major_seg=18, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "head"),
        (add_torus("EyeRimR", (0.14, -0.26, 0.88), 0.118, 0.018, m_metal, major_seg=18, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "head"),
        (add_sphere("EyeL", (-0.14, -0.27, 0.88), (0.115, 0.08, 0.115), m_eye, 16, 12), "head"),
        (add_sphere("EyeR", (0.14, -0.27, 0.88), (0.115, 0.08, 0.115), m_eye, 16, 12), "head"),
        (add_sphere("PupL", (-0.12, -0.34, 0.88), (0.048, 0.03, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.12, -0.34, 0.88), (0.048, 0.03, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("CheekL", (-0.10, -0.33, 0.72), (0.095, 0.075, 0.070), m_tan, 12, 8), "head"),
        (add_sphere("CheekR", (0.10, -0.33, 0.72), (0.095, 0.075, 0.070), m_tan, 12, 8), "head"),
        (add_sphere("Nose", (0, -0.37, 0.76), (0.082, 0.068, 0.056), m_pupil, 12, 8), "head"),
        (add_beveled_box("ToothL", (-0.042, -0.345, 0.65), (0.068, 0.048, 0.11), m_eye, bevel_width=0.012), "head"),
        (add_beveled_box("ToothR", (0.042, -0.345, 0.65), (0.068, 0.048, 0.11), m_eye, bevel_width=0.012), "head"),
        # Detailed twin-tank thruster jetpack + cross-manifold + fins + bells
        (add_cylinder("PackL", (-0.15, 0.36, 0.58), 0.10, 0.42, m_metal, verts=16, bevel_width=0.015), "body"),
        (add_cylinder("PackR", (0.15, 0.36, 0.58), 0.10, 0.42, m_metal, verts=16, bevel_width=0.015), "body"),
        (add_torus("PackBandL", (-0.15, 0.36, 0.64), 0.104, 0.018, m_strap, major_seg=16, minor_seg=8), "body"),
        (add_torus("PackBandR", (0.15, 0.36, 0.64), 0.104, 0.018, m_strap, major_seg=16, minor_seg=8), "body"),
        (add_cylinder("Manifold", (0, 0.36, 0.64), 0.045, 0.24, m_strap, rot=(0, math.pi * 0.5, 0)), "body"),
        (add_beveled_box("PackFinL", (-0.28, 0.38, 0.58), (0.12, 0.18, 0.28), m_strap, rot=(0, 0, -0.25), bevel_width=0.012), "body"),
        (add_beveled_box("PackFinR", (0.28, 0.38, 0.58), (0.12, 0.18, 0.28), m_strap, rot=(0, 0, 0.25), bevel_width=0.012), "body"),
        (add_cone("NozzleL", (-0.15, 0.36, 0.32), 0.095, 0.055, 0.12, m_strap, verts=14, rot=(0, 0, 0)), "body"),
        (add_cone("NozzleR", (0.15, 0.36, 0.32), 0.095, 0.055, 0.12, m_strap, verts=14, rot=(0, 0, 0)), "body"),
        (add_cone("ThrusterL", (-0.15, 0.36, 0.22), 0.072, 0.01, 0.19, m_glow, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ThrusterR", (0.15, 0.36, 0.22), 0.072, 0.01, 0.19, m_glow, rot=(math.pi, 0, 0)), "body"),
        # Dual detailed pulse blasters
        (add_capsule("ArmL", (-0.42, -0.06, 0.48), 0.07, 0.22, m_tan, rot=(0.45, 0.4, 0)), "arm_l"),
        (add_beveled_box("GunL", (-0.48, -0.22, 0.45), (0.11, 0.26, 0.11), m_metal, bevel_width=0.018), "arm_l"),
        (add_torus("MuzL", (-0.48, -0.36, 0.45), 0.045, 0.014, m_glow, major_seg=12, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.06, 0.48), 0.07, 0.22, m_tan, rot=(0.45, -0.4, 0)), "arm_r"),
        (add_beveled_box("GunR", (0.48, -0.22, 0.45), (0.11, 0.26, 0.11), m_metal, bevel_width=0.018), "arm_r"),
        (add_torus("MuzR", (0.48, -0.36, 0.45), 0.045, 0.014, m_glow, major_seg=12, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.105, 0.165, 0.07), m_tan, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.105, 0.165, 0.07), m_tan, 12, 8), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "gopher.glb"), [arm, mesh])


def build_wilber():
    reset_scene()
    m_fur = make_pbr_mat(
        "WilberFur", (0.36, 0.26, 0.19, 1.0), roughness=0.56,
        surface="organic_feather", normal_strength=0.50, uv_scale=2.4,
    )
    m_gold = make_pbr_mat(
        "WilberGold", (0.98, 0.72, 0.18, 1.0), roughness=0.34, coat=0.3,
        surface="organic_feather", normal_strength=0.35, uv_scale=2.4,
    )
    m_beret = make_pbr_mat("WilberBeret", (0.68, 0.14, 0.24, 1.0), roughness=0.62)
    m_brass = make_pbr_mat(
        "BrushBrass", (0.92, 0.74, 0.26, 1.0), metallic=0.88, roughness=0.22,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.12, coat=0.7)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.02, 0.03, 1.0), roughness=0.06, coat=0.95)
    m_paint = make_pbr_mat(
        "PaintGlow", (1.0, 0.28, 0.68, 1.0),
        emission_rgba=(1.0, 0.28, 0.68, 1.0), emission_strength=2.6,
    )
    m_cyan = make_pbr_mat(
        "VialCyan", (0.18, 0.92, 1.0, 1.0),
        emission_rgba=(0.18, 0.92, 1.0, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "Wilber",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.15), "body"),
            ("arm_l", (-0.34, 0, 0.56), (-0.54, -0.18, 0.42), "body"),
            ("arm_r", (0.34, 0, 0.56), (0.54, -0.18, 0.42), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.06, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.06, 0.03), "body"),
        ],
    )
    torso_profile = [
        (0.10, 0.10), (0.28, 0.18), (0.36, 0.36), (0.34, 0.54), (0.26, 0.68), (0.15, 0.75),
    ]
    tail_profile = [
        (0.05, 0.0), (0.16, 0.12), (0.23, 0.28), (0.18, 0.44), (0.04, 0.58),
    ]
    bristle_profile = [
        (0.085, 0.0), (0.125, 0.08), (0.10, 0.18), (0.045, 0.26), (0.012, 0.32),
    ]
    parts = [
        (add_lathe("Torso", (0, 0.02, 0.0), torso_profile, m_fur, verts=20, scale=(1.0, 0.90, 1.0)), "body"),
        (add_sphere("Belly", (0, -0.14, 0.43), (0.24, 0.22, 0.29), m_gold, 18, 12), "body"),
        # Crossbody paint-vial utility strap!
        (add_torus("Strap", (0, -0.01, 0.48), 0.33, 0.028, m_brass, major_seg=22, minor_seg=8, rot=(0.55, 0.52, 0)), "body"),
        (add_cylinder("Vial1", (-0.12, -0.28, 0.52), 0.035, 0.11, m_paint, verts=10, rot=(0.15, 0.5, 0)), "body"),
        (add_cylinder("Vial2", (-0.02, -0.31, 0.46), 0.035, 0.11, m_cyan, verts=10, rot=(0.15, 0.5, 0)), "body"),
        (add_cylinder("Vial3", (0.08, -0.30, 0.40), 0.035, 0.11, m_gold, verts=10, rot=(0.15, 0.5, 0)), "body"),
        # Bushy striped fox tail
        (add_lathe("Tail", (0, 0.24, 0.24), tail_profile, m_fur, verts=16, rot=(-1.18, 0, 0)), "body"),
        (add_cone("TailTip", (0, 0.72, 0.46), 0.11, 0.02, 0.22, m_gold, verts=12, rot=(-1.18, 0, 0)), "body"),
        # Expressive fox head + cheek fluff + pointed ears + tilted artist beret
        (add_sphere("Head", (0, -0.03, 0.94), (0.32, 0.30, 0.28), m_fur, 22, 14), "head"),
        (add_cone("FluffL", (-0.30, -0.08, 0.88), 0.10, 0.02, 0.20, m_gold, rot=(0.15, -1.25, 0)), "head"),
        (add_cone("FluffR", (0.30, -0.08, 0.88), 0.10, 0.02, 0.20, m_gold, rot=(0.15, 1.25, 0)), "head"),
        (add_sphere("Snout", (0, -0.32, 0.87), (0.16, 0.22, 0.13), m_fur, 16, 10), "head"),
        (add_sphere("Nose", (0, -0.50, 0.89), (0.075, 0.065, 0.065), m_pupil, 10, 8), "head"),
        (add_cone("EarL", (-0.22, 0.0, 1.24), 0.11, 0.02, 0.32, m_fur, rot=(0, -0.22, 0)), "head"),
        (add_cone("EarInL", (-0.22, -0.04, 1.23), 0.065, 0.012, 0.22, m_gold, rot=(0, -0.22, 0)), "head"),
        (add_cone("EarR", (0.22, 0.0, 1.24), 0.11, 0.02, 0.32, m_fur, rot=(0, 0.22, 0)), "head"),
        (add_cone("EarInR", (0.22, -0.04, 1.23), 0.065, 0.012, 0.22, m_gold, rot=(0, 0.22, 0)), "head"),
        (add_sphere("Beret", (0.08, 0.02, 1.20), (0.28, 0.26, 0.085), m_beret, 18, 10, rot=(0.10, 0.26, 0)), "head"),
        (add_cylinder("BeretStem", (0.12, 0.03, 1.28), 0.022, 0.08, m_beret, verts=8, rot=(0.1, 0.26, 0)), "head"),
        (add_sphere("EyeL", (-0.13, -0.26, 0.99), (0.088, 0.065, 0.095), m_eye, 14, 10), "head"),
        (add_sphere("EyeR", (0.13, -0.26, 0.99), (0.088, 0.065, 0.095), m_eye, 14, 10), "head"),
        (add_sphere("PupL", (-0.13, -0.32, 0.99), (0.042, 0.028, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.13, -0.32, 0.99), (0.042, 0.028, 0.048), m_pupil, 10, 8), "head"),
        # Detailed paintbrush cannon with turned handle, brass ferrule & dripping bristles
        (add_capsule("ArmL", (-0.42, -0.05, 0.48), 0.075, 0.24, m_fur, rot=(0.4, 0.5, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.05, 0.48), 0.075, 0.24, m_fur, rot=(0.4, -0.5, 0)), "arm_r"),
        (add_cylinder("BrushShaft", (0.50, -0.20, 0.48), 0.048, 0.56, m_gold, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_cylinder("Ferrule", (0.50, -0.50, 0.48), 0.076, 0.14, m_brass, verts=16, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_torus("FerruleRim", (0.50, -0.56, 0.48), 0.078, 0.015, m_brass, major_seg=14, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_lathe("Bristles", (0.50, -0.57, 0.48), bristle_profile, m_paint, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_sphere("PaintDrop", (0.50, -0.82, 0.41), (0.036, 0.036, 0.048), m_cyan, 8, 6), "arm_r"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_fur, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_fur, 12, 8), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "wilber.glb"), [arm, mesh])


def build_beastie():
    reset_scene()
    m_red = make_pbr_mat(
        "BeastieRed", (0.86, 0.11, 0.16, 1.0), roughness=0.30, coat=0.45,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.2,
    )
    m_dark = make_pbr_mat(
        "BeastieCape", (0.11, 0.08, 0.16, 1.0), roughness=0.50,
        surface="organic_feather", normal_strength=0.42, uv_scale=2.2,
    )
    m_gold = make_pbr_mat(
        "BeastieGold", (1.0, 0.80, 0.22, 1.0), metallic=0.86, roughness=0.20,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.2,
    )
    m_shoe = make_pbr_mat("SneakerBlue", (0.14, 0.44, 0.96, 1.0), roughness=0.36)
    m_white = make_pbr_mat("SneakerWhite", (0.96, 0.97, 0.99, 1.0), roughness=0.42)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.12)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.02, 0.03, 1.0), roughness=0.06)
    m_glow = make_pbr_mat(
        "TridentGlow", (1.0, 0.56, 0.14, 1.0),
        emission_rgba=(1.0, 0.56, 0.14, 1.0), emission_strength=2.9,
    )

    arm = create_armature(
        "Beastie",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.16), "body"),
            ("arm_l", (-0.34, 0, 0.58), (-0.54, -0.14, 0.40), "body"),
            ("arm_r", (0.34, 0, 0.58), (0.56, -0.22, 0.48), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.06, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.06, 0.03), "body"),
        ],
    )
    cape_outline = [
        (-0.26, 0.34), (0.26, 0.34), (0.42, -0.10), (0.30, -0.34),
        (0.14, -0.24), (0.0, -0.38), (-0.14, -0.24), (-0.30, -0.34), (-0.42, -0.10),
    ]
    parts = [
        (add_sphere("Torso", (0, 0.0, 0.46), (0.34, 0.30, 0.38), m_red, 20, 14), "body"),
        # Layered scalloped cape + gold shoulder clasps
        (add_extruded_plate("Cape", (0, 0.28, 0.48), cape_outline, 0.05, m_dark, rot=(1.32, 0, 0), bevel_width=0.018), "body"),
        (add_sphere("ClaspL", (-0.22, -0.12, 0.68), (0.055, 0.04, 0.055), m_gold, 10, 8), "body"),
        (add_sphere("ClaspR", (0.22, -0.12, 0.68), (0.055, 0.04, 0.055), m_gold, 10, 8), "body"),
        (add_sphere("Head", (0, -0.02, 0.96), (0.315, 0.295, 0.29), m_red, 22, 14), "head"),
        # Pointed ears + curved ridged golden horns + slanted brows
        (add_cone("EarL", (-0.32, 0.0, 0.98), 0.065, 0.012, 0.20, m_red, rot=(0, -1.25, 0)), "head"),
        (add_cone("EarR", (0.32, 0.0, 0.98), 0.065, 0.012, 0.20, m_red, rot=(0, 1.25, 0)), "head"),
        (add_curved_tube("HornL", [(-0.16, -0.02, 1.16), (-0.25, 0.04, 1.30), (-0.29, 0.14, 1.40)], [0.072, 0.048, 0.012], m_gold, verts=10), "head"),
        (add_curved_tube("HornR", [(0.16, -0.02, 1.16), (0.25, 0.04, 1.30), (0.29, 0.14, 1.40)], [0.072, 0.048, 0.012], m_gold, verts=10), "head"),
        (add_beveled_box("BrowL", (-0.12, -0.29, 1.07), (0.12, 0.036, 0.03), m_dark, rot=(0, 0.28, 0), bevel_width=0.008), "head"),
        (add_beveled_box("BrowR", (0.12, -0.29, 1.07), (0.12, 0.036, 0.03), m_dark, rot=(0, -0.28, 0), bevel_width=0.008), "head"),
        (add_sphere("EyeL", (-0.12, -0.27, 0.99), (0.080, 0.056, 0.084), m_eye, 14, 10), "head"),
        (add_sphere("EyeR", (0.12, -0.27, 0.99), (0.080, 0.056, 0.084), m_eye, 14, 10), "head"),
        (add_sphere("PupL", (-0.12, -0.318, 0.99), (0.038, 0.024, 0.046), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.12, -0.318, 0.99), (0.038, 0.024, 0.046), m_pupil, 10, 8), "head"),
        (add_capsule("ArmL", (-0.42, -0.06, 0.48), 0.07, 0.24, m_red, rot=(0.4, 0.45, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.08, 0.48), 0.07, 0.24, m_red, rot=(0.55, -0.45, 0)), "arm_r"),
        # Ornate cyber-trident with energy coils & barbed plasma prongs
        (add_cylinder("TriShaft", (0.56, -0.22, 0.56), 0.034, 1.02, m_gold, verts=12, rot=(0.14, 0, 0)), "arm_r"),
        (add_torus("TriCoil1", (0.56, -0.27, 0.80), 0.052, 0.014, m_glow, major_seg=12, minor_seg=6, rot=(0.14, 0, 0)), "arm_r"),
        (add_torus("TriCoil2", (0.56, -0.28, 0.88), 0.052, 0.014, m_glow, major_seg=12, minor_seg=6, rot=(0.14, 0, 0)), "arm_r"),
        (add_beveled_box("TriBar", (0.56, -0.29, 0.98), (0.32, 0.055, 0.055), m_gold, bevel_width=0.014), "arm_r"),
        (add_cone("TriM", (0.56, -0.32, 1.17), 0.046, 0.008, 0.34, m_glow), "arm_r"),
        (add_cone("TriL", (0.41, -0.31, 1.12), 0.036, 0.008, 0.26, m_glow, rot=(0, -0.14, 0)), "arm_r"),
        (add_cone("TriR", (0.71, -0.31, 1.12), 0.036, 0.008, 0.26, m_glow, rot=(0, 0.14, 0)), "arm_r"),
        # Iconic blue high-top sneakers with white soles, toe caps & lace bars
        (add_beveled_box("SoleL", (-0.17, -0.10, 0.03), (0.185, 0.30, 0.045), m_white, bevel_width=0.015), "leg_l"),
        (add_beveled_box("ShoeL", (-0.17, -0.09, 0.10), (0.17, 0.26, 0.115), m_shoe, bevel_width=0.032), "leg_l"),
        (add_sphere("ToeL", (-0.17, -0.22, 0.075), (0.088, 0.065, 0.052), m_white, 10, 8), "leg_l"),
        (add_beveled_box("LaceL", (-0.17, -0.14, 0.155), (0.12, 0.09, 0.02), m_white, bevel_width=0.006), "leg_l"),
        (add_beveled_box("SoleR", (0.17, -0.10, 0.03), (0.185, 0.30, 0.045), m_white, bevel_width=0.015), "leg_r"),
        (add_beveled_box("ShoeR", (0.17, -0.09, 0.10), (0.17, 0.26, 0.115), m_shoe, bevel_width=0.032), "leg_r"),
        (add_sphere("ToeR", (0.17, -0.22, 0.075), (0.088, 0.065, 0.052), m_white, 10, 8), "leg_r"),
        (add_beveled_box("LaceR", (0.17, -0.14, 0.155), (0.12, 0.09, 0.02), m_white, bevel_width=0.006), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "beastie.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 6 high-detail rigged & animated FOSS Hero .glb models...")
    build_cute_tux()
    build_ferris()
    build_konqi()
    build_gopher()
    build_wilber()
    build_beastie()
