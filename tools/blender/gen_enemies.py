"""Generate all 11 high-detail sculpted, textured, rigged, animated Enemy & Boss .glb models.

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
    m_red = make_pbr_mat(
        "DroneRed", (0.86, 0.12, 0.18, 1.0), metallic=0.48, roughness=0.28, coat=0.55,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.2,
    )
    m_dark = make_pbr_mat(
        "ChassisDark", (0.10, 0.11, 0.16, 1.0), metallic=0.78, roughness=0.32,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.4,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.78, 0.84, 0.92, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.35, uv_scale=2.0,
    )
    m_eye = make_pbr_mat(
        "LensGlow", (1.0, 0.42, 0.08, 1.0),
        emission_rgba=(1.0, 0.42, 0.08, 1.0), emission_strength=3.5,
    )

    arm = create_armature(
        "TelemetryDrone",
        [
            ("body", (0, 0, 0.25), (0, 0, 0.65), None),
            ("wing_l", (-0.28, 0, 0.46), (-0.82, 0.08, 0.50), "body"),
            ("wing_r", (0.28, 0, 0.46), (0.82, 0.08, 0.50), "body"),
            ("spin", (0, 0, 0.72), (0, 0, 0.92), "body"),
        ],
    )
    wing_outline = [
        (0.0, 0.16), (0.22, 0.14), (0.58, -0.02), (0.54, -0.18), (0.18, -0.16), (0.0, -0.14),
    ]
    parts = [
        # Multi-panel stealth fuselage + rear turbine cowl + whip antenna
        (add_sphere("Fuselage", (0, 0.04, 0.46), (0.35, 0.48, 0.25), m_red, 22, 14), "body"),
        (add_beveled_box("SpinePlate", (0, 0.06, 0.66), (0.26, 0.54, 0.09), m_dark, bevel_width=0.022), "body"),
        (add_beveled_box("BellyPod", (0, 0.02, 0.24), (0.28, 0.42, 0.10), m_dark, bevel_width=0.02), "body"),
        (add_cone("Stinger", (0, 0.56, 0.44), 0.16, 0.04, 0.36, m_dark, verts=12, rot=(-1.62, 0, 0)), "body"),
        (add_torus("ExhaustRim", (0, 0.72, 0.43), 0.068, 0.018, m_chrome, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("ExhaustCore", (0, 0.72, 0.43), (0.055, 0.03, 0.055), m_eye, 10, 8), "body"),
        # Recessed multi-ring camera gimbal iris + side rangefinder
        (add_torus("GimbalOuter", (0, -0.40, 0.46), 0.18, 0.034, m_dark, major_seg=18, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_cylinder("LensBezel", (0, -0.42, 0.46), 0.15, 0.12, m_chrome, verts=16, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("LensEye", (0, -0.46, 0.46), (0.118, 0.075, 0.118), m_eye, 14, 10), "body"),
        (add_cylinder("Rangefinder", (0.25, -0.24, 0.52), 0.045, 0.18, m_chrome, verts=10, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("RangeGlow", (0.25, -0.34, 0.52), (0.032, 0.02, 0.032), m_eye, 8, 6), "body"),
        (add_curved_tube("Antenna", [(-0.18, 0.28, 0.68), (-0.22, 0.40, 0.90), (-0.26, 0.52, 1.04)], [0.018, 0.011, 0.005], m_chrome, verts=8), "body"),
        # Ducted coaxial rotor shroud + struts
        (add_torus("RotorShroud", (0, 0.0, 0.78), 0.54, 0.036, m_dark, major_seg=28, minor_seg=8), "body"),
        (add_beveled_box("Strut1", (-0.34, 0.0, 0.73), (0.34, 0.04, 0.03), m_chrome, rot=(0, -0.22, 0), bevel_width=0.006), "body"),
        (add_beveled_box("Strut2", (0.34, 0.0, 0.73), (0.34, 0.04, 0.03), m_chrome, rot=(0, 0.22, 0), bevel_width=0.006), "body"),
        # Swept aerodynamic wings + angled winglets + micro-missile pods
        (add_extruded_plate("WingL", (-0.24, 0.06, 0.46), wing_outline, 0.052, m_dark, rot=(0, 0.18, math.pi), bevel_width=0.012), "wing_l"),
        (add_beveled_box("WingletL", (-0.82, 0.08, 0.54), (0.04, 0.22, 0.20), m_red, rot=(0.2, -0.22, 0), bevel_width=0.008), "wing_l"),
        (add_cylinder("MissileL", (-0.56, -0.02, 0.37), 0.052, 0.28, m_chrome, verts=10, rot=(math.pi * 0.5, 0, 0)), "wing_l"),
        (add_sphere("PodL", (-0.56, -0.17, 0.37), (0.048, 0.055, 0.048), m_eye, 10, 8), "wing_l"),
        (add_extruded_plate("WingR", (0.24, 0.06, 0.46), wing_outline, 0.052, m_dark, rot=(0, -0.18, 0), bevel_width=0.012), "wing_r"),
        (add_beveled_box("WingletR", (0.82, 0.08, 0.54), (0.04, 0.22, 0.20), m_red, rot=(0.2, 0.22, 0), bevel_width=0.008), "wing_r"),
        (add_cylinder("MissileR", (0.56, -0.02, 0.37), 0.052, 0.28, m_chrome, verts=10, rot=(math.pi * 0.5, 0, 0)), "wing_r"),
        (add_sphere("PodR", (0.56, -0.17, 0.37), (0.048, 0.055, 0.048), m_eye, 10, 8), "wing_r"),
        # Pitched 4-blade coaxial rotor inside shroud
        (add_cylinder("Mast", (0, 0, 0.72), 0.05, 0.20, m_chrome, verts=12), "spin"),
        (add_beveled_box("Blade1", (0, 0, 0.79), (0.98, 0.095, 0.022), m_chrome, rot=(0.14, 0, 0), bevel_width=0.006), "spin"),
        (add_beveled_box("Blade2", (0, 0, 0.79), (0.095, 0.98, 0.022), m_chrome, rot=(0, 0.14, 0), bevel_width=0.006), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.28, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "telemetry_drone.glb"), [arm, mesh])


def build_drm_lock():
    reset_scene()
    m_vault = make_pbr_mat(
        "VaultViolet", (0.34, 0.16, 0.56, 1.0), metallic=0.70, roughness=0.28,
        surface="armor_panel", normal_strength=0.72, uv_scale=2.2,
    )
    m_gold = make_pbr_mat(
        "TrimGold", (0.96, 0.74, 0.18, 1.0), metallic=0.90, roughness=0.20,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.80, 0.86, 0.94, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.2,
    )
    m_eye = make_pbr_mat(
        "KeyGlow", (1.0, 0.34, 0.12, 1.0),
        emission_rgba=(1.0, 0.34, 0.12, 1.0), emission_strength=3.4,
    )
    m_dark = make_pbr_mat(
        "DarkIron", (0.10, 0.11, 0.16, 1.0), metallic=0.82, roughness=0.36,
        surface="concrete_hazard", normal_strength=0.55, uv_scale=2.4,
    )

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
        (add_beveled_box("LockBody", (0, 0, 0.56), (0.74, 0.46, 0.64), m_vault, bevel_width=0.075, bevel_segs=3), "body"),
        (add_beveled_box("Belt", (0, 0, 0.34), (0.79, 0.50, 0.10), m_gold, bevel_width=0.025), "body"),
        (add_beveled_box("TopCap", (0, 0, 0.87), (0.78, 0.48, 0.09), m_dark, bevel_width=0.022), "body"),
        # Thick ribbed U-shackle with bolted locking collars
        (add_curved_tube(
            "Shackle",
            [(-0.24, 0, 0.86), (-0.24, 0, 1.06), (-0.16, 0, 1.22), (0.0, 0, 1.28),
             (0.16, 0, 1.22), (0.24, 0, 1.06), (0.24, 0, 0.86)],
            [0.075, 0.075, 0.072, 0.072, 0.072, 0.075, 0.075], m_chrome, verts=12,
        ), "body"),
        (add_cylinder("CollarL", (-0.24, 0, 0.94), 0.115, 0.09, m_gold, verts=12), "body"),
        (add_cylinder("CollarR", (0.24, 0, 0.94), 0.115, 0.09, m_gold, verts=12), "body"),
        # Corner rivet plates + vault combination dial + recessed glowing keyhole
        (add_beveled_box("Plate", (0, -0.23, 0.58), (0.38, 0.08, 0.38), m_dark, bevel_width=0.022), "body"),
        (add_gear("VaultDial", (0, -0.275, 0.62), 0.165, 0.085, 8, 0.05, m_gold, rot=(math.pi * 0.5, 0, 0), bevel_width=0.008), "body"),
        (add_sphere("KeyEye", (0, -0.295, 0.62), (0.082, 0.045, 0.082), m_eye, 12, 8), "body"),
        (add_cone("KeySlot", (0, -0.295, 0.49), 0.050, 0.022, 0.14, m_eye), "body"),
        # Dual beveled riot shields with hazard glow bars & shoulder strobes
        (add_beveled_box("ShieldL", (-0.52, -0.06, 0.54), (0.18, 0.34, 0.46), m_chrome, bevel_width=0.036), "arm_l"),
        (add_beveled_box("ShieldBarL", (-0.52, -0.24, 0.54), (0.12, 0.035, 0.30), m_eye, bevel_width=0.008), "arm_l"),
        (add_sphere("StrobeL", (-0.48, 0.0, 0.80), (0.055, 0.055, 0.055), m_eye, 10, 8), "arm_l"),
        (add_beveled_box("ShieldR", (0.52, -0.06, 0.54), (0.18, 0.34, 0.46), m_chrome, bevel_width=0.036), "arm_r"),
        (add_beveled_box("ShieldBarR", (0.52, -0.24, 0.54), (0.12, 0.035, 0.30), m_eye, bevel_width=0.008), "arm_r"),
        (add_sphere("StrobeR", (0.48, 0.0, 0.80), (0.055, 0.055, 0.055), m_eye, 10, 8), "arm_r"),
        # Hydraulic piston legs + heavy treaded boots
        (add_cylinder("PistonL", (-0.21, 0.0, 0.24), 0.065, 0.18, m_chrome, verts=10), "leg_l"),
        (add_beveled_box("BootL", (-0.21, -0.05, 0.10), (0.21, 0.32, 0.20), m_dark, bevel_width=0.038), "leg_l"),
        (add_cylinder("PistonR", (0.21, 0.0, 0.24), 0.065, 0.18, m_chrome, verts=10), "leg_r"),
        (add_beveled_box("BootR", (0.21, -0.05, 0.10), (0.21, 0.32, 0.20), m_dark, bevel_width=0.038), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.62, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, "drm_lock.glb"), [arm, mesh])


def build_bloatware_cube():
    reset_scene()
    m_gun = make_pbr_mat(
        "Gunmetal", (0.17, 0.19, 0.25, 1.0), metallic=0.80, roughness=0.34,
        surface="concrete_hazard", normal_strength=0.72, uv_scale=2.0,
    )
    m_rust = make_pbr_mat(
        "HeatOrange", (0.94, 0.32, 0.08, 1.0), metallic=0.38, roughness=0.34,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "FurnaceGlow", (1.0, 0.44, 0.06, 1.0),
        emission_rgba=(1.0, 0.44, 0.06, 1.0), emission_strength=3.6,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.76, 0.82, 0.90, 1.0), metallic=0.90, roughness=0.22,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )

    arm = create_armature(
        "BloatwareCube",
        [
            ("body", (0, 0, 0.26), (0, 0, 1.02), None),
            ("arm_l", (-0.54, 0, 0.72), (-0.78, 0, 0.42), "body"),
            ("arm_r", (0.54, 0, 0.72), (0.78, 0, 0.42), "body"),
            ("leg_l", (-0.28, 0, 0.28), (-0.28, 0, 0.04), "body"),
            ("leg_r", (0.28, 0, 0.28), (0.28, 0, 0.04), "body"),
            ("spin", (0, 0.34, 0.72), (0, 0.56, 0.72), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Chassis", (0, 0, 0.62), (0.94, 0.68, 0.76), m_gun, bevel_width=0.08, bevel_segs=3), "body"),
        (add_beveled_box("HeadDome", (0, -0.02, 1.08), (0.64, 0.50, 0.28), m_rust, bevel_width=0.055), "body"),
        (add_beveled_box("VisorGlow", (0, -0.27, 1.08), (0.50, 0.08, 0.12), m_glow, bevel_width=0.015), "body"),
        (add_beveled_box("BrowBar", (0, -0.29, 1.15), (0.58, 0.09, 0.05), m_gun, bevel_width=0.012), "body"),
        # Cracked glowing furnace chest grille with iron bars
        (add_beveled_box("ChestVent", (0, -0.34, 0.60), (0.58, 0.08, 0.34), m_glow, bevel_width=0.018), "body"),
        (add_beveled_box("Bar1", (-0.16, -0.38, 0.60), (0.045, 0.05, 0.36), m_gun, bevel_width=0.008), "body"),
        (add_beveled_box("Bar2", (0.0, -0.38, 0.60), (0.045, 0.05, 0.36), m_gun, bevel_width=0.008), "body"),
        (add_beveled_box("Bar3", (0.16, -0.38, 0.60), (0.045, 0.05, 0.36), m_gun, bevel_width=0.008), "body"),
        # Twin industrial smokestacks
        (add_cylinder("StackL", (-0.34, 0.22, 1.24), 0.09, 0.42, m_chrome, verts=14, bevel_width=0.01), "body"),
        (add_torus("StackRimL", (-0.34, 0.22, 1.44), 0.095, 0.024, m_rust, major_seg=14, minor_seg=6), "body"),
        (add_cylinder("StackR", (0.34, 0.22, 1.24), 0.09, 0.42, m_chrome, verts=14, bevel_width=0.01), "body"),
        (add_torus("StackRimR", (0.34, 0.22, 1.44), 0.095, 0.024, m_rust, major_seg=14, minor_seg=6), "body"),
        # Caged rear cooling turbine with 6 angled blades
        (add_torus("FanRing", (0, 0.38, 0.72), 0.28, 0.055, m_chrome, major_seg=24, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "spin"),
        (add_cylinder("FanHub", (0, 0.38, 0.72), 0.08, 0.09, m_rust, verts=12, rot=(math.pi * 0.5, 0, 0)), "spin"),
        # Hazard-striped shoulder rams & heavy piston legs
        (add_beveled_box("ShoulderL", (-0.62, 0, 0.68), (0.28, 0.48, 0.46), m_rust, bevel_width=0.045), "arm_l"),
        (add_beveled_box("RamL", (-0.66, -0.25, 0.58), (0.24, 0.14, 0.28), m_chrome, bevel_width=0.025), "arm_l"),
        (add_beveled_box("ShoulderR", (0.62, 0, 0.68), (0.28, 0.48, 0.46), m_rust, bevel_width=0.045), "arm_r"),
        (add_beveled_box("RamR", (0.66, -0.25, 0.58), (0.24, 0.14, 0.28), m_chrome, bevel_width=0.025), "arm_r"),
        (add_cylinder("PistonL", (-0.28, 0.0, 0.26), 0.09, 0.16, m_chrome, verts=10), "leg_l"),
        (add_beveled_box("LegL", (-0.28, -0.02, 0.12), (0.27, 0.38, 0.24), m_gun, bevel_width=0.045), "leg_l"),
        (add_cylinder("PistonR", (0.28, 0.0, 0.26), 0.09, 0.16, m_chrome, verts=10), "leg_r"),
        (add_beveled_box("LegR", (0.28, -0.02, 0.12), (0.27, 0.38, 0.24), m_gun, bevel_width=0.045), "leg_r"),
    ]
    for i in range(6):
        ang = i * (math.tau / 6.0)
        parts.append((
            add_beveled_box(
                f"FanBlade{i}",
                (math.cos(ang) * 0.16, 0.38, 0.72 + math.sin(ang) * 0.16),
                (0.20, 0.032, 0.068), m_chrome, rot=(0.28, -ang, 0), bevel_width=0.008,
            ),
            "spin",
        ))

    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.09, spinner=True)
    export_glb(os.path.join(OUT_DIR, "bloatware_cube.glb"), [arm, mesh])


def build_kernel_ogre():
    reset_scene()
    m_obs = make_pbr_mat(
        "OgreObsidian", (0.08, 0.09, 0.14, 1.0), metallic=0.76, roughness=0.28,
        surface="armor_panel", normal_strength=0.72, uv_scale=2.2,
    )
    m_crim = make_pbr_mat(
        "OgreCrimson", (0.86, 0.10, 0.20, 1.0), metallic=0.38, roughness=0.28, coat=0.50,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "CoreRed", (1.0, 0.22, 0.18, 1.0),
        emission_rgba=(1.0, 0.22, 0.18, 1.0), emission_strength=3.8,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.76, 0.80, 0.88, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )

    arm = create_armature(
        "KernelOgre",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.18), None),
            ("arm_l", (-0.64, 0, 0.88), (-0.88, -0.22, 0.48), "body"),
            ("arm_r", (0.64, 0, 0.88), (0.88, -0.22, 0.48), "body"),
            ("leg_l", (-0.30, 0, 0.34), (-0.30, 0, 0.04), "body"),
            ("leg_r", (0.30, 0, 0.34), (0.30, 0, 0.04), "body"),
        ],
    )
    parts = [
        # Layered chest armor + caged glowing reactor core
        (add_beveled_box("Torso", (0, 0, 0.74), (1.00, 0.66, 0.78), m_obs, bevel_width=0.09, bevel_segs=3), "body"),
        (add_beveled_box("RibL", (-0.34, -0.34, 0.74), (0.20, 0.14, 0.56), m_crim, rot=(0, 0.2, 0), bevel_width=0.03), "body"),
        (add_beveled_box("RibR", (0.34, -0.34, 0.74), (0.20, 0.14, 0.56), m_crim, rot=(0, -0.2, 0), bevel_width=0.03), "body"),
        (add_torus("CoreRing", (0, -0.34, 0.74), 0.23, 0.048, m_chrome, major_seg=20, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("ChestCore", (0, -0.36, 0.74), (0.20, 0.09, 0.20), m_glow, 16, 12), "body"),
        # Dorsal heat vents
        (add_beveled_box("VentL", (-0.28, 0.36, 0.90), (0.22, 0.20, 0.42), m_obs, rot=(0.25, 0, 0), bevel_width=0.03), "body"),
        (add_beveled_box("VentR", (0.28, 0.36, 0.90), (0.22, 0.20, 0.42), m_obs, rot=(0.25, 0, 0), bevel_width=0.03), "body"),
        # Fierce horned oni-samurai helm + jaw grille + curved crimson horns
        (add_sphere("Head", (0, -0.06, 1.26), (0.35, 0.33, 0.30), m_obs, 20, 14), "body"),
        (add_beveled_box("JawMask", (0, -0.32, 1.13), (0.36, 0.14, 0.15), m_chrome, bevel_width=0.025), "body"),
        (add_beveled_box("EyeL", (-0.14, -0.37, 1.29), (0.14, 0.055, 0.055), m_glow, rot=(0, 0.28, 0), bevel_width=0.01), "body"),
        (add_beveled_box("EyeR", (0.14, -0.37, 1.29), (0.14, 0.055, 0.055), m_glow, rot=(0, -0.28, 0), bevel_width=0.01), "body"),
        (add_curved_tube("HornL", [(-0.24, -0.06, 1.44), (-0.42, -0.14, 1.62), (-0.48, -0.28, 1.82)], [0.105, 0.068, 0.018], m_crim, verts=10), "body"),
        (add_curved_tube("HornR", [(0.24, -0.06, 1.44), (0.42, -0.14, 1.62), (0.48, -0.28, 1.82)], [0.105, 0.068, 0.018], m_crim, verts=10), "body"),
        # Curved power cables connecting shoulders to torso
        (add_curved_tube("CableL", [(-0.42, 0.10, 1.05), (-0.56, 0.24, 1.12), (-0.64, 0.14, 0.98)], [0.036, 0.034, 0.036], m_glow, verts=8), "body"),
        (add_curved_tube("CableR", [(0.42, 0.10, 1.05), (0.56, 0.24, 1.12), (0.64, 0.14, 0.98)], [0.036, 0.034, 0.036], m_glow, verts=8), "body"),
        # Spiked pauldrons & multi-barrel rotary arm cannons
        (add_sphere("PauldronL", (-0.68, 0, 0.98), (0.29, 0.29, 0.25), m_crim, 18, 12), "arm_l"),
        (add_cone("SpikeL", (-0.82, 0, 1.22), 0.08, 0.015, 0.26, m_chrome, rot=(0, -0.5, 0)), "arm_l"),
        (add_cylinder("DrumL", (-0.74, -0.18, 0.68), 0.17, 0.34, m_obs, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_torus("ClampL", (-0.74, -0.56, 0.68), 0.14, 0.028, m_crim, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_sphere("PauldronR", (0.68, 0, 0.98), (0.29, 0.29, 0.25), m_crim, 18, 12), "arm_r"),
        (add_cone("SpikeR", (0.82, 0, 1.22), 0.08, 0.015, 0.26, m_chrome, rot=(0, 0.5, 0)), "arm_r"),
        (add_cylinder("DrumR", (0.74, -0.18, 0.68), 0.17, 0.34, m_obs, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_torus("ClampR", (0.74, -0.56, 0.68), 0.14, 0.028, m_crim, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        # Heavy hydraulic armored legs with knee guards
        (add_beveled_box("KneeL", (-0.30, -0.16, 0.30), (0.24, 0.12, 0.18), m_crim, bevel_width=0.025), "leg_l"),
        (add_beveled_box("LegL", (-0.30, -0.02, 0.15), (0.28, 0.38, 0.30), m_obs, bevel_width=0.045), "leg_l"),
        (add_beveled_box("KneeR", (0.30, -0.16, 0.30), (0.24, 0.12, 0.18), m_crim, bevel_width=0.025), "leg_r"),
        (add_beveled_box("LegR", (0.30, -0.02, 0.15), (0.28, 0.38, 0.30), m_obs, bevel_width=0.045), "leg_r"),
    ]
    for side, bname in ((-1.0, "arm_l"), (1.0, "arm_r")):
        cx = side * 0.74
        for dx, dz in ((-0.065, 0.065), (0.065, 0.065), (-0.065, -0.065), (0.065, -0.065)):
            parts.append((
                add_cylinder(f"Brl_{bname}_{dx}_{dz}", (cx + dx, -0.44, 0.68 + dz), 0.036, 0.44, m_chrome, verts=8, rot=(math.pi * 0.5, 0, 0)),
                bname,
            ))

    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.56, bob_amp=0.11)
    export_glb(os.path.join(OUT_DIR, "kernel_ogre.glb"), [arm, mesh])


def build_dirty_wrap(root_variant=False):
    reset_scene()
    name = "DirtyWrapRoot" if root_variant else "DirtyWrapUnpriv"
    fname = "dirty_wrap_root.glb" if root_variant else "dirty_wrap_unpriv.glb"
    m_slime = make_pbr_mat(
        "ToxicSlime", (0.28, 0.92, 0.18, 1.0), metallic=0.08, roughness=0.20, coat=0.85,
        emission_rgba=(0.24, 0.85, 0.12, 1.0), emission_strength=0.45 if root_variant else 0.22,
        surface="organic_slime", normal_strength=0.65, uv_scale=2.2,
    )
    m_iron = make_pbr_mat(
        "CollarIron", (0.12, 0.14, 0.19, 1.0), metallic=0.84, roughness=0.30,
        surface="concrete_hazard", normal_strength=0.60, uv_scale=2.4,
    )
    m_eye = make_pbr_mat(
        "SlimeEye", (1.0, 0.18, 0.20, 1.0),
        emission_rgba=(1.0, 0.18, 0.20, 1.0), emission_strength=3.4,
    )
    m_crown = make_pbr_mat(
        "RootGold", (1.0, 0.82, 0.18, 1.0), metallic=0.86, roughness=0.20,
        emission_rgba=(1.0, 0.82, 0.18, 1.0), emission_strength=1.5,
    )

    arm = create_armature(
        name,
        [
            ("body", (0, 0, 0.22), (0, 0, 0.78), None),
            ("arm_l", (-0.38, 0, 0.50), (-0.62, 0, 0.30), "body"),
            ("arm_r", (0.38, 0, 0.50), (0.62, 0, 0.30), "body"),
            ("leg_l", (-0.22, 0, 0.22), (-0.22, 0, 0.04), "body"),
            ("leg_r", (0.22, 0, 0.22), (0.22, 0, 0.04), "body"),
        ],
    )
    parts = [
        # Displaced oozing multi-lobe bio-slime body + side pustules
        (add_organic_blob("SlimeBlob", (0, 0, 0.50), (0.43, 0.39, 0.35), m_slime, bumps=7, seed=12 if root_variant else 5, amp=0.18), "body"),
        (add_sphere("Bubble1", (-0.30, 0.16, 0.74), (0.13, 0.13, 0.13), m_slime, 12, 8), "body"),
        (add_sphere("Bubble2", (0.26, 0.22, 0.68), (0.11, 0.11, 0.11), m_slime, 12, 8), "body"),
        (add_sphere("Bubble3", (0.04, 0.34, 0.54), (0.12, 0.10, 0.12), m_slime, 10, 8), "body"),
        # Bolted containment collar + coolant hoses + cracked biohazard visor
        (add_torus("Collar", (0, 0, 0.29), 0.38, 0.065, m_iron, major_seg=22, minor_seg=10), "body"),
        (add_curved_tube("HoseL", [(-0.34, 0.06, 0.32), (-0.42, 0.28, 0.56), (-0.22, 0.32, 0.74)], [0.032, 0.03, 0.032], m_iron, verts=8), "body"),
        (add_curved_tube("HoseR", [(0.34, 0.06, 0.32), (0.42, 0.28, 0.56), (0.22, 0.32, 0.74)], [0.032, 0.03, 0.032], m_iron, verts=8), "body"),
        (add_beveled_box("Visor", (0, -0.35, 0.54), (0.44, 0.10, 0.19), m_iron, bevel_width=0.025), "body"),
        (add_sphere("BioEye", (0, -0.41, 0.54), (0.105, 0.055, 0.085), m_eye, 12, 8), "body"),
        (add_capsule("LegL", (-0.24, 0, 0.13), 0.09, 0.14, m_iron), "leg_l"),
        (add_capsule("LegR", (0.24, 0, 0.13), 0.09, 0.14, m_iron), "leg_r"),
        (add_capsule("ArmL", (-0.48, -0.05, 0.44), 0.075, 0.22, m_iron, rot=(0.2, 0.55, 0)), "arm_l"),
        (add_capsule("ArmR", (0.48, -0.05, 0.44), 0.075, 0.22, m_iron, rot=(0.2, -0.55, 0)), "arm_r"),
    ]
    if root_variant:
        parts.extend([
            (add_cone("SpikeL", (-0.36, 0, 0.88), 0.13, 0.02, 0.44, m_iron, rot=(0, -0.48, 0)), "body"),
            (add_cone("SpikeR", (0.36, 0, 0.88), 0.13, 0.02, 0.44, m_iron, rot=(0, 0.48, 0)), "body"),
            (add_cylinder("VialL", (-0.16, 0.34, 0.72), 0.055, 0.26, m_slime, verts=10), "body"),
            (add_cylinder("VialR", (0.16, 0.34, 0.72), 0.055, 0.26, m_slime, verts=10), "body"),
            (add_torus("RootCrown", (0, 0, 0.96), 0.30, 0.045, m_crown, major_seg=22, minor_seg=8), "body"),
        ])
        for i in range(6):
            ang = i * (math.tau / 6.0)
            parts.append((
                add_cone(f"CrPt{i}", (math.cos(ang) * 0.29, math.sin(ang) * 0.29, 1.07), 0.048, 0.01, 0.18, m_crown, verts=6),
                "body",
            ))
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.64, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, fname), [arm, mesh])


def build_root2shell_elite():
    reset_scene()
    m_obs = make_pbr_mat(
        "ReaperObs", (0.06, 0.05, 0.10, 1.0), metallic=0.68, roughness=0.25,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.2,
    )
    m_mag = make_pbr_mat(
        "ReaperMagenta", (0.98, 0.14, 0.80, 1.0),
        emission_rgba=(0.98, 0.14, 0.80, 1.0), emission_strength=3.6,
    )

    arm = create_armature(
        "Root2ShellElite",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.05), None),
            ("wing_l", (-0.30, 0.08, 0.72), (-0.98, 0.18, 0.96), "body"),
            ("wing_r", (0.30, 0.08, 0.72), (0.98, 0.18, 0.96), "body"),
            ("spin", (0, 0, 0.56), (0, 0, 0.76), "body"),
        ],
    )
    scythe_outline = [
        (0.0, 0.10), (0.34, 0.28), (0.78, 0.12), (0.62, -0.02), (0.28, -0.10), (0.0, -0.04),
    ]
    cloak_profile = [(0.42, 0.18), (0.36, 0.38), (0.28, 0.62), (0.23, 0.82)]
    parts = [
        (add_lathe("Cloak", (0, 0, 0.0), cloak_profile, m_obs, verts=16), "body"),
        (add_sphere("Hood", (0, -0.04, 0.99), (0.29, 0.32, 0.29), m_obs, 18, 12), "body"),
        (add_beveled_box("PauldronL", (-0.30, 0.0, 0.80), (0.22, 0.26, 0.18), m_obs, rot=(0, -0.35, 0), bevel_width=0.03), "body"),
        (add_beveled_box("PauldronR", (0.30, 0.0, 0.80), (0.22, 0.26, 0.18), m_obs, rot=(0, 0.35, 0), bevel_width=0.03), "body"),
        (add_beveled_box("EyeL", (-0.11, -0.31, 0.98), (0.12, 0.04, 0.045), m_mag, rot=(0, 0.28, 0), bevel_width=0.01), "body"),
        (add_beveled_box("EyeR", (0.11, -0.31, 0.98), (0.12, 0.04, 0.045), m_mag, rot=(0, -0.28, 0), bevel_width=0.01), "body"),
        # Curved crescent energy scythe wings
        (add_curved_tube("HiltL", [(-0.24, 0.06, 0.72), (-0.54, 0.14, 0.88), (-0.86, 0.18, 0.92)], [0.042, 0.035, 0.022], m_obs, verts=8), "wing_l"),
        (add_extruded_plate("ScytheL", (-0.30, 0.10, 0.74), scythe_outline, 0.045, m_mag, rot=(1.35, 0.0, math.pi), bevel_width=0.012), "wing_l"),
        (add_curved_tube("HiltR", [(0.24, 0.06, 0.72), (0.54, 0.14, 0.88), (0.86, 0.18, 0.92)], [0.042, 0.035, 0.022], m_obs, verts=8), "wing_r"),
        (add_extruded_plate("ScytheR", (0.30, 0.10, 0.74), scythe_outline, 0.045, m_mag, rot=(1.35, 0.0, 0.0), bevel_width=0.012), "wing_r"),
    ]
    for i in range(4):
        ang = i * (math.tau / 4.0)
        parts.append((
            add_beveled_box(f"Tatter{i}", (math.cos(ang) * 0.34, math.sin(ang) * 0.34, 0.16), (0.14, 0.04, 0.24), m_obs, rot=(0.15, 0, ang), bevel_width=0.01),
            "body",
        ))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.45, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "root2shell_elite.glb"), [arm, mesh])


def build_uaf_echo():
    reset_scene()
    m_cyan = make_pbr_mat(
        "UafCyan", (0.18, 0.92, 1.0, 0.88),
        emission_rgba=(0.18, 0.92, 1.0, 1.0), emission_strength=2.8, alpha=0.88,
    )
    m_vio = make_pbr_mat(
        "UafViolet", (0.68, 0.24, 1.0, 1.0),
        emission_rgba=(0.68, 0.24, 1.0, 1.0), emission_strength=2.6,
    )
    m_obs = make_pbr_mat(
        "UafObs", (0.08, 0.08, 0.16, 1.0), metallic=0.82, roughness=0.20,
        surface="crystal_facet", normal_strength=0.75, uv_scale=2.2,
    )

    arm = create_armature(
        "UafEcho",
        [
            ("body", (0, 0, 0.22), (0, 0, 0.82), None),
            ("wing_l", (-0.28, 0, 0.52), (-0.62, 0, 0.52), "body"),
            ("wing_r", (0.28, 0, 0.52), (0.62, 0, 0.52), "body"),
            ("spin", (0, 0, 0.52), (0, 0, 0.72), "body"),
        ],
    )
    parts = [
        (add_faceted_crystal("InnerCore", (0, 0, 0.50), 0.18, 0.52, m_obs, sides=6, double_ended=True), "body"),
        (add_faceted_crystal("CrystalTop", (0, 0, 0.72), 0.28, 0.48, m_cyan, sides=6, double_ended=False), "body"),
        (add_faceted_crystal("CrystalBot", (0, 0, 0.28), 0.28, 0.48, m_vio, sides=6, rot=(math.pi, 0, 0), double_ended=False), "body"),
        (add_faceted_crystal("ShardL", (-0.50, 0, 0.52), 0.11, 0.34, m_vio, sides=5, rot=(0, -1.2, 0)), "wing_l"),
        (add_faceted_crystal("ShardR", (0.50, 0, 0.52), 0.11, 0.34, m_vio, sides=5, rot=(0, 1.2, 0)), "wing_r"),
        (add_faceted_crystal("MicroA", (0.44, 0.12, 0.56), 0.065, 0.18, m_cyan, sides=5, rot=(0.45, 0.25, 0)), "spin"),
        (add_faceted_crystal("MicroB", (-0.44, -0.12, 0.44), 0.065, 0.18, m_obs, sides=5, rot=(-0.45, -0.25, 0)), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.55, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "uaf_echo.glb"), [arm, mesh])


def build_boss_spider_mech():
    reset_scene()
    m_dark = make_pbr_mat(
        "SpiderObs", (0.10, 0.11, 0.15, 1.0), metallic=0.82, roughness=0.28,
        surface="armor_panel", normal_strength=0.75, uv_scale=2.0,
    )
    m_crim = make_pbr_mat(
        "SpiderCrim", (0.86, 0.10, 0.18, 1.0), metallic=0.45, roughness=0.26, coat=0.55,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.0,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.80, 0.85, 0.92, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.42, uv_scale=2.2,
    )
    m_eye = make_pbr_mat(
        "BossCore", (1.0, 0.28, 0.12, 1.0),
        emission_rgba=(1.0, 0.28, 0.12, 1.0), emission_strength=4.0,
    )

    arm = create_armature(
        "SpiderMech",
        [
            ("body", (0, 0, 0.44), (0, 0, 1.15), None),
            ("arm_l", (-0.82, -0.22, 0.72), (-1.10, -0.72, 0.72), "body"),
            ("arm_r", (0.82, -0.22, 0.72), (1.10, -0.72, 0.72), "body"),
            ("leg_l", (-0.72, -0.38, 0.48), (-1.30, -0.68, 0.04), "body"),
            ("leg_r", (0.72, -0.38, 0.48), (1.30, -0.68, 0.04), "body"),
            ("leg_bl", (-0.72, 0.38, 0.48), (-1.30, 0.68, 0.04), "body"),
            ("leg_br", (0.72, 0.38, 0.48), (1.30, 0.68, 0.04), "body"),
            ("spin", (0, 0, 1.24), (0, 0, 1.48), "body"),
        ],
    )
    parts = [
        # Octagonal armored lower hull + stepped turret dome
        (add_cylinder("LowerHull", (0, 0, 0.56), 0.96, 0.44, m_dark, verts=8, bevel_width=0.06), "body"),
        (add_sphere("TurretDome", (0, -0.05, 0.90), (0.70, 0.66, 0.42), m_crim, 24, 14), "body"),
        (add_torus("TurretRing", (0, -0.05, 0.78), 0.76, 0.055, m_chrome, major_seg=24, minor_seg=8), "body"),
        # Recessed central cannon lens + 6-optic spider eye cluster
        (add_cylinder("EyeRim", (0, -0.64, 0.88), 0.25, 0.16, m_chrome, verts=18, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("CyclopsEye", (0, -0.71, 0.88), (0.19, 0.095, 0.19), m_eye, 16, 12), "body"),
        (add_sphere("SubEyeL1", (-0.30, -0.58, 0.96), (0.065, 0.045, 0.065), m_eye, 10, 8), "body"),
        (add_sphere("SubEyeL2", (-0.38, -0.52, 0.86), (0.055, 0.040, 0.055), m_eye, 10, 8), "body"),
        (add_sphere("SubEyeR1", (0.30, -0.58, 0.96), (0.065, 0.045, 0.065), m_eye, 10, 8), "body"),
        (add_sphere("SubEyeR2", (0.38, -0.52, 0.86), (0.055, 0.040, 0.055), m_eye, 10, 8), "body"),
        # Dorsal twin missile pod racks
        (add_beveled_box("MissPodL", (-0.52, 0.36, 1.18), (0.28, 0.34, 0.22), m_dark, rot=(0.25, 0, 0), bevel_width=0.03), "body"),
        (add_beveled_box("MissPodR", (0.52, 0.36, 1.18), (0.28, 0.34, 0.22), m_dark, rot=(0.25, 0, 0), bevel_width=0.03), "body"),
        # Dual triple-barrel rotary plasma cannons
        (add_cylinder("PodL", (-0.88, -0.18, 0.72), 0.19, 0.42, m_dark, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_torus("ShroudL", (-0.88, -0.68, 0.72), 0.16, 0.032, m_crim, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_cylinder("PodR", (0.88, -0.18, 0.72), 0.19, 0.42, m_dark, verts=14, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_torus("ShroudR", (0.88, -0.68, 0.72), 0.16, 0.032, m_crim, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        # Spinning metallic parabolic radar dish
        (add_cone("RadarDish", (0, -0.04, 1.46), 0.10, 0.44, 0.18, m_chrome, verts=20, rot=(-0.65, 0, 0)), "spin"),
        (add_cone("RadarBacking", (0, 0.04, 1.42), 0.08, 0.40, 0.12, m_dark, verts=20, rot=(-0.65, 0, 0)), "spin"),
        (add_cylinder("RadarMast", (0, -0.18, 1.56), 0.028, 0.34, m_chrome, verts=8, rot=(-0.65, 0, 0)), "spin"),
        (add_sphere("RadarTip", (0, -0.28, 1.69), (0.055, 0.055, 0.055), m_eye, 10, 8), "spin"),
    ]
    for side, bname in ((-1.0, "arm_l"), (1.0, "arm_r")):
        for ang in (0.0, math.tau / 3.0, math.tau * 2.0 / 3.0):
            dx, dz = math.cos(ang) * 0.075, math.sin(ang) * 0.075
            parts.append((
                add_cylinder(f"Bar_{bname}_{ang:.1f}", (side * 0.88 + dx, -0.52, 0.72 + dz), 0.044, 0.56, m_chrome, verts=8, rot=(math.pi * 0.5, 0, 0)),
                bname,
            ))
    # 4 articulated 2-segment armored spider legs
    for sx, sy, bname in ((-1.0, -1.0, "leg_l"), (1.0, -1.0, "leg_r"), (-1.0, 1.0, "leg_bl"), (1.0, 1.0, "leg_br")):
        hip = (sx * 0.72, sy * 0.36, 0.54)
        knee = (sx * 1.18, sy * 0.62, 0.82)
        foot = (sx * 1.44, sy * 0.82, 0.04)
        parts.append((add_sphere(f"Hip_{bname}", hip, (0.14, 0.14, 0.14), m_dark, 10, 8), bname))
        parts.append((add_curved_tube(f"Fem_{bname}", [hip, knee], [0.11, 0.095], m_crim, verts=8), bname))
        parts.append((add_sphere(f"Knee_{bname}", knee, (0.12, 0.12, 0.12), m_chrome, 10, 8), bname))
        parts.append((add_curved_tube(f"Tib_{bname}", [knee, foot], [0.095, 0.045], m_dark, verts=8), bname))

    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.50, bob_amp=0.10, four_leg=True, spinner=True)
    export_glb(os.path.join(OUT_DIR, "boss_spider_mech.glb"), [arm, mesh])


def build_boss_drm_titan():
    reset_scene()
    m_vault = make_pbr_mat(
        "TitanVault", (0.30, 0.12, 0.52, 1.0), metallic=0.74, roughness=0.28,
        surface="armor_panel", normal_strength=0.78, uv_scale=2.0,
    )
    m_gold = make_pbr_mat(
        "TitanGold", (1.0, 0.78, 0.20, 1.0), metallic=0.90, roughness=0.20,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_chrome = make_pbr_mat(
        "Chrome", (0.82, 0.87, 0.94, 1.0), metallic=0.92, roughness=0.16,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.2,
    )
    m_eye = make_pbr_mat(
        "Furnace", (1.0, 0.30, 0.10, 1.0),
        emission_rgba=(1.0, 0.30, 0.10, 1.0), emission_strength=4.2,
    )
    m_dark = make_pbr_mat(
        "Obsidian", (0.09, 0.09, 0.14, 1.0), metallic=0.82, roughness=0.35,
        surface="concrete_hazard", normal_strength=0.60, uv_scale=2.2,
    )

    arm = create_armature(
        "DrmTitan",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.24), None),
            ("arm_l", (-0.82, 0, 0.82), (-1.12, -0.24, 0.42), "body"),
            ("arm_r", (0.82, 0, 0.82), (1.12, -0.24, 0.42), "body"),
            ("leg_l", (-0.36, 0, 0.36), (-0.36, 0, 0.04), "body"),
            ("leg_r", (0.36, 0, 0.36), (0.36, 0, 0.04), "body"),
            ("spin", (0, 0, 1.28), (0, 0, 1.56), "body"),
        ],
    )
    parts = [
        # Stepped cathedral-vault chest armor + battlements
        (add_beveled_box("VaultTorso", (0, 0, 0.80), (1.38, 0.84, 1.04), m_vault, bevel_width=0.12, bevel_segs=3), "body"),
        (add_beveled_box("GoldTrim", (0, 0, 0.46), (1.46, 0.90, 0.14), m_gold, bevel_width=0.038), "body"),
        (add_beveled_box("GoldTop", (0, 0, 1.26), (1.44, 0.88, 0.12), m_gold, bevel_width=0.032), "body"),
        (add_beveled_box("BatL", (-0.64, 0, 1.44), (0.30, 0.54, 0.28), m_dark, bevel_width=0.04), "body"),
        (add_beveled_box("BatR", (0.64, 0, 1.44), (0.30, 0.54, 0.28), m_dark, bevel_width=0.04), "body"),
        # Massive spoked bank-vault locking wheel over raging furnace core
        (add_gear("VaultWheel", (0, -0.44, 0.84), 0.44, 0.24, 8, 0.10, m_gold, rot=(math.pi * 0.5, 0, 0), bevel_width=0.015), "body"),
        (add_sphere("CoreEye", (0, -0.47, 0.84), (0.28, 0.12, 0.28), m_eye, 18, 12), "body"),
        # Giant spinning barbed padlock crown
        (add_curved_tube(
            "CrownShackle",
            [(-0.48, 0, 1.28), (-0.48, 0, 1.62), (-0.30, 0, 1.88), (0.0, 0, 1.98),
             (0.30, 0, 1.88), (0.48, 0, 1.62), (0.48, 0, 1.28)],
            [0.10, 0.10, 0.095, 0.095, 0.095, 0.10, 0.10], m_chrome, verts=12,
        ), "spin"),
        # Heavy knuckle-plated vault-door gauntlets & shackles
        (add_beveled_box("GauntL", (-0.98, -0.22, 0.68), (0.56, 0.62, 0.56), m_gold, bevel_width=0.08), "arm_l"),
        (add_torus("ShkL", (-0.98, -0.22, 0.68), 0.38, 0.045, m_eye, major_seg=16, minor_seg=6), "arm_l"),
        (add_beveled_box("GauntR", (0.98, -0.22, 0.68), (0.56, 0.62, 0.56), m_gold, bevel_width=0.08), "arm_r"),
        (add_torus("ShkR", (0.98, -0.22, 0.68), 0.38, 0.045, m_eye, major_seg=16, minor_seg=6), "arm_r"),
        # Towering siege greaves
        (add_beveled_box("KneeL", (-0.36, -0.24, 0.32), (0.34, 0.14, 0.22), m_gold, bevel_width=0.03), "leg_l"),
        (add_beveled_box("FootL", (-0.36, -0.06, 0.16), (0.38, 0.50, 0.32), m_dark, bevel_width=0.055), "leg_l"),
        (add_beveled_box("KneeR", (0.36, -0.24, 0.32), (0.34, 0.14, 0.22), m_gold, bevel_width=0.03), "leg_r"),
        (add_beveled_box("FootR", (0.36, -0.06, 0.16), (0.38, 0.50, 0.32), m_dark, bevel_width=0.055), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.12, spinner=True)
    export_glb(os.path.join(OUT_DIR, "boss_drm_titan.glb"), [arm, mesh])


def build_boss_root2shell_overlord():
    reset_scene()
    m_obs = make_pbr_mat(
        "OverlordObs", (0.06, 0.05, 0.10, 1.0), metallic=0.76, roughness=0.22,
        surface="armor_panel", normal_strength=0.75, uv_scale=2.0,
    )
    m_mag = make_pbr_mat(
        "OverlordMag", (0.98, 0.12, 0.84, 1.0),
        emission_rgba=(0.98, 0.12, 0.84, 1.0), emission_strength=3.8,
    )
    m_red = make_pbr_mat(
        "OverlordRed", (1.0, 0.24, 0.28, 1.0),
        emission_rgba=(1.0, 0.24, 0.28, 1.0), emission_strength=2.9,
    )
    m_gold = make_pbr_mat(
        "OverlordGold", (1.0, 0.82, 0.26, 1.0), metallic=0.90, roughness=0.18,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )

    arm = create_armature(
        "Root2ShellOverlord",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.38), None),
            ("wing_l", (-0.42, 0.12, 0.94), (-1.56, 0.26, 1.24), "body"),
            ("wing_r", (0.42, 0.12, 0.94), (1.56, 0.26, 1.24), "body"),
            ("spin", (0, 0, 0.72), (0, 0, 0.96), "body"),
        ],
    )
    feather_outline = [
        (0.0, 0.06), (0.36, 0.14), (0.96, 0.04), (0.68, -0.09), (0.18, -0.10), (0.0, -0.04),
    ]
    torso_profile = [(0.52, 0.24), (0.40, 0.56), (0.48, 0.88), (0.38, 1.16), (0.20, 1.24)]
    parts = [
        # Sculpted armored breastplate + sternum core + shadow mantle
        (add_lathe("Torso", (0, 0, 0.0), torso_profile, m_obs, verts=18), "body"),
        (add_beveled_box("ChestPlate", (0, -0.34, 0.88), (0.62, 0.20, 0.44), m_gold, bevel_width=0.04), "body"),
        (add_faceted_crystal("SternumCore", (0, -0.46, 0.90), 0.16, 0.38, m_mag, sides=6), "body"),
        # Horned obsidian crown-helm + blazing visor
        (add_sphere("Head", (0, -0.06, 1.36), (0.38, 0.38, 0.36), m_obs, 20, 14), "body"),
        (add_beveled_box("Visor", (0, -0.40, 1.38), (0.58, 0.10, 0.15), m_mag, bevel_width=0.02), "body"),
        (add_curved_tube("HornL", [(-0.26, -0.06, 1.56), (-0.44, -0.08, 1.82), (-0.52, 0.04, 2.04)], [0.11, 0.068, 0.018], m_mag, verts=10), "body"),
        (add_curved_tube("HornR", [(0.26, -0.06, 1.56), (0.44, -0.08, 1.82), (0.52, 0.04, 2.04)], [0.11, 0.068, 0.018], m_mag, verts=10), "body"),
        # 6-feathered articulated plasma cyber-wings (3 layered feathers per side!)
        (add_curved_tube("SpineL", [(-0.32, 0.14, 0.98), (-0.82, 0.22, 1.24), (-1.42, 0.28, 1.18)], [0.08, 0.06, 0.028], m_obs, verts=8), "wing_l"),
        (add_extruded_plate("FeaL1", (-0.46, 0.16, 1.10), feather_outline, 0.045, m_mag, rot=(1.38, 0.18, math.pi), bevel_width=0.012), "wing_l"),
        (add_extruded_plate("FeaL2", (-0.42, 0.14, 0.84), feather_outline, 0.042, m_red, rot=(1.32, -0.06, math.pi), bevel_width=0.012), "wing_l"),
        (add_extruded_plate("FeaL3", (-0.36, 0.12, 0.58), feather_outline, 0.038, m_mag, rot=(1.26, -0.32, math.pi), bevel_width=0.012), "wing_l"),
        (add_curved_tube("SpineR", [(0.32, 0.14, 0.98), (0.82, 0.22, 1.24), (1.42, 0.28, 1.18)], [0.08, 0.06, 0.028], m_obs, verts=8), "wing_r"),
        (add_extruded_plate("FeaR1", (0.46, 0.16, 1.10), feather_outline, 0.045, m_mag, rot=(1.38, -0.18, 0.0), bevel_width=0.012), "wing_r"),
        (add_extruded_plate("FeaR2", (0.42, 0.14, 0.84), feather_outline, 0.042, m_red, rot=(1.32, 0.06, 0.0), bevel_width=0.012), "wing_r"),
        (add_extruded_plate("FeaR3", (0.36, 0.12, 0.58), feather_outline, 0.038, m_mag, rot=(1.26, 0.32, 0.0), bevel_width=0.012), "wing_r"),
        # 3 small floating dark-obsidian crown shards orbiting above the shoulders
        (add_faceted_crystal("CrownShard0", (0.0, 0.26, 1.98), 0.09, 0.32, m_obs, sides=5, rot=(0.25, 0.0, 0.0)), "spin"),
        (add_faceted_crystal("CrownShard1", (-0.42, 0.08, 1.88), 0.08, 0.28, m_obs, sides=5, rot=(-0.22, 0.28, 0.35)), "spin"),
        (add_faceted_crystal("CrownShard2", (0.42, 0.08, 1.88), 0.08, 0.28, m_obs, sides=5, rot=(-0.22, -0.28, -0.35)), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.40, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "boss_root2shell_overlord.glb"), [arm, mesh])


def build_fork_bomb_imp():
    """Hunched orange-crimson gremlin with forked horns holding a pulsing fuse bomb."""
    reset_scene()
    m_skin = make_pbr_mat(
        "ImpOrange", (0.94, 0.28, 0.12, 1.0), metallic=0.18, roughness=0.40, coat=0.35,
        surface="chitin_scale", normal_strength=0.55, uv_scale=2.2,
    )
    m_dark = make_pbr_mat(
        "ImpChar", (0.14, 0.11, 0.13, 1.0), metallic=0.68, roughness=0.34,
        surface="armor_panel", normal_strength=0.50, uv_scale=2.2,
    )
    m_horn = make_pbr_mat("ImpHorn", (0.96, 0.88, 0.68, 1.0), roughness=0.36)
    m_glow = make_pbr_mat(
        "ImpFuse", (1.0, 0.66, 0.10, 1.0),
        emission_rgba=(1.0, 0.58, 0.08, 1.0), emission_strength=3.6,
    )
    arm = create_armature("ForkBombImp", [
        ("body", (0, 0, 0.28), (0, -0.06, 0.82), None),
        ("leg_l", (-0.18, 0, 0.30), (-0.20, 0, 0.04), "body"),
        ("leg_r", (0.18, 0, 0.30), (0.20, 0, 0.04), "body"),
        ("arm_l", (-0.30, -0.04, 0.62), (-0.36, -0.32, 0.56), "body"),
        ("arm_r", (0.30, -0.04, 0.62), (0.36, -0.32, 0.56), "body"),
    ])
    parts = [
        (add_sphere("Torso", (0, 0.04, 0.52), (0.32, 0.28, 0.30), m_skin, 16, 12, rot=(0.24, 0, 0)), "body"),
        (add_beveled_box("Vest", (0, 0.08, 0.56), (0.50, 0.34, 0.24), m_dark, rot=(0.22, 0, 0), bevel_width=0.04), "body"),
        (add_sphere("Head", (0, -0.14, 0.86), (0.27, 0.24, 0.24), m_skin, 16, 12), "body"),
        (add_sphere("EyeL", (-0.11, -0.34, 0.89), (0.068, 0.045, 0.055), m_glow, 10, 8), "body"),
        (add_sphere("EyeR", (0.11, -0.34, 0.89), (0.068, 0.045, 0.055), m_glow, 10, 8), "body"),
        # Forked horns (signature silhouette!)
        (add_curved_tube("HornL", [(-0.18, -0.10, 1.00), (-0.34, -0.06, 1.24), (-0.42, -0.14, 1.44)], [0.065, 0.042, 0.012], m_horn, verts=8), "body"),
        (add_curved_tube("HornLProng", [(-0.28, -0.08, 1.18), (-0.22, -0.18, 1.38)], [0.036, 0.010], m_horn, verts=7), "body"),
        (add_curved_tube("HornR", [(0.18, -0.10, 1.00), (0.34, -0.06, 1.24), (0.42, -0.14, 1.44)], [0.065, 0.042, 0.012], m_horn, verts=8), "body"),
        (add_curved_tube("HornRProng", [(0.28, -0.08, 1.18), (0.22, -0.18, 1.38)], [0.036, 0.010], m_horn, verts=7), "body"),
        # Pulsing fuse bomb held in front by both arms
        (add_sphere("Bomb", (0, -0.38, 0.56), (0.21, 0.21, 0.21), m_dark, 14, 10), "body"),
        (add_torus("BombBand", (0, -0.38, 0.56), 0.215, 0.025, m_glow, major_seg=18, minor_seg=6), "body"),
        (add_cylinder("BombCap", (0, -0.38, 0.77), 0.065, 0.06, m_dark, verts=10), "body"),
        (add_sphere("Spark", (0, -0.44, 0.89), (0.075, 0.075, 0.075), m_glow, 10, 8), "body"),
        (add_capsule("LegL", (-0.18, 0.0, 0.17), 0.095, 0.22, m_dark, verts=10), "leg_l"),
        (add_capsule("LegR", (0.18, 0.0, 0.17), 0.095, 0.22, m_dark, verts=10), "leg_r"),
        (add_capsule("ArmL", (-0.28, -0.22, 0.58), 0.075, 0.28, m_skin, verts=10, rot=(1.25, 0, -0.38)), "arm_l"),
        (add_capsule("ArmR", (0.28, -0.22, 0.58), 0.075, 0.28, m_skin, verts=10, rot=(1.25, 0, 0.38)), "arm_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.68, bob_amp=0.12)
    export_glb(os.path.join(OUT_DIR, "fork_bomb_imp.glb"), [arm, mesh])


def build_crypto_miner_rig():
    """Quadrupedal industrial GPU-rack walker with spinning amber fans, copper pipes & twin cannons."""
    reset_scene()
    m_frame = make_pbr_mat(
        "MinerSteel", (0.16, 0.18, 0.23, 1.0), metallic=0.84, roughness=0.32,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.2,
    )
    m_copper = make_pbr_mat(
        "MinerCopper", (0.86, 0.48, 0.20, 1.0), metallic=0.88, roughness=0.24,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_amber = make_pbr_mat(
        "MinerAmber", (1.0, 0.72, 0.10, 1.0),
        emission_rgba=(1.0, 0.68, 0.08, 1.0), emission_strength=3.0,
    )
    m_dark = make_pbr_mat("MinerDark", (0.09, 0.10, 0.14, 1.0), metallic=0.78, roughness=0.38)
    arm = create_armature("CryptoMinerRig", [
        ("body", (0, 0, 0.48), (0, 0, 1.10), None),
        ("leg_l", (-0.48, -0.32, 0.48), (-0.64, -0.44, 0.04), "body"),
        ("leg_r", (0.48, -0.32, 0.48), (0.64, -0.44, 0.04), "body"),
        ("leg_bl", (-0.48, 0.34, 0.48), (-0.64, 0.46, 0.04), "body"),
        ("leg_br", (0.48, 0.34, 0.48), (0.64, 0.46, 0.04), "body"),
        ("arm_l", (-0.54, -0.10, 0.96), (-0.54, -0.68, 0.96), "body"),
        ("arm_r", (0.54, -0.10, 0.96), (0.54, -0.68, 0.96), "body"),
        ("spin", (0, -0.50, 0.74), (0, -0.58, 0.74), "body"),
    ])
    parts = [
        (add_beveled_box("Chassis", (0, 0, 0.72), (0.98, 0.88, 0.56), m_frame, bevel_width=0.06), "body"),
        (add_beveled_box("TopRack", (0, 0.08, 1.06), (0.86, 0.62, 0.24), m_dark, bevel_width=0.04), "body"),
        # 3 front GPU intake housings + spinning fan hub
        (add_torus("FanRingC", (0, -0.46, 0.74), 0.16, 0.032, m_amber, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_torus("FanRingL", (-0.34, -0.46, 0.74), 0.13, 0.028, m_copper, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_torus("FanRingR", (0.34, -0.46, 0.74), 0.13, 0.028, m_copper, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_gear("FanBladeC", (0, -0.49, 0.74), 0.135, 0.055, 6, 0.06, m_amber, rot=(math.pi * 0.5, 0, 0)), "spin"),
        # Copper heatpipes arching over chassis
        (add_curved_tube("PipeL", [(-0.28, -0.24, 1.18), (-0.28, 0.08, 1.38), (-0.28, 0.42, 1.02)], [0.055, 0.055, 0.055], m_copper, verts=8), "body"),
        (add_curved_tube("PipeR", [(0.28, -0.24, 1.18), (0.28, 0.08, 1.38), (0.28, 0.42, 1.02)], [0.055, 0.055, 0.055], m_copper, verts=8), "body"),
        # Twin dorsal breaker cannons
        (add_cylinder("CanL", (-0.54, -0.42, 0.96), 0.085, 0.62, m_copper, verts=12, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_sphere("MuzL", (-0.54, -0.74, 0.96), (0.065, 0.065, 0.065), m_amber, 8, 6), "arm_l"),
        (add_cylinder("CanR", (0.54, -0.42, 0.96), 0.085, 0.62, m_copper, verts=12, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_sphere("MuzR", (0.54, -0.74, 0.96), (0.065, 0.065, 0.065), m_amber, 8, 6), "arm_r"),
        # 4 heavy mechanical legs
        (add_capsule("LegFL", (-0.56, -0.36, 0.28), 0.11, 0.36, m_dark, verts=10, rot=(0.24, -0.28, 0)), "leg_l"),
        (add_capsule("LegFR", (0.56, -0.36, 0.28), 0.11, 0.36, m_dark, verts=10, rot=(0.24, 0.28, 0)), "leg_r"),
        (add_capsule("LegBL", (-0.56, 0.38, 0.28), 0.11, 0.36, m_dark, verts=10, rot=(-0.24, -0.28, 0)), "leg_bl"),
        (add_capsule("LegBR", (0.56, 0.38, 0.28), 0.11, 0.36, m_dark, verts=10, rot=(-0.24, 0.28, 0)), "leg_br"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.45, bob_amp=0.07, four_leg=True, spinner=True)
    export_glb(os.path.join(OUT_DIR, "crypto_miner_rig.glb"), [arm, mesh])


def build_ransomware_warden():
    """Tall obsidian-gold cloaked warden with rotating cipher-wheel halo and key-halberd."""
    reset_scene()
    m_obs = make_pbr_mat(
        "WardenObs", (0.10, 0.09, 0.16, 1.0), metallic=0.76, roughness=0.26, coat=0.55,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.2,
    )
    m_gold = make_pbr_mat(
        "WardenGold", (0.98, 0.78, 0.18, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )
    m_glow = make_pbr_mat(
        "WardenGlow", (1.0, 0.62, 0.12, 1.0),
        emission_rgba=(1.0, 0.62, 0.12, 1.0), emission_strength=3.2,
    )
    arm = create_armature("RansomwareWarden", [
        ("body", (0, 0, 0.40), (0, 0, 1.55), None),
        ("leg_l", (-0.18, 0, 0.42), (-0.18, 0, 0.02), "body"),
        ("leg_r", (0.18, 0, 0.42), (0.18, 0, 0.02), "body"),
        ("arm_l", (-0.42, 0, 1.18), (-0.52, -0.34, 0.90), "body"),
        ("arm_r", (0.42, 0, 1.18), (0.54, -0.36, 0.92), "body"),
        ("spin", (0, 0.28, 1.38), (0, 0.36, 1.38), "body"),
    ])
    cloak_profile = [(0.52, 0.06), (0.44, 0.46), (0.36, 0.92), (0.42, 1.18), (0.22, 1.34)]
    parts = [
        (add_lathe("Cloak", (0, 0, 0.0), cloak_profile, m_obs, verts=16), "body"),
        (add_beveled_box("PauldronL", (-0.42, 0, 1.24), (0.32, 0.36, 0.22), m_gold, rot=(0, -0.32, 0), bevel_width=0.04), "body"),
        (add_beveled_box("PauldronR", (0.42, 0, 1.24), (0.32, 0.36, 0.22), m_gold, rot=(0, 0.32, 0), bevel_width=0.04), "body"),
        (add_faceted_crystal("LockCore", (0, -0.38, 0.94), 0.14, 0.32, m_glow, sides=6), "body"),
        (add_sphere("Hood", (0, -0.02, 1.50), (0.28, 0.30, 0.28), m_obs, 16, 12), "body"),
        (add_beveled_box("Visor", (0, -0.26, 1.50), (0.36, 0.08, 0.09), m_glow, bevel_width=0.02), "body"),
        # Rotating cipher-wheel halo behind shoulders
        (add_gear("CipherWheel", (0, 0.32, 1.38), 0.72, 0.50, 10, 0.09, m_gold, rot=(math.pi * 0.5, 0, 0)), "spin"),
        (add_torus("CipherGlow", (0, 0.32, 1.38), 0.58, 0.032, m_glow, major_seg=22, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "spin"),
        # Key-halberd carried in right arm
        (add_cylinder("Staff", (0.56, -0.28, 1.02), 0.042, 1.72, m_gold, verts=10), "arm_r"),
        (add_torus("KeyBow", (0.56, -0.28, 1.94), 0.16, 0.036, m_glow, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_beveled_box("KeyBlade", (0.56, -0.44, 1.62), (0.06, 0.28, 0.26), m_gold, bevel_width=0.015), "arm_r"),
        (add_capsule("ArmL", (-0.44, -0.14, 0.96), 0.095, 0.38, m_obs, verts=10, rot=(0.65, 0, -0.20)), "arm_l"),
        (add_capsule("LegL", (-0.18, 0, 0.20), 0.10, 0.28, m_obs, verts=8), "leg_l"),
        (add_capsule("LegR", (0.18, 0, 0.20), 0.10, 0.28, m_obs, verts=8), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.38, bob_amp=0.05, spinner=True)
    export_glb(os.path.join(OUT_DIR, "ransomware_warden.glb"), [arm, mesh])


def build_packet_siphon():
    """Hovering cobalt-violet manta-leech with articulated fiber-optic wings & siphon mouth."""
    reset_scene()
    m_body = make_pbr_mat(
        "SiphonCobalt", (0.18, 0.20, 0.62, 1.0), metallic=0.58, roughness=0.22, coat=0.65,
        surface="chitin_scale", normal_strength=0.55, uv_scale=2.2,
    )
    m_violet = make_pbr_mat(
        "SiphonViolet", (0.64, 0.22, 0.98, 1.0),
        emission_rgba=(0.64, 0.22, 0.98, 1.0), emission_strength=2.8,
    )
    m_cyan = make_pbr_mat(
        "SiphonCyan", (0.18, 0.92, 1.0, 1.0),
        emission_rgba=(0.18, 0.92, 1.0, 1.0), emission_strength=2.6,
    )
    arm = create_armature("PacketSiphon", [
        ("body", (0, 0, 0.20), (0, -0.45, 0.25), None),
        ("wing_l", (-0.28, 0.0, 0.22), (-1.05, 0.18, 0.28), "body"),
        ("wing_r", (0.28, 0.0, 0.22), (1.05, 0.18, 0.28), "body"),
    ])
    wing_pts = [(0.0, 0.28), (0.58, 0.16), (0.96, -0.22), (0.44, -0.34), (0.0, -0.22)]
    parts = [
        (add_sphere("Mantle", (0, 0.0, 0.20), (0.36, 0.62, 0.20), m_body, 18, 12), "body"),
        (add_cone("Mouth", (0, -0.62, 0.18), 0.16, 0.08, 0.28, m_cyan, verts=12, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("Core", (0, 0.02, 0.34), (0.16, 0.28, 0.10), m_violet, 12, 8), "body"),
        (add_curved_tube("Tail1", [(0, 0.52, 0.18), (-0.10, 0.92, 0.14), (0.04, 1.28, 0.20)], [0.07, 0.042, 0.014], m_body, verts=8), "body"),
        (add_curved_tube("Tail2", [(0, 0.52, 0.18), (0.12, 0.88, 0.22), (-0.06, 1.20, 0.14)], [0.055, 0.032, 0.012], m_violet, verts=8), "body"),
        (add_extruded_plate("WingL", (-0.28, 0.02, 0.22), wing_pts, 0.06, m_body, rot=(0, 0, math.pi), bevel_width=0.016), "wing_l"),
        (add_beveled_box("VeinL", (-0.62, -0.02, 0.26), (0.64, 0.06, 0.04), m_cyan, rot=(0, 0, 0.22), bevel_width=0.01), "wing_l"),
        (add_extruded_plate("WingR", (0.28, 0.02, 0.22), wing_pts, 0.06, m_body, bevel_width=0.016), "wing_r"),
        (add_beveled_box("VeinR", (0.62, -0.02, 0.26), (0.64, 0.06, 0.04), m_cyan, rot=(0, 0, -0.22), bevel_width=0.01), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.46)
    export_glb(os.path.join(OUT_DIR, "packet_siphon.glb"), [arm, mesh])


def build_zero_day_specter():
    """Hovering fractured chrome-cyan phantom assassin with split visor & dagger wings."""
    reset_scene()
    m_chrome = make_pbr_mat(
        "SpecChrome", (0.72, 0.84, 0.94, 1.0), metallic=0.94, roughness=0.14,
        surface="crystal_facet", normal_strength=0.65, uv_scale=2.2,
    )
    m_dark = make_pbr_mat("SpecObs", (0.08, 0.12, 0.18, 1.0), metallic=0.80, roughness=0.28)
    m_cyan = make_pbr_mat(
        "SpecCyan", (0.14, 0.96, 1.0, 1.0),
        emission_rgba=(0.14, 0.96, 1.0, 1.0), emission_strength=3.8,
    )
    arm = create_armature("ZeroDaySpecter", [
        ("body", (0, 0, 0.18), (0, 0, 1.25), None),
        ("wing_l", (-0.28, 0.10, 0.86), (-0.98, 0.22, 1.02), "body"),
        ("wing_r", (0.28, 0.10, 0.86), (0.98, 0.22, 1.02), "body"),
    ])
    parts = [
        (add_faceted_crystal("Torso", (0, 0, 0.72), 0.34, 0.96, m_dark, sides=6), "body"),
        (add_faceted_crystal("ChestShard", (0, -0.26, 0.82), 0.14, 0.36, m_cyan, sides=4), "body"),
        (add_faceted_crystal("Mask", (0, -0.10, 1.28), 0.24, 0.44, m_chrome, sides=5), "body"),
        # Split cyan visor blades
        (add_beveled_box("VisorL", (-0.11, -0.28, 1.29), (0.16, 0.05, 0.055), m_cyan, rot=(0, 0.24, 0), bevel_width=0.01), "body"),
        (add_beveled_box("VisorR", (0.11, -0.28, 1.25), (0.16, 0.05, 0.055), m_cyan, rot=(0, -0.24, 0), bevel_width=0.01), "body"),
        # Floating dagger-wing shards
        (add_faceted_crystal("DagL1", (-0.58, 0.14, 1.00), 0.11, 0.78, m_chrome, sides=4, rot=(0.25, -0.85, 0)), "wing_l"),
        (add_faceted_crystal("DagL2", (-0.82, 0.18, 0.70), 0.08, 0.60, m_cyan, sides=4, rot=(0.15, -1.05, 0)), "wing_l"),
        (add_faceted_crystal("DagR1", (0.58, 0.14, 1.00), 0.11, 0.78, m_chrome, sides=4, rot=(0.25, 0.85, 0)), "wing_r"),
        (add_faceted_crystal("DagR2", (0.82, 0.18, 0.70), 0.08, 0.60, m_cyan, sides=4, rot=(0.15, 1.05, 0)), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.38)
    export_glb(os.path.join(OUT_DIR, "zero_day_specter.glb"), [arm, mesh])


def build_botnet_hive_node():
    """Hovering hexagonal C2 saucer with spinning antenna array & 3 underslung drone pods."""
    reset_scene()
    m_hull = make_pbr_mat(
        "HiveSteel", (0.18, 0.22, 0.29, 1.0), metallic=0.84, roughness=0.28,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.0,
    )
    m_mag = make_pbr_mat(
        "HiveGlow", (1.0, 0.28, 0.42, 1.0),
        emission_rgba=(1.0, 0.28, 0.42, 1.0), emission_strength=3.0,
    )
    m_trim = make_pbr_mat("HiveTrim", (0.64, 0.74, 0.88, 1.0), metallic=0.90, roughness=0.20)
    arm = create_armature("BotnetHiveNode", [
        ("body", (0, 0, 0.18), (0, 0, 0.90), None),
        ("wing_l", (-0.55, 0, 0.50), (-1.05, 0, 0.52), "body"),
        ("wing_r", (0.55, 0, 0.50), (1.05, 0, 0.52), "body"),
        ("spin", (0, 0, 0.82), (0, 0, 1.38), "body"),
    ])
    parts = [
        (add_cylinder("Saucer", (0, 0, 0.54), 0.78, 0.30, m_hull, verts=6, bevel_width=0.05), "body"),
        (add_cylinder("Dome", (0, 0, 0.76), 0.42, 0.22, m_trim, verts=12, bevel_width=0.03), "body"),
        (add_torus("RimGlow", (0, 0, 0.54), 0.78, 0.048, m_mag, major_seg=24, minor_seg=6), "body"),
        (add_beveled_box("FinL", (-0.86, 0, 0.54), (0.42, 0.28, 0.10), m_hull, bevel_width=0.02), "wing_l"),
        (add_beveled_box("FinR", (0.86, 0, 0.54), (0.42, 0.28, 0.10), m_hull, bevel_width=0.02), "wing_r"),
        # Spinning C2 antenna mast & 3 broadcast arms
        (add_cylinder("Mast", (0, 0, 1.08), 0.065, 0.58, m_trim, verts=10), "spin"),
        (add_sphere("MastOrb", (0, 0, 1.40), (0.13, 0.13, 0.13), m_mag, 10, 8), "spin"),
    ]
    for i in range(3):
        a = i * math.tau / 3.0
        ca, sa = math.cos(a), math.sin(a)
        parts.append((add_sphere(f"Pod{i}", (ca * 0.46, sa * 0.46, 0.28), (0.17, 0.17, 0.15), m_hull, 10, 8), "body"))
        parts.append((add_sphere(f"PodEye{i}", (ca * 0.46, sa * 0.46 - 0.13, 0.26), (0.06, 0.06, 0.06), m_mag, 8, 6), "body"))
        parts.append((add_beveled_box(f"Dish{i}", (ca * 0.36, sa * 0.36, 1.02), (0.58, 0.06, 0.06), m_trim, rot=(0, 0, a), bevel_width=0.01), "spin"))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.14, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "botnet_hive_node.glb"), [arm, mesh])


def build_buffer_overflow_ram():
    """Massive armored crimson-steel battering bull-ram with wedge-horns & twin rear thrusters."""
    reset_scene()
    m_armor = make_pbr_mat(
        "RamCrimson", (0.76, 0.12, 0.16, 1.0), metallic=0.68, roughness=0.26, coat=0.50,
        surface="armor_panel", normal_strength=0.72, uv_scale=2.0,
    )
    m_dark = make_pbr_mat(
        "RamSteel", (0.14, 0.15, 0.20, 1.0), metallic=0.86, roughness=0.30,
        surface="brushed_metal", normal_strength=0.55, uv_scale=2.2,
    )
    m_horn = make_pbr_mat("RamChrome", (0.84, 0.88, 0.94, 1.0), metallic=0.92, roughness=0.18)
    m_glow = make_pbr_mat(
        "RamHeat", (1.0, 0.46, 0.08, 1.0),
        emission_rgba=(1.0, 0.46, 0.08, 1.0), emission_strength=3.6,
    )
    arm = create_armature("BufferOverflowRam", [
        ("body", (0, 0, 0.44), (0, -0.35, 0.90), None),
        ("leg_l", (-0.48, -0.36, 0.46), (-0.52, -0.40, 0.04), "body"),
        ("leg_r", (0.48, -0.36, 0.46), (0.52, -0.40, 0.04), "body"),
        ("leg_bl", (-0.46, 0.42, 0.46), (-0.50, 0.44, 0.04), "body"),
        ("leg_br", (0.46, 0.42, 0.46), (0.50, 0.44, 0.04), "body"),
        ("arm_l", (-0.56, -0.62, 0.72), (-0.64, -1.04, 0.76), "body"),
        ("arm_r", (0.56, -0.62, 0.72), (0.64, -1.04, 0.76), "body"),
    ])
    parts = [
        (add_beveled_box("Hull", (0, 0.04, 0.72), (0.98, 1.18, 0.66), m_armor, bevel_width=0.08), "body"),
        (add_beveled_box("Wedge", (0, -0.66, 0.68), (0.86, 0.44, 0.50), m_dark, rot=(0.35, 0, 0), bevel_width=0.06), "body"),
        (add_beveled_box("Grille", (0, -0.84, 0.70), (0.54, 0.12, 0.16), m_glow, bevel_width=0.02), "body"),
        (add_beveled_box("Hump", (0, -0.14, 1.10), (0.82, 0.64, 0.28), m_dark, bevel_width=0.06), "body"),
        # Twin rear thrusters
        (add_cylinder("ThrustL", (-0.30, 0.74, 0.74), 0.17, 0.36, m_dark, verts=12, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("FlameL", (-0.30, 0.94, 0.74), (0.14, 0.16, 0.14), m_glow, 10, 8), "body"),
        (add_cylinder("ThrustR", (0.30, 0.74, 0.74), 0.17, 0.36, m_dark, verts=12, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("FlameR", (0.30, 0.94, 0.74), (0.14, 0.16, 0.14), m_glow, 10, 8), "body"),
        # Swept forward battering wedge-horns
        (add_curved_tube("HornL", [(-0.46, -0.58, 0.78), (-0.68, -0.92, 0.80), (-0.42, -1.24, 0.88)], [0.13, 0.095, 0.024], m_horn, verts=8), "arm_l"),
        (add_curved_tube("HornR", [(0.46, -0.58, 0.78), (0.68, -0.92, 0.80), (0.42, -1.24, 0.88)], [0.13, 0.095, 0.024], m_horn, verts=8), "arm_r"),
        # 4 armored bull legs
        (add_beveled_box("LegFL", (-0.50, -0.38, 0.24), (0.26, 0.30, 0.48), m_dark, bevel_width=0.04), "leg_l"),
        (add_beveled_box("LegFR", (0.50, -0.38, 0.24), (0.26, 0.30, 0.48), m_dark, bevel_width=0.04), "leg_r"),
        (add_beveled_box("LegBL", (-0.48, 0.42, 0.24), (0.24, 0.28, 0.48), m_dark, bevel_width=0.04), "leg_bl"),
        (add_beveled_box("LegBR", (0.48, 0.42, 0.24), (0.24, 0.28, 0.48), m_dark, bevel_width=0.04), "leg_br"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.08, four_leg=True)
    export_glb(os.path.join(OUT_DIR, "buffer_overflow_ram.glb"), [arm, mesh])


def build_dns_poison_spore():
    """Hovering toxic-lime and dark-indigo fungal satellite orb with dangling root cables."""
    reset_scene()
    m_cap = make_pbr_mat(
        "SporeIndigo", (0.16, 0.12, 0.36, 1.0), metallic=0.35, roughness=0.36, coat=0.45,
        surface="chitin_scale", normal_strength=0.60, uv_scale=2.2,
    )
    m_lime = make_pbr_mat(
        "SporeLime", (0.42, 1.0, 0.18, 1.0),
        emission_rgba=(0.42, 1.0, 0.18, 1.0), emission_strength=3.2,
    )
    m_dark = make_pbr_mat("SporeDark", (0.09, 0.10, 0.18, 1.0), metallic=0.72, roughness=0.32)
    arm = create_armature("DnsPoisonSpore", [
        ("body", (0, 0, 0.30), (0, 0, 1.05), None),
        ("wing_l", (-0.42, 0, 0.68), (-0.88, 0, 0.72), "body"),
        ("wing_r", (0.42, 0, 0.68), (0.88, 0, 0.72), "body"),
    ])
    parts = [
        (add_organic_blob("Cap", (0, 0, 0.78), (0.56, 0.56, 0.42), m_cap, bumps=8, seed=17, amp=0.14), "body"),
        (add_torus("Ring", (0, 0, 0.66), 0.54, 0.045, m_lime, major_seg=22, minor_seg=6), "body"),
        (add_sphere("CoreEye", (0, -0.44, 0.64), (0.16, 0.12, 0.14), m_lime, 12, 8), "body"),
        (add_beveled_box("DishL", (-0.72, 0, 0.78), (0.38, 0.24, 0.08), m_dark, rot=(0, 0.32, 0), bevel_width=0.015), "wing_l"),
        (add_beveled_box("DishR", (0.72, 0, 0.78), (0.38, 0.24, 0.08), m_dark, rot=(0, -0.32, 0), bevel_width=0.015), "wing_r"),
    ]
    for i in range(5):
        a = i * math.tau / 5.0
        ca, sa = math.cos(a), math.sin(a)
        parts.append((add_sphere(f"Pustule{i}", (ca * 0.42, sa * 0.42, 0.96), (0.10, 0.10, 0.09), m_lime, 8, 6), "body"))
        parts.append((add_curved_tube(
            f"Root{i}",
            [(ca * 0.24, sa * 0.24, 0.52), (ca * 0.30, sa * 0.30, 0.24), (ca * 0.18, sa * 0.18, -0.02)],
            [0.055, 0.036, 0.016], m_dark, verts=7,
        ), "body"))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.22)
    export_glb(os.path.join(OUT_DIR, "dns_poison_spore.glb"), [arm, mesh])


def build_boss_kernel_vortex():
    """Towering biomechanical gyroscopic singularity boss with 3 angled razor rings & crimson core."""
    reset_scene()
    m_obs = make_pbr_mat(
        "VortexObs", (0.09, 0.08, 0.15, 1.0), metallic=0.86, roughness=0.22, coat=0.60,
        surface="armor_panel", normal_strength=0.72, uv_scale=1.8,
    )
    m_gold = make_pbr_mat(
        "VortexGold", (0.98, 0.78, 0.22, 1.0), metallic=0.92, roughness=0.18,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_core = make_pbr_mat(
        "VortexRed", (1.0, 0.16, 0.34, 1.0),
        emission_rgba=(1.0, 0.16, 0.34, 1.0), emission_strength=4.2,
    )
    arm = create_armature("KernelVortex", [
        ("body", (0, 0, 0.55), (0, 0, 1.65), None),
        ("wing_l", (-0.85, 0, 1.25), (-1.75, 0.15, 1.45), "body"),
        ("wing_r", (0.85, 0, 1.25), (1.75, 0.15, 1.45), "body"),
        ("spin", (0, 0, 1.25), (0, 0, 2.05), "body"),
    ])
    parts = [
        (add_sphere("Singularity", (0, 0, 1.25), (0.56, 0.56, 0.56), m_core, 20, 14), "body"),
        (add_torus("Ring1", (0, 0, 1.25), 0.96, 0.10, m_obs, major_seg=28, minor_seg=8, rot=(0.45, 0.25, 0)), "spin"),
        (add_torus("Ring2", (0, 0, 1.25), 1.24, 0.085, m_gold, major_seg=28, minor_seg=8, rot=(-0.55, 0.65, 0)), "spin"),
        (add_torus("Ring3", (0, 0, 1.25), 1.48, 0.07, m_core, major_seg=28, minor_seg=6, rot=(1.15, -0.30, 0)), "body"),
        (add_faceted_crystal("CrownL", (-1.18, 0.0, 1.38), 0.22, 1.05, m_obs, sides=5, rot=(0.2, -0.55, 0)), "wing_l"),
        (add_faceted_crystal("CrownR", (1.18, 0.0, 1.38), 0.22, 1.05, m_obs, sides=5, rot=(0.2, 0.55, 0)), "wing_r"),
        (add_beveled_box("BladeL", (-1.52, -0.06, 1.22), (0.62, 0.14, 0.28), m_gold, rot=(0, -0.35, 0), bevel_width=0.03), "wing_l"),
        (add_beveled_box("BladeR", (1.52, -0.06, 1.22), (0.62, 0.14, 0.28), m_gold, rot=(0, 0.35, 0), bevel_width=0.03), "wing_r"),
        (add_faceted_crystal("Apex", (0, 0, 2.28), 0.20, 0.56, m_core, sides=6), "body"),
        (add_faceted_crystal("BaseSpire", (0, 0, 0.28), 0.24, 0.56, m_obs, sides=6), "body"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.28, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "boss_kernel_vortex.glb"), [arm, mesh])


def build_boss_cloud_hydra():
    """Massive 3-headed cyber-hydra mech rising from an armored server-cluster chassis."""
    reset_scene()
    m_hull = make_pbr_mat(
        "HydraTeal", (0.12, 0.30, 0.44, 1.0), metallic=0.80, roughness=0.26, coat=0.55,
        surface="circuit_glass", normal_strength=0.72, uv_scale=1.8,
    )
    m_dark = make_pbr_mat(
        "HydraSteel", (0.10, 0.13, 0.20, 1.0), metallic=0.86, roughness=0.30,
        surface="armor_panel", normal_strength=0.65, uv_scale=2.0,
    )
    m_gold = make_pbr_mat("HydraGold", (0.98, 0.78, 0.22, 1.0), metallic=0.90, roughness=0.20)
    m_glow = make_pbr_mat(
        "HydraGlow", (0.20, 0.96, 1.0, 1.0),
        emission_rgba=(0.20, 0.96, 1.0, 1.0), emission_strength=3.6,
    )
    arm = create_armature("CloudHydra", [
        ("body", (0, 0, 0.42), (0, 0, 1.30), None),
        ("leg_l", (-0.72, -0.45, 0.48), (-0.98, -0.62, 0.04), "body"),
        ("leg_r", (0.72, -0.45, 0.48), (0.98, -0.62, 0.04), "body"),
        ("leg_bl", (-0.72, 0.50, 0.48), (-0.98, 0.66, 0.04), "body"),
        ("leg_br", (0.72, 0.50, 0.48), (0.98, 0.66, 0.04), "body"),
        ("arm_l", (-0.64, -0.30, 1.15), (-0.92, -0.95, 1.65), "body"),
        ("arm_r", (0.64, -0.30, 1.15), (0.92, -0.95, 1.65), "body"),
    ])
    parts = [
        (add_beveled_box("Chassis", (0, 0.06, 0.74), (1.38, 1.24, 0.68), m_hull, bevel_width=0.10), "body"),
        (add_beveled_box("BackFin", (0, 0.54, 1.18), (0.24, 0.62, 0.72), m_gold, rot=(-0.25, 0, 0), bevel_width=0.04), "body"),
        (add_torus("CoreRing", (0, -0.58, 0.74), 0.28, 0.055, m_glow, major_seg=20, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        # Center Hydra Neck + Head
        (add_curved_tube("NeckC", [(0, -0.22, 1.05), (0, -0.36, 1.65), (0, -0.78, 1.98)], [0.24, 0.18, 0.14], m_dark, verts=10), "body"),
        (add_beveled_box("HeadC", (0, -0.94, 1.98), (0.44, 0.56, 0.34), m_hull, bevel_width=0.06), "body"),
        (add_beveled_box("VisorC", (0, -1.20, 2.02), (0.34, 0.08, 0.10), m_glow, bevel_width=0.02), "body"),
        # Left Hydra Neck + Head (rigged to arm_l for lunging attack!)
        (add_curved_tube("NeckL", [(-0.48, -0.18, 1.00), (-0.82, -0.44, 1.46), (-0.88, -0.82, 1.66)], [0.20, 0.15, 0.12], m_dark, verts=10), "arm_l"),
        (add_beveled_box("HeadL", (-0.88, -0.98, 1.66), (0.38, 0.48, 0.28), m_hull, bevel_width=0.05), "arm_l"),
        (add_beveled_box("VisorL", (-0.88, -1.20, 1.69), (0.28, 0.08, 0.09), m_glow, bevel_width=0.02), "arm_l"),
        # Right Hydra Neck + Head (rigged to arm_r for lunging attack!)
        (add_curved_tube("NeckR", [(0.48, -0.18, 1.00), (0.82, -0.44, 1.46), (0.88, -0.82, 1.66)], [0.20, 0.15, 0.12], m_dark, verts=10), "arm_r"),
        (add_beveled_box("HeadR", (0.88, -0.98, 1.66), (0.38, 0.48, 0.28), m_hull, bevel_width=0.05), "arm_r"),
        (add_beveled_box("VisorR", (0.88, -1.20, 1.69), (0.28, 0.08, 0.09), m_glow, bevel_width=0.02), "arm_r"),
        # 4 heavy stabilizer legs
        (add_capsule("LegFL", (-0.84, -0.52, 0.28), 0.16, 0.40, m_dark, verts=10, rot=(0.24, -0.32, 0)), "leg_l"),
        (add_capsule("LegFR", (0.84, -0.52, 0.28), 0.16, 0.40, m_dark, verts=10, rot=(0.24, 0.32, 0)), "leg_r"),
        (add_capsule("LegBL", (-0.84, 0.56, 0.28), 0.16, 0.40, m_dark, verts=10, rot=(-0.24, -0.32, 0)), "leg_bl"),
        (add_capsule("LegBR", (0.84, 0.56, 0.28), 0.16, 0.40, m_dark, verts=10, rot=(-0.24, 0.32, 0)), "leg_br"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.38, bob_amp=0.08, four_leg=True)
    export_glb(os.path.join(OUT_DIR, "boss_cloud_hydra.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 21 high-detail rigged & animated Enemy/Boss .glb models...")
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
    build_fork_bomb_imp()
    build_crypto_miner_rig()
    build_ransomware_warden()
    build_packet_siphon()
    build_zero_day_specter()
    build_botnet_hive_node()
    build_buffer_overflow_ram()
    build_dns_poison_spore()
    build_boss_kernel_vortex()
    build_boss_cloud_hydra()
