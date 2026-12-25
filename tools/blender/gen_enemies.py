"""Generate all 11 sculpted, rigged, animated Enemy & Stage Boss .glb models for TuxFighter.

Facing convention: -Y in Blender (-Z in glTF/Bevy). Each enemy exports 2 named skeletal animation
clips: Move (walk/stomp/4-leg spider gait OR wing-flap/rotor flight) and Attack.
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

OUT_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/enemies"))


def add_walk_anims(arm, stride_amp=0.58, bob_amp=0.09, four_leg=False, spinner=False):
    tau = math.tau

    def move(_pb, t):
        s = math.sin(t * tau)
        c = math.cos(t * tau)
        d = {
            "body": ((0, 0, abs(s) * bob_amp), (0.08, 0, 0.06 * c), None),
            "leg_l": ((0, -0.07 * s, 0.06 * max(0.0, s)), (stride_amp * s, 0, 0), None),
            "leg_r": ((0, 0.07 * s, 0.06 * max(0.0, -s)), (-stride_amp * s, 0, 0), None),
            "arm_l": ((0, 0, 0), (-0.38 * s, 0, -0.10), None),
            "arm_r": ((0, 0, 0), (0.38 * s, 0, 0.10), None),
        }
        if four_leg:
            d["leg_bl"] = ((0, 0.07 * s, 0.06 * max(0.0, -s)), (-stride_amp * s, 0, 0), None)
            d["leg_br"] = ((0, -0.07 * s, 0.06 * max(0.0, s)), (stride_amp * s, 0, 0), None)
        if spinner:
            d["spin"] = ((0, 0, 0), (0, 0, t * tau), None)
        return d

    def attack(_pb, t):
        p = math.sin(t * math.pi)
        d = {
            "body": ((0, -0.22 * p, 0.08 * p), (0.32 * p, 0, 0), None),
            "arm_l": ((0, -0.12 * p, 0), (-0.95 * p, 0, -0.22 * p), None),
            "arm_r": ((0, -0.12 * p, 0), (-0.95 * p, 0, 0.22 * p), None),
        }
        if spinner:
            d["spin"] = ((0, 0, 0), (0, 0, t * tau * 2.0), None)
        return d

    add_pose_action(arm, "Move", 24, 17, move)
    add_pose_action(arm, "Attack", 24, 13, attack)


def add_fly_anims(arm, flap_amp=0.52, has_rotor=False):
    tau = math.tau

    def move(_pb, t):
        s = math.sin(t * tau)
        d = {
            "body": ((0, 0, 0.14 * s), (0.20 + 0.06 * s, 0, 0.07 * math.cos(t * tau)), None),
            "wing_l": ((0, 0, 0), (0.08 * s, 0.14 * s, flap_amp * s), None),
            "wing_r": ((0, 0, 0), (0.08 * s, -0.14 * s, -flap_amp * s), None),
        }
        if has_rotor:
            d["spin"] = ((0, 0, 0), (0, 0, t * tau * 2.0), None)
        return d

    def attack(_pb, t):
        p = math.sin(t * math.pi)
        d = {
            "body": ((0, -0.28 * p, -0.06 * p), (0.45 * p, 0, 0), None),
            "wing_l": ((0, 0, 0), (-0.30 * p, 0, 0.72 * p), None),
            "wing_r": ((0, 0, 0), (-0.30 * p, 0, -0.72 * p), None),
        }
        if has_rotor:
            d["spin"] = ((0, 0, 0), (0, 0, t * tau * 3.0), None)
        return d

    add_pose_action(arm, "Move", 24, 17, move)
    add_pose_action(arm, "Attack", 24, 13, attack)


def build_telemetry_drone():
    reset_scene()
    m_red = make_pbr_mat("DroneRed", (0.86, 0.12, 0.18, 1.0), metallic=0.45, roughness=0.28, coat=0.5)
    m_dark = make_pbr_mat("ChassisDark", (0.10, 0.11, 0.16, 1.0), metallic=0.72, roughness=0.34)
    m_chrome = make_pbr_mat("Chrome", (0.78, 0.84, 0.92, 1.0), metallic=0.92, roughness=0.18)
    m_eye = make_pbr_mat("LensGlow", (1.0, 0.42, 0.08, 1.0), emission_rgba=(1.0, 0.42, 0.08, 1.0), emission_strength=3.2)

    arm = create_armature(
        "TelemetryDrone",
        [
            ("body", (0, 0, 0.25), (0, 0, 0.65), None),
            ("wing_l", (-0.28, 0, 0.46), (-0.78, 0.08, 0.50), "body"),
            ("wing_r", (0.28, 0, 0.46), (0.78, 0.08, 0.50), "body"),
            ("spin", (0, 0, 0.72), (0, 0, 0.92), "body"),
        ],
    )
    parts = [
        (add_sphere("Fuselage", (0, 0.04, 0.46), (0.34, 0.46, 0.26), m_red), "body"),
        (add_cone("Stinger", (0, 0.52, 0.44), 0.14, 0.02, 0.34, m_dark, rot=(-1.62, 0, 0)), "body"),
        (add_cylinder("LensBezel", (0, -0.40, 0.46), 0.17, 0.12, m_chrome, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("LensEye", (0, -0.44, 0.46), (0.125, 0.08, 0.125), m_eye, 14, 10), "body"),
        (add_beveled_box("WingL", (-0.54, 0.06, 0.46), (0.52, 0.24, 0.055), m_dark, rot=(0, -0.15, 0.25), bevel_width=0.015), "wing_l"),
        (add_beveled_box("WingR", (0.54, 0.06, 0.46), (0.52, 0.24, 0.055), m_dark, rot=(0, 0.15, -0.25), bevel_width=0.015), "wing_r"),
        (add_sphere("PodL", (-0.76, 0.08, 0.46), (0.09, 0.16, 0.07), m_eye, 10, 8), "wing_l"),
        (add_sphere("PodR", (0.76, 0.08, 0.46), (0.09, 0.16, 0.07), m_eye, 10, 8), "wing_r"),
        (add_cylinder("Mast", (0, 0, 0.72), 0.045, 0.18, m_chrome), "spin"),
        (add_beveled_box("Blade1", (0, 0, 0.80), (0.98, 0.10, 0.025), m_chrome, bevel_width=0.008), "spin"),
        (add_beveled_box("Blade2", (0, 0, 0.80), (0.10, 0.98, 0.025), m_chrome, bevel_width=0.008), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.32, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "telemetry_drone.glb"), [arm, mesh])


def build_drm_lock():
    reset_scene()
    m_vault = make_pbr_mat("VaultViolet", (0.34, 0.16, 0.56, 1.0), metallic=0.68, roughness=0.30)
    m_gold = make_pbr_mat("TrimGold", (0.96, 0.74, 0.18, 1.0), metallic=0.88, roughness=0.22)
    m_chrome = make_pbr_mat("Chrome", (0.80, 0.86, 0.94, 1.0), metallic=0.92, roughness=0.18)
    m_eye = make_pbr_mat("KeyGlow", (1.0, 0.34, 0.12, 1.0), emission_rgba=(1.0, 0.34, 0.12, 1.0), emission_strength=3.0)
    m_dark = make_pbr_mat("DarkIron", (0.10, 0.11, 0.16, 1.0), metallic=0.8, roughness=0.38)

    arm = create_armature(
        "DrmLock",
        [
            ("body", (0, 0, 0.24), (0, 0, 0.92), None),
            ("arm_l", (-0.42, 0, 0.62), (-0.64, -0.05, 0.34), "body"),
            ("arm_r", (0.42, 0, 0.62), (0.64, -0.05, 0.34), "body"),
            ("leg_l", (-0.20, 0, 0.26), (-0.20, 0, 0.04), "body"),
            ("leg_r", (0.20, 0, 0.26), (0.20, 0, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("LockBody", (0, 0, 0.56), (0.72, 0.44, 0.64), m_vault, bevel_width=0.08, bevel_segs=3), "body"),
        (add_beveled_box("Belt", (0, 0, 0.34), (0.76, 0.48, 0.10), m_gold, bevel_width=0.03), "body"),
        (add_torus("Shackle", (0, 0, 0.90), 0.24, 0.075, m_chrome, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_beveled_box("Plate", (0, -0.22, 0.58), (0.34, 0.08, 0.36), m_dark, bevel_width=0.02), "body"),
        (add_sphere("KeyEye", (0, -0.27, 0.64), (0.095, 0.05, 0.095), m_eye, 12, 8), "body"),
        (add_cone("KeySlot", (0, -0.27, 0.50), 0.055, 0.025, 0.15, m_eye), "body"),
        (add_beveled_box("ShieldL", (-0.50, -0.06, 0.54), (0.20, 0.30, 0.42), m_chrome, bevel_width=0.04), "arm_l"),
        (add_beveled_box("ShieldR", (0.50, -0.06, 0.54), (0.20, 0.30, 0.42), m_chrome, bevel_width=0.04), "arm_r"),
        (add_beveled_box("BootL", (-0.21, -0.04, 0.12), (0.20, 0.30, 0.24), m_dark, bevel_width=0.04), "leg_l"),
        (add_beveled_box("BootR", (0.21, -0.04, 0.12), (0.20, 0.30, 0.24), m_dark, bevel_width=0.04), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.62, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, "drm_lock.glb"), [arm, mesh])


def build_bloatware_cube():
    reset_scene()
    m_gun = make_pbr_mat("Gunmetal", (0.18, 0.20, 0.26, 1.0), metallic=0.80, roughness=0.32)
    m_rust = make_pbr_mat("HeatOrange", (0.94, 0.32, 0.08, 1.0), metallic=0.35, roughness=0.36)
    m_glow = make_pbr_mat("FurnaceGlow", (1.0, 0.44, 0.06, 1.0), emission_rgba=(1.0, 0.44, 0.06, 1.0), emission_strength=3.2)
    m_chrome = make_pbr_mat("Chrome", (0.76, 0.82, 0.90, 1.0), metallic=0.90, roughness=0.22)

    arm = create_armature(
        "BloatwareCube",
        [
            ("body", (0, 0, 0.26), (0, 0, 1.02), None),
            ("arm_l", (-0.54, 0, 0.72), (-0.76, 0, 0.42), "body"),
            ("arm_r", (0.54, 0, 0.72), (0.76, 0, 0.42), "body"),
            ("leg_l", (-0.28, 0, 0.28), (-0.28, 0, 0.04), "body"),
            ("leg_r", (0.28, 0, 0.28), (0.28, 0, 0.04), "body"),
            ("spin", (0, 0.34, 0.78), (0, 0.56, 0.78), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Chassis", (0, 0, 0.62), (0.92, 0.68, 0.74), m_gun, bevel_width=0.09, bevel_segs=3), "body"),
        (add_beveled_box("HeadDome", (0, -0.02, 1.06), (0.62, 0.48, 0.28), m_rust, bevel_width=0.06), "body"),
        (add_beveled_box("VisorGlow", (0, -0.26, 1.06), (0.48, 0.08, 0.12), m_glow, bevel_width=0.015), "body"),
        (add_beveled_box("ChestVent", (0, -0.34, 0.62), (0.54, 0.08, 0.30), m_glow, bevel_width=0.02), "body"),
        (add_torus("FanRing", (0, 0.38, 0.76), 0.26, 0.055, m_chrome, rot=(math.pi * 0.5, 0, 0)), "spin"),
        (add_beveled_box("FanBlade1", (0, 0.38, 0.76), (0.46, 0.04, 0.09), m_chrome, bevel_width=0.01), "spin"),
        (add_beveled_box("FanBlade2", (0, 0.38, 0.76), (0.09, 0.04, 0.46), m_chrome, bevel_width=0.01), "spin"),
        (add_beveled_box("ShoulderL", (-0.60, 0, 0.68), (0.28, 0.44, 0.44), m_rust, bevel_width=0.05), "arm_l"),
        (add_beveled_box("ShoulderR", (0.60, 0, 0.68), (0.28, 0.44, 0.44), m_rust, bevel_width=0.05), "arm_r"),
        (add_beveled_box("LegL", (-0.28, -0.02, 0.14), (0.26, 0.36, 0.28), m_gun, bevel_width=0.05), "leg_l"),
        (add_beveled_box("LegR", (0.28, -0.02, 0.14), (0.26, 0.36, 0.28), m_gun, bevel_width=0.05), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.09, spinner=True)
    export_glb(os.path.join(OUT_DIR, "bloatware_cube.glb"), [arm, mesh])


def build_kernel_ogre():
    reset_scene()
    m_obs = make_pbr_mat("OgreObsidian", (0.08, 0.09, 0.13, 1.0), metallic=0.72, roughness=0.28)
    m_crim = make_pbr_mat("OgreCrimson", (0.86, 0.10, 0.20, 1.0), metallic=0.35, roughness=0.30, coat=0.45)
    m_glow = make_pbr_mat("CoreRed", (1.0, 0.22, 0.18, 1.0), emission_rgba=(1.0, 0.22, 0.18, 1.0), emission_strength=3.6)
    m_chrome = make_pbr_mat("Chrome", (0.76, 0.80, 0.88, 1.0), metallic=0.92, roughness=0.18)

    arm = create_armature(
        "KernelOgre",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.18), None),
            ("arm_l", (-0.64, 0, 0.88), (-0.86, -0.18, 0.48), "body"),
            ("arm_r", (0.64, 0, 0.88), (0.86, -0.18, 0.48), "body"),
            ("leg_l", (-0.30, 0, 0.34), (-0.30, 0, 0.04), "body"),
            ("leg_r", (0.30, 0, 0.34), (0.30, 0, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Torso", (0, 0, 0.72), (0.98, 0.64, 0.78), m_obs, bevel_width=0.10, bevel_segs=3), "body"),
        (add_sphere("ChestCore", (0, -0.34, 0.74), (0.24, 0.10, 0.24), m_glow, 16, 12), "body"),
        (add_sphere("Head", (0, -0.06, 1.24), (0.34, 0.32, 0.30), m_obs), "body"),
        (add_beveled_box("EyeL", (-0.14, -0.36, 1.26), (0.14, 0.06, 0.06), m_glow, rot=(0, 0.26, 0), bevel_width=0.01), "body"),
        (add_beveled_box("EyeR", (0.14, -0.36, 1.26), (0.14, 0.06, 0.06), m_glow, rot=(0, -0.26, 0), bevel_width=0.01), "body"),
        (add_cone("HornL", (-0.32, -0.04, 1.56), 0.11, 0.02, 0.44, m_crim, rot=(-0.22, -0.45, 0)), "body"),
        (add_cone("HornR", (0.32, -0.04, 1.56), 0.11, 0.02, 0.44, m_crim, rot=(-0.22, 0.45, 0)), "body"),
        (add_sphere("PauldronL", (-0.66, 0, 0.96), (0.28, 0.28, 0.26), m_crim), "arm_l"),
        (add_cylinder("CannonL", (-0.72, -0.28, 0.68), 0.12, 0.62, m_chrome, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_sphere("PauldronR", (0.66, 0, 0.96), (0.28, 0.28, 0.26), m_crim), "arm_r"),
        (add_cylinder("CannonR", (0.72, -0.28, 0.68), 0.12, 0.62, m_chrome, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_beveled_box("LegL", (-0.30, -0.02, 0.17), (0.28, 0.36, 0.34), m_obs, bevel_width=0.05), "leg_l"),
        (add_beveled_box("LegR", (0.30, -0.02, 0.17), (0.28, 0.36, 0.34), m_obs, bevel_width=0.05), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.56, bob_amp=0.11)
    export_glb(os.path.join(OUT_DIR, "kernel_ogre.glb"), [arm, mesh])


def build_dirty_wrap(root_variant=False):
    reset_scene()
    name = "DirtyWrapRoot" if root_variant else "DirtyWrapUnpriv"
    fname = "dirty_wrap_root.glb" if root_variant else "dirty_wrap_unpriv.glb"
    m_slime = make_pbr_mat(
        "ToxicSlime",
        (0.28, 0.92, 0.18, 1.0),
        metallic=0.08,
        roughness=0.18,
        coat=0.8,
        emission_rgba=(0.24, 0.85, 0.12, 1.0),
        emission_strength=0.45 if root_variant else 0.20,
    )
    m_iron = make_pbr_mat("CollarIron", (0.12, 0.14, 0.18, 1.0), metallic=0.82, roughness=0.32)
    m_eye = make_pbr_mat("SlimeEye", (1.0, 0.18, 0.20, 1.0), emission_rgba=(1.0, 0.18, 0.20, 1.0), emission_strength=3.0)
    m_crown = make_pbr_mat("RootGold", (1.0, 0.82, 0.18, 1.0), metallic=0.85, roughness=0.2, emission_rgba=(1.0, 0.82, 0.18, 1.0), emission_strength=1.4)

    arm = create_armature(
        name,
        [
            ("body", (0, 0, 0.22), (0, 0, 0.78), None),
            ("arm_l", (-0.38, 0, 0.50), (-0.60, 0, 0.30), "body"),
            ("arm_r", (0.38, 0, 0.50), (0.60, 0, 0.30), "body"),
            ("leg_l", (-0.22, 0, 0.22), (-0.22, 0, 0.04), "body"),
            ("leg_r", (0.22, 0, 0.22), (0.22, 0, 0.04), "body"),
        ],
    )
    parts = [
        (add_sphere("SlimeBlob", (0, 0, 0.48), (0.42, 0.38, 0.34), m_slime), "body"),
        (add_torus("Collar", (0, 0, 0.28), 0.36, 0.06, m_iron), "body"),
        (add_beveled_box("Visor", (0, -0.34, 0.54), (0.42, 0.10, 0.18), m_iron, bevel_width=0.025), "body"),
        (add_sphere("BioEye", (0, -0.40, 0.54), (0.10, 0.05, 0.08), m_eye, 12, 8), "body"),
        (add_capsule("LegL", (-0.24, 0, 0.13), 0.085, 0.14, m_iron), "leg_l"),
        (add_capsule("LegR", (0.24, 0, 0.13), 0.085, 0.14, m_iron), "leg_r"),
        (add_capsule("ArmL", (-0.46, -0.05, 0.44), 0.07, 0.20, m_iron, rot=(0.2, 0.55, 0)), "arm_l"),
        (add_capsule("ArmR", (0.46, -0.05, 0.44), 0.07, 0.20, m_iron, rot=(0.2, -0.55, 0)), "arm_r"),
    ]
    if root_variant:
        parts.append((add_cone("SpikeL", (-0.34, 0, 0.84), 0.12, 0.02, 0.38, m_iron, rot=(0, -0.45, 0)), "body"))
        parts.append((add_cone("SpikeR", (0.34, 0, 0.84), 0.12, 0.02, 0.38, m_iron, rot=(0, 0.45, 0)), "body"))
        parts.append((add_torus("RootCrown", (0, 0, 0.96), 0.30, 0.045, m_crown), "body"))
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.64, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, fname), [arm, mesh])


def build_root2shell_elite():
    reset_scene()
    m_obs = make_pbr_mat("ReaperObs", (0.06, 0.05, 0.10, 1.0), metallic=0.65, roughness=0.25)
    m_mag = make_pbr_mat("ReaperMagenta", (0.98, 0.14, 0.80, 1.0), emission_rgba=(0.98, 0.14, 0.80, 1.0), emission_strength=3.2)

    arm = create_armature(
        "Root2ShellElite",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.05), None),
            ("wing_l", (-0.30, 0.08, 0.72), (-0.92, 0.18, 0.92), "body"),
            ("wing_r", (0.30, 0.08, 0.72), (0.92, 0.18, 0.92), "body"),
            ("spin", (0, 0, 0.56), (0, 0, 0.76), "body"),
        ],
    )
    parts = [
        (add_cone("Cloak", (0, 0, 0.52), 0.40, 0.22, 0.72, m_obs), "body"),
        (add_sphere("Hood", (0, -0.04, 0.98), (0.28, 0.30, 0.28), m_obs), "body"),
        (add_beveled_box("EyeL", (-0.11, -0.31, 0.98), (0.12, 0.04, 0.045), m_mag, rot=(0, 0.28, 0), bevel_width=0.01), "body"),
        (add_beveled_box("EyeR", (0.11, -0.31, 0.98), (0.12, 0.04, 0.045), m_mag, rot=(0, -0.28, 0), bevel_width=0.01), "body"),
        (add_cone("ScytheL", (-0.64, 0.06, 0.74), 0.16, 0.02, 0.96, m_mag, rot=(0.2, -0.95, 0)), "wing_l"),
        (add_cone("ScytheR", (0.64, 0.06, 0.74), 0.16, 0.02, 0.96, m_mag, rot=(0.2, 0.95, 0)), "wing_r"),
        (add_torus("GlitchRing", (0, 0, 0.58), 0.62, 0.038, m_mag, rot=(0.55, 0, 0)), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.45, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "root2shell_elite.glb"), [arm, mesh])


def build_uaf_echo():
    reset_scene()
    m_cyan = make_pbr_mat("UafCyan", (0.18, 0.92, 1.0, 0.88), emission_rgba=(0.18, 0.92, 1.0, 1.0), emission_strength=2.6, alpha=0.88)
    m_vio = make_pbr_mat("UafViolet", (0.68, 0.24, 1.0, 1.0), emission_rgba=(0.68, 0.24, 1.0, 1.0), emission_strength=2.4)

    arm = create_armature(
        "UafEcho",
        [
            ("body", (0, 0, 0.22), (0, 0, 0.82), None),
            ("wing_l", (-0.28, 0, 0.52), (-0.58, 0, 0.52), "body"),
            ("wing_r", (0.28, 0, 0.52), (0.58, 0, 0.52), "body"),
            ("spin", (0, 0, 0.52), (0, 0, 0.72), "body"),
        ],
    )
    parts = [
        (add_cone("CrystalTop", (0, 0, 0.68), 0.28, 0.02, 0.44, m_cyan, verts=6), "body"),
        (add_cone("CrystalBot", (0, 0, 0.28), 0.28, 0.02, 0.44, m_vio, verts=6, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ShardL", (-0.48, 0, 0.52), 0.10, 0.015, 0.28, m_vio, verts=5, rot=(0, -1.2, 0)), "wing_l"),
        (add_cone("ShardR", (0.48, 0, 0.52), 0.10, 0.015, 0.28, m_vio, verts=5, rot=(0, 1.2, 0)), "wing_r"),
        (add_torus("DataRing", (0, 0, 0.50), 0.48, 0.032, m_cyan, rot=(0.45, 0.35, 0)), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.55, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "uaf_echo.glb"), [arm, mesh])


def build_boss_spider_mech():
    reset_scene()
    m_dark = make_pbr_mat("SpiderObs", (0.10, 0.11, 0.15, 1.0), metallic=0.80, roughness=0.28)
    m_crim = make_pbr_mat("SpiderCrim", (0.86, 0.10, 0.18, 1.0), metallic=0.45, roughness=0.26, coat=0.55)
    m_chrome = make_pbr_mat("Chrome", (0.80, 0.85, 0.92, 1.0), metallic=0.92, roughness=0.18)
    m_eye = make_pbr_mat("BossCore", (1.0, 0.28, 0.12, 1.0), emission_rgba=(1.0, 0.28, 0.12, 1.0), emission_strength=3.8)

    arm = create_armature(
        "SpiderMech",
        [
            ("body", (0, 0, 0.44), (0, 0, 1.15), None),
            ("arm_l", (-0.82, -0.22, 0.72), (-1.05, -0.65, 0.72), "body"),
            ("arm_r", (0.82, -0.22, 0.72), (1.05, -0.65, 0.72), "body"),
            ("leg_l", (-0.72, -0.38, 0.48), (-1.22, -0.62, 0.04), "body"),
            ("leg_r", (0.72, -0.38, 0.48), (1.22, -0.62, 0.04), "body"),
            ("leg_bl", (-0.72, 0.38, 0.48), (-1.22, 0.62, 0.04), "body"),
            ("leg_br", (0.72, 0.38, 0.48), (1.22, 0.62, 0.04), "body"),
            ("spin", (0, 0, 1.24), (0, 0, 1.48), "body"),
        ],
    )
    parts = [
        (add_sphere("LowerHull", (0, 0, 0.56), (0.98, 0.90, 0.42), m_dark), "body"),
        (add_sphere("TurretDome", (0, -0.05, 0.88), (0.68, 0.64, 0.42), m_crim), "body"),
        (add_cylinder("EyeRim", (0, -0.62, 0.86), 0.26, 0.16, m_chrome, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("CyclopsEye", (0, -0.69, 0.86), (0.20, 0.10, 0.20), m_eye, 16, 12), "body"),
        (add_cylinder("PodL", (-0.86, -0.28, 0.72), 0.17, 0.76, m_chrome, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_cylinder("PodR", (0.86, -0.28, 0.72), 0.17, 0.76, m_chrome, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_capsule("LegFL", (-0.98, -0.48, 0.28), 0.14, 0.66, m_crim, rot=(0.22, -0.78, 0)), "leg_l"),
        (add_capsule("LegFR", (0.98, -0.48, 0.28), 0.14, 0.66, m_crim, rot=(0.22, 0.78, 0)), "leg_r"),
        (add_capsule("LegBL", (-0.98, 0.48, 0.28), 0.14, 0.66, m_crim, rot=(-0.22, -0.78, 0)), "leg_bl"),
        (add_capsule("LegBR", (0.98, 0.48, 0.28), 0.14, 0.66, m_crim, rot=(-0.22, 0.78, 0)), "leg_br"),
        (add_torus("Radar", (0, 0, 1.32), 0.44, 0.055, m_eye), "spin"),
        (add_beveled_box("RadarBar", (0, 0, 1.32), (0.78, 0.08, 0.06), m_chrome, bevel_width=0.015), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.10, four_leg=True, spinner=True)
    export_glb(os.path.join(OUT_DIR, "boss_spider_mech.glb"), [arm, mesh])


def build_boss_drm_titan():
    reset_scene()
    m_vault = make_pbr_mat("TitanVault", (0.30, 0.12, 0.52, 1.0), metallic=0.72, roughness=0.28)
    m_gold = make_pbr_mat("TitanGold", (1.0, 0.78, 0.20, 1.0), metallic=0.88, roughness=0.20)
    m_chrome = make_pbr_mat("Chrome", (0.82, 0.87, 0.94, 1.0), metallic=0.92, roughness=0.16)
    m_eye = make_pbr_mat("Furnace", (1.0, 0.30, 0.10, 1.0), emission_rgba=(1.0, 0.30, 0.10, 1.0), emission_strength=3.8)
    m_dark = make_pbr_mat("Obsidian", (0.09, 0.09, 0.14, 1.0), metallic=0.8, roughness=0.35)

    arm = create_armature(
        "DrmTitan",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.24), None),
            ("arm_l", (-0.82, 0, 0.82), (-1.08, -0.22, 0.42), "body"),
            ("arm_r", (0.82, 0, 0.82), (1.08, -0.22, 0.42), "body"),
            ("leg_l", (-0.36, 0, 0.36), (-0.36, 0, 0.04), "body"),
            ("leg_r", (0.36, 0, 0.36), (0.36, 0, 0.04), "body"),
            ("spin", (0, 0, 1.28), (0, 0, 1.56), "body"),
        ],
    )
    parts = [
        (add_beveled_box("VaultTorso", (0, 0, 0.78), (1.36, 0.82, 1.02), m_vault, bevel_width=0.14, bevel_segs=3), "body"),
        (add_beveled_box("GoldTrim", (0, 0, 0.46), (1.42, 0.88, 0.14), m_gold, bevel_width=0.04), "body"),
        (add_sphere("CoreEye", (0, -0.44, 0.82), (0.34, 0.14, 0.34), m_eye, 18, 12), "body"),
        (add_torus("CrownShackle", (0, 0, 1.38), 0.56, 0.11, m_chrome, rot=(math.pi * 0.5, 0, 0)), "spin"),
        (add_sphere("GauntletL", (-0.96, -0.20, 0.68), (0.36, 0.38, 0.36), m_gold), "arm_l"),
        (add_sphere("GauntletR", (0.96, -0.20, 0.68), (0.36, 0.38, 0.36), m_gold), "arm_r"),
        (add_beveled_box("FootL", (-0.36, -0.06, 0.18), (0.36, 0.48, 0.36), m_dark, bevel_width=0.06), "leg_l"),
        (add_beveled_box("FootR", (0.36, -0.06, 0.18), (0.36, 0.48, 0.36), m_dark, bevel_width=0.06), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.12, spinner=True)
    export_glb(os.path.join(OUT_DIR, "boss_drm_titan.glb"), [arm, mesh])


def build_boss_root2shell_overlord():
    reset_scene()
    m_obs = make_pbr_mat("OverlordObs", (0.06, 0.05, 0.10, 1.0), metallic=0.72, roughness=0.24)
    m_mag = make_pbr_mat("OverlordMag", (0.98, 0.12, 0.84, 1.0), emission_rgba=(0.98, 0.12, 0.84, 1.0), emission_strength=3.6)
    m_red = make_pbr_mat("OverlordRed", (1.0, 0.24, 0.28, 1.0), emission_rgba=(1.0, 0.24, 0.28, 1.0), emission_strength=2.6)

    arm = create_armature(
        "Root2ShellOverlord",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.38), None),
            ("wing_l", (-0.42, 0.12, 0.94), (-1.45, 0.26, 1.24), "body"),
            ("wing_r", (0.42, 0.12, 0.94), (1.45, 0.26, 1.24), "body"),
            ("spin", (0, 0, 0.72), (0, 0, 0.96), "body"),
        ],
    )
    parts = [
        (add_cone("Torso", (0, 0, 0.76), 0.62, 0.34, 1.12, m_obs), "body"),
        (add_sphere("Head", (0, -0.06, 1.34), (0.38, 0.38, 0.36), m_obs), "body"),
        (add_beveled_box("Visor", (0, -0.40, 1.36), (0.56, 0.10, 0.16), m_mag, bevel_width=0.02), "body"),
        (add_cone("HornL", (-0.34, -0.04, 1.72), 0.12, 0.02, 0.46, m_mag, rot=(-0.18, -0.38, 0)), "body"),
        (add_cone("HornR", (0.34, -0.04, 1.72), 0.12, 0.02, 0.46, m_mag, rot=(-0.18, 0.38, 0)), "body"),
        # Massive winged cyber-blades
        (add_cone("WingMainL", (-0.98, 0.16, 1.02), 0.26, 0.03, 1.48, m_mag, rot=(0.18, -1.04, 0)), "wing_l"),
        (add_cone("WingSubL", (-0.72, 0.02, 0.64), 0.18, 0.02, 0.96, m_red, rot=(0.12, -0.78, 0)), "wing_l"),
        (add_cone("WingMainR", (0.98, 0.16, 1.02), 0.26, 0.03, 1.48, m_mag, rot=(0.18, 1.04, 0)), "wing_r"),
        (add_cone("WingSubR", (0.72, 0.02, 0.64), 0.18, 0.02, 0.96, m_red, rot=(0.12, 0.78, 0)), "wing_r"),
        # Dual orbiting rings
        (add_torus("Ring1", (0, 0, 0.74), 0.96, 0.055, m_mag, rot=(0.55, 0, 0)), "spin"),
        (add_torus("Ring2", (0, 0, 0.74), 0.80, 0.045, m_red, rot=(0, 0.72, 0)), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.42, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "boss_root2shell_overlord.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 11 rigged & animated Enemy/Boss .glb models...")
    build_telemetry_drone()
    build_drm_lock()
    build_bloatware_cube()
    build_kernel_ogre()
    build_dirty_wrap(False)
    build_dirty_wrap(True)
    build_root2shell_elite()
    build_uaf_echo()
    build_boss_spider_mech()
    build_boss_drm_titan()
    build_boss_root2shell_overlord()
