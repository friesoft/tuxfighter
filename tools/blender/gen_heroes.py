"""Generate 6 sculpted, rigged, animated Open-Source Hero .glb models for TuxFighter.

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
    add_cylinder,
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
    m_black = make_pbr_mat("TuxBlack", (0.045, 0.055, 0.085, 1.0), metallic=0.05, roughness=0.32, coat=0.35)
    m_belly = make_pbr_mat("TuxBelly", (0.96, 0.97, 0.99, 1.0), roughness=0.52)
    m_orange = make_pbr_mat("TuxOrange", (1.0, 0.48, 0.06, 1.0), roughness=0.36, coat=0.25)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.14, coat=0.6)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.025, 0.04, 1.0), roughness=0.08, coat=0.9)
    m_scarf = make_pbr_mat("TuxScarf", (0.12, 0.86, 1.0, 1.0), roughness=0.40, emission_rgba=(0.12, 0.86, 1.0, 1.0), emission_strength=0.45)
    m_metal = make_pbr_mat("BlasterMetal", (0.28, 0.34, 0.44, 1.0), metallic=0.82, roughness=0.28)
    m_glow = make_pbr_mat("BlasterGlow", (0.25, 0.95, 1.0, 1.0), emission_rgba=(0.25, 0.95, 1.0, 1.0), emission_strength=2.6)

    arm = create_armature(
        "CuteTux",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.15), "body"),
            ("arm_l", (-0.34, 0, 0.62), (-0.56, 0, 0.34), "body"),
            ("arm_r", (0.34, 0, 0.62), (0.56, 0, 0.34), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.10, 0.04), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.10, 0.04), "body"),
        ],
    )

    parts = [
        # Plump pear-shaped penguin body + white front belly + cute tail tuft
        (add_sphere("TuxTorso", (0, 0.02, 0.45), (0.39, 0.36, 0.42), m_black), "body"),
        (add_sphere("TuxBelly", (0, -0.14, 0.43), (0.30, 0.25, 0.34), m_belly), "body"),
        (add_cone("TuxTail", (0, 0.36, 0.28), 0.13, 0.03, 0.22, m_black, rot=(-1.1, 0, 0)), "body"),
        # Cozy cyber-scarf ring + trailing tail
        (add_torus("ScarfCollar", (0, 0.0, 0.74), 0.27, 0.065, m_scarf), "body"),
        (add_beveled_box("ScarfTail", (0.16, 0.22, 0.64), (0.13, 0.36, 0.06), m_scarf, rot=(0.45, 0.12, -0.2), bevel_width=0.02), "body"),
        # Round expressive head + face mask + beak + eyes
        (add_sphere("TuxHead", (0, -0.02, 0.96), (0.31, 0.29, 0.28), m_black), "head"),
        (add_sphere("TuxFace", (0, -0.15, 0.93), (0.23, 0.18, 0.20), m_belly), "head"),
        (add_sphere("BeakTop", (0, -0.34, 0.89), (0.12, 0.14, 0.065), m_orange), "head"),
        (add_sphere("BeakBot", (0, -0.31, 0.85), (0.095, 0.11, 0.045), m_orange), "head"),
        (add_sphere("EyeL", (-0.11, -0.24, 1.00), (0.072, 0.055, 0.085), m_eye, 14, 10), "head"),
        (add_sphere("EyeR", (0.11, -0.24, 1.00), (0.072, 0.055, 0.085), m_eye, 14, 10), "head"),
        (add_sphere("PupilL", (-0.11, -0.285, 1.00), (0.040, 0.028, 0.050), m_pupil, 10, 8), "head"),
        (add_sphere("PupilR", (0.11, -0.285, 1.00), (0.040, 0.028, 0.050), m_pupil, 10, 8), "head"),
        (add_sphere("EyeShineL", (-0.092, -0.305, 1.028), (0.014, 0.012, 0.016), m_eye, 8, 6), "head"),
        (add_sphere("EyeShineR", (0.128, -0.305, 1.028), (0.014, 0.012, 0.016), m_eye, 8, 6), "head"),
        # Articulated flippers + cute cyber-blaster on right flipper
        (add_capsule("FlipperL", (-0.42, 0.0, 0.45), 0.075, 0.28, m_black, rot=(0.15, 0.55, 0.0)), "arm_l"),
        (add_capsule("FlipperR", (0.42, 0.0, 0.45), 0.075, 0.28, m_black, rot=(0.15, -0.55, 0.0)), "arm_r"),
        (add_beveled_box("BlasterBody", (0.49, -0.20, 0.42), (0.12, 0.30, 0.13), m_metal, bevel_width=0.025), "arm_r"),
        (add_cylinder("BlasterBarrel", (0.49, -0.39, 0.43), 0.042, 0.12, m_glow, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        # Webbed orange penguin feet
        (add_sphere("FootL", (-0.17, -0.10, 0.06), (0.12, 0.18, 0.06), m_orange, 14, 10), "leg_l"),
        (add_sphere("FootR", (0.17, -0.10, 0.06), (0.12, 0.18, 0.06), m_orange, 14, 10), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "cute_tux.glb"), [arm, mesh])


def build_ferris():
    reset_scene()
    m_shell = make_pbr_mat("FerrisOrange", (0.98, 0.34, 0.06, 1.0), metallic=0.12, roughness=0.28, coat=0.55)
    m_dark = make_pbr_mat("FerrisDark", (0.62, 0.16, 0.03, 1.0), roughness=0.40)
    m_eye = make_pbr_mat("EyePupil", (0.03, 0.03, 0.04, 1.0), roughness=0.08, coat=0.9)
    m_white = make_pbr_mat("EyeWhite", (1, 1, 1, 1), roughness=0.1, emission_rgba=(1, 1, 1, 1), emission_strength=0.2)

    arm = create_armature(
        "Ferris",
        [
            ("body", (0, 0, 0.22), (0, 0, 0.62), None),
            ("head", (0, -0.12, 0.52), (0, -0.12, 0.78), "body"),
            ("arm_l", (-0.42, -0.05, 0.42), (-0.64, -0.35, 0.48), "body"),
            ("arm_r", (0.42, -0.05, 0.42), (0.64, -0.35, 0.48), "body"),
            ("leg_l", (-0.34, 0.05, 0.22), (-0.52, 0.05, 0.02), "body"),
            ("leg_r", (0.34, 0.05, 0.22), (0.52, 0.05, 0.02), "body"),
        ],
    )

    parts = [
        (add_sphere("Carapace", (0, 0.04, 0.40), (0.48, 0.36, 0.27), m_shell), "body"),
        (add_beveled_box("Smile", (0, -0.31, 0.34), (0.24, 0.06, 0.05), m_dark, bevel_width=0.02), "head"),
        (add_cylinder("StalkL", (-0.17, -0.16, 0.62), 0.045, 0.16, m_shell), "head"),
        (add_cylinder("StalkR", (0.17, -0.16, 0.62), 0.045, 0.16, m_shell), "head"),
        (add_sphere("EyeL", (-0.17, -0.19, 0.72), (0.095, 0.08, 0.095), m_eye, 14, 10), "head"),
        (add_sphere("EyeR", (0.17, -0.19, 0.72), (0.095, 0.08, 0.095), m_eye, 14, 10), "head"),
        (add_sphere("ShineL", (-0.145, -0.255, 0.75), (0.024, 0.015, 0.024), m_white, 8, 6), "head"),
        (add_sphere("ShineR", (0.195, -0.255, 0.75), (0.024, 0.015, 0.024), m_white, 8, 6), "head"),
        # Back shell ridges
        (add_cone("Spk1", (-0.28, 0.28, 0.48), 0.09, 0.02, 0.22, m_dark, rot=(0.65, -0.45, 0)), "body"),
        (add_cone("Spk2", (0.28, 0.28, 0.48), 0.09, 0.02, 0.22, m_dark, rot=(0.65, 0.45, 0)), "body"),
        # Twin chunky snapping claws
        (add_sphere("ClawL", (-0.54, -0.28, 0.44), (0.16, 0.22, 0.13), m_shell, rot=(0, 0, -0.3)), "arm_l"),
        (add_cone("PincerL1", (-0.50, -0.48, 0.49), 0.07, 0.02, 0.18, m_dark, rot=(-1.4, 0, -0.25)), "arm_l"),
        (add_sphere("ClawR", (0.54, -0.28, 0.44), (0.16, 0.22, 0.13), m_shell, rot=(0, 0, 0.3)), "arm_r"),
        (add_cone("PincerR1", (0.50, -0.48, 0.49), 0.07, 0.02, 0.18, m_dark, rot=(-1.4, 0, 0.25)), "arm_r"),
    ]
    # 3 legs per side
    for i, y_off in enumerate((-0.14, 0.04, 0.22)):
        parts.append((add_capsule(f"LegL{i}", (-0.48, y_off, 0.14), 0.055, 0.22, m_dark, rot=(0, -0.68, 0)), "leg_l"))
        parts.append((add_capsule(f"LegR{i}", (0.48, y_off, 0.14), 0.055, 0.22, m_dark, rot=(0, 0.68, 0)), "leg_r"))
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "ferris.glb"), [arm, mesh])


def build_konqi():
    reset_scene()
    m_green = make_pbr_mat("KonqiGreen", (0.16, 0.78, 0.32, 1.0), roughness=0.34, coat=0.3)
    m_belly = make_pbr_mat("KonqiBelly", (0.94, 0.90, 0.62, 1.0), roughness=0.48)
    m_horn = make_pbr_mat("KonqiHorn", (0.98, 0.78, 0.22, 1.0), roughness=0.32)
    m_wing = make_pbr_mat("KonqiWing", (0.10, 0.56, 0.26, 1.0), roughness=0.42)
    m_visor = make_pbr_mat("TechVisor", (0.16, 0.88, 1.0, 1.0), emission_rgba=(0.16, 0.88, 1.0, 1.0), emission_strength=2.2)

    arm = create_armature(
        "Konqi",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("head", (0, 0, 0.72), (0, 0, 1.15), "body"),
            ("arm_l", (-0.30, 0.16, 0.62), (-0.72, 0.34, 0.78), "body"),
            ("arm_r", (0.30, 0.16, 0.62), (0.72, 0.34, 0.78), "body"),
            ("leg_l", (-0.17, 0, 0.18), (-0.17, -0.06, 0.03), "body"),
            ("leg_r", (0.17, 0, 0.18), (0.17, -0.06, 0.03), "body"),
        ],
    )
    parts = [
        (add_sphere("Torso", (0, 0.02, 0.44), (0.34, 0.32, 0.40), m_green), "body"),
        (add_sphere("Belly", (0, -0.14, 0.42), (0.24, 0.21, 0.31), m_belly), "body"),
        (add_cone("Tail", (0, 0.42, 0.24), 0.16, 0.03, 0.56, m_green, rot=(-1.25, 0, 0)), "body"),
        (add_sphere("Head", (0, -0.04, 0.94), (0.29, 0.30, 0.26), m_green), "head"),
        (add_sphere("Snout", (0, -0.28, 0.88), (0.20, 0.22, 0.14), m_green), "head"),
        (add_beveled_box("Visor", (0, -0.23, 0.99), (0.40, 0.12, 0.08), m_visor, bevel_width=0.02), "head"),
        (add_cone("HornL", (-0.18, 0.06, 1.18), 0.065, 0.015, 0.28, m_horn, rot=(0.4, -0.35, 0)), "head"),
        (add_cone("HornR", (0.18, 0.06, 1.18), 0.065, 0.015, 0.28, m_horn, rot=(0.4, 0.35, 0)), "head"),
        # Dragon wings
        (add_beveled_box("WingL", (-0.54, 0.24, 0.64), (0.58, 0.07, 0.38), m_wing, rot=(0.35, -0.35, 0.32), bevel_width=0.025), "arm_l"),
        (add_beveled_box("WingR", (0.54, 0.24, 0.64), (0.58, 0.07, 0.38), m_wing, rot=(0.35, 0.35, -0.32), bevel_width=0.025), "arm_r"),
        (add_capsule("FootL", (-0.18, -0.06, 0.08), 0.09, 0.14, m_green, rot=(1.57, 0, 0)), "leg_l"),
        (add_capsule("FootR", (0.18, -0.06, 0.08), 0.09, 0.14, m_green, rot=(1.57, 0, 0)), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=True)
    export_glb(os.path.join(OUT_DIR, "konqi.glb"), [arm, mesh])


def build_gopher():
    reset_scene()
    m_cyan = make_pbr_mat("GopherCyan", (0.08, 0.72, 0.90, 1.0), roughness=0.38, coat=0.25)
    m_tan = make_pbr_mat("GopherTan", (0.94, 0.80, 0.62, 1.0), roughness=0.52)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.14, coat=0.6)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.03, 0.05, 1.0), roughness=0.08, coat=0.9)
    m_metal = make_pbr_mat("PackMetal", (0.30, 0.36, 0.46, 1.0), metallic=0.82, roughness=0.26)
    m_glow = make_pbr_mat("JetGlow", (0.20, 0.96, 1.0, 1.0), emission_rgba=(0.20, 0.96, 1.0, 1.0), emission_strength=2.4)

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
    parts = [
        (add_capsule("Body", (0, 0.0, 0.56), 0.34, 0.52, m_cyan), "body"),
        (add_sphere("EarL", (-0.28, 0.02, 1.02), (0.10, 0.08, 0.10), m_cyan, 12, 8), "head"),
        (add_sphere("EarR", (0.28, 0.02, 1.02), (0.10, 0.08, 0.10), m_cyan, 12, 8), "head"),
        (add_sphere("EyeL", (-0.14, -0.27, 0.88), (0.115, 0.08, 0.115), m_eye, 14, 10), "head"),
        (add_sphere("EyeR", (0.14, -0.27, 0.88), (0.115, 0.08, 0.115), m_eye, 14, 10), "head"),
        (add_sphere("PupL", (-0.12, -0.34, 0.88), (0.048, 0.03, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.12, -0.34, 0.88), (0.048, 0.03, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("Nose", (0, -0.35, 0.74), (0.085, 0.07, 0.06), m_pupil, 12, 8), "head"),
        (add_beveled_box("Teeth", (0, -0.33, 0.65), (0.14, 0.05, 0.11), m_eye, bevel_width=0.015), "head"),
        # Mini jetpack
        (add_cylinder("PackL", (-0.14, 0.34, 0.56), 0.09, 0.38, m_metal), "body"),
        (add_cylinder("PackR", (0.14, 0.34, 0.56), 0.09, 0.38, m_metal), "body"),
        (add_cone("ThrusterL", (-0.14, 0.34, 0.30), 0.07, 0.01, 0.16, m_glow, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ThrusterR", (0.14, 0.34, 0.30), 0.07, 0.01, 0.16, m_glow, rot=(math.pi, 0, 0)), "body"),
        # Arms + dual blasters
        (add_capsule("ArmL", (-0.42, -0.06, 0.48), 0.07, 0.22, m_tan, rot=(0.45, 0.4, 0)), "arm_l"),
        (add_beveled_box("GunL", (-0.48, -0.22, 0.45), (0.10, 0.24, 0.10), m_metal, bevel_width=0.02), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.06, 0.48), 0.07, 0.22, m_tan, rot=(0.45, -0.4, 0)), "arm_r"),
        (add_beveled_box("GunR", (0.48, -0.22, 0.45), (0.10, 0.24, 0.10), m_metal, bevel_width=0.02), "arm_r"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.10, 0.16, 0.07), m_tan, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.10, 0.16, 0.07), m_tan, 12, 8), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "gopher.glb"), [arm, mesh])


def build_wilber():
    reset_scene()
    m_fur = make_pbr_mat("WilberFur", (0.36, 0.26, 0.19, 1.0), roughness=0.58)
    m_gold = make_pbr_mat("WilberGold", (0.98, 0.72, 0.18, 1.0), roughness=0.34, coat=0.3)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.14, coat=0.6)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.02, 0.03, 1.0), roughness=0.08, coat=0.9)
    m_paint = make_pbr_mat("PaintGlow", (1.0, 0.28, 0.68, 1.0), emission_rgba=(1.0, 0.28, 0.68, 1.0), emission_strength=2.2)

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
    parts = [
        (add_sphere("Torso", (0, 0.02, 0.45), (0.36, 0.32, 0.38), m_fur), "body"),
        (add_sphere("Belly", (0, -0.14, 0.43), (0.24, 0.22, 0.28), m_gold), "body"),
        (add_sphere("Head", (0, -0.03, 0.94), (0.32, 0.30, 0.28), m_fur), "head"),
        (add_sphere("Snout", (0, -0.32, 0.87), (0.16, 0.20, 0.13), m_fur), "head"),
        (add_sphere("Nose", (0, -0.49, 0.89), (0.075, 0.065, 0.065), m_pupil, 10, 8), "head"),
        (add_cone("EarL", (-0.22, 0.0, 1.24), 0.10, 0.02, 0.30, m_fur, rot=(0, -0.22, 0)), "head"),
        (add_cone("EarR", (0.22, 0.0, 1.24), 0.10, 0.02, 0.30, m_fur, rot=(0, 0.22, 0)), "head"),
        (add_sphere("EyeL", (-0.13, -0.26, 0.99), (0.088, 0.065, 0.095), m_eye, 12, 8), "head"),
        (add_sphere("EyeR", (0.13, -0.26, 0.99), (0.088, 0.065, 0.095), m_eye, 12, 8), "head"),
        (add_sphere("PupL", (-0.13, -0.32, 0.99), (0.042, 0.028, 0.048), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.13, -0.32, 0.99), (0.042, 0.028, 0.048), m_pupil, 10, 8), "head"),
        # Paintbrush cannon!
        (add_capsule("ArmL", (-0.42, -0.05, 0.48), 0.075, 0.24, m_fur, rot=(0.4, 0.5, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.05, 0.48), 0.075, 0.24, m_fur, rot=(0.4, -0.5, 0)), "arm_r"),
        (add_cylinder("BrushShaft", (0.50, -0.24, 0.48), 0.045, 0.58, m_gold, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_cone("BrushTip", (0.50, -0.60, 0.48), 0.095, 0.015, 0.22, m_paint, rot=(-math.pi * 0.5, 0, 0)), "arm_r"),
        (add_sphere("Tail", (0, 0.40, 0.34), (0.20, 0.30, 0.18), m_gold), "body"),
        (add_sphere("FootL", (-0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_fur, 12, 8), "leg_l"),
        (add_sphere("FootR", (0.17, -0.06, 0.07), (0.11, 0.17, 0.07), m_fur, 12, 8), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "wilber.glb"), [arm, mesh])


def build_beastie():
    reset_scene()
    m_red = make_pbr_mat("BeastieRed", (0.86, 0.11, 0.16, 1.0), roughness=0.30, coat=0.45)
    m_dark = make_pbr_mat("BeastieCape", (0.12, 0.09, 0.16, 1.0), roughness=0.48)
    m_gold = make_pbr_mat("BeastieGold", (1.0, 0.80, 0.24, 1.0), metallic=0.80, roughness=0.22)
    m_shoe = make_pbr_mat("SneakerBlue", (0.16, 0.44, 0.96, 1.0), roughness=0.38)
    m_eye = make_pbr_mat("EyeWhite", (0.99, 0.99, 1.0, 1.0), roughness=0.14)
    m_pupil = make_pbr_mat("EyePupil", (0.02, 0.02, 0.03, 1.0), roughness=0.08)
    m_glow = make_pbr_mat("TridentGlow", (1.0, 0.56, 0.16, 1.0), emission_rgba=(1.0, 0.56, 0.16, 1.0), emission_strength=2.5)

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
    parts = [
        (add_sphere("Torso", (0, 0.0, 0.46), (0.34, 0.30, 0.38), m_red), "body"),
        (add_beveled_box("Cape", (0, 0.30, 0.44), (0.62, 0.06, 0.58), m_dark, rot=(0.24, 0, 0), bevel_width=0.025), "body"),
        (add_sphere("Head", (0, -0.02, 0.96), (0.31, 0.29, 0.29), m_red), "head"),
        (add_cone("HornL", (-0.19, -0.02, 1.24), 0.075, 0.015, 0.28, m_gold, rot=(-0.2, -0.35, 0)), "head"),
        (add_cone("HornR", (0.19, -0.02, 1.24), 0.075, 0.015, 0.28, m_gold, rot=(-0.2, 0.35, 0)), "head"),
        (add_sphere("EyeL", (-0.12, -0.27, 0.99), (0.078, 0.055, 0.082), m_eye, 12, 8), "head"),
        (add_sphere("EyeR", (0.12, -0.27, 0.99), (0.078, 0.055, 0.082), m_eye, 12, 8), "head"),
        (add_sphere("PupL", (-0.12, -0.315, 0.99), (0.038, 0.024, 0.045), m_pupil, 10, 8), "head"),
        (add_sphere("PupR", (0.12, -0.315, 0.99), (0.038, 0.024, 0.045), m_pupil, 10, 8), "head"),
        (add_capsule("ArmL", (-0.42, -0.06, 0.48), 0.07, 0.24, m_red, rot=(0.4, 0.45, 0)), "arm_l"),
        (add_capsule("ArmR", (0.42, -0.08, 0.48), 0.07, 0.24, m_red, rot=(0.55, -0.45, 0)), "arm_r"),
        # Cyber-trident!
        (add_cylinder("TriShaft", (0.56, -0.22, 0.56), 0.032, 0.95, m_gold, rot=(0.15, 0, 0)), "arm_r"),
        (add_beveled_box("TriBar", (0.56, -0.29, 0.96), (0.28, 0.05, 0.05), m_gold, bevel_width=0.015), "arm_r"),
        (add_cone("TriM", (0.56, -0.31, 1.12), 0.042, 0.008, 0.28, m_glow), "arm_r"),
        (add_cone("TriL", (0.43, -0.30, 1.08), 0.034, 0.008, 0.22, m_glow), "arm_r"),
        (add_cone("TriR", (0.69, -0.30, 1.08), 0.034, 0.008, 0.22, m_glow), "arm_r"),
        # Iconic blue sneakers
        (add_beveled_box("ShoeL", (-0.17, -0.09, 0.08), (0.17, 0.28, 0.13), m_shoe, bevel_width=0.035), "leg_l"),
        (add_beveled_box("ShoeR", (0.17, -0.09, 0.08), (0.17, 0.28, 0.13), m_shoe, bevel_width=0.035), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_standard_hero_anims(arm, wing_mode=False)
    export_glb(os.path.join(OUT_DIR, "beastie.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 6 rigged & animated FOSS Hero .glb models...")
    build_cute_tux()
    build_ferris()
    build_konqi()
    build_gopher()
    build_wilber()
    build_beastie()
