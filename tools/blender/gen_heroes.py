"""Generate 6 high-detail sculpted, textured, rigged, animated Open-Source Hero .glb models
faithfully matching the hand-painted Nano Banana hero portraits.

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
    add_expressive_eye,
    add_extruded_plate,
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
    """Plump adorable penguin with twin-lobed heart face mask, 3 crown tufts, warm brown eyes & teal scarf."""
    reset_scene()
    m_black = make_pbr_mat(
        "TuxCharcoal", (0.065, 0.082, 0.115, 1.0), metallic=0.04, roughness=0.72,
        surface="organic_feather", normal_strength=0.45, uv_scale=2.4,
    )
    m_belly = make_pbr_mat(
        "TuxCream", (0.95, 0.94, 0.91, 1.0), roughness=0.78,
        surface="organic_feather", normal_strength=0.30, uv_scale=2.6,
    )
    m_orange = make_pbr_mat("TuxBeakOrange", (0.98, 0.56, 0.12, 1.0), roughness=0.62)
    m_orange_dk = make_pbr_mat("TuxBeakShadow", (0.78, 0.36, 0.06, 1.0), roughness=0.68)
    m_cheek = make_pbr_mat("TuxRosyCheek", (0.98, 0.62, 0.64, 1.0), roughness=0.80)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.22)
    m_iris = make_pbr_mat("TuxBrownIris", (0.28, 0.16, 0.09, 1.0), roughness=0.18)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)
    m_scarf = make_pbr_mat(
        "TuxTealScarf", (0.14, 0.66, 0.72, 1.0), roughness=0.82,
        surface="organic_feather", normal_strength=0.38, uv_scale=3.0,
    )
    m_scarf_dk = make_pbr_mat(
        "TuxTealScarfFold", (0.08, 0.46, 0.54, 1.0), roughness=0.85,
        surface="organic_feather", normal_strength=0.35, uv_scale=3.0,
    )

    arm = create_armature(
        "CuteTux",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.18), "body"),
            ("arm_l", (-0.36, 0, 0.64), (-0.58, 0, 0.34), "body"),
            ("arm_r", (0.36, 0, 0.64), (0.58, 0, 0.34), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.10, 0.04), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.10, 0.04), "body"),
        ],
    )

    torso_profile = [
        (0.10, 0.08), (0.28, 0.14), (0.41, 0.26), (0.44, 0.42),
        (0.41, 0.58), (0.34, 0.72), (0.26, 0.80), (0.14, 0.84),
    ]
    belly_profile = [
        (0.08, 0.12), (0.25, 0.20), (0.33, 0.34), (0.34, 0.49),
        (0.28, 0.63), (0.20, 0.73), (0.08, 0.76),
    ]
    flipper_outline = [
        (0.0, 0.19), (0.10, 0.13), (0.13, -0.02), (0.10, -0.20),
        (0.02, -0.29), (-0.06, -0.20), (-0.09, -0.02), (-0.07, 0.14),
    ]
    foot_outline = [
        (-0.08, 0.08), (0.08, 0.08), (0.14, -0.06), (0.11, -0.17),
        (0.05, -0.13), (0.0, -0.20), (-0.05, -0.13), (-0.11, -0.17), (-0.14, -0.06),
    ]

    parts = [
        (add_lathe("TuxTorso", (0, 0.02, 0.0), torso_profile, m_black, verts=24, scale=(1.02, 0.94, 1.0)), "body"),
        (add_lathe("TuxBelly", (0, -0.13, 0.0), belly_profile, m_belly, verts=22, scale=(1.0, 0.84, 1.0)), "body"),
        # Cute plump tail feathers
        (add_cone("TuxTail", (0, 0.39, 0.26), 0.15, 0.03, 0.24, m_black, verts=12, rot=(-1.12, 0, 0)), "body"),
        (add_cone("TuxTailSubL", (-0.08, 0.36, 0.23), 0.085, 0.02, 0.18, m_black, verts=10, rot=(-1.18, -0.25, 0)), "body"),
        (add_cone("TuxTailSubR", (0.08, 0.36, 0.23), 0.085, 0.02, 0.18, m_black, verts=10, rot=(-1.18, 0.25, 0)), "body"),
        # Cozy draped teal cloth scarf with layered wrap, side knot & twin fluttering tails
        (add_torus("ScarfWrapTop", (0, -0.01, 0.745), 0.285, 0.072, m_scarf, major_seg=26, minor_seg=12, scale=(1.06, 0.98, 0.88)), "body"),
        (add_torus("ScarfWrapBot", (0, -0.03, 0.675), 0.312, 0.062, m_scarf_dk, major_seg=26, minor_seg=12, scale=(1.05, 0.96, 0.82)), "body"),
        (add_sphere("ScarfDrapeFront", (0, -0.30, 0.66), (0.20, 0.075, 0.082), m_scarf, 16, 10, rot=(0.25, 0, 0)), "body"),
        (add_sphere("ScarfKnot", (-0.28, -0.04, 0.69), (0.088, 0.078, 0.074), m_scarf_dk, 14, 10), "body"),
        (add_curved_tube(
            "ScarfTail1",
            [(-0.30, -0.03, 0.69), (-0.42, 0.08, 0.65), (-0.54, 0.18, 0.66), (-0.64, 0.25, 0.62)],
            [0.056, 0.072, 0.058, 0.022], m_scarf, verts=12,
        ), "body"),
        (add_curved_tube(
            "ScarfTail2",
            [(-0.29, 0.02, 0.66), (-0.38, 0.16, 0.56), (-0.47, 0.28, 0.50), (-0.53, 0.36, 0.44)],
            [0.048, 0.060, 0.046, 0.018], m_scarf_dk, verts=12,
        ), "body"),
        # Chubby rounded head + twin-lobed heart white face mask + 3 swept feather tufts
        (add_sphere("TuxHead", (0, -0.01, 0.98), (0.335, 0.305, 0.300), m_black, 26, 18), "head"),
        (add_sphere("FaceLobeL", (-0.095, -0.155, 1.00), (0.165, 0.175, 0.180), m_belly, 18, 14), "head"),
        (add_sphere("FaceLobeR", (0.095, -0.155, 1.00), (0.165, 0.175, 0.180), m_belly, 18, 14), "head"),
        (add_sphere("FaceLower", (0, -0.165, 0.885), (0.240, 0.185, 0.145), m_belly, 20, 14), "head"),
        # Peak black forehead widow's peak between the twin white lobes
        (add_cone("WidowPeak", (0, -0.22, 1.15), 0.085, 0.025, 0.14, m_black, verts=10, rot=(2.65, 0, 0)), "head"),
        # 3 adorable swept head tufts on crown
        (add_cone("HeadTuftC", (0.0, 0.02, 1.29), 0.068, 0.012, 0.18, m_black, verts=10, rot=(-0.55, 0.0, 0)), "head"),
        (add_cone("HeadTuftL", (-0.075, 0.05, 1.26), 0.052, 0.010, 0.14, m_black, verts=10, rot=(-0.72, -0.35, 0)), "head"),
        (add_cone("HeadTuftR", (0.075, 0.05, 1.26), 0.052, 0.010, 0.14, m_black, verts=10, rot=(-0.72, 0.35, 0)), "head"),
        # Soft rosy blush cheeks
        (add_sphere("CheekL", (-0.195, -0.235, 0.905), (0.062, 0.032, 0.042), m_cheek, 12, 8), "head"),
        (add_sphere("CheekR", (0.195, -0.235, 0.905), (0.062, 0.032, 0.042), m_cheek, 12, 8), "head"),
        # Cute rounded smiling orange beak + subtle mouth seam & nostrils
        (add_sphere("BeakTop", (0, -0.34, 0.915), (0.118, 0.148, 0.064), m_orange, 18, 12, rot=(0.12, 0, 0)), "head"),
        (add_sphere("BeakBot", (0, -0.305, 0.862), (0.095, 0.112, 0.044), m_orange_dk, 16, 10, rot=(-0.05, 0, 0)), "head"),
        (add_curved_tube(
            "BeakSmile",
            [(-0.105, -0.32, 0.895), (-0.05, -0.405, 0.880), (0.0, -0.425, 0.876), (0.05, -0.405, 0.880), (0.105, -0.32, 0.895)],
            [0.010, 0.012, 0.012, 0.012, 0.010], m_black, verts=8,
        ), "head"),
        (add_sphere("NostrilL", (-0.032, -0.398, 0.946), (0.013, 0.013, 0.010), m_orange_dk, 8, 6), "head"),
        (add_sphere("NostrilR", (0.032, -0.398, 0.946), (0.013, 0.013, 0.010), m_orange_dk, 8, 6), "head"),
        # Contoured cute penguin flippers
        (add_extruded_plate("FlipperL", (-0.44, 0.0, 0.45), flipper_outline, 0.095, m_black, rot=(1.35, -0.92, 0.18), bevel_width=0.030), "arm_l"),
        (add_extruded_plate("FlipperR", (0.44, 0.0, 0.45), flipper_outline, 0.095, m_black, rot=(1.35, 0.92, -0.18), bevel_width=0.030), "arm_r"),
        # 3-toed webbed orange feet
        (add_extruded_plate("FootL", (-0.17, -0.10, 0.055), foot_outline, 0.075, m_orange, bevel_width=0.022), "leg_l"),
        (add_extruded_plate("FootR", (0.17, -0.10, 0.055), foot_outline, 0.075, m_orange, bevel_width=0.022), "leg_r"),
    ]
    # Big expressive warm brown penguin eyes with dark rim & dual catchlights
    add_expressive_eye(parts, "head", "EyeL", (-0.125, -0.258, 1.015), 0.078, m_eye, m_iris, m_pupil, m_rim=m_black, scale_z=1.08)
    add_expressive_eye(parts, "head", "EyeR", (0.125, -0.258, 1.015), 0.078, m_eye, m_iris, m_pupil, m_rim=m_black, scale_z=1.08)

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "cute_tux.glb"), [arm, mesh])


def build_ferris():
    """Cute clockwork orange-brass crab with front bezel-mounted eyes (no eyestalks!), riveted plates & piston claws."""
    reset_scene()
    m_shell = make_pbr_mat(
        "FerrisCopperOrange", (0.94, 0.40, 0.12, 1.0), metallic=0.22, roughness=0.64,
        surface="armor_panel", normal_strength=0.45, uv_scale=2.2,
    )
    m_dark = make_pbr_mat(
        "FerrisRustDark", (0.58, 0.20, 0.07, 1.0), metallic=0.28, roughness=0.68,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.4,
    )
    m_brass = make_pbr_mat(
        "FerrisBrass", (0.88, 0.64, 0.24, 1.0), metallic=0.72, roughness=0.58,
        surface="brushed_metal", normal_strength=0.38, uv_scale=2.2,
    )
    m_steel = make_pbr_mat(
        "FerrisPistonSteel", (0.52, 0.50, 0.48, 1.0), metallic=0.78, roughness=0.58,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.4,
    )
    m_white = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.20)
    m_iris = make_pbr_mat("FerrisBrownIris", (0.30, 0.16, 0.08, 1.0), roughness=0.18)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)

    arm = create_armature(
        "Ferris",
        [
            ("body", (0, 0, 0.20), (0, 0, 0.62), None),
            ("head", (0, -0.14, 0.42), (0, -0.14, 0.68), "body"),
            ("arm_l", (-0.42, -0.02, 0.42), (-0.72, -0.34, 0.36), "body"),
            ("arm_r", (0.42, -0.02, 0.42), (0.72, -0.34, 0.36), "body"),
            ("leg_l", (-0.34, 0.05, 0.20), (-0.58, 0.05, 0.02), "body"),
            ("leg_r", (0.34, 0.05, 0.20), (0.58, 0.05, 0.02), "body"),
        ],
    )

    carapace_profile = [
        (0.20, 0.16), (0.44, 0.24), (0.53, 0.38), (0.49, 0.52), (0.36, 0.63), (0.14, 0.69),
    ]
    parts = [
        (add_lathe("Carapace", (0, 0.04, 0.0), carapace_profile, m_shell, verts=24, scale=(1.08, 0.80, 1.0)), "body"),
        # Wide overhanging flared clockwork dome cap + riveted brass trim rim + hatch plate
        (add_lathe(
            "DomeOverhang", (0, 0.05, 0.115),
            [(0.57, 0.44), (0.54, 0.54), (0.42, 0.64), (0.20, 0.70), (0.04, 0.72)],
            m_shell, verts=24, scale=(1.10, 0.84, 0.90),
        ), "body"),
        (add_torus("DomeRim", (0, 0.05, 0.515), 0.56, 0.032, m_dark, major_seg=26, minor_seg=10, scale=(1.10, 0.84, 0.85)), "body"),
        (add_beveled_box("HatchPlate", (0.30, -0.02, 0.65), (0.16, 0.18, 0.04), m_brass, rot=(0.24, 0.55, -0.25), bevel_width=0.012), "body"),
        (add_beveled_box("HatchInner", (0.30, -0.02, 0.665), (0.10, 0.12, 0.03), m_dark, rot=(0.24, 0.55, -0.25), bevel_width=0.008), "body"),
        # Forehead rivets & segmented seams
        (add_sphere("RivetTopL", (-0.18, -0.28, 0.64), (0.022, 0.022, 0.022), m_brass, 8, 6), "body"),
        (add_sphere("RivetTopR", (0.18, -0.28, 0.64), (0.022, 0.022, 0.022), m_brass, 8, 6), "body"),
        (add_sphere("RivetMidL", (-0.32, -0.26, 0.55), (0.022, 0.022, 0.022), m_brass, 8, 6), "body"),
        (add_sphere("RivetMidR", (0.32, -0.26, 0.55), (0.022, 0.022, 0.022), m_brass, 8, 6), "body"),
        # Two cute segmented orange-brass antennae curving UP from forehead
        (add_curved_tube(
            "AntL",
            [(-0.14, -0.24, 0.66), (-0.18, -0.26, 0.78), (-0.22, -0.24, 0.90), (-0.19, -0.22, 0.99)],
            [0.026, 0.020, 0.018, 0.014], m_shell, verts=10,
        ), "head"),
        (add_sphere("AntKnobL1", (-0.18, -0.26, 0.78), (0.028, 0.028, 0.028), m_brass, 8, 6), "head"),
        (add_sphere("AntTipL", (-0.19, -0.22, 0.99), (0.026, 0.026, 0.032), m_shell, 8, 6), "head"),
        (add_curved_tube(
            "AntR",
            [(0.14, -0.24, 0.66), (0.18, -0.26, 0.78), (0.22, -0.24, 0.90), (0.19, -0.22, 0.99)],
            [0.026, 0.020, 0.018, 0.014], m_shell, verts=10,
        ), "head"),
        (add_sphere("AntKnobR1", (0.18, -0.26, 0.78), (0.028, 0.028, 0.028), m_brass, 8, 6), "head"),
        (add_sphere("AntTipR", (0.19, -0.22, 0.99), (0.026, 0.026, 0.032), m_shell, 8, 6), "head"),
        # Friendly curved smile tucked between front eyes
        (add_curved_tube(
            "Smile",
            [(-0.13, -0.355, 0.34), (-0.06, -0.388, 0.31), (0.06, -0.388, 0.31), (0.13, -0.355, 0.34)],
            [0.016, 0.019, 0.019, 0.016], m_dark, verts=8,
        ), "head"),
        # Piston steel arm struts + orange shoulder ball joints + riveted brass claws
        (add_sphere("ShldL", (-0.48, -0.05, 0.41), (0.085, 0.085, 0.085), m_shell, 12, 8), "arm_l"),
        (add_cylinder("PistonL", (-0.61, -0.14, 0.38), 0.048, 0.24, m_steel, verts=12, rot=(0.45, -1.25, 0.25)), "arm_l"),
        (add_torus("PistonBandL", (-0.61, -0.14, 0.38), 0.055, 0.014, m_brass, major_seg=14, minor_seg=6, rot=(0.45, -1.25, 0.25)), "arm_l"),
        (add_sphere("ElbowL", (-0.69, -0.23, 0.33), (0.095, 0.095, 0.095), m_dark, 12, 8), "arm_l"),
        (add_sphere("ClawL", (-0.64, -0.39, 0.31), (0.17, 0.22, 0.145), m_shell, 16, 12, rot=(0.15, 0, -0.32)), "arm_l"),
        (add_curved_tube("PincerLUp", [(-0.62, -0.52, 0.37), (-0.54, -0.66, 0.40), (-0.45, -0.71, 0.33)], [0.072, 0.056, 0.016], m_shell, verts=10), "arm_l"),
        (add_curved_tube("PincerLLo", [(-0.61, -0.52, 0.26), (-0.53, -0.63, 0.22), (-0.47, -0.67, 0.26)], [0.058, 0.044, 0.014], m_brass, verts=10), "arm_l"),
        (add_sphere("ClawRivetL", (-0.75, -0.40, 0.34), (0.025, 0.025, 0.025), m_brass, 8, 6), "arm_l"),

        (add_sphere("ShldR", (0.48, -0.05, 0.41), (0.085, 0.085, 0.085), m_shell, 12, 8), "arm_r"),
        (add_cylinder("PistonR", (0.61, -0.14, 0.38), 0.048, 0.24, m_steel, verts=12, rot=(0.45, 1.25, -0.25)), "arm_r"),
        (add_torus("PistonBandR", (0.61, -0.14, 0.38), 0.055, 0.014, m_brass, major_seg=14, minor_seg=6, rot=(0.45, 1.25, -0.25)), "arm_r"),
        (add_sphere("ElbowR", (0.69, -0.23, 0.33), (0.095, 0.095, 0.095), m_dark, 12, 8), "arm_r"),
        (add_sphere("ClawR", (0.64, -0.39, 0.31), (0.17, 0.22, 0.145), m_shell, 16, 12, rot=(0.15, 0, 0.32)), "arm_r"),
        (add_curved_tube("PincerRUp", [(0.62, -0.52, 0.37), (0.54, -0.66, 0.40), (0.45, -0.71, 0.33)], [0.072, 0.056, 0.016], m_shell, verts=10), "arm_r"),
        (add_curved_tube("PincerRLo", [(0.61, -0.52, 0.26), (0.53, -0.63, 0.22), (0.47, -0.67, 0.26)], [0.058, 0.044, 0.014], m_brass, verts=10), "arm_r"),
        (add_sphere("ClawRivetR", (0.75, -0.40, 0.34), (0.025, 0.025, 0.025), m_brass, 8, 6), "arm_r"),
    ]
    # Front-mounted large bezel eyes directly on carapace (NO eyestalks!)
    add_expressive_eye(parts, "head", "EyeL", (-0.195, -0.325, 0.425), 0.105, m_white, m_iris, m_pupil, m_rim=m_brass, scale_z=1.02)
    add_expressive_eye(parts, "head", "EyeR", (0.195, -0.325, 0.425), 0.105, m_white, m_iris, m_pupil, m_rim=m_brass, scale_z=1.02)

    # 3 curved jointed orange-brass crab legs per side
    for i, y_off in enumerate((-0.14, 0.04, 0.22)):
        for side, bname in ((-1.0, "leg_l"), (1.0, "leg_r")):
            pts = [
                (side * 0.38, y_off, 0.24),
                (side * 0.56, y_off * 1.15, 0.28),
                (side * 0.65, y_off * 1.25, 0.03),
            ]
            parts.append((add_curved_tube(f"Leg_{bname}_{i}", pts, [0.056, 0.046, 0.022], m_shell, verts=10), bname))
            parts.append((add_sphere(f"Knee_{bname}_{i}", pts[1], (0.054, 0.054, 0.054), m_brass, 10, 8), bname))

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "ferris.glb"), [arm, mesh])


def build_konqi():
    """Adorable chibi green baby dragon (NO visor!) with amber eyes, tiny fang, ivory horns, ear frills & red scarf."""
    reset_scene()
    m_green = make_pbr_mat(
        "KonqiGreen", (0.34, 0.74, 0.30, 1.0), roughness=0.68,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.6,
    )
    m_belly = make_pbr_mat(
        "KonqiCreamGold", (0.94, 0.85, 0.48, 1.0), roughness=0.72,
        surface="armor_panel", normal_strength=0.30, uv_scale=2.6,
    )
    m_horn = make_pbr_mat(
        "KonqiIvoryHorn", (0.86, 0.78, 0.58, 1.0), roughness=0.64,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.4,
    )
    m_wing = make_pbr_mat(
        "KonqiWingMem", (0.84, 0.80, 0.38, 1.0), roughness=0.76,
        surface="organic_feather", normal_strength=0.32, uv_scale=2.4,
    )
    m_scarf = make_pbr_mat(
        "KonqiRedScarf", (0.78, 0.16, 0.18, 1.0), roughness=0.80,
        surface="organic_feather", normal_strength=0.38, uv_scale=2.8,
    )
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.20)
    m_iris = make_pbr_mat("KonqiAmberIris", (0.88, 0.54, 0.10, 1.0), roughness=0.16)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)
    m_dk = make_pbr_mat("KonqiDark", (0.14, 0.34, 0.14, 1.0), roughness=0.72)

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
        (0.11, 0.10), (0.28, 0.18), (0.36, 0.36), (0.33, 0.56), (0.25, 0.72), (0.16, 0.80),
    ]
    wing_outline = [
        (0.0, 0.18), (0.24, 0.26), (0.58, 0.18), (0.48, -0.02),
        (0.56, -0.22), (0.32, -0.14), (0.18, -0.26), (0.04, -0.12),
    ]
    frill_outline = [
        (0.0, 0.12), (0.18, 0.18), (0.25, 0.06), (0.18, -0.02),
        (0.22, -0.12), (0.10, -0.14), (0.0, -0.10),
    ]
    parts = [
        (add_lathe("Torso", (0, 0.02, 0.0), torso_profile, m_green, verts=22, scale=(1.0, 0.92, 1.0)), "body"),
        # Segmented warm golden-cream belly plates
        (add_beveled_box("BellyPlate1", (0, -0.24, 0.26), (0.32, 0.12, 0.10), m_belly, bevel_width=0.028), "body"),
        (add_beveled_box("BellyPlate2", (0, -0.28, 0.38), (0.38, 0.12, 0.11), m_belly, bevel_width=0.028), "body"),
        (add_beveled_box("BellyPlate3", (0, -0.27, 0.50), (0.36, 0.12, 0.11), m_belly, bevel_width=0.028), "body"),
        (add_beveled_box("BellyPlate4", (0, -0.23, 0.62), (0.28, 0.10, 0.09), m_belly, bevel_width=0.024), "body"),
        # Cozy crimson cloth bandana scarf tied around neck!
        (add_torus("ScarfNeck", (0, -0.01, 0.725), 0.255, 0.066, m_scarf, major_seg=24, minor_seg=12, scale=(1.05, 0.95, 0.9)), "body"),
        (add_cone("ScarfTriangle", (0, -0.25, 0.62), 0.16, 0.03, 0.20, m_scarf, verts=12, rot=(math.pi * 0.5 + 0.55, 0, 0)), "body"),
        (add_curved_tube("ScarfTailL", [(-0.22, -0.04, 0.72), (-0.34, 0.08, 0.74), (-0.42, 0.16, 0.68)], [0.045, 0.055, 0.018], m_scarf, verts=10), "body"),
        # Curved tapering dragon tail with spade tip + dorsal spikes
        (add_curved_tube(
            "Tail",
            [(0, 0.26, 0.28), (0, 0.48, 0.22), (0, 0.68, 0.28), (0, 0.84, 0.40)],
            [0.16, 0.11, 0.068, 0.026], m_green, verts=12,
        ), "body"),
        (add_cone("TailSpade", (0, 0.89, 0.45), 0.10, 0.015, 0.22, m_wing, verts=6, rot=(-0.85, 0, 0)), "body"),
        (add_cone("BackSpike1", (0, 0.30, 0.64), 0.06, 0.012, 0.18, m_horn, rot=(0.9, 0, 0)), "body"),
        (add_cone("BackSpike2", (0, 0.35, 0.46), 0.055, 0.012, 0.16, m_horn, rot=(1.05, 0, 0)), "body"),
        # Chibi baby dragon head (NO cyber visor!) + broad soft snout + tiny fang grin
        (add_sphere("Head", (0, -0.03, 0.96), (0.315, 0.305, 0.280), m_green, 24, 16), "head"),
        (add_sphere("Snout", (0, -0.28, 0.895), (0.215, 0.215, 0.135), m_green, 18, 12), "head"),
        (add_sphere("NostL", (-0.068, -0.45, 0.935), (0.022, 0.020, 0.016), m_dk, 8, 6), "head"),
        (add_sphere("NostR", (0.068, -0.45, 0.935), (0.022, 0.020, 0.016), m_dk, 8, 6), "head"),
        (add_curved_tube(
            "DragonSmile",
            [(-0.18, -0.28, 0.865), (-0.09, -0.425, 0.835), (0.0, -0.45, 0.830), (0.09, -0.425, 0.835), (0.18, -0.28, 0.865)],
            [0.011, 0.012, 0.012, 0.012, 0.011], m_dk, verts=8,
        ), "head"),
        (add_cone("FangL", (-0.115, -0.39, 0.822), 0.020, 0.004, 0.065, m_eye, rot=(math.pi, 0, 0)), "head"),
        (add_cone("FangR", (0.115, -0.39, 0.822), 0.020, 0.004, 0.065, m_eye, rot=(math.pi, 0, 0)), "head"),
        # 3 small golden dorsal head crests + ridged curved ivory horns
        (add_cone("CrestF", (0, -0.10, 1.24), 0.044, 0.010, 0.12, m_horn, rot=(-0.22, 0, 0)), "head"),
        (add_cone("CrestM", (0, 0.04, 1.26), 0.052, 0.010, 0.14, m_horn, rot=(-0.55, 0, 0)), "head"),
        (add_cone("CrestB", (0, 0.18, 1.21), 0.044, 0.010, 0.12, m_horn, rot=(-0.92, 0, 0)), "head"),
        (add_curved_tube(
            "HornL",
            [(-0.15, 0.0, 1.15), (-0.23, 0.08, 1.28), (-0.29, 0.18, 1.38)],
            [0.070, 0.048, 0.014], m_horn, verts=12,
        ), "head"),
        (add_torus("HornRidgeL1", (-0.18, 0.03, 1.20), 0.058, 0.012, m_horn, major_seg=12, minor_seg=6, rot=(0.6, -0.5, 0)), "head"),
        (add_torus("HornRidgeL2", (-0.23, 0.09, 1.28), 0.046, 0.010, m_horn, major_seg=12, minor_seg=6, rot=(0.7, -0.5, 0)), "head"),
        (add_curved_tube(
            "HornR",
            [(0.15, 0.0, 1.15), (0.23, 0.08, 1.28), (0.29, 0.18, 1.38)],
            [0.070, 0.048, 0.014], m_horn, verts=12,
        ), "head"),
        (add_torus("HornRidgeR1", (0.18, 0.03, 1.20), 0.058, 0.012, m_horn, major_seg=12, minor_seg=6, rot=(0.6, 0.5, 0)), "head"),
        (add_torus("HornRidgeR2", (0.23, 0.09, 1.28), 0.046, 0.010, m_horn, major_seg=12, minor_seg=6, rot=(0.7, 0.5, 0)), "head"),
        # Fin-webbed golden ear frills on both sides of head!
        (add_extruded_plate("FrillL", (-0.27, 0.04, 1.00), frill_outline, 0.032, m_wing, rot=(1.35, -0.15, math.pi + 0.12), bevel_width=0.010), "head"),
        (add_extruded_plate("FrillR", (0.27, 0.04, 1.00), frill_outline, 0.032, m_wing, rot=(1.35, 0.15, -0.12), bevel_width=0.010), "head"),
        # Scalloped golden-membraned dragon wings
        (add_curved_tube(
            "WingSparL",
            [(-0.22, 0.16, 0.62), (-0.48, 0.26, 0.84), (-0.86, 0.36, 0.78)],
            [0.055, 0.044, 0.020], m_green, verts=8,
        ), "arm_l"),
        (add_cone("WingClawL", (-0.48, 0.24, 0.91), 0.036, 0.008, 0.14, m_horn, rot=(-0.4, -0.3, 0)), "arm_l"),
        (add_extruded_plate("WingMemL", (-0.26, 0.26, 0.64), wing_outline, 0.042, m_wing, rot=(1.25, 0.0, math.pi - 0.18), bevel_width=0.014), "arm_l"),
        (add_curved_tube(
            "WingSparR",
            [(0.22, 0.16, 0.62), (0.48, 0.26, 0.84), (0.86, 0.36, 0.78)],
            [0.055, 0.044, 0.020], m_green, verts=8,
        ), "arm_r"),
        (add_cone("WingClawR", (0.48, 0.24, 0.91), 0.036, 0.008, 0.14, m_horn, rot=(-0.4, 0.3, 0)), "arm_r"),
        (add_extruded_plate("WingMemR", (0.26, 0.26, 0.64), wing_outline, 0.042, m_wing, rot=(1.25, 0.0, 0.18), bevel_width=0.014), "arm_r"),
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
    # Expressive warm golden-amber dragon eyes (no visor!)
    add_expressive_eye(parts, "head", "EyeL", (-0.140, -0.258, 1.005), 0.082, m_eye, m_iris, m_pupil, m_rim=m_dk, scale_z=1.08)
    add_expressive_eye(parts, "head", "EyeR", (0.140, -0.258, 1.005), 0.082, m_eye, m_iris, m_pupil, m_rim=m_dk, scale_z=1.08)

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=True)
    export_glb(os.path.join(OUT_DIR, "konqi.glb"), [arm, mesh])


def build_gopher():
    """Fluffy sky-blue aviator gopher with forehead brass goggles, khaki fur-collar jacket & buck teeth."""
    reset_scene()
    m_blue = make_pbr_mat(
        "GopherSkyBlue", (0.34, 0.68, 0.88, 1.0), roughness=0.80,
        surface="organic_feather", normal_strength=0.45, uv_scale=2.8,
    )
    m_belly = make_pbr_mat(
        "GopherFluffWhite", (0.90, 0.94, 0.98, 1.0), roughness=0.84,
        surface="organic_feather", normal_strength=0.35, uv_scale=2.8,
    )
    m_jacket = make_pbr_mat(
        "AviatorKhaki", (0.48, 0.44, 0.30, 1.0), roughness=0.82,
        surface="armor_panel", normal_strength=0.38, uv_scale=2.4,
    )
    m_collar = make_pbr_mat(
        "AviatorShearling", (0.86, 0.80, 0.66, 1.0), roughness=0.90,
        surface="organic_feather", normal_strength=0.52, uv_scale=3.0,
    )
    m_leather = make_pbr_mat(
        "GoggleLeather", (0.34, 0.22, 0.14, 1.0), roughness=0.76,
    )
    m_brass = make_pbr_mat(
        "GoggleBrass", (0.86, 0.68, 0.32, 1.0), metallic=0.72, roughness=0.56,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.2,
    )
    m_lens = make_pbr_mat(
        "GoggleLens", (0.72, 0.88, 0.98, 1.0), roughness=0.18,
    )
    m_pink = make_pbr_mat("GopherPink", (0.90, 0.60, 0.64, 1.0), roughness=0.76)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.20)
    m_iris = make_pbr_mat("GopherBrownIris", (0.28, 0.16, 0.08, 1.0), roughness=0.18)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)

    arm = create_armature(
        "Gopher",
        [
            ("body", (0, 0, 0.16), (0, 0, 0.74), None),
            ("head", (0, 0, 0.74), (0, 0, 1.14), "body"),
            ("arm_l", (-0.36, 0, 0.56), (-0.54, -0.14, 0.42), "body"),
            ("arm_r", (0.36, 0, 0.56), (0.54, -0.14, 0.42), "body"),
            ("leg_l", (-0.17, 0, 0.16), (-0.17, -0.05, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.16), (0.17, -0.05, 0.03), "body"),
        ],
    )
    body_profile = [
        (0.14, 0.10), (0.32, 0.18), (0.38, 0.36), (0.37, 0.64), (0.34, 0.88), (0.28, 1.04), (0.14, 1.12),
    ]
    parts = [
        (add_lathe("Body", (0, 0.0, 0.0), body_profile, m_blue, verts=24), "body"),
        # Cozy khaki aviator pilot jacket with puffy shearling fur collar & front zipper
        (add_lathe(
            "Jacket", (0, 0.01, 0.0),
            [(0.38, 0.22), (0.41, 0.38), (0.40, 0.58), (0.35, 0.72), (0.28, 0.75)],
            m_jacket, verts=22,
        ), "body"),
        (add_sphere("ChestFluff", (0, -0.25, 0.54), (0.18, 0.16, 0.22), m_belly, 16, 12), "body"),
        (add_torus("FurCollar", (0, 0.0, 0.72), 0.31, 0.088, m_collar, major_seg=22, minor_seg=10, scale=(1.08, 0.96, 0.85)), "body"),
        (add_beveled_box("StrapL", (-0.18, -0.28, 0.54), (0.06, 0.14, 0.34), m_leather, rot=(0.15, 0, 0.08), bevel_width=0.012), "body"),
        (add_beveled_box("StrapR", (0.18, -0.28, 0.54), (0.06, 0.14, 0.34), m_leather, rot=(0.15, 0, -0.08), bevel_width=0.012), "body"),
        # Fluffy cheeks & head silhouette + spiky top blue fur tuft
        (add_sphere("CheekFluffL", (-0.25, -0.14, 0.80), (0.16, 0.15, 0.13), m_blue, 14, 10), "head"),
        (add_sphere("CheekFluffR", (0.25, -0.14, 0.80), (0.16, 0.15, 0.13), m_blue, 14, 10), "head"),
        (add_cone("HeadTuft", (0, -0.02, 1.18), 0.085, 0.014, 0.18, m_blue, verts=10, rot=(-0.38, 0, 0)), "head"),
        (add_cone("HeadTuft2", (-0.06, 0.04, 1.16), 0.055, 0.012, 0.13, m_blue, verts=8, rot=(-0.55, -0.28, 0)), "head"),
        # Cute round ears with pink inner cups
        (add_sphere("EarL", (-0.30, 0.02, 1.04), (0.095, 0.072, 0.098), m_blue, 14, 10), "head"),
        (add_sphere("EarInL", (-0.30, -0.025, 1.04), (0.055, 0.036, 0.060), m_pink, 10, 8), "head"),
        (add_sphere("EarR", (0.30, 0.02, 1.04), (0.095, 0.072, 0.098), m_blue, 14, 10), "head"),
        (add_sphere("EarInR", (0.30, -0.025, 1.04), (0.055, 0.036, 0.060), m_pink, 10, 8), "head"),
        # Iconic brass aviator goggles perched on forehead!
        (add_torus("GoggleStrap", (0, 0.0, 1.04), 0.305, 0.036, m_leather, major_seg=24, minor_seg=8, rot=(-0.18, 0, 0)), "head"),
        (add_cylinder("GoggleBridge", (0, -0.29, 1.09), 0.026, 0.09, m_leather, rot=(0, math.pi * 0.5, 0)), "head"),
        (add_torus("GoggleRimL", (-0.125, -0.265, 1.09), 0.092, 0.026, m_brass, major_seg=20, minor_seg=10, rot=(math.pi * 0.5 - 0.38, 0, -0.18)), "head"),
        (add_sphere("GoggleGlassL", (-0.125, -0.278, 1.095), (0.078, 0.036, 0.078), m_lens, 14, 10, rot=(-0.38, 0, -0.18)), "head"),
        (add_torus("GoggleRimR", (0.125, -0.265, 1.09), 0.092, 0.026, m_brass, major_seg=20, minor_seg=10, rot=(math.pi * 0.5 - 0.38, 0, 0.18)), "head"),
        (add_sphere("GoggleGlassR", (0.125, -0.278, 1.095), (0.078, 0.036, 0.078), m_lens, 14, 10, rot=(-0.38, 0, 0.18)), "head"),
        # Cute muzzle, dark button nose, happy open mouth & signature twin buck teeth
        (add_sphere("MuzzleL", (-0.088, -0.32, 0.785), (0.098, 0.082, 0.068), m_belly, 14, 10), "head"),
        (add_sphere("MuzzleR", (0.088, -0.32, 0.785), (0.098, 0.082, 0.068), m_belly, 14, 10), "head"),
        (add_sphere("Nose", (0, -0.39, 0.825), (0.068, 0.056, 0.048), m_pupil, 12, 8), "head"),
        (add_sphere("MouthBack", (0, -0.335, 0.715), (0.085, 0.055, 0.062), m_pink, 12, 8), "head"),
        (add_beveled_box("ToothL", (-0.034, -0.362, 0.742), (0.056, 0.032, 0.076), m_eye, bevel_width=0.010), "head"),
        (add_beveled_box("ToothR", (0.034, -0.362, 0.742), (0.056, 0.032, 0.076), m_eye, bevel_width=0.010), "head"),
        # Puffy jacket arms + fluffy paws & feet
        (add_capsule("ArmL", (-0.44, -0.05, 0.48), 0.085, 0.22, m_jacket, rot=(0.45, 0.4, 0)), "arm_l"),
        (add_sphere("PawL", (-0.50, -0.18, 0.41), (0.078, 0.078, 0.072), m_blue, 10, 8), "arm_l"),
        (add_capsule("ArmR", (0.44, -0.05, 0.48), 0.085, 0.22, m_jacket, rot=(0.45, -0.4, 0)), "arm_r"),
        (add_sphere("PawR", (0.50, -0.18, 0.41), (0.078, 0.078, 0.072), m_blue, 10, 8), "arm_r"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.105, 0.165, 0.07), m_belly, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.105, 0.165, 0.07), m_belly, 12, 8), "leg_r"),
    ]
    add_expressive_eye(parts, "head", "EyeL", (-0.132, -0.295, 0.915), 0.082, m_eye, m_iris, m_pupil, scale_z=1.08)
    add_expressive_eye(parts, "head", "EyeR", (0.132, -0.295, 0.915), 0.082, m_eye, m_iris, m_pupil, scale_z=1.08)

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "gopher.glb"), [arm, mesh])


def build_wilber():
    """Golden-chestnut fox (NO red beret!) with cream cheek fluff, terracotta bandana, leather vest & rainbow brush."""
    reset_scene()
    m_fur = make_pbr_mat(
        "WilberChestnut", (0.64, 0.40, 0.22, 1.0), roughness=0.78,
        surface="organic_feather", normal_strength=0.48, uv_scale=2.6,
    )
    m_cream = make_pbr_mat(
        "WilberCream", (0.94, 0.86, 0.72, 1.0), roughness=0.82,
        surface="organic_feather", normal_strength=0.38, uv_scale=2.6,
    )
    m_bandana = make_pbr_mat(
        "WilberTerracotta", (0.66, 0.34, 0.16, 1.0), roughness=0.86,
        surface="organic_feather", normal_strength=0.42, uv_scale=3.0,
    )
    m_vest = make_pbr_mat(
        "WilberVest", (0.38, 0.24, 0.14, 1.0), roughness=0.80,
        surface="armor_panel", normal_strength=0.35, uv_scale=2.6,
    )
    m_ear_dk = make_pbr_mat("WilberEarDark", (0.18, 0.12, 0.08, 1.0), roughness=0.80)
    m_silver = make_pbr_mat(
        "BrushSilver", (0.76, 0.80, 0.86, 1.0), metallic=0.82, roughness=0.45,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.2,
    )
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.20)
    m_iris = make_pbr_mat("WilberAmberIris", (0.86, 0.54, 0.12, 1.0), roughness=0.16)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)
    m_rainbow_1 = make_pbr_mat("PaintCyan", (0.18, 0.86, 1.0, 1.0), emission_rgba=(0.18, 0.86, 1.0, 1.0), emission_strength=2.2)
    m_rainbow_2 = make_pbr_mat("PaintGold", (1.0, 0.78, 0.16, 1.0), emission_rgba=(1.0, 0.78, 0.16, 1.0), emission_strength=2.2)
    m_rainbow_3 = make_pbr_mat("PaintPink", (1.0, 0.28, 0.64, 1.0), emission_rgba=(1.0, 0.28, 0.64, 1.0), emission_strength=2.4)
    m_rainbow_4 = make_pbr_mat("PaintLime", (0.34, 0.94, 0.42, 1.0), emission_rgba=(0.34, 0.94, 0.42, 1.0), emission_strength=2.0)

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
        (0.10, 0.10), (0.28, 0.18), (0.36, 0.36), (0.33, 0.54), (0.25, 0.68), (0.15, 0.75),
    ]
    tail_profile = [
        (0.05, 0.0), (0.18, 0.14), (0.25, 0.32), (0.19, 0.48), (0.04, 0.62),
    ]
    parts = [
        (add_lathe("Torso", (0, 0.02, 0.0), torso_profile, m_fur, verts=22, scale=(1.0, 0.90, 1.0)), "body"),
        (add_sphere("Belly", (0, -0.14, 0.43), (0.23, 0.21, 0.28), m_cream, 18, 12), "body"),
        # Brown leather open vest panels + brass buttons
        (add_beveled_box("VestL", (-0.21, -0.16, 0.44), (0.16, 0.22, 0.40), m_vest, rot=(0, 0, 0.22), bevel_width=0.026), "body"),
        (add_beveled_box("VestR", (0.21, -0.16, 0.44), (0.16, 0.22, 0.40), m_vest, rot=(0, 0, -0.22), bevel_width=0.026), "body"),
        # Terracotta neckerchief bandana wrapped cleanly around neck
        (add_torus("BandanaCollar", (0, -0.01, 0.72), 0.265, 0.068, m_bandana, major_seg=22, minor_seg=10, scale=(1.06, 0.96, 0.85)), "body"),
        (add_cone("BandanaFront", (0, -0.28, 0.58), 0.18, 0.028, 0.24, m_bandana, verts=12, rot=(math.pi * 0.5 + 0.52, 0, 0)), "body"),
        (add_curved_tube("BandanaKnot", [(-0.22, 0.0, 0.70), (-0.34, 0.10, 0.68), (-0.42, 0.18, 0.62)], [0.044, 0.052, 0.020], m_bandana, verts=10), "body"),
        # Fluffy bushy chestnut tail with cream tip
        (add_lathe("Tail", (0, 0.24, 0.24), tail_profile, m_fur, verts=18, rot=(-1.15, 0, 0)), "body"),
        (add_cone("TailTip", (0, 0.74, 0.49), 0.125, 0.02, 0.24, m_cream, verts=14, rot=(-1.15, 0, 0)), "body"),
        # Golden-chestnut fox head (NO beret!) + fluffy crown tuft + eyebrow spots + wide cream cheek ruffs
        (add_sphere("Head", (0, -0.03, 0.96), (0.31, 0.295, 0.275), m_fur, 24, 16), "head"),
        (add_cone("HeadTuft", (0, -0.04, 1.24), 0.085, 0.015, 0.15, m_fur, verts=10, rot=(-0.45, 0, 0)), "head"),
        (add_sphere("BrowSpotL", (-0.11, -0.245, 1.095), (0.046, 0.028, 0.030), m_cream, 10, 8, rot=(0, -0.28, 0)), "head"),
        (add_sphere("BrowSpotR", (0.11, -0.245, 1.095), (0.046, 0.028, 0.030), m_cream, 10, 8, rot=(0, 0.28, 0)), "head"),
        (add_cone("FluffL1", (-0.31, -0.10, 0.89), 0.11, 0.018, 0.24, m_cream, rot=(0.15, -1.25, 0)), "head"),
        (add_cone("FluffL2", (-0.28, -0.12, 0.81), 0.085, 0.015, 0.18, m_cream, rot=(0.18, -1.12, 0)), "head"),
        (add_cone("FluffR1", (0.31, -0.10, 0.89), 0.11, 0.018, 0.24, m_cream, rot=(0.15, 1.25, 0)), "head"),
        (add_cone("FluffR2", (0.28, -0.12, 0.81), 0.085, 0.015, 0.18, m_cream, rot=(0.18, 1.12, 0)), "head"),
        # Pointed fox snout + cream lower jaw + black button nose
        (add_sphere("Snout", (0, -0.32, 0.885), (0.155, 0.215, 0.125), m_cream, 18, 12), "head"),
        (add_sphere("Nose", (0, -0.50, 0.91), (0.068, 0.056, 0.050), m_pupil, 12, 8), "head"),
        # Tall pointed ears with dark outer tips & creamy inner fluff
        (add_cone("EarL", (-0.23, 0.0, 1.26), 0.12, 0.022, 0.34, m_fur, rot=(0, -0.26, 0)), "head"),
        (add_cone("EarTipL", (-0.265, 0.0, 1.38), 0.058, 0.012, 0.12, m_ear_dk, rot=(0, -0.26, 0)), "head"),
        (add_cone("EarInL", (-0.23, -0.045, 1.24), 0.068, 0.014, 0.24, m_cream, rot=(0, -0.26, 0)), "head"),
        (add_cone("EarR", (0.23, 0.0, 1.26), 0.12, 0.022, 0.34, m_fur, rot=(0, 0.26, 0)), "head"),
        (add_cone("EarTipR", (0.265, 0.0, 1.38), 0.058, 0.012, 0.12, m_ear_dk, rot=(0, 0.26, 0)), "head"),
        (add_cone("EarInR", (0.23, -0.045, 1.24), 0.068, 0.014, 0.24, m_cream, rot=(0, 0.26, 0)), "head"),
        # Arms + turned paintbrush with silver ferrule & vibrant rainbow-glowing bristle plume
        (add_capsule("ArmL", (-0.42, -0.05, 0.48), 0.075, 0.24, m_fur, rot=(0.4, 0.5, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.06, 0.50), 0.075, 0.24, m_fur, rot=(0.4, -0.45, 0)), "arm_r"),
        (add_cylinder("BrushShaft", (0.50, -0.20, 0.52), 0.042, 0.58, m_vest, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_cylinder("Ferrule", (0.50, -0.50, 0.52), 0.068, 0.14, m_silver, verts=16, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_lathe(
            "BristleBase", (0.50, -0.57, 0.52),
            [(0.070, 0.0), (0.105, 0.08), (0.085, 0.16), (0.040, 0.24), (0.010, 0.30)],
            m_rainbow_1, verts=14, rot=(math.pi * 0.5, 0, 0),
        ), "arm_r"),
        (add_sphere("BristleGold", (0.54, -0.69, 0.55), (0.048, 0.088, 0.048), m_rainbow_2, 10, 8), "arm_r"),
        (add_sphere("BristlePink", (0.46, -0.71, 0.50), (0.046, 0.085, 0.046), m_rainbow_3, 10, 8), "arm_r"),
        (add_sphere("BristleLime", (0.50, -0.67, 0.58), (0.042, 0.076, 0.042), m_rainbow_4, 10, 8), "arm_r"),
        (add_sphere("PaintDrop", (0.50, -0.88, 0.53), (0.032, 0.032, 0.044), m_rainbow_3, 8, 6), "arm_r"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_ear_dk, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_ear_dk, 12, 8), "leg_r"),
    ]
    add_expressive_eye(parts, "head", "EyeL", (-0.132, -0.258, 1.005), 0.080, m_eye, m_iris, m_pupil, scale_z=1.08)
    add_expressive_eye(parts, "head", "EyeR", (0.132, -0.258, 1.005), 0.080, m_eye, m_iris, m_pupil, scale_z=1.08)

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "wilber.glb"), [arm, mesh])


def build_beastie():
    """Mischievous crimson baby daemon (NO cape!) with bat wings, ridged dark-bronze horns, golden trident & sneakers."""
    reset_scene()
    m_red = make_pbr_mat(
        "BeastieCrimson", (0.84, 0.19, 0.17, 1.0), roughness=0.68,
        surface="chitin_scale", normal_strength=0.40, uv_scale=2.4,
    )
    m_wing = make_pbr_mat(
        "BeastieBatWing", (0.64, 0.24, 0.22, 1.0), roughness=0.78,
        surface="organic_feather", normal_strength=0.38, uv_scale=2.2,
    )
    m_horn = make_pbr_mat(
        "BeastieBronzeHorn", (0.34, 0.24, 0.20, 1.0), metallic=0.22, roughness=0.72,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )
    m_gold = make_pbr_mat(
        "BeastieGold", (0.96, 0.74, 0.22, 1.0), metallic=0.80, roughness=0.46,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.2,
    )
    m_wood = make_pbr_mat("TridentWood", (0.36, 0.20, 0.12, 1.0), roughness=0.80)
    m_shoe = make_pbr_mat("SneakerBlue", (0.14, 0.44, 0.96, 1.0), roughness=0.64)
    m_white = make_pbr_mat("SneakerWhite", (0.96, 0.97, 0.99, 1.0), roughness=0.70)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.20)
    m_iris = make_pbr_mat("BeastieAmberIris", (0.96, 0.62, 0.10, 1.0), roughness=0.16)
    m_pupil = make_pbr_mat("EyePupil", (0.025, 0.025, 0.035, 1.0), roughness=0.14)

    arm = create_armature(
        "Beastie",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.18), "body"),
            ("arm_l", (-0.34, 0, 0.58), (-0.54, -0.14, 0.40), "body"),
            ("arm_r", (0.34, 0, 0.58), (0.56, -0.22, 0.48), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.06, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.06, 0.03), "body"),
        ],
    )
    bat_wing_outline = [
        (0.0, 0.14), (0.18, 0.24), (0.48, 0.16), (0.38, -0.04),
        (0.46, -0.20), (0.26, -0.14), (0.12, -0.24), (0.0, -0.12),
    ]
    parts = [
        (add_sphere("Torso", (0, 0.0, 0.46), (0.31, 0.28, 0.36), m_red, 22, 14), "body"),
        # Leathery bat wings spreading from back (NO cape!)
        (add_curved_tube("WingSparL", [(-0.18, 0.22, 0.58), (-0.42, 0.32, 0.78), (-0.72, 0.38, 0.68)], [0.038, 0.030, 0.014], m_red, verts=8), "body"),
        (add_extruded_plate("WingMemL", (-0.20, 0.30, 0.56), bat_wing_outline, 0.032, m_wing, rot=(1.32, 0.0, math.pi - 0.22), bevel_width=0.010), "body"),
        (add_curved_tube("WingSparR", [(0.18, 0.22, 0.58), (0.42, 0.32, 0.78), (0.72, 0.38, 0.68)], [0.038, 0.030, 0.014], m_red, verts=8), "body"),
        (add_extruded_plate("WingMemR", (0.20, 0.30, 0.56), bat_wing_outline, 0.032, m_wing, rot=(1.32, 0.0, 0.22), bevel_width=0.010), "body"),
        # Cute round imp head + messy hair tuft + pointed ears + ridged dark-bronze horns
        (add_sphere("Head", (0, -0.02, 0.96), (0.32, 0.295, 0.29), m_red, 24, 16), "head"),
        (add_cone("HairTuftC", (0.0, -0.06, 1.27), 0.085, 0.014, 0.18, m_red, verts=10, rot=(-0.38, 0.12, 0)), "head"),
        (add_cone("HairTuftL", (-0.09, -0.02, 1.24), 0.058, 0.012, 0.14, m_red, verts=8, rot=(-0.55, -0.26, 0)), "head"),
        (add_cone("EarL", (-0.34, 0.0, 0.99), 0.082, 0.014, 0.24, m_red, rot=(0.08, -1.22, 0)), "head"),
        (add_cone("EarR", (0.34, 0.0, 0.99), 0.082, 0.014, 0.24, m_red, rot=(0.08, 1.22, 0)), "head"),
        (add_curved_tube("HornL", [(-0.16, -0.02, 1.18), (-0.23, 0.03, 1.30), (-0.24, 0.10, 1.40)], [0.068, 0.044, 0.012], m_horn, verts=12), "head"),
        (add_torus("HornRL1", (-0.19, 0.0, 1.23), 0.054, 0.011, m_horn, major_seg=12, minor_seg=6, rot=(0.45, -0.35, 0)), "head"),
        (add_curved_tube("HornR", [(0.16, -0.02, 1.18), (0.23, 0.03, 1.30), (0.24, 0.10, 1.40)], [0.068, 0.044, 0.012], m_horn, verts=12), "head"),
        (add_torus("HornRR1", (0.19, 0.0, 1.23), 0.054, 0.011, m_horn, major_seg=12, minor_seg=6, rot=(0.45, 0.35, 0)), "head"),
        # Cheeky smirk + tiny fang + expressive brows
        (add_curved_tube(
            "Smirk",
            [(-0.11, -0.30, 0.875), (0.0, -0.325, 0.855), (0.11, -0.30, 0.875)],
            [0.011, 0.013, 0.011], m_horn, verts=8,
        ), "head"),
        (add_cone("FangR", (0.078, -0.308, 0.852), 0.016, 0.004, 0.048, m_eye, rot=(math.pi, 0, 0)), "head"),
        (add_beveled_box("BrowL", (-0.125, -0.285, 1.08), (0.11, 0.034, 0.026), m_horn, rot=(0, 0.28, 0), bevel_width=0.008), "head"),
        (add_beveled_box("BrowR", (0.125, -0.285, 1.08), (0.11, 0.034, 0.026), m_horn, rot=(0, -0.28, 0), bevel_width=0.008), "head"),
        (add_capsule("ArmL", (-0.42, -0.06, 0.48), 0.068, 0.24, m_red, rot=(0.4, 0.45, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.08, 0.48), 0.068, 0.24, m_red, rot=(0.55, -0.45, 0)), "arm_r"),
        # Ornate golden trident with flared curved prongs on wooden shaft
        (add_cylinder("TriShaft", (0.56, -0.22, 0.54), 0.032, 0.96, m_wood, verts=12, rot=(0.14, 0, 0)), "arm_r"),
        (add_sphere("TriCollar", (0.56, -0.28, 0.96), (0.062, 0.062, 0.056), m_gold, 12, 8), "arm_r"),
        (add_curved_tube(
            "TriArc",
            [(0.38, -0.30, 1.12), (0.43, -0.29, 0.98), (0.56, -0.28, 0.96), (0.69, -0.29, 0.98), (0.74, -0.30, 1.12)],
            [0.030, 0.036, 0.042, 0.036, 0.030], m_gold, verts=10,
        ), "arm_r"),
        (add_cone("TriM", (0.56, -0.31, 1.18), 0.044, 0.008, 0.34, m_gold), "arm_r"),
        (add_cone("TriL", (0.38, -0.30, 1.16), 0.034, 0.008, 0.24, m_gold, rot=(0, -0.18, 0)), "arm_r"),
        (add_cone("TriR", (0.74, -0.30, 1.16), 0.034, 0.008, 0.24, m_gold, rot=(0, 0.18, 0)), "arm_r"),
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
    add_expressive_eye(parts, "head", "EyeL", (-0.128, -0.258, 0.995), 0.080, m_eye, m_iris, m_pupil, scale_z=1.08)
    add_expressive_eye(parts, "head", "EyeR", (0.128, -0.258, 0.995), 0.080, m_eye, m_iris, m_pupil, scale_z=1.08)

    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "beastie.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 6 high-detail rigged & animated FOSS Hero .glb models (Nano Banana lookalikes)...")
    build_cute_tux()
    build_ferris()
    build_konqi()
    build_gopher()
    build_wilber()
    build_beastie()
