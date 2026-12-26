"""Generate all 21 high-detail sculpted, textured, rigged, animated Enemy & Boss .glb models
faithfully matching the hand-painted Nano Banana enemy & boss portraits.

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


def _add_chain_links(parts, bone, prefix, start, end, count, mat, radius=0.052):
    """Build interlocking metallic chain links from start to end."""
    sx, sy, sz = start
    ex, ey, ez = end
    for i in range(count):
        t = i / max(1, count - 1)
        x = sx + (ex - sx) * t
        y = sy + (ey - sy) * t
        z = sz + (ez - sz) * t
        rot = (math.pi * 0.5, 0, 0) if i % 2 == 0 else (math.pi * 0.5, 0, math.pi * 0.5)
        parts.append((
            add_torus(
                f"{prefix}_{i}", (x, y, z), radius, radius * 0.34, mat,
                major_seg=12, minor_seg=6, rot=rot, scale=(0.82, 1.25, 1.0),
            ),
            bone,
        ))


def build_telemetry_drone():
    """Round riveted crimson spy-drone orb with giant orange cyclops eye, twin side ducted fan pods & claw arms."""
    reset_scene()
    m_red = make_pbr_mat(
        "DroneRed", (0.84, 0.20, 0.16, 1.0), metallic=0.38, roughness=0.58,
        surface="armor_panel", normal_strength=0.55, uv_scale=2.2,
    )
    m_steel = make_pbr_mat(
        "DroneSteel", (0.58, 0.62, 0.68, 1.0), metallic=0.82, roughness=0.48,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )
    m_dark = make_pbr_mat("DroneDark", (0.16, 0.18, 0.22, 1.0), metallic=0.78, roughness=0.56)
    m_eye = make_pbr_mat(
        "LensOrange", (1.0, 0.46, 0.10, 1.0),
        emission_rgba=(1.0, 0.46, 0.10, 1.0), emission_strength=1.8,
    )
    m_pupil = make_pbr_mat("LensDark", (0.12, 0.05, 0.02, 1.0), roughness=0.20)

    arm = create_armature(
        "TelemetryDrone",
        [
            ("body", (0, 0, 0.25), (0, 0, 0.65), None),
            ("wing_l", (-0.36, 0, 0.56), (-0.78, 0.0, 0.56), "body"),
            ("wing_r", (0.36, 0, 0.56), (0.78, 0.0, 0.56), "body"),
            ("spin", (0, 0, 0.56), (0, 0, 0.78), "body"),
        ],
    )
    parts = [
        # Riveted spherical crimson drone hull + top & bottom dark intake vents
        (add_sphere("HullOrb", (0, 0.0, 0.56), (0.42, 0.40, 0.41), m_red, 24, 16), "body"),
        (add_beveled_box("TopVent", (0, 0.0, 0.96), (0.20, 0.26, 0.09), m_dark, bevel_width=0.02), "body"),
        (add_beveled_box("BotVent", (0, 0.0, 0.16), (0.22, 0.24, 0.09), m_dark, bevel_width=0.02), "body"),
        # Back-swept red antennas & thin steel whip rods
        (add_cone("FinL", (-0.28, 0.16, 0.86), 0.06, 0.015, 0.28, m_red, rot=(-0.45, -0.62, 0)), "body"),
        (add_cone("FinR", (0.28, 0.16, 0.86), 0.06, 0.015, 0.28, m_red, rot=(-0.45, 0.62, 0)), "body"),
        (add_cylinder("WhipL", (-0.22, 0.10, 1.06), 0.014, 0.34, m_steel, verts=8, rot=(-0.25, -0.35, 0)), "body"),
        (add_cylinder("WhipR", (0.22, 0.10, 1.02), 0.012, 0.26, m_steel, verts=8, rot=(-0.25, 0.35, 0)), "body"),
        # Giant recessed front silver bezel + glowing amber-orange cyclops camera lens!
        (add_torus("EyeBezelOuter", (0, -0.35, 0.56), 0.24, 0.045, m_steel, major_seg=22, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_torus("EyeBezelInner", (0, -0.38, 0.56), 0.19, 0.025, m_dark, major_seg=20, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeGlow", (0, -0.38, 0.56), (0.175, 0.08, 0.175), m_eye, 16, 12), "body"),
        (add_sphere("EyeCore", (0, -0.445, 0.56), (0.075, 0.038, 0.075), m_pupil, 12, 8), "body"),
        # Twin dangling mechanical under-slung gripper claw arms!
        (add_cylinder("ClawArmL", (-0.28, -0.14, 0.24), 0.055, 0.24, m_red, verts=10, rot=(0.45, -0.45, 0)), "body"),
        (add_sphere("ClawGlowL", (-0.34, -0.22, 0.14), (0.045, 0.045, 0.045), m_eye, 8, 6), "body"),
        (add_cone("PinchL1", (-0.38, -0.25, 0.07), 0.024, 0.008, 0.11, m_steel, rot=(math.pi, 0.25, 0)), "body"),
        (add_cone("PinchL2", (-0.30, -0.25, 0.07), 0.024, 0.008, 0.11, m_steel, rot=(math.pi, -0.25, 0)), "body"),
        (add_cylinder("ClawArmR", (0.28, -0.14, 0.24), 0.055, 0.24, m_red, verts=10, rot=(0.45, 0.45, 0)), "body"),
        (add_sphere("ClawGlowR", (0.34, -0.22, 0.14), (0.045, 0.045, 0.045), m_eye, 8, 6), "body"),
        (add_cone("PinchR1", (0.38, -0.25, 0.07), 0.024, 0.008, 0.11, m_steel, rot=(math.pi, -0.25, 0)), "body"),
        (add_cone("PinchR2", (0.30, -0.25, 0.07), 0.024, 0.008, 0.11, m_steel, rot=(math.pi, 0.25, 0)), "body"),
        # Twin side horizontal ducted fan hover pods (ring shrouds + impeller hubs + amber thruster jets)!
        (add_cylinder("PodStrutL", (-0.48, 0.0, 0.58), 0.06, 0.18, m_steel, verts=10, rot=(0, math.pi * 0.5, 0)), "wing_l"),
        (add_torus("FanShroudL", (-0.68, 0.0, 0.58), 0.20, 0.055, m_red, major_seg=20, minor_seg=8), "wing_l"),
        (add_cylinder("FanHubL", (-0.68, 0.0, 0.58), 0.062, 0.11, m_steel, verts=12), "wing_l"),
        *[(add_beveled_box(f"FanBladeL_{i}", (-0.68 + math.cos(i * math.tau / 6.0) * 0.105, math.sin(i * math.tau / 6.0) * 0.105, 0.58), (0.145, 0.044, 0.016), m_steel, rot=(0.38, 0.0, i * math.tau / 6.0), bevel_width=0.004), "wing_l") for i in range(6)],
        (add_cone("JetL", (-0.68, 0.0, 0.42), 0.11, 0.015, 0.24, m_eye, rot=(math.pi, 0, 0)), "wing_l"),

        (add_cylinder("PodStrutR", (0.48, 0.0, 0.58), 0.06, 0.18, m_steel, verts=10, rot=(0, math.pi * 0.5, 0)), "wing_r"),
        (add_torus("FanShroudR", (0.68, 0.0, 0.58), 0.20, 0.055, m_red, major_seg=20, minor_seg=8), "wing_r"),
        (add_cylinder("FanHubR", (0.68, 0.0, 0.58), 0.062, 0.11, m_steel, verts=12), "wing_r"),
        *[(add_beveled_box(f"FanBladeR_{i}", (0.68 + math.cos(i * math.tau / 6.0) * 0.105, math.sin(i * math.tau / 6.0) * 0.105, 0.58), (0.145, 0.044, 0.016), m_steel, rot=(-0.38, 0.0, i * math.tau / 6.0), bevel_width=0.004), "wing_r") for i in range(6)],
        (add_cone("JetR", (0.68, 0.0, 0.42), 0.11, 0.015, 0.24, m_eye, rot=(math.pi, 0, 0)), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.22, has_rotor=False)
    export_glb(os.path.join(OUT_DIR, "telemetry_drone.glb"), [arm, mesh])


def build_drm_lock():
    """Chunky faceted violet iron padlock with fierce angry glowing amber eyes, keyhole & side chains."""
    reset_scene()
    m_violet = make_pbr_mat(
        "VaultViolet", (0.44, 0.32, 0.56, 1.0), metallic=0.48, roughness=0.60,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_trim = make_pbr_mat(
        "VaultTrim", (0.34, 0.26, 0.46, 1.0), metallic=0.62, roughness=0.58,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )
    m_steel = make_pbr_mat(
        "LockSteel", (0.52, 0.54, 0.60, 1.0), metallic=0.82, roughness=0.50,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.2,
    )
    m_dark = make_pbr_mat("KeyVoid", (0.08, 0.07, 0.11, 1.0), roughness=0.80)
    m_eye = make_pbr_mat(
        "LockAmberEye", (1.0, 0.62, 0.14, 1.0),
        emission_rgba=(1.0, 0.62, 0.14, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "DrmLock",
        [
            ("body", (0, 0, 0.24), (0, 0, 0.92), None),
            ("arm_l", (-0.46, 0, 0.66), (-0.64, -0.05, 0.28), "body"),
            ("arm_r", (0.46, 0, 0.66), (0.64, -0.05, 0.28), "body"),
            ("leg_l", (-0.20, 0, 0.24), (-0.20, 0, 0.04), "body"),
            ("leg_r", (0.20, 0, 0.24), (0.20, 0, 0.04), "body"),
        ],
    )
    parts = [
        # Chunky beveled shield-shaped violet padlock body + angled lower wedge
        (add_beveled_box("LockBody", (0, 0, 0.60), (0.78, 0.44, 0.62), m_violet, bevel_width=0.065, bevel_segs=2), "body"),
        (add_cone("LockChin", (0, 0, 0.26), 0.44, 0.16, 0.20, m_trim, verts=4, rot=(math.pi, 0, math.pi * 0.25)), "body"),
        # Heavy steel U-shackle arch
        (add_curved_tube(
            "Shackle",
            [(-0.24, 0, 0.88), (-0.24, 0, 1.12), (-0.16, 0, 1.28), (0.0, 0, 1.34),
             (0.16, 0, 1.28), (0.24, 0, 1.12), (0.24, 0, 0.88)],
            [0.080, 0.080, 0.078, 0.078, 0.078, 0.080, 0.080], m_steel, verts=14,
        ), "body"),
        # Fierce slanted metallic V-eyebrows + twin glowing amber eyes!
        (add_beveled_box("BrowL", (-0.18, -0.24, 0.72), (0.28, 0.09, 0.10), m_trim, rot=(0, 0.42, 0), bevel_width=0.018), "body"),
        (add_beveled_box("BrowR", (0.18, -0.24, 0.72), (0.28, 0.09, 0.10), m_trim, rot=(0, -0.42, 0), bevel_width=0.018), "body"),
        (add_sphere("EyeL", (-0.18, -0.235, 0.65), (0.095, 0.065, 0.085), m_eye, 14, 10), "body"),
        (add_sphere("EyeR", (0.18, -0.235, 0.65), (0.095, 0.065, 0.085), m_eye, 14, 10), "body"),
        # Central dark keyhole + riveted surround plate
        (add_beveled_box("KeyFrame", (0, -0.235, 0.44), (0.24, 0.06, 0.28), m_trim, bevel_width=0.018), "body"),
        (add_cylinder("KeyTop", (0, -0.26, 0.49), 0.060, 0.04, m_dark, verts=12, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_cone("KeySlot", (0, -0.26, 0.39), 0.050, 0.020, 0.14, m_dark), "body"),
        # Side heavy iron shackles + hanging chain links (animated with arm_l / arm_r!)
        (add_torus("RingL", (-0.42, 0.0, 0.68), 0.08, 0.025, m_steel, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "arm_l"),
        (add_torus("RingR", (0.42, 0.0, 0.68), 0.08, 0.025, m_steel, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "arm_r"),
        # Compact iron stomper feet
        (add_beveled_box("BootL", (-0.21, -0.04, 0.10), (0.18, 0.28, 0.18), m_trim, bevel_width=0.036), "leg_l"),
        (add_beveled_box("BootR", (0.21, -0.04, 0.10), (0.18, 0.28, 0.18), m_trim, bevel_width=0.036), "leg_r"),
    ]
    _add_chain_links(parts, "arm_l", "ChainL", (-0.46, -0.02, 0.64), (-0.58, -0.06, 0.24), 5, m_steel, radius=0.065)
    _add_chain_links(parts, "arm_r", "ChainR", (0.46, -0.02, 0.64), (0.58, -0.06, 0.24), 5, m_steel, radius=0.065)
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.58, bob_amp=0.09)
    export_glb(os.path.join(OUT_DIR, "drm_lock.glb"), [arm, mesh])


def build_bloatware_cube():
    """Rusted yellow-ochre junkyard scrap-cube monster with open top gears, amber sirens, furious eyes & toothed jaw."""
    reset_scene()
    m_ochre = make_pbr_mat(
        "ScrapOchre", (0.86, 0.58, 0.18, 1.0), metallic=0.22, roughness=0.68,
        surface="armor_panel", normal_strength=0.58, uv_scale=2.0,
    )
    m_steel = make_pbr_mat(
        "ScrapSteel", (0.48, 0.50, 0.54, 1.0), metallic=0.80, roughness=0.56,
        surface="brushed_metal", normal_strength=0.50, uv_scale=2.2,
    )
    m_dark = make_pbr_mat("ScrapDark", (0.14, 0.13, 0.12, 1.0), metallic=0.65, roughness=0.66)
    m_eye = make_pbr_mat("EyeWhite", (0.98, 0.94, 0.78, 1.0), roughness=0.28)
    m_pupil = make_pbr_mat("EyePupil", (0.06, 0.04, 0.03, 1.0), roughness=0.20)
    m_beacon = make_pbr_mat(
        "AmberSiren", (1.0, 0.58, 0.10, 1.0),
        emission_rgba=(1.0, 0.58, 0.10, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "BloatwareCube",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.05), None),
            ("arm_l", (-0.54, 0, 0.66), (-0.82, -0.10, 0.32), "body"),
            ("arm_r", (0.54, 0, 0.66), (0.82, -0.10, 0.32), "body"),
            ("leg_l", (-0.28, 0, 0.30), (-0.28, 0, 0.04), "body"),
            ("leg_r", (0.28, 0, 0.30), (0.28, 0, 0.04), "body"),
            ("spin", (0, 0, 1.15), (0, 0, 1.38), "body"),
        ],
    )
    parts = [
        # Chunky ochre scrap-metal cube torso + steel riveted corner brackets
        (add_beveled_box("CubeMain", (0, 0, 0.68), (0.96, 0.84, 0.80), m_ochre, bevel_width=0.055), "body"),
        (add_beveled_box("MouthRecess", (0, -0.34, 0.46), (0.68, 0.24, 0.26), m_dark, bevel_width=0.025), "body"),
        # Jagged metal teeth along upper & lower jaw!
        (add_cone("ToothU1", (-0.22, -0.44, 0.54), 0.055, 0.012, 0.12, m_steel, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ToothU2", (-0.06, -0.44, 0.55), 0.048, 0.012, 0.10, m_steel, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ToothU3", (0.10, -0.44, 0.54), 0.055, 0.012, 0.12, m_steel, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ToothU4", (0.24, -0.44, 0.55), 0.046, 0.012, 0.10, m_steel, rot=(math.pi, 0, 0)), "body"),
        (add_cone("ToothL1", (-0.16, -0.44, 0.38), 0.050, 0.012, 0.11, m_steel), "body"),
        (add_cone("ToothL2", (0.04, -0.44, 0.37), 0.052, 0.012, 0.11, m_steel), "body"),
        (add_cone("ToothL3", (0.20, -0.44, 0.38), 0.048, 0.012, 0.10, m_steel), "body"),
        # Angry bolted eyebrows + bulging yellow-white cartoon eyes!
        (add_beveled_box("BrowL", (-0.20, -0.45, 0.86), (0.30, 0.10, 0.10), m_ochre, rot=(0, 0.36, 0), bevel_width=0.018), "body"),
        (add_beveled_box("BrowR", (0.20, -0.45, 0.86), (0.30, 0.10, 0.10), m_steel, rot=(0, -0.36, 0), bevel_width=0.018), "body"),
        (add_sphere("EyeL", (-0.18, -0.42, 0.76), (0.11, 0.08, 0.11), m_eye, 14, 10), "body"),
        (add_sphere("EyeR", (0.18, -0.42, 0.76), (0.11, 0.08, 0.11), m_eye, 14, 10), "body"),
        (add_sphere("PupL", (-0.16, -0.495, 0.76), (0.042, 0.028, 0.042), m_pupil, 10, 8), "body"),
        (add_sphere("PupR", (0.16, -0.495, 0.76), (0.042, 0.028, 0.042), m_pupil, 10, 8), "body"),
        # Spinning top gears + twin glowing amber warning siren beacons + protruding springs!
        (add_gear("TopGear1", (-0.14, 0.0, 1.14), 0.24, 0.08, 9, 0.08, m_steel, rot=(0.25, 0.18, 0), bevel_width=0.010), "spin"),
        (add_gear("TopGear2", (0.18, 0.06, 1.12), 0.20, 0.06, 8, 0.08, m_steel, rot=(-0.22, -0.25, 0.4), bevel_width=0.010), "spin"),
        (add_cylinder("BeaconL", (-0.34, -0.22, 1.18), 0.10, 0.20, m_beacon, verts=12), "body"),
        (add_cylinder("BeaconR", (0.34, 0.20, 1.15), 0.085, 0.16, m_beacon, verts=12), "body"),
        (add_cylinder("SpringBoltL", (-0.52, -0.10, 0.90), 0.045, 0.20, m_steel, verts=10, rot=(0, 1.25, 0)), "body"),
        (add_cylinder("SpringBoltR", (0.52, -0.05, 0.88), 0.045, 0.20, m_steel, verts=10, rot=(0, -1.25, 0)), "body"),
        # Ribbed flex-tube arms + yellow forearm guards + steel clamp claws
        (add_capsule("ArmTubeL", (-0.64, -0.05, 0.64), 0.085, 0.24, m_steel, rot=(0.2, 0.7, 0)), "arm_l"),
        (add_beveled_box("ForearmL", (-0.78, -0.14, 0.44), (0.20, 0.20, 0.28), m_ochre, bevel_width=0.025), "arm_l"),
        (add_beveled_box("ClawL", (-0.78, -0.16, 0.24), (0.16, 0.18, 0.16), m_steel, bevel_width=0.020), "arm_l"),
        (add_capsule("ArmTubeR", (0.64, -0.05, 0.64), 0.085, 0.24, m_steel, rot=(0.2, -0.7, 0)), "arm_r"),
        (add_beveled_box("ForearmR", (0.78, -0.14, 0.44), (0.20, 0.20, 0.28), m_ochre, bevel_width=0.025), "arm_r"),
        (add_beveled_box("ClawR", (0.78, -0.16, 0.24), (0.16, 0.18, 0.16), m_steel, bevel_width=0.020), "arm_r"),
        # Accordion-pipe legs + blocky steel feet
        (add_cylinder("LegPipeL", (-0.28, 0, 0.20), 0.085, 0.24, m_steel, verts=12), "leg_l"),
        (add_beveled_box("FootL", (-0.28, -0.06, 0.08), (0.22, 0.34, 0.14), m_dark, bevel_width=0.030), "leg_l"),
        (add_cylinder("LegPipeR", (0.28, 0, 0.20), 0.085, 0.24, m_steel, verts=12), "leg_r"),
        (add_beveled_box("FootR", (0.28, -0.06, 0.08), (0.22, 0.34, 0.14), m_dark, bevel_width=0.030), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.09, spinner=True)
    export_glb(os.path.join(OUT_DIR, "bloatware_cube.glb"), [arm, mesh])


def build_kernel_ogre():
    """Volcanic basalt-skin magma ogre with blazing orange chest core, cracked lava veins, fiery horns & spiked pauldrons."""
    reset_scene()
    m_basalt = make_pbr_mat(
        "OgreBasalt", (0.20, 0.19, 0.22, 1.0), roughness=0.76,
        surface="volcanic_stone", normal_strength=0.72, uv_scale=1.8,
    )
    m_armor = make_pbr_mat(
        "OgreObsidianArmor", (0.24, 0.22, 0.26, 1.0), metallic=0.62, roughness=0.58,
        surface="armor_panel", normal_strength=0.55, uv_scale=2.0,
    )
    m_magma = make_pbr_mat(
        "OgreMagma", (1.0, 0.42, 0.06, 1.0),
        emission_rgba=(1.0, 0.42, 0.06, 1.0), emission_strength=2.0,
    )
    m_tusk = make_pbr_mat("OgreTusk", (0.90, 0.82, 0.64, 1.0), roughness=0.66)

    arm = create_armature(
        "KernelOgre",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.24), None),
            ("arm_l", (-0.64, 0, 0.98), (-0.94, -0.18, 0.42), "body"),
            ("arm_r", (0.64, 0, 0.98), (0.94, -0.18, 0.42), "body"),
            ("leg_l", (-0.28, 0, 0.36), (-0.28, -0.05, 0.05), "body"),
            ("leg_r", (0.28, 0, 0.36), (0.28, -0.05, 0.05), "body"),
        ],
    )
    parts = [
        # Hulking volcanic rock torso + blazing orange molten magma chest furnace!
        (add_organic_blob("Torso", (0, 0.04, 0.78), (0.58, 0.46, 0.50), m_basalt, bumps=8, seed=14, amp=0.10), "body"),
        (add_sphere("MagmaHeart", (0, -0.36, 0.76), (0.24, 0.14, 0.22), m_magma, 14, 10), "body"),
        (add_curved_tube("LavaVeinL", [(0, -0.38, 0.76), (-0.26, -0.34, 0.90), (-0.48, -0.18, 0.96)], [0.036, 0.026, 0.018], m_magma, verts=8), "body"),
        (add_curved_tube("LavaVeinR", [(0, -0.38, 0.76), (0.26, -0.34, 0.90), (0.48, -0.18, 0.96)], [0.036, 0.026, 0.018], m_magma, verts=8), "body"),
        (add_beveled_box("Belt", (0, 0.0, 0.42), (0.98, 0.74, 0.16), m_armor, bevel_width=0.032), "body"),
        (add_beveled_box("Buckle", (0, -0.39, 0.42), (0.22, 0.08, 0.20), m_magma, bevel_width=0.022), "body"),
        # Craggy basalt head + fierce underbite with twin ivory tusks + blazing eyes + lava horns!
        (add_organic_blob("Head", (0, -0.14, 1.32), (0.31, 0.29, 0.28), m_basalt, bumps=6, seed=3, amp=0.09), "body"),
        (add_beveled_box("Jaw", (0, -0.30, 1.18), (0.40, 0.22, 0.16), m_basalt, bevel_width=0.042), "body"),
        (add_cone("TuskL", (-0.14, -0.40, 1.24), 0.048, 0.010, 0.18, m_tusk, rot=(-0.22, -0.16, 0)), "body"),
        (add_cone("TuskR", (0.14, -0.40, 1.24), 0.048, 0.010, 0.18, m_tusk, rot=(-0.22, 0.16, 0)), "body"),
        (add_sphere("EyeL", (-0.11, -0.41, 1.36), (0.056, 0.032, 0.036), m_magma, 10, 8), "body"),
        (add_sphere("EyeR", (0.11, -0.41, 1.36), (0.056, 0.032, 0.036), m_magma, 10, 8), "body"),
        (add_curved_tube("HornL", [(-0.18, -0.10, 1.50), (-0.28, -0.14, 1.68), (-0.22, -0.22, 1.82)], [0.082, 0.054, 0.014], m_magma, verts=10), "body"),
        (add_curved_tube("HornR", [(0.18, -0.10, 1.50), (0.28, -0.14, 1.68), (0.22, -0.22, 1.82)], [0.082, 0.054, 0.014], m_magma, verts=10), "body"),
        # Massive magma-cracked spiked pauldrons & rocky fists
        (add_sphere("PauldronL", (-0.64, 0.0, 1.08), (0.34, 0.32, 0.30), m_armor, 16, 12), "arm_l"),
        (add_cone("PSpkL1", (-0.78, 0.0, 1.34), 0.09, 0.016, 0.28, m_basalt, rot=(0, -0.45, 0)), "arm_l"),
        (add_sphere("PVolcL", (-0.66, -0.24, 1.08), (0.12, 0.08, 0.12), m_magma, 10, 8), "arm_l"),
        (add_capsule("ArmL", (-0.76, -0.10, 0.72), 0.19, 0.42, m_basalt, rot=(0.24, 0.18, 0)), "arm_l"),
        (add_sphere("FistL", (-0.82, -0.20, 0.40), (0.23, 0.23, 0.21), m_basalt, 14, 10), "arm_l"),
        (add_sphere("PauldronR", (0.64, 0.0, 1.08), (0.34, 0.32, 0.30), m_armor, 16, 12), "arm_r"),
        (add_cone("PSpkR1", (0.78, 0.0, 1.34), 0.09, 0.016, 0.28, m_basalt, rot=(0, 0.45, 0)), "arm_r"),
        (add_sphere("PVolcR", (0.66, -0.24, 1.08), (0.12, 0.08, 0.12), m_magma, 10, 8), "arm_r"),
        (add_capsule("ArmR", (0.76, -0.10, 0.72), 0.19, 0.42, m_basalt, rot=(0.24, -0.18, 0)), "arm_r"),
        (add_sphere("FistR", (0.82, -0.20, 0.40), (0.23, 0.23, 0.21), m_basalt, 14, 10), "arm_r"),
        # Heavy basalt legs
        (add_capsule("LegL", (-0.30, 0.0, 0.22), 0.18, 0.26, m_basalt), "leg_l"),
        (add_beveled_box("FootL", (-0.30, -0.08, 0.09), (0.28, 0.40, 0.16), m_armor, bevel_width=0.04), "leg_l"),
        (add_capsule("LegR", (0.30, 0.0, 0.22), 0.18, 0.26, m_basalt), "leg_r"),
        (add_beveled_box("FootR", (0.30, -0.08, 0.09), (0.28, 0.40, 0.16), m_armor, bevel_width=0.04), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.48, bob_amp=0.11)
    export_glb(os.path.join(OUT_DIR, "kernel_ogre.glb"), [arm, mesh])


def build_dirty_wrap(root_variant=False):
    """Unpriv: Hooded hunched green goblin clutching glowing emerald crystals.
    Root: Towering fel-green horned warlord in dark spiked armor with floating neon-green crown!"""
    reset_scene()
    fname = "dirty_wrap_root.glb" if root_variant else "dirty_wrap_unpriv.glb"
    m_glow = make_pbr_mat(
        "FelGreenGlow", (0.30, 1.0, 0.22, 1.0),
        emission_rgba=(0.30, 1.0, 0.22, 1.0), emission_strength=2.0,
    )

    if not root_variant:
        # UNPRIV: Sneaky hunched hooded green goblin clutching glowing emerald crystals
        m_skin = make_pbr_mat(
            "GoblinGreen", (0.42, 0.56, 0.20, 1.0), roughness=0.72,
            surface="chitin_scale", normal_strength=0.45, uv_scale=2.6,
        )
        m_hood = make_pbr_mat(
            "GoblinRags", (0.18, 0.20, 0.14, 1.0), roughness=0.86,
            surface="woven_cloth", normal_strength=0.46, uv_scale=2.6,
        )
        m_leather = make_pbr_mat("GoblinBelt", (0.34, 0.22, 0.12, 1.0), roughness=0.80)
        arm = create_armature(
            "DirtyUnpriv",
            [
                ("body", (0, 0, 0.18), (0, 0, 0.72), None),
                ("arm_l", (-0.28, -0.06, 0.52), (-0.36, -0.34, 0.44), "body"),
                ("arm_r", (0.28, -0.06, 0.52), (0.36, -0.34, 0.44), "body"),
                ("leg_l", (-0.15, 0, 0.18), (-0.15, -0.04, 0.03), "body"),
                ("leg_r", (0.15, 0, 0.18), (0.15, -0.04, 0.03), "body"),
            ],
        )
        parts = [
            (add_lathe("RobeTorso", (0, 0.04, 0.0), [(0.26, 0.14), (0.34, 0.34), (0.32, 0.58), (0.22, 0.72)], m_hood, verts=18), "body"),
            (add_torus("Belt", (0, 0.02, 0.36), 0.33, 0.042, m_leather, major_seg=20, minor_seg=8), "body"),
            # Pointed ragged dark hood + hunched green goblin face + long pointed ears + crooked nose
            (add_sphere("HoodOuter", (0, 0.02, 0.86), (0.30, 0.32, 0.30), m_hood, 18, 12), "body"),
            (add_cone("HoodTip", (0, 0.28, 1.02), 0.18, 0.02, 0.36, m_hood, rot=(-1.05, 0, 0)), "body"),
            (add_sphere("GobHead", (0, -0.10, 0.84), (0.22, 0.22, 0.21), m_skin, 18, 12), "body"),
            (add_cone("GobNose", (0, -0.32, 0.83), 0.055, 0.012, 0.16, m_skin, rot=(-1.72, 0, 0)), "body"),
            (add_cone("EarL", (-0.34, -0.04, 0.90), 0.075, 0.012, 0.34, m_skin, rot=(0.15, -1.20, 0)), "body"),
            (add_cone("EarR", (0.34, -0.04, 0.90), 0.075, 0.012, 0.34, m_skin, rot=(0.15, 1.20, 0)), "body"),
            (add_sphere("EyeL", (-0.085, -0.285, 0.88), (0.044, 0.025, 0.032), m_glow, 10, 8), "body"),
            (add_sphere("EyeR", (0.085, -0.285, 0.88), (0.044, 0.025, 0.032), m_glow, 10, 8), "body"),
            # Clutching glowing jagged emerald crystals in both hands!
            (add_capsule("ArmL", (-0.30, -0.18, 0.48), 0.075, 0.26, m_hood, rot=(1.05, 0.35, 0)), "arm_l"),
            (add_faceted_crystal("CryL1", (-0.24, -0.38, 0.50), 0.085, 0.28, m_glow, sides=5, rot=(0.25, -0.20, 0)), "arm_l"),
            (add_faceted_crystal("CryL2", (-0.32, -0.35, 0.46), 0.055, 0.18, m_glow, sides=5, rot=(0.15, -0.45, 0.5)), "arm_l"),
            (add_capsule("ArmR", (0.30, -0.18, 0.48), 0.075, 0.26, m_hood, rot=(1.05, -0.35, 0)), "arm_r"),
            (add_faceted_crystal("CryR1", (0.24, -0.38, 0.52), 0.092, 0.32, m_glow, sides=5, rot=(0.20, 0.25, 0.2)), "arm_r"),
            (add_capsule("LegL", (-0.15, 0, 0.14), 0.075, 0.18, m_skin), "leg_l"),
            (add_capsule("LegR", (0.15, 0, 0.14), 0.075, 0.18, m_skin), "leg_r"),
        ]
        mesh = bind_parts_to_bones(arm, parts)
        add_walk_anims(arm, stride_amp=0.68, bob_amp=0.11)
        export_glb(os.path.join(OUT_DIR, fname), [arm, mesh])
        return

    # ROOT VARIANT: Armored fel-green horned warlord with glowing green floating crown & spiked pauldrons!
    m_armor = make_pbr_mat(
        "FelArmor", (0.18, 0.22, 0.20, 1.0), metallic=0.72, roughness=0.54,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_flesh = make_pbr_mat("FelFlesh", (0.34, 0.22, 0.20, 1.0), roughness=0.74, surface="bio_spore", normal_strength=0.42, uv_scale=2.2)
    m_horn = make_pbr_mat("FelHorn", (0.28, 0.24, 0.16, 1.0), roughness=0.68)
    arm = create_armature(
        "DirtyRoot",
        [
            ("body", (0, 0, 0.26), (0, 0, 1.10), None),
            ("arm_l", (-0.54, 0, 0.90), (-0.78, -0.18, 0.42), "body"),
            ("arm_r", (0.54, 0, 0.90), (0.78, -0.18, 0.42), "body"),
            ("leg_l", (-0.24, 0, 0.28), (-0.24, -0.04, 0.04), "body"),
            ("leg_r", (0.24, 0, 0.28), (0.24, -0.04, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Chestplate", (0, 0.02, 0.72), (0.76, 0.50, 0.64), m_armor, bevel_width=0.065), "body"),
        (add_beveled_box("FelCrackV", (0, -0.24, 0.74), (0.10, 0.06, 0.44), m_glow, bevel_width=0.016), "body"),
        (add_beveled_box("FelCrackH", (0, -0.24, 0.80), (0.38, 0.06, 0.09), m_glow, bevel_width=0.016), "body"),
        (add_sphere("Head", (0, -0.06, 1.24), (0.24, 0.24, 0.24), m_flesh, 18, 12), "body"),
        (add_sphere("EyeL", (-0.085, -0.28, 1.27), (0.045, 0.025, 0.032), m_glow, 10, 8), "body"),
        (add_sphere("EyeR", (0.085, -0.28, 1.27), (0.045, 0.025, 0.032), m_glow, 10, 8), "body"),
        (add_beveled_box("FelMaw", (0, -0.28, 1.16), (0.16, 0.06, 0.07), m_glow, bevel_width=0.012), "body"),
        # Massive swept dark demon horns + blazing floating fel-green energy crown!
        (add_curved_tube("HornL", [(-0.16, -0.02, 1.38), (-0.36, 0.0, 1.54), (-0.38, -0.06, 1.82)], [0.085, 0.058, 0.016], m_horn, verts=12), "body"),
        (add_curved_tube("HornR", [(0.16, -0.02, 1.38), (0.36, 0.0, 1.54), (0.38, -0.06, 1.82)], [0.085, 0.058, 0.016], m_horn, verts=12), "body"),
        (add_cone("CrownCenter", (0, -0.08, 1.68), 0.085, 0.012, 0.34, m_glow, verts=6), "body"),
        (add_cone("CrownL", (-0.16, -0.08, 1.58), 0.055, 0.010, 0.22, m_glow, verts=6, rot=(0, -0.25, 0)), "body"),
        (add_cone("CrownR", (0.16, -0.08, 1.58), 0.055, 0.010, 0.22, m_glow, verts=6, rot=(0, 0.25, 0)), "body"),
        (add_torus("CrownBase", (0, -0.06, 1.48), 0.20, 0.034, m_glow, major_seg=18, minor_seg=6), "body"),
        # Heavy spiked shoulder pauldrons + gauntlets
        (add_sphere("PauldronL", (-0.54, 0.0, 0.98), (0.28, 0.26, 0.24), m_armor, 14, 10), "arm_l"),
        (add_cone("SpkL1", (-0.70, 0.0, 1.18), 0.07, 0.012, 0.26, m_armor, rot=(0, -0.62, 0)), "arm_l"),
        (add_cone("SpkL2", (-0.56, 0.0, 1.24), 0.06, 0.012, 0.22, m_armor, rot=(0, -0.18, 0)), "arm_l"),
        (add_capsule("ArmL", (-0.64, -0.10, 0.64), 0.14, 0.36, m_armor, rot=(0.25, 0.18, 0)), "arm_l"),
        (add_sphere("PauldronR", (0.54, 0.0, 0.98), (0.28, 0.26, 0.24), m_armor, 14, 10), "arm_r"),
        (add_cone("SpkR1", (0.70, 0.0, 1.18), 0.07, 0.012, 0.26, m_armor, rot=(0, 0.62, 0)), "arm_r"),
        (add_cone("SpkR2", (0.56, 0.0, 1.24), 0.06, 0.012, 0.22, m_armor, rot=(0, 0.18, 0)), "arm_r"),
        (add_capsule("ArmR", (0.64, -0.10, 0.64), 0.14, 0.36, m_armor, rot=(0.25, -0.18, 0)), "arm_r"),
        (add_capsule("LegL", (-0.24, 0, 0.22), 0.15, 0.28, m_armor), "leg_l"),
        (add_capsule("LegR", (0.24, 0, 0.22), 0.15, 0.28, m_armor), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, fname), [arm, mesh])


def build_root2shell_elite():
    """Obsidian hooded cyber-ninja with metallic face mask, glowing magenta eyes & crossed neon-pink energy katanas."""
    reset_scene()
    m_obs = make_pbr_mat(
        "NinjaObsidian", (0.14, 0.14, 0.18, 1.0), metallic=0.68, roughness=0.52,
        surface="armor_panel", normal_strength=0.55, uv_scale=2.2,
    )
    m_hood = make_pbr_mat(
        "NinjaHood", (0.11, 0.10, 0.14, 1.0), roughness=0.80,
        surface="woven_cloth", normal_strength=0.46, uv_scale=2.6,
    )
    m_pink = make_pbr_mat(
        "NeonMagentaBlade", (1.0, 0.26, 0.80, 1.0),
        emission_rgba=(1.0, 0.26, 0.80, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "Root2ShellElite",
        [
            ("body", (0, 0, 0.24), (0, 0, 1.02), None),
            ("arm_l", (-0.38, -0.06, 0.84), (-0.42, -0.36, 0.56), "body"),
            ("arm_r", (0.38, -0.06, 0.84), (0.42, -0.36, 0.56), "body"),
            ("leg_l", (-0.18, 0, 0.26), (-0.18, -0.04, 0.04), "body"),
            ("leg_r", (0.18, 0, 0.26), (0.18, -0.04, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("ChestArmor", (0, 0, 0.68), (0.58, 0.36, 0.56), m_obs, bevel_width=0.052), "body"),
        (add_beveled_box("TrimL", (-0.16, -0.185, 0.66), (0.04, 0.025, 0.42), m_pink, rot=(0, 0.12, 0), bevel_width=0.008), "body"),
        (add_beveled_box("TrimR", (0.16, -0.185, 0.66), (0.04, 0.025, 0.42), m_pink, rot=(0, -0.12, 0), bevel_width=0.008), "body"),
        # Pointed obsidian hood + sculpted cyber-ninja mask + twin glowing magenta eye slits
        (add_sphere("Hood", (0, 0.02, 1.14), (0.28, 0.29, 0.30), m_hood, 18, 12), "body"),
        (add_cone("HoodPeak", (0, 0.10, 1.38), 0.16, 0.02, 0.26, m_hood, rot=(-0.45, 0, 0)), "body"),
        (add_sphere("Mask", (0, -0.10, 1.11), (0.20, 0.20, 0.22), m_obs, 16, 12), "body"),
        (add_beveled_box("EyeL", (-0.085, -0.285, 1.14), (0.085, 0.035, 0.028), m_pink, rot=(0, 0.28, 0), bevel_width=0.006), "body"),
        (add_beveled_box("EyeR", (0.085, -0.285, 1.14), (0.085, 0.035, 0.028), m_pink, rot=(0, -0.28, 0), bevel_width=0.006), "body"),
        # Armored shoulders + crossed glowing neon-magenta katanas!
        (add_sphere("ShldL", (-0.40, 0.0, 0.88), (0.18, 0.18, 0.16), m_obs, 12, 8), "arm_l"),
        (add_capsule("ArmL", (-0.36, -0.20, 0.68), 0.095, 0.34, m_obs, rot=(0.85, 0.45, 0)), "arm_l"),
        (add_beveled_box("KatanaL", (0.08, -0.44, 0.96), (0.06, 0.10, 0.96), m_pink, rot=(0.15, -0.72, 0), bevel_width=0.014), "arm_l"),
        (add_sphere("ShldR", (0.40, 0.0, 0.88), (0.18, 0.18, 0.16), m_obs, 12, 8), "arm_r"),
        (add_capsule("ArmR", (0.36, -0.20, 0.68), 0.095, 0.34, m_obs, rot=(0.85, -0.45, 0)), "arm_r"),
        (add_beveled_box("KatanaR", (-0.08, -0.44, 0.96), (0.06, 0.10, 0.96), m_pink, rot=(0.15, 0.72, 0), bevel_width=0.014), "arm_r"),
        (add_capsule("LegL", (-0.18, 0, 0.22), 0.11, 0.30, m_obs), "leg_l"),
        (add_capsule("LegR", (0.18, 0, 0.22), 0.11, 0.30, m_obs), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.66, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, "root2shell_elite.glb"), [arm, mesh])


def build_uaf_echo():
    """Ethereal violet-lavender hooded wraith ghost with glowing purple eyes & orbiting shattered energy arcs."""
    reset_scene()
    m_robe = make_pbr_mat(
        "WraithLavender", (0.50, 0.36, 0.74, 1.0), roughness=0.76,
        surface="woven_cloth", normal_strength=0.42, uv_scale=2.4,
    )
    m_void = make_pbr_mat("WraithVoid", (0.06, 0.03, 0.12, 1.0), roughness=0.88)
    m_glow = make_pbr_mat(
        "WraithArcGlow", (0.78, 0.46, 1.0, 1.0),
        emission_rgba=(0.78, 0.46, 1.0, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "UafEcho",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.05), None),
            ("wing_l", (-0.36, 0, 0.72), (-0.64, -0.18, 0.56), "body"),
            ("wing_r", (0.36, 0, 0.72), (0.64, -0.18, 0.56), "body"),
            ("spin", (0, 0, 0.66), (0, 0, 0.96), "body"),
        ],
    )
    parts = [
        # Tapered tattered floating ghost mantle & swirling wispy tail
        (add_lathe("Robe", (0, 0, 0.0), [(0.05, 0.14), (0.18, 0.28), (0.32, 0.56), (0.30, 0.86), (0.20, 1.02)], m_robe, verts=18), "body"),
        (add_curved_tube("WispTail", [(0, 0.0, 0.22), (0.08, 0.12, 0.12), (-0.06, 0.20, 0.04)], [0.12, 0.07, 0.02], m_glow, verts=8), "body"),
        # Deep shadowed hood + glowing violet eyes
        (add_sphere("Hood", (0, 0.02, 1.12), (0.28, 0.30, 0.32), m_robe, 18, 12), "body"),
        (add_cone("HoodPeak", (0, 0.14, 1.38), 0.14, 0.02, 0.28, m_robe, rot=(-0.65, 0, 0)), "body"),
        (add_sphere("FaceVoid", (0, -0.12, 1.10), (0.19, 0.16, 0.20), m_void, 14, 10), "body"),
        (add_sphere("EyeL", (-0.075, -0.255, 1.13), (0.048, 0.025, 0.036), m_glow, 10, 8), "body"),
        (add_sphere("EyeR", (0.075, -0.255, 1.13), (0.048, 0.025, 0.036), m_glow, 10, 8), "body"),
        # Wide flowing ghostly sleeves + glowing spectral claw hands
        (add_cone("SleeveL", (-0.42, -0.06, 0.72), 0.16, 0.06, 0.44, m_robe, rot=(0.45, -1.15, 0)), "wing_l"),
        (add_sphere("HandL", (-0.58, -0.18, 0.60), (0.085, 0.085, 0.085), m_glow, 10, 8), "wing_l"),
        (add_cone("SleeveR", (0.42, -0.06, 0.72), 0.16, 0.06, 0.44, m_robe, rot=(0.45, 1.15, 0)), "wing_r"),
        (add_sphere("HandR", (0.58, -0.18, 0.60), (0.085, 0.085, 0.085), m_glow, 10, 8), "wing_r"),
        # Orbiting shattered holographic memory-ring fragments!
        (add_torus("MemRing1", (0, 0, 0.72), 0.62, 0.028, m_glow, major_seg=22, minor_seg=6, rot=(0.28, 0.16, 0)), "spin"),
        (add_beveled_box("Shard1", (-0.64, -0.18, 0.78), (0.20, 0.04, 0.11), m_glow, rot=(0.2, 0.1, 0.6), bevel_width=0.008), "spin"),
        (add_beveled_box("Shard2", (0.64, 0.12, 0.66), (0.22, 0.04, 0.11), m_glow, rot=(-0.2, 0.1, -0.4), bevel_width=0.008), "spin"),
        (add_beveled_box("Shard3", (0.12, -0.64, 0.62), (0.24, 0.04, 0.10), m_glow, rot=(0.2, 0.0, 0.1), bevel_width=0.008), "spin"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.32, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "uaf_echo.glb"), [arm, mesh])


def build_fork_bomb_imp():
    """Fiery red grinning imp with blazing flame hair, curved horns, fiery tail & big sparking round iron bomb."""
    reset_scene()
    m_red = make_pbr_mat(
        "ImpCrimson", (0.86, 0.22, 0.14, 1.0), roughness=0.70,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.4,
    )
    m_horn = make_pbr_mat("ImpHorn", (0.24, 0.18, 0.16, 1.0), roughness=0.72)
    m_iron = make_pbr_mat(
        "BombIron", (0.22, 0.24, 0.28, 1.0), metallic=0.82, roughness=0.52,
        surface="runic_metal", normal_strength=0.58, uv_scale=2.0,
    )
    m_fire = make_pbr_mat(
        "ImpFire", (1.0, 0.62, 0.10, 1.0),
        emission_rgba=(1.0, 0.62, 0.10, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "ForkBombImp",
        [
            ("body", (0, 0, 0.18), (0, 0, 0.72), None),
            ("arm_l", (-0.30, -0.04, 0.56), (-0.28, -0.34, 0.44), "body"),
            ("arm_r", (0.30, -0.04, 0.56), (0.28, -0.34, 0.44), "body"),
            ("leg_l", (-0.16, 0, 0.18), (-0.16, -0.04, 0.03), "body"),
            ("leg_r", (0.16, 0, 0.18), (0.16, -0.04, 0.03), "body"),
        ],
    )
    parts = [
        (add_sphere("Torso", (0, 0.0, 0.46), (0.28, 0.24, 0.30), m_red, 16, 12), "body"),
        (add_sphere("Head", (0, -0.04, 0.88), (0.27, 0.25, 0.25), m_red, 18, 12), "body"),
        (add_cone("EarL", (-0.34, 0.0, 0.90), 0.075, 0.012, 0.28, m_red, rot=(0.15, -1.22, 0)), "body"),
        (add_cone("EarR", (0.34, 0.0, 0.90), 0.075, 0.012, 0.28, m_red, rot=(0.15, 1.22, 0)), "body"),
        (add_curved_tube("HornL", [(-0.14, 0.0, 1.06), (-0.24, 0.02, 1.24), (-0.20, -0.04, 1.38)], [0.065, 0.044, 0.012], m_horn, verts=10), "body"),
        (add_curved_tube("HornR", [(0.14, 0.0, 1.06), (0.24, 0.02, 1.24), (0.20, -0.04, 1.38)], [0.065, 0.044, 0.012], m_horn, verts=10), "body"),
        # Blazing flame mane on crown & fiery tail!
        (add_cone("FlameCrownC", (0.0, 0.0, 1.24), 0.11, 0.014, 0.34, m_fire, rot=(-0.15, 0, 0)), "body"),
        (add_cone("FlameCrownL", (-0.09, 0.04, 1.18), 0.075, 0.012, 0.24, m_fire, rot=(-0.25, -0.25, 0)), "body"),
        (add_cone("FlameCrownR", (0.09, 0.04, 1.18), 0.075, 0.012, 0.24, m_fire, rot=(-0.25, 0.25, 0)), "body"),
        (add_curved_tube("ImpTail", [(0, 0.22, 0.34), (0.14, 0.42, 0.36), (0.24, 0.50, 0.56)], [0.045, 0.030, 0.016], m_red, verts=8), "body"),
        (add_cone("TailFlame", (0.24, 0.50, 0.68), 0.075, 0.012, 0.24, m_fire), "body"),
        (add_sphere("EyeL", (-0.10, -0.26, 0.91), (0.056, 0.032, 0.044), m_fire, 10, 8), "body"),
        (add_sphere("EyeR", (0.10, -0.26, 0.91), (0.056, 0.032, 0.044), m_fire, 10, 8), "body"),
        # Arms cradling a huge cast-iron round cartoon bomb with sparking burning fuse!
        (add_capsule("ArmL", (-0.28, -0.16, 0.50), 0.068, 0.24, m_red, rot=(0.95, 0.42, 0)), "arm_l"),
        (add_capsule("ArmR", (0.28, -0.16, 0.50), 0.068, 0.24, m_red, rot=(0.95, -0.42, 0)), "arm_r"),
        (add_sphere("BombSphere", (0.0, -0.42, 0.48), (0.23, 0.23, 0.23), m_iron, 18, 12), "arm_r"),
        (add_cylinder("BombCap", (0.0, -0.42, 0.72), 0.068, 0.08, m_iron, verts=12), "arm_r"),
        (add_curved_tube("Fuse", [(0.0, -0.42, 0.76), (-0.06, -0.46, 0.86), (-0.12, -0.50, 0.92)], [0.018, 0.014, 0.010], m_horn, verts=8), "arm_r"),
        (add_sphere("FuseSpark", (-0.12, -0.50, 0.94), (0.072, 0.072, 0.072), m_fire, 10, 8), "arm_r"),
        (add_capsule("LegL", (-0.16, 0, 0.15), 0.072, 0.18, m_red), "leg_l"),
        (add_capsule("LegR", (0.16, 0, 0.15), 0.072, 0.18, m_red), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.72, bob_amp=0.12)
    export_glb(os.path.join(OUT_DIR, "fork_bomb_imp.glb"), [arm, mesh])


def build_crypto_miner_rig():
    """Steampunk brass-and-steel spider furnace mech with 3 glowing amber cooling fans, domed goggle head & twin chimneys."""
    reset_scene()
    m_steel = make_pbr_mat(
        "MinerSteel", (0.38, 0.40, 0.44, 1.0), metallic=0.82, roughness=0.52,
        surface="armor_panel", normal_strength=0.55, uv_scale=2.2,
    )
    m_brass = make_pbr_mat(
        "MinerBrass", (0.82, 0.62, 0.26, 1.0), metallic=0.80, roughness=0.48,
        surface="brushed_metal", normal_strength=0.42, uv_scale=2.2,
    )
    m_fan = make_pbr_mat(
        "MinerAmberFan", (1.0, 0.62, 0.12, 1.0),
        emission_rgba=(1.0, 0.62, 0.12, 1.0), emission_strength=1.8,
    )

    arm = create_armature(
        "CryptoMinerRig",
        [
            ("body", (0, 0, 0.34), (0, 0, 1.02), None),
            ("leg_l", (-0.44, -0.24, 0.38), (-0.72, -0.36, 0.04), "body"),
            ("leg_r", (0.44, -0.24, 0.38), (0.72, -0.36, 0.04), "body"),
            ("leg_bl", (-0.44, 0.28, 0.38), (-0.72, 0.40, 0.04), "body"),
            ("leg_br", (0.44, 0.28, 0.38), (0.72, 0.40, 0.04), "body"),
            ("arm_l", (-0.48, 0, 0.80), (-0.64, -0.14, 0.72), "body"),
            ("arm_r", (0.48, 0, 0.80), (0.64, -0.14, 0.72), "body"),
            ("spin", (0, -0.34, 0.62), (0, -0.52, 0.62), "body"),
        ],
    )
    parts = [
        # Barrel-chested steel & brass boiler torso + brass shoulder fan turbines + top fan & chimneys!
        (add_sphere("BoilerTorso", (0, 0.0, 0.68), (0.44, 0.38, 0.42), m_steel, 20, 14), "body"),
        (add_torus("ChestFanRim", (0, -0.34, 0.60), 0.19, 0.042, m_brass, major_seg=20, minor_seg=8, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_gear("ChestFanBlades", (0, -0.35, 0.60), 0.165, 0.04, 6, 0.04, m_fan, rot=(math.pi * 0.5, 0, 0), bevel_width=0.006), "spin"),
        # Top cooling turbine + twin brass exhaust smokestacks
        (add_torus("TopFanRim", (0, 0.16, 1.18), 0.22, 0.045, m_brass, major_seg=20, minor_seg=8), "body"),
        (add_gear("TopFanBlades", (0, 0.16, 1.18), 0.19, 0.04, 6, 0.04, m_fan, bevel_width=0.006), "body"),
        (add_cylinder("StackL", (-0.28, 0.22, 1.24), 0.065, 0.30, m_brass, verts=12, rot=(-0.22, -0.18, 0)), "body"),
        (add_cylinder("StackR", (0.28, 0.22, 1.24), 0.065, 0.30, m_brass, verts=12, rot=(-0.22, 0.18, 0)), "body"),
        # Domed steampunk robot head with brass stripe, glowing goggle eyes & respirator grille
        (add_sphere("HeadDome", (0, -0.10, 1.06), (0.22, 0.22, 0.24), m_steel, 18, 12), "body"),
        (add_beveled_box("HeadCrest", (0, -0.10, 1.14), (0.10, 0.34, 0.24), m_brass, bevel_width=0.020), "body"),
        (add_torus("GogL", (-0.09, -0.30, 1.07), 0.062, 0.018, m_brass, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeL", (-0.09, -0.31, 1.07), (0.048, 0.025, 0.048), m_fan, 10, 8), "body"),
        (add_torus("GogR", (0.09, -0.30, 1.07), 0.062, 0.018, m_brass, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeR", (0.09, -0.31, 1.07), (0.048, 0.025, 0.048), m_fan, 10, 8), "body"),
        # Twin side shoulder fan pods
        (add_cylinder("ShldFanL", (-0.52, -0.02, 0.84), 0.22, 0.18, m_brass, verts=18, rot=(0, math.pi * 0.5, 0)), "arm_l"),
        (add_gear("ShldBladesL", (-0.62, -0.02, 0.84), 0.16, 0.04, 6, 0.04, m_fan, rot=(0, math.pi * 0.5, 0), bevel_width=0.006), "arm_l"),
        (add_cylinder("ShldFanR", (0.52, -0.02, 0.84), 0.22, 0.18, m_brass, verts=18, rot=(0, math.pi * 0.5, 0)), "arm_r"),
        (add_gear("ShldBladesR", (0.62, -0.02, 0.84), 0.16, 0.04, 6, 0.04, m_fan, rot=(0, math.pi * 0.5, 0), bevel_width=0.006), "arm_r"),
    ]
    # 4 jointed steampunk brass-and-steel spider legs
    for bname, sx, sy in [("leg_l", -1, -1), ("leg_r", 1, -1), ("leg_bl", -1, 1), ("leg_br", 1, 1)]:
        pts = [(sx * 0.34, sy * 0.20, 0.46), (sx * 0.64, sy * 0.34, 0.54), (sx * 0.78, sy * 0.42, 0.04)]
        parts.append((add_curved_tube(f"SpLeg_{bname}", pts, [0.072, 0.060, 0.032], m_steel, verts=10), bname))
        parts.append((add_sphere(f"SpKnee_{bname}", pts[1], (0.088, 0.088, 0.088), m_brass, 10, 8), bname))
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.45, bob_amp=0.08, four_leg=True, spinner=True)
    export_glb(os.path.join(OUT_DIR, "crypto_miner_rig.glb"), [arm, mesh])


def build_ransomware_warden():
    """Black-and-gold armored padlock-knight with huge golden shackle on helm, glowing keyhole visor & gold chains."""
    reset_scene()
    m_black = make_pbr_mat(
        "WardenObsidian", (0.14, 0.15, 0.18, 1.0), metallic=0.76, roughness=0.52,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_gold = make_pbr_mat(
        "WardenGold", (0.94, 0.74, 0.24, 1.0), metallic=0.86, roughness=0.42,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "WardenKeyGlow", (1.0, 0.76, 0.22, 1.0),
        emission_rgba=(1.0, 0.76, 0.22, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "RansomwareWarden",
        [
            ("body", (0, 0, 0.26), (0, 0, 1.10), None),
            ("arm_l", (-0.52, 0, 0.88), (-0.72, -0.14, 0.42), "body"),
            ("arm_r", (0.52, 0, 0.88), (0.72, -0.14, 0.42), "body"),
            ("leg_l", (-0.22, 0, 0.26), (-0.22, -0.04, 0.04), "body"),
            ("leg_r", (0.22, 0, 0.26), (0.22, -0.04, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Breastplate", (0, 0.0, 0.72), (0.74, 0.48, 0.62), m_black, bevel_width=0.065), "body"),
        (add_beveled_box("GoldTrimChest", (0, -0.245, 0.72), (0.64, 0.06, 0.12), m_gold, bevel_width=0.016), "body"),
        (add_beveled_box("Helm", (0, -0.02, 1.24), (0.44, 0.42, 0.44), m_black, bevel_width=0.06), "body"),
        (add_beveled_box("HelmTrim", (0, -0.02, 1.44), (0.48, 0.46, 0.08), m_gold, bevel_width=0.018), "body"),
        # Massive golden padlock U-shackle arch rising from knight helm!
        (add_curved_tube(
            "HelmShackle",
            [(-0.20, 0, 1.44), (-0.20, 0, 1.66), (-0.12, 0, 1.82), (0.0, 0, 1.88),
             (0.12, 0, 1.82), (0.20, 0, 1.66), (0.20, 0, 1.44)],
            [0.064, 0.064, 0.062, 0.062, 0.062, 0.064, 0.064], m_gold, verts=14,
        ), "body"),
        # Glowing golden keyhole face visor!
        (add_cylinder("VisorKeyTop", (0, -0.23, 1.29), 0.070, 0.04, m_glow, verts=12, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_cone("VisorKeyBot", (0, -0.23, 1.16), 0.055, 0.022, 0.18, m_glow), "body"),
        # Huge gold-rimmed spiked black pauldrons + gauntlets
        (add_sphere("PauldronL", (-0.54, 0.0, 0.96), (0.28, 0.28, 0.25), m_black, 14, 10), "arm_l"),
        (add_torus("PauldRimL", (-0.54, 0.0, 0.96), 0.26, 0.036, m_gold, major_seg=16, minor_seg=6, rot=(0, 0.45, 0)), "arm_l"),
        (add_cone("SpkL", (-0.72, 0.0, 1.16), 0.065, 0.012, 0.22, m_black, rot=(0, -0.65, 0)), "arm_l"),
        (add_capsule("ArmL", (-0.60, -0.08, 0.62), 0.13, 0.34, m_black, rot=(0.2, 0.16, 0)), "arm_l"),
        (add_sphere("PauldronR", (0.54, 0.0, 0.96), (0.28, 0.28, 0.25), m_black, 14, 10), "arm_r"),
        (add_torus("PauldRimR", (0.54, 0.0, 0.96), 0.26, 0.036, m_gold, major_seg=16, minor_seg=6, rot=(0, -0.45, 0)), "arm_r"),
        (add_cone("SpkR", (0.72, 0.0, 1.16), 0.065, 0.012, 0.22, m_black, rot=(0, 0.65, 0)), "arm_r"),
        (add_capsule("ArmR", (0.60, -0.08, 0.62), 0.13, 0.34, m_black, rot=(0.2, -0.16, 0)), "arm_r"),
        (add_capsule("LegL", (-0.22, 0, 0.20), 0.14, 0.28, m_black), "leg_l"),
        (add_capsule("LegR", (0.22, 0, 0.20), 0.14, 0.28, m_black), "leg_r"),
    ]
    _add_chain_links(parts, "body", "ChestChain", (-0.36, -0.27, 0.78), (0.36, -0.27, 0.78), 7, m_gold, radius=0.052)
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.50, bob_amp=0.09)
    export_glb(os.path.join(OUT_DIR, "ransomware_warden.glb"), [arm, mesh])


def build_packet_siphon():
    """Deep indigo-cyan cybernetic winged manta-eel with glowing circuit wings, fanged maw & cyan energy orb."""
    reset_scene()
    m_indigo = make_pbr_mat(
        "SiphonIndigo", (0.22, 0.24, 0.56, 1.0), roughness=0.64,
        surface="chitin_scale", normal_strength=0.45, uv_scale=2.4,
    )
    m_wing = make_pbr_mat(
        "SiphonCircuitWing", (0.16, 0.52, 0.76, 1.0), roughness=0.58,
        surface="circuit_glass", normal_strength=0.50, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "SiphonCyanOrb", (0.24, 0.92, 1.0, 1.0),
        emission_rgba=(0.24, 0.92, 1.0, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "PacketSiphon",
        [
            ("body", (0, 0, 0.45), (0, 0, 0.95), None),
            ("wing_l", (-0.26, 0, 0.76), (-1.05, 0.16, 0.88), "body"),
            ("wing_r", (0.26, 0, 0.76), (1.05, 0.16, 0.88), "body"),
        ],
    )
    wing_outline = [
        (0.0, 0.24), (0.36, 0.36), (0.86, 0.26), (0.68, -0.06),
        (0.76, -0.28), (0.42, -0.18), (0.18, -0.30), (0.0, -0.16),
    ]
    parts = [
        # Curved sinuous indigo eel body + wide fanged maw holding glowing cyan orb!
        (add_curved_tube("EelBody", [(0, -0.22, 0.74), (0, 0.08, 0.66), (0, 0.44, 0.46), (0, 0.76, 0.30), (0, 0.98, 0.42)], [0.26, 0.22, 0.16, 0.09, 0.02], m_indigo, verts=14), "body"),
        (add_sphere("Head", (0, -0.34, 0.76), (0.26, 0.28, 0.24), m_indigo, 16, 12), "body"),
        (add_sphere("MawOrb", (0, -0.58, 0.68), (0.13, 0.13, 0.13), m_glow, 12, 8), "body"),
        (add_sphere("EyeL", (-0.12, -0.52, 0.84), (0.052, 0.032, 0.036), m_glow, 10, 8), "body"),
        (add_sphere("EyeR", (0.12, -0.52, 0.84), (0.052, 0.032, 0.036), m_glow, 10, 8), "body"),
        # Antenna horns + side feeler tendrils
        (add_curved_tube("AntL", [(-0.10, -0.34, 0.94), (-0.18, -0.28, 1.14), (-0.22, -0.18, 1.28)], [0.036, 0.022, 0.008], m_indigo, verts=8), "body"),
        (add_curved_tube("AntR", [(0.10, -0.34, 0.94), (0.18, -0.28, 1.14), (0.22, -0.18, 1.28)], [0.036, 0.022, 0.008], m_indigo, verts=8), "body"),
        (add_curved_tube("TendL", [(-0.22, -0.36, 0.68), (-0.42, -0.44, 0.56), (-0.54, -0.36, 0.42)], [0.032, 0.022, 0.008], m_indigo, verts=8), "body"),
        (add_curved_tube("TendR", [(0.22, -0.36, 0.68), (0.42, -0.44, 0.56), (0.54, -0.36, 0.42)], [0.032, 0.022, 0.008], m_indigo, verts=8), "body"),
        # Wide translucent circuit-lined bat/manta wings!
        (add_extruded_plate("WingL", (-0.24, 0.02, 0.78), wing_outline, 0.038, m_wing, rot=(1.32, 0.0, math.pi - 0.14), bevel_width=0.010), "wing_l"),
        (add_extruded_plate("WingR", (0.24, 0.02, 0.78), wing_outline, 0.038, m_wing, rot=(1.32, 0.0, 0.14), bevel_width=0.010), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.58, has_rotor=False)
    export_glb(os.path.join(OUT_DIR, "packet_siphon.glb"), [arm, mesh])


def build_zero_day_specter():
    """Sleek matte-black cyber assassin with glowing ice-blue chevron visor & 6 floating translucent cyan wing blades."""
    reset_scene()
    m_black = make_pbr_mat(
        "SpecterMatte", (0.14, 0.16, 0.20, 1.0), metallic=0.68, roughness=0.54,
        surface="armor_panel", normal_strength=0.50, uv_scale=2.2,
    )
    m_cyan = make_pbr_mat(
        "SpecterIceCyan", (0.26, 0.90, 1.0, 1.0),
        emission_rgba=(0.26, 0.90, 1.0, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "ZeroDaySpecter",
        [
            ("body", (0, 0, 0.30), (0, 0, 1.08), None),
            ("wing_l", (-0.28, 0.16, 0.88), (-0.88, 0.28, 1.18), "body"),
            ("wing_r", (0.28, 0.16, 0.88), (0.88, 0.28, 1.18), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Torso", (0, 0, 0.70), (0.56, 0.34, 0.62), m_black, bevel_width=0.05), "body"),
        (add_beveled_box("ChestV1", (-0.12, -0.175, 0.74), (0.24, 0.025, 0.035), m_cyan, rot=(0, -0.52, 0), bevel_width=0.006), "body"),
        (add_beveled_box("ChestV2", (0.12, -0.175, 0.74), (0.24, 0.025, 0.035), m_cyan, rot=(0, 0.52, 0), bevel_width=0.006), "body"),
        # Sleek angular stealth helm with twin pointed ear fins & glowing ice-blue chevron visor!
        (add_sphere("Helm", (0, -0.02, 1.18), (0.22, 0.24, 0.26), m_black, 16, 12), "body"),
        (add_cone("EarFinL", (-0.18, 0.04, 1.40), 0.045, 0.008, 0.28, m_black, rot=(-0.22, -0.35, 0)), "body"),
        (add_cone("EarFinR", (0.18, 0.04, 1.40), 0.045, 0.008, 0.28, m_black, rot=(-0.22, 0.35, 0)), "body"),
        (add_beveled_box("VisorL", (-0.08, -0.24, 1.18), (0.14, 0.04, 0.042), m_cyan, rot=(0, 0.32, 0), bevel_width=0.008), "body"),
        (add_beveled_box("VisorR", (0.08, -0.24, 1.18), (0.14, 0.04, 0.042), m_cyan, rot=(0, -0.32, 0), bevel_width=0.008), "body"),
        (add_capsule("ArmL", (-0.38, -0.06, 0.66), 0.095, 0.38, m_black, rot=(0.24, 0.22, 0)), "body"),
        (add_capsule("ArmR", (0.38, -0.06, 0.66), 0.095, 0.38, m_black, rot=(0.24, -0.22, 0)), "body"),
        (add_capsule("LegL", (-0.16, 0, 0.24), 0.10, 0.34, m_black), "body"),
        (add_capsule("LegR", (0.16, 0, 0.24), 0.10, 0.34, m_black), "body"),
    ]
    # 6 floating jagged translucent cyan crystal wing blades (3 per side)!
    for side, bname in ((-1.0, "wing_l"), (1.0, "wing_r")):
        for idx, (dz, length, ang) in enumerate([(0.24, 0.64, 0.55), (0.06, 0.56, 0.92), (-0.10, 0.44, 1.25)]):
            parts.append((
                add_beveled_box(
                    f"WingBlade_{bname}_{idx}",
                    (side * (0.44 + idx * 0.08), 0.22, 0.96 + dz),
                    (0.11, 0.032, length), m_cyan,
                    rot=(0.18, side * ang, 0), bevel_width=0.010,
                ),
                bname,
            ))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.38, has_rotor=False)
    export_glb(os.path.join(OUT_DIR, "zero_day_specter.glb"), [arm, mesh])


def build_botnet_hive_node():
    """Crimson-and-gunmetal UFO hive carrier saucer with red cyclops eye, top red beacon spire & 3 orbiting mini-drones."""
    reset_scene()
    m_red = make_pbr_mat(
        "HiveCrimson", (0.76, 0.20, 0.18, 1.0), metallic=0.45, roughness=0.56,
        surface="armor_panel", normal_strength=0.55, uv_scale=2.0,
    )
    m_gun = make_pbr_mat(
        "HiveGunmetal", (0.34, 0.36, 0.42, 1.0), metallic=0.82, roughness=0.50,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_glow = make_pbr_mat(
        "HiveRedGlow", (1.0, 0.22, 0.14, 1.0),
        emission_rgba=(1.0, 0.22, 0.14, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "BotnetHiveNode",
        [
            ("body", (0, 0, 0.40), (0, 0, 1.05), None),
            ("wing_l", (-0.62, 0, 0.68), (-1.05, 0, 0.68), "body"),
            ("wing_r", (0.62, 0, 0.68), (1.05, 0, 0.68), "body"),
            ("spin", (0, 0, 0.72), (0, 0, 1.20), "body"),
        ],
    )
    saucer_profile = [
        (0.24, 0.38), (0.58, 0.48), (0.86, 0.62), (0.90, 0.70), (0.68, 0.84), (0.44, 0.96), (0.14, 1.04),
    ]
    parts = [
        (add_lathe("SaucerHull", (0, 0, 0.0), saucer_profile, m_red, verts=24), "body"),
        (add_torus("SaucerRim", (0, 0, 0.66), 0.88, 0.068, m_gun, major_seg=26, minor_seg=8), "body"),
        (add_torus("UpperRing", (0, 0, 0.92), 0.46, 0.055, m_gun, major_seg=20, minor_seg=8), "body"),
        # Front cyclops red sensor turret
        (add_torus("EyeBezel", (0, -0.84, 0.66), 0.18, 0.042, m_gun, major_seg=18, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeCore", (0, -0.86, 0.66), (0.13, 0.08, 0.13), m_glow, 12, 8), "body"),
        # Tall glowing red transmitter antenna beacon spire on top!
        (add_cylinder("BeaconMast", (0, 0, 1.24), 0.042, 0.44, m_gun, verts=10), "body"),
        (add_sphere("BeaconLight", (0, 0, 1.48), (0.085, 0.085, 0.11), m_glow, 12, 8), "body"),
        # Underside thruster bells
        (add_cylinder("ThrustL", (-0.36, -0.22, 0.40), 0.10, 0.14, m_gun, verts=12), "body"),
        (add_sphere("ThrustGL", (-0.36, -0.22, 0.33), (0.075, 0.075, 0.05), m_glow, 8, 6), "body"),
        (add_cylinder("ThrustR", (0.36, -0.22, 0.40), 0.10, 0.14, m_gun, verts=12), "body"),
        (add_sphere("ThrustGR", (0.36, -0.22, 0.33), (0.075, 0.075, 0.05), m_glow, 8, 6), "body"),
    ]
    # 3 orbiting mini-drones rigged to `spin`!
    for k in range(3):
        ang = k * (math.tau / 3.0)
        mx = math.cos(ang) * 1.14
        my = math.sin(ang) * 1.14
        mz = 0.72 + (0.20 if k == 0 else -0.14)
        parts.append((add_sphere(f"MiniDrone_{k}", (mx, my, mz), (0.13, 0.13, 0.11), m_gun, 12, 8), "spin"))
        parts.append((add_sphere(f"MiniEye_{k}", (mx, my - 0.11, mz), (0.062, 0.04, 0.062), m_glow, 8, 6), "spin"))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.14, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "botnet_hive_node.glb"), [arm, mesh])


def build_buffer_overflow_ram():
    """Crimson bull-horned heavy ram-knight with glowing orange vertical furnace grille visor & spiked red pauldrons."""
    reset_scene()
    m_red = make_pbr_mat(
        "RamCrimson", (0.72, 0.18, 0.14, 1.0), metallic=0.45, roughness=0.58,
        surface="armor_panel", normal_strength=0.60, uv_scale=2.2,
    )
    m_steel = make_pbr_mat(
        "RamSteel", (0.46, 0.48, 0.52, 1.0), metallic=0.82, roughness=0.50,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.2,
    )
    m_horn = make_pbr_mat("RamBoneHorn", (0.76, 0.68, 0.56, 1.0), roughness=0.68)
    m_fire = make_pbr_mat(
        "RamFurnaceGlow", (1.0, 0.56, 0.10, 1.0),
        emission_rgba=(1.0, 0.56, 0.10, 1.0), emission_strength=2.0,
    )

    arm = create_armature(
        "BufferOverflowRam",
        [
            ("body", (0, 0, 0.28), (0, 0, 1.12), None),
            ("arm_l", (-0.58, 0, 0.90), (-0.84, -0.18, 0.40), "body"),
            ("arm_r", (0.58, 0, 0.90), (0.84, -0.18, 0.40), "body"),
            ("leg_l", (-0.26, 0, 0.28), (-0.26, -0.05, 0.04), "body"),
            ("leg_r", (0.26, 0, 0.28), (0.26, -0.05, 0.04), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Chest", (0, 0, 0.72), (0.84, 0.56, 0.66), m_red, bevel_width=0.07), "body"),
        (add_beveled_box("Collar", (0, -0.18, 1.02), (0.58, 0.34, 0.14), m_steel, bevel_width=0.025), "body"),
        # Crimson furnace-grille knight helmet + glowing vertical orange grill slits + giant bull horns!
        (add_cylinder("Helm", (0, -0.06, 1.24), 0.28, 0.44, m_red, verts=16), "body"),
        (add_beveled_box("GrilleBack", (0, -0.32, 1.22), (0.34, 0.08, 0.28), m_fire, bevel_width=0.020), "body"),
        (add_beveled_box("GrilleBar1", (-0.09, -0.355, 1.22), (0.045, 0.05, 0.30), m_steel, bevel_width=0.008), "body"),
        (add_beveled_box("GrilleBar2", (0.0, -0.365, 1.22), (0.055, 0.06, 0.32), m_steel, bevel_width=0.008), "body"),
        (add_beveled_box("GrilleBar3", (0.09, -0.355, 1.22), (0.045, 0.05, 0.30), m_steel, bevel_width=0.008), "body"),
        (add_curved_tube("BullHornL", [(-0.24, -0.04, 1.38), (-0.48, -0.12, 1.44), (-0.46, -0.26, 1.72)], [0.092, 0.065, 0.016], m_horn, verts=12), "body"),
        (add_curved_tube("BullHornR", [(0.24, -0.04, 1.38), (0.48, -0.12, 1.44), (0.46, -0.26, 1.72)], [0.092, 0.065, 0.016], m_horn, verts=12), "body"),
        # Huge riveted spiked crimson pauldrons + battering fists
        (add_sphere("PauldL", (-0.60, 0, 0.98), (0.34, 0.32, 0.30), m_red, 16, 12), "arm_l"),
        (add_cone("SpkL1", (-0.82, 0, 1.14), 0.075, 0.014, 0.24, m_steel, rot=(0, -0.95, 0)), "arm_l"),
        (add_cone("SpkL2", (-0.62, 0, 1.28), 0.065, 0.014, 0.22, m_steel, rot=(0, -0.20, 0)), "arm_l"),
        (add_capsule("ArmL", (-0.68, -0.10, 0.62), 0.16, 0.38, m_steel, rot=(0.25, 0.2, 0)), "arm_l"),
        (add_sphere("PauldR", (0.60, 0, 0.98), (0.34, 0.32, 0.30), m_red, 16, 12), "arm_r"),
        (add_cone("SpkR1", (0.82, 0, 1.14), 0.075, 0.014, 0.24, m_steel, rot=(0, 0.95, 0)), "arm_r"),
        (add_cone("SpkR2", (0.62, 0, 1.28), 0.065, 0.014, 0.22, m_steel, rot=(0, 0.20, 0)), "arm_r"),
        (add_capsule("ArmR", (0.68, -0.10, 0.62), 0.16, 0.38, m_steel, rot=(0.25, -0.2, 0)), "arm_r"),
        (add_capsule("LegL", (-0.26, 0, 0.22), 0.16, 0.28, m_red), "leg_l"),
        (add_capsule("LegR", (0.26, 0, 0.22), 0.16, 0.28, m_red), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.52, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, "buffer_overflow_ram.glb"), [arm, mesh])


def build_dns_poison_spore():
    """Bioluminescent purple-and-lime toxic jellyfish with spotted cap, cluster of glowing green eyes & wavy tentacles."""
    reset_scene()
    m_purple = make_pbr_mat(
        "SporePurple", (0.46, 0.26, 0.68, 1.0), roughness=0.64,
        surface="bio_spore", normal_strength=0.56, uv_scale=2.2,
    )
    m_lime = make_pbr_mat(
        "SporeToxicLime", (0.48, 1.0, 0.22, 1.0),
        emission_rgba=(0.48, 1.0, 0.22, 1.0), emission_strength=1.8,
    )
    m_dark = make_pbr_mat("SporeDarkCore", (0.20, 0.12, 0.34, 1.0), roughness=0.72)

    arm = create_armature(
        "DnsPoisonSpore",
        [
            ("body", (0, 0, 0.56), (0, 0, 1.25), None),
            ("wing_l", (-0.34, 0, 0.64), (-0.54, 0, 0.16), "body"),
            ("wing_r", (0.34, 0, 0.64), (0.54, 0, 0.16), "body"),
        ],
    )
    cap_profile = [
        (0.64, 0.72), (0.68, 0.86), (0.58, 1.08), (0.38, 1.24), (0.14, 1.32),
    ]
    parts = [
        (add_lathe("BellCap", (0, 0, 0.0), cap_profile, m_purple, verts=22), "body"),
        (add_sphere("CapCrownGlow", (0, 0, 1.24), (0.28, 0.26, 0.14), m_lime, 14, 10), "body"),
        # Under-bell dark eye cluster core + 6 glowing lime eyes!
        (add_sphere("EyeCore", (0, -0.06, 0.68), (0.30, 0.28, 0.24), m_dark, 14, 10), "body"),
        (add_sphere("EyeC", (0.0, -0.32, 0.70), (0.095, 0.065, 0.095), m_lime, 12, 8), "body"),
        (add_sphere("EyeL1", (-0.15, -0.28, 0.74), (0.060, 0.045, 0.060), m_lime, 10, 8), "body"),
        (add_sphere("EyeR1", (0.15, -0.28, 0.74), (0.060, 0.045, 0.060), m_lime, 10, 8), "body"),
        (add_sphere("EyeL2", (-0.12, -0.29, 0.60), (0.052, 0.042, 0.052), m_lime, 10, 8), "body"),
        (add_sphere("EyeR2", (0.12, -0.29, 0.60), (0.052, 0.042, 0.052), m_lime, 10, 8), "body"),
    ]
    # Bioluminescent lime spots around the purple jellyfish bell
    for k in range(8):
        ang = k * (math.tau / 8.0)
        parts.append((
            add_sphere(f"Spot_{k}", (math.cos(ang) * 0.60, math.sin(ang) * 0.60, 0.94 + (k % 2) * 0.12), (0.065, 0.065, 0.055), m_lime, 8, 6),
            "body",
        ))
    # 6 sinuous flowing tentacles (alternating lime & purple)
    for k in range(6):
        ang = k * (math.tau / 6.0) + 0.25
        cx, cy = math.cos(ang) * 0.34, math.sin(ang) * 0.34
        bname = "wing_l" if cx < 0 else "wing_r"
        tmat = m_lime if k % 2 == 0 else m_purple
        parts.append((
            add_curved_tube(
                f"Tentacle_{k}",
                [(cx, cy, 0.68), (cx * 1.25, cy * 1.25, 0.44), (cx * 0.95, cy * 0.95, 0.22), (cx * 1.35, cy * 1.35, 0.05)],
                [0.055, 0.042, 0.028, 0.012], tmat, verts=8,
            ),
            bname,
        ))
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.35, has_rotor=False)
    export_glb(os.path.join(OUT_DIR, "dns_poison_spore.glb"), [arm, mesh])


def build_boss_spider_mech():
    """Crimson-and-brass steampunk siege spider boss with glowing furnace back, twin smokestacks, 4 amber eyes & fangs."""
    reset_scene()
    m_crimson = make_pbr_mat(
        "SpiderCrimson", (0.74, 0.18, 0.14, 1.0), metallic=0.45, roughness=0.56,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.8,
    )
    m_brass = make_pbr_mat(
        "SpiderBrass", (0.86, 0.66, 0.26, 1.0), metallic=0.82, roughness=0.46,
        surface="brushed_metal", normal_strength=0.40, uv_scale=2.0,
    )
    m_steel = make_pbr_mat(
        "SpiderSteel", (0.34, 0.36, 0.40, 1.0), metallic=0.84, roughness=0.52,
        surface="brushed_metal", normal_strength=0.45, uv_scale=2.0,
    )
    m_glow = make_pbr_mat(
        "SpiderAmberGlow", (1.0, 0.56, 0.10, 1.0),
        emission_rgba=(1.0, 0.56, 0.10, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "BossSpiderMech",
        [
            ("body", (0, 0, 0.56), (0, 0, 1.48), None),
            ("leg_l", (-0.68, -0.42, 0.72), (-1.28, -0.78, 0.06), "body"),
            ("leg_r", (0.68, -0.42, 0.72), (1.28, -0.78, 0.06), "body"),
            ("leg_bl", (-0.68, 0.46, 0.72), (-1.28, 0.82, 0.06), "body"),
            ("leg_br", (0.68, 0.46, 0.72), (1.28, 0.82, 0.06), "body"),
            ("arm_l", (-0.42, -0.72, 0.64), (-0.54, -1.16, 0.42), "body"),
            ("arm_r", (0.42, -0.72, 0.64), (0.54, -1.16, 0.42), "body"),
        ],
    )
    parts = [
        # Domed crimson-and-brass armored boiler carapace + glowing dorsal furnace vent!
        (add_sphere("Carapace", (0, 0.06, 0.92), (0.86, 0.92, 0.66), m_crimson, 24, 16), "body"),
        (add_beveled_box("FurnaceCore", (0, 0.08, 1.54), (0.44, 0.48, 0.14), m_glow, bevel_width=0.03), "body"),
        (add_torus("FurnaceRim", (0, 0.08, 1.56), 0.34, 0.06, m_brass, major_seg=20, minor_seg=8), "body"),
        # Twin perforated brass exhaust smokestacks angled rearward!
        (add_cylinder("SmokeStackL", (-0.34, 0.48, 1.72), 0.11, 0.54, m_brass, verts=14, rot=(-0.45, -0.22, 0)), "body"),
        (add_cylinder("SmokeStackR", (0.34, 0.48, 1.72), 0.11, 0.54, m_brass, verts=14, rot=(-0.45, 0.22, 0)), "body"),
        # Huge brass-trimmed spiked crimson shoulder armor plates
        (add_sphere("ShldPlateL", (-0.72, 0.0, 1.24), (0.42, 0.46, 0.34), m_crimson, 16, 12), "body"),
        (add_torus("ShldRimL", (-0.72, 0.0, 1.24), 0.38, 0.048, m_brass, major_seg=18, minor_seg=6, rot=(0, 0.55, 0)), "body"),
        (add_cone("ShldSpkL", (-0.98, 0.0, 1.48), 0.09, 0.016, 0.30, m_steel, rot=(0, -0.65, 0)), "body"),
        (add_sphere("ShldPlateR", (0.72, 0.0, 1.24), (0.42, 0.46, 0.34), m_crimson, 16, 12), "body"),
        (add_torus("ShldRimR", (0.72, 0.0, 1.24), 0.38, 0.048, m_brass, major_seg=18, minor_seg=6, rot=(0, -0.55, 0)), "body"),
        (add_cone("ShldSpkR", (0.98, 0.0, 1.48), 0.09, 0.016, 0.30, m_steel, rot=(0, 0.65, 0)), "body"),
        # 4 glowing amber arachnid eyes in brass bezels!
        (add_torus("EyeRimL1", (-0.22, -0.84, 0.90), 0.14, 0.032, m_brass, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeL1", (-0.22, -0.87, 0.90), (0.11, 0.07, 0.11), m_glow, 12, 8), "body"),
        (add_torus("EyeRimR1", (0.22, -0.84, 0.90), 0.14, 0.032, m_brass, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_sphere("EyeR1", (0.22, -0.87, 0.90), (0.11, 0.07, 0.11), m_glow, 12, 8), "body"),
        (add_sphere("EyeL2", (-0.42, -0.74, 1.02), (0.075, 0.055, 0.075), m_glow, 10, 8), "body"),
        (add_sphere("EyeR2", (0.42, -0.74, 1.02), (0.075, 0.055, 0.075), m_glow, 10, 8), "body"),
        # Curved steel pincer mandibles!
        (add_curved_tube("FangL", [(-0.28, -0.80, 0.66), (-0.40, -1.04, 0.54), (-0.24, -1.16, 0.36)], [0.095, 0.072, 0.016], m_steel, verts=10), "arm_l"),
        (add_curved_tube("FangR", [(0.28, -0.80, 0.66), (0.40, -1.04, 0.54), (0.24, -1.16, 0.36)], [0.095, 0.072, 0.016], m_steel, verts=10), "arm_r"),
    ]
    # 4 heavy crimson-armored brass-jointed spider legs
    for bname, sx, sy in [("leg_l", -1, -1), ("leg_r", 1, -1), ("leg_bl", -1, 1), ("leg_br", 1, 1)]:
        pts = [(sx * 0.64, sy * 0.34, 0.78), (sx * 1.16, sy * 0.64, 1.04), (sx * 1.38, sy * 0.78, 0.06)]
        parts.append((add_curved_tube(f"Leg_{bname}", pts, [0.14, 0.11, 0.055], m_steel, verts=10), bname))
        parts.append((add_sphere(f"Knee_{bname}", pts[1], (0.17, 0.17, 0.17), m_brass, 12, 8), bname))
        parts.append((add_beveled_box(f"ShinGuard_{bname}", (sx * 1.24, sy * 0.70, 0.66), (0.18, 0.24, 0.44), m_crimson, rot=(0, sx * 0.25, 0), bevel_width=0.03), bname))
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.42, bob_amp=0.10, four_leg=True)
    export_glb(os.path.join(OUT_DIR, "boss_spider_mech.glb"), [arm, mesh])


def build_boss_drm_titan():
    """Regal purple-and-gold crowned dreadnought king boss with glowing gold eyes, gemmed crown & rune collar."""
    reset_scene()
    m_purple = make_pbr_mat(
        "KingPurple", (0.36, 0.24, 0.56, 1.0), metallic=0.52, roughness=0.56,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.8,
    )
    m_gold = make_pbr_mat(
        "KingGold", (0.94, 0.74, 0.22, 1.0), metallic=0.86, roughness=0.42,
        surface="runic_metal", normal_strength=0.50, uv_scale=2.0,
    )
    m_dark = make_pbr_mat("KingHelmVoid", (0.09, 0.07, 0.14, 1.0), roughness=0.80)
    m_gem = make_pbr_mat(
        "KingVioletGem", (0.82, 0.34, 1.0, 1.0),
        emission_rgba=(0.82, 0.34, 1.0, 1.0), emission_strength=1.8,
    )
    m_eye = make_pbr_mat(
        "KingAmberEye", (1.0, 0.70, 0.14, 1.0),
        emission_rgba=(1.0, 0.70, 0.14, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "BossDrmTitan",
        [
            ("body", (0, 0, 0.42), (0, 0, 1.62), None),
            ("arm_l", (-0.84, 0, 1.32), (-1.14, -0.18, 0.56), "body"),
            ("arm_r", (0.84, 0, 1.32), (1.14, -0.18, 0.56), "body"),
            ("leg_l", (-0.36, 0, 0.44), (-0.36, -0.06, 0.06), "body"),
            ("leg_r", (0.36, 0, 0.44), (0.36, -0.06, 0.06), "body"),
        ],
    )
    parts = [
        # Massive purple dreadnought breastplate + ornate gold chest cross & rune gorget!
        (add_beveled_box("Chest", (0, 0, 1.02), (1.12, 0.72, 0.92), m_purple, bevel_width=0.09), "body"),
        (add_beveled_box("GoldCrossV", (0, -0.37, 1.02), (0.16, 0.08, 0.76), m_gold, bevel_width=0.022), "body"),
        (add_beveled_box("GoldCrossH", (0, -0.37, 1.18), (0.86, 0.08, 0.16), m_gold, bevel_width=0.022), "body"),
        (add_torus("RuneCollar", (0, -0.04, 1.50), 0.46, 0.10, m_gold, major_seg=22, minor_seg=8), "body"),
        # Knight helm + T-slit dark faceplate + fierce glowing golden eyes + 5-point jeweled golden king crown!
        (add_cylinder("Helm", (0, -0.04, 1.78), 0.30, 0.46, m_purple, verts=16), "body"),
        (add_beveled_box("FaceVoid", (0, -0.32, 1.76), (0.28, 0.08, 0.28), m_dark, bevel_width=0.015), "body"),
        (add_sphere("EyeL", (-0.11, -0.35, 1.82), (0.068, 0.036, 0.042), m_eye, 10, 8), "body"),
        (add_sphere("EyeR", (0.11, -0.35, 1.82), (0.068, 0.036, 0.042), m_eye, 10, 8), "body"),
        (add_torus("CrownBand", (0, -0.04, 2.04), 0.31, 0.058, m_gold, major_seg=20, minor_seg=8), "body"),
        (add_cone("CrownSpireC", (0, -0.32, 2.26), 0.088, 0.014, 0.38, m_gold, verts=6), "body"),
        (add_faceted_crystal("CrownGem", (0, -0.36, 2.18), 0.068, 0.16, m_gem, sides=4), "body"),
        (add_cone("CrownSpireL", (-0.26, -0.14, 2.22), 0.072, 0.014, 0.30, m_gold, verts=6, rot=(0, -0.18, 0)), "body"),
        (add_cone("CrownSpireR", (0.26, -0.14, 2.22), 0.072, 0.014, 0.30, m_gold, verts=6, rot=(0, 0.18, 0)), "body"),
        # Towering arched gold-trimmed purple pauldrons with diamond gems + gauntlets
        (add_sphere("PauldL", (-0.86, 0, 1.40), (0.46, 0.44, 0.42), m_purple, 16, 12), "arm_l"),
        (add_torus("PauldGoldL", (-0.86, 0, 1.40), 0.44, 0.065, m_gold, major_seg=18, minor_seg=8, rot=(0, 0.55, 0)), "arm_l"),
        (add_faceted_crystal("PGemL", (-0.86, -0.40, 1.38), 0.095, 0.20, m_gem, sides=4, rot=(math.pi * 0.5, 0, 0)), "arm_l"),
        (add_capsule("ArmL", (-0.98, -0.12, 0.88), 0.20, 0.54, m_purple, rot=(0.2, 0.16, 0)), "arm_l"),
        (add_sphere("PauldR", (0.86, 0, 1.40), (0.46, 0.44, 0.42), m_purple, 16, 12), "arm_r"),
        (add_torus("PauldGoldR", (0.86, 0, 1.40), 0.44, 0.065, m_gold, major_seg=18, minor_seg=8, rot=(0, -0.55, 0)), "arm_r"),
        (add_faceted_crystal("PGemR", (0.86, -0.40, 1.38), 0.095, 0.20, m_gem, sides=4, rot=(math.pi * 0.5, 0, 0)), "arm_r"),
        (add_capsule("ArmR", (0.98, -0.12, 0.88), 0.20, 0.54, m_purple, rot=(0.2, -0.16, 0)), "arm_r"),
        (add_capsule("LegL", (-0.36, 0, 0.34), 0.22, 0.44, m_purple), "leg_l"),
        (add_beveled_box("BootL", (-0.36, -0.10, 0.12), (0.34, 0.52, 0.22), m_gold, bevel_width=0.05), "leg_l"),
        (add_capsule("LegR", (0.36, 0, 0.34), 0.22, 0.44, m_purple), "leg_r"),
        (add_beveled_box("BootR", (0.36, -0.10, 0.12), (0.34, 0.52, 0.22), m_gold, bevel_width=0.05), "leg_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.40, bob_amp=0.10)
    export_glb(os.path.join(OUT_DIR, "boss_drm_titan.glb"), [arm, mesh])


def build_boss_root2shell_overlord():
    """Winged obsidian-and-magenta cyber-valkyrie overlord boss with tall spiked pink crown, plasma wings & twin energy scythes."""
    reset_scene()
    m_obs = make_pbr_mat(
        "OverlordObsidian", (0.14, 0.13, 0.18, 1.0), metallic=0.78, roughness=0.48,
        surface="armor_panel", normal_strength=0.60, uv_scale=1.8,
    )
    m_pink = make_pbr_mat(
        "OverlordMagenta", (0.96, 0.26, 0.86, 1.0),
        emission_rgba=(0.96, 0.26, 0.86, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "BossRoot2ShellOverlord",
        [
            ("body", (0, 0, 0.40), (0, 0, 1.56), None),
            ("arm_l", (-0.72, 0, 1.24), (-1.12, -0.26, 0.72), "body"),
            ("arm_r", (0.72, 0, 1.24), (1.12, -0.26, 0.72), "body"),
            ("leg_l", (-0.30, 0, 0.42), (-0.30, -0.04, 0.06), "body"),
            ("leg_r", (0.30, 0, 0.42), (0.30, -0.04, 0.06), "body"),
        ],
    )
    parts = [
        (add_beveled_box("Chest", (0, 0, 0.98), (0.86, 0.52, 0.82), m_obs, bevel_width=0.075), "body"),
        (add_faceted_crystal("ChestGem", (0, -0.28, 1.12), 0.14, 0.28, m_pink, sides=4), "body"),
        (add_faceted_crystal("BeltGem", (0, -0.28, 0.62), 0.11, 0.22, m_pink, sides=4), "body"),
        # Angular dark helm + glowing magenta visor + 4-pronged magenta-edged crown!
        (add_sphere("Helm", (0, -0.04, 1.62), (0.27, 0.28, 0.30), m_obs, 18, 12), "body"),
        (add_beveled_box("VisorV", (0, -0.30, 1.60), (0.24, 0.06, 0.16), m_pink, bevel_width=0.016), "body"),
        (add_cone("CrownL1", (-0.18, -0.06, 2.02), 0.075, 0.012, 0.48, m_pink, rot=(0, -0.14, 0)), "body"),
        (add_cone("CrownR1", (0.18, -0.06, 2.02), 0.075, 0.012, 0.48, m_pink, rot=(0, 0.14, 0)), "body"),
        (add_cone("CrownL2", (-0.34, -0.04, 1.88), 0.060, 0.012, 0.36, m_pink, rot=(0, -0.38, 0)), "body"),
        (add_cone("CrownR2", (0.34, -0.04, 1.88), 0.060, 0.012, 0.36, m_pink, rot=(0, 0.38, 0)), "body"),
        # Spiked obsidian pauldrons + twin plasma energy scythes!
        (add_sphere("PauldL", (-0.70, 0, 1.34), (0.34, 0.32, 0.30), m_obs, 14, 10), "arm_l"),
        (add_cone("PSpkL", (-0.82, 0, 1.62), 0.08, 0.014, 0.30, m_pink, rot=(0, -0.45, 0)), "arm_l"),
        (add_capsule("ArmL", (-0.82, -0.14, 0.90), 0.14, 0.48, m_obs, rot=(0.35, 0.22, 0)), "arm_l"),
        (add_cylinder("ScythePoleL", (-1.04, -0.34, 0.94), 0.042, 1.48, m_obs, verts=10, rot=(0.18, 0.25, 0)), "arm_l"),
        (add_curved_tube("ScytheBladeL", [(-1.18, -0.46, 1.56), (-1.48, -0.58, 1.46), (-1.58, -0.64, 1.12)], [0.11, 0.085, 0.016], m_pink, verts=10), "arm_l"),

        (add_sphere("PauldR", (0.70, 0, 1.34), (0.34, 0.32, 0.30), m_obs, 14, 10), "arm_r"),
        (add_cone("PSpkR", (0.82, 0, 1.62), 0.08, 0.014, 0.30, m_pink, rot=(0, 0.45, 0)), "arm_r"),
        (add_capsule("ArmR", (0.82, -0.14, 0.90), 0.14, 0.48, m_obs, rot=(0.35, -0.22, 0)), "arm_r"),
        (add_cylinder("ScythePoleR", (1.04, -0.34, 0.94), 0.042, 1.48, m_obs, verts=10, rot=(0.18, -0.25, 0)), "arm_r"),
        (add_curved_tube("ScytheBladeR", [(1.18, -0.46, 1.56), (1.48, -0.58, 1.46), (1.58, -0.64, 1.12)], [0.11, 0.085, 0.016], m_pink, verts=10), "arm_r"),
        (add_capsule("LegL", (-0.30, 0, 0.32), 0.16, 0.44, m_obs), "leg_l"),
        (add_capsule("LegR", (0.30, 0, 0.32), 0.16, 0.44, m_obs), "leg_r"),
    ]
    # Sweeping 6-feather radiant magenta plasma wings!
    for side in (-1.0, 1.0):
        for idx, (dz, length, ang) in enumerate([(0.34, 1.12, 0.65), (0.08, 0.98, 0.95), (-0.16, 0.76, 1.24)]):
            parts.append((
                add_beveled_box(
                    f"PlasmaWing_{int(side)}_{idx}",
                    (side * (0.74 + idx * 0.14), 0.34, 1.48 + dz),
                    (0.16, 0.045, length), m_pink,
                    rot=(0.24, side * ang, 0), bevel_width=0.014,
                ),
                "body",
            ))
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.45, bob_amp=0.11)
    export_glb(os.path.join(OUT_DIR, "boss_root2shell_overlord.glb"), [arm, mesh])


def build_boss_kernel_vortex():
    """Cosmic fiery solar-blackhole vortex core wrapped in 3 nested + 2 orbiting rune-inscribed brass gyroscope rings."""
    reset_scene()
    m_brass = make_pbr_mat(
        "VortexRuneBrass", (0.86, 0.64, 0.24, 1.0), metallic=0.84, roughness=0.44,
        surface="runic_metal", normal_strength=0.56, uv_scale=1.8,
    )
    m_void = make_pbr_mat("VortexCenter", (0.04, 0.01, 0.02, 1.0), roughness=0.92)
    m_fire = make_pbr_mat(
        "VortexSolarFire", (1.0, 0.44, 0.08, 1.0),
        emission_rgba=(1.0, 0.44, 0.08, 1.0), emission_strength=2.3,
    )
    m_red = make_pbr_mat(
        "VortexRuneRed", (1.0, 0.22, 0.08, 1.0),
        emission_rgba=(1.0, 0.22, 0.08, 1.0), emission_strength=1.8,
    )

    arm = create_armature(
        "BossKernelVortex",
        [
            ("body", (0, 0, 1.15), (0, 0, 1.65), None),
            ("wing_l", (-0.85, 0, 1.15), (-1.45, 0, 1.45), "body"),
            ("wing_r", (0.85, 0, 1.15), (1.45, 0, 0.85), "body"),
            ("spin", (0, 0, 1.15), (0, 0, 1.85), "body"),
        ],
    )
    parts = [
        # Swirled fiery solar vortex black-hole core!
        (add_sphere("BlackHole", (0, 0, 1.15), (0.36, 0.36, 0.36), m_void, 20, 14), "body"),
        (add_torus("FireCorona1", (0, 0, 1.15), 0.44, 0.095, m_fire, major_seg=24, minor_seg=10, rot=(math.pi * 0.5, 0, 0)), "body"),
        (add_torus("FireCorona2", (0, 0, 1.15), 0.48, 0.055, m_fire, major_seg=24, minor_seg=8, rot=(0.45, 0.55, 0)), "spin"),
        # 3 nested heavy rune-inscribed golden-brass gyro rings with glowing red rune edges!
        (add_torus("GyroA", (0, 0, 1.15), 0.82, 0.078, m_brass, major_seg=28, minor_seg=10, rot=(0.35, 0.22, 0)), "spin"),
        (add_torus("GyroAGlow", (0, 0, 1.15), 0.82, 0.036, m_red, major_seg=24, minor_seg=6, rot=(0.35, 0.22, 0)), "spin"),
        (add_torus("GyroB", (0, 0, 1.15), 1.06, 0.082, m_brass, major_seg=28, minor_seg=10, rot=(1.25, -0.45, 0.3)), "body"),
        (add_torus("GyroBGlow", (0, 0, 1.15), 1.06, 0.036, m_red, major_seg=24, minor_seg=6, rot=(1.25, -0.45, 0.3)), "body"),
        (add_torus("GyroC", (0, 0, 1.15), 1.28, 0.075, m_brass, major_seg=28, minor_seg=10, rot=(-0.55, 0.85, 0.2)), "spin"),
        # 2 detached smaller orbiting brass rune rings flanking the sphere!
        (add_torus("MiniRingL", (-1.18, -0.18, 1.62), 0.38, 0.058, m_brass, major_seg=18, minor_seg=8, rot=(0.8, 0.5, 0)), "wing_l"),
        (add_torus("MiniGlowL", (-1.18, -0.18, 1.62), 0.38, 0.025, m_red, major_seg=16, minor_seg=6, rot=(0.8, 0.5, 0)), "wing_l"),
        (add_torus("MiniRingR", (1.18, 0.18, 0.68), 0.38, 0.058, m_brass, major_seg=18, minor_seg=8, rot=(-0.7, 0.4, 0)), "wing_r"),
        (add_torus("MiniGlowR", (1.18, 0.18, 0.68), 0.38, 0.025, m_red, major_seg=16, minor_seg=6, rot=(-0.7, 0.4, 0)), "wing_r"),
    ]
    mesh = bind_parts_to_bones(arm, parts)
    add_fly_anims(arm, flap_amp=0.40, has_rotor=True)
    export_glb(os.path.join(OUT_DIR, "boss_kernel_vortex.glb"), [arm, mesh])


def _add_dragon_head(parts, bone, prefix, origin, scale, yaw, m_blue, m_silver, m_horn, m_glow):
    """Build a sculpted ferocious electric-blue cyber-dragon head with horns, fangs & glowing plasma maw."""
    ox, oy, oz = origin
    s = scale
    # Sculpted snout + armored brow + lower jaw
    parts.append((add_sphere(f"{prefix}_Skull", (ox, oy, oz), (0.28 * s, 0.34 * s, 0.24 * s), m_blue, 16, 12, rot=(0, 0, yaw)), bone))
    parts.append((add_beveled_box(f"{prefix}_Snout", (ox + math.sin(yaw) * 0.28 * s, oy - math.cos(yaw) * 0.32 * s, oz + 0.02 * s), (0.28 * s, 0.38 * s, 0.18 * s), m_blue, rot=(0, 0, yaw), bevel_width=0.04 * s), bone))
    parts.append((add_beveled_box(f"{prefix}_Jaw", (ox + math.sin(yaw) * 0.26 * s, oy - math.cos(yaw) * 0.30 * s, oz - 0.14 * s), (0.24 * s, 0.34 * s, 0.10 * s), m_silver, rot=(0.24, 0, yaw), bevel_width=0.025 * s), bone))
    # Glowing electric cyan breath inside open jaws + forehead diamond + fierce eyes!
    parts.append((add_sphere(f"{prefix}_Breath", (ox + math.sin(yaw) * 0.32 * s, oy - math.cos(yaw) * 0.36 * s, oz - 0.06 * s), (0.14 * s, 0.20 * s, 0.11 * s), m_glow, 12, 8), bone))
    parts.append((add_faceted_crystal(f"{prefix}_Gem", (ox, oy - 0.12 * s, oz + 0.26 * s), 0.08 * s, 0.18 * s, m_glow, sides=4), bone))
    parts.append((add_sphere(f"{prefix}_EyeL", (ox - 0.14 * s, oy - 0.26 * s, oz + 0.08 * s), (0.055 * s, 0.04 * s, 0.042 * s), m_glow, 10, 8), bone))
    parts.append((add_sphere(f"{prefix}_EyeR", (ox + 0.14 * s, oy - 0.26 * s, oz + 0.08 * s), (0.055 * s, 0.04 * s, 0.042 * s), m_glow, 10, 8), bone))
    # Curved twin cyber-dragon horns!
    parts.append((add_curved_tube(f"{prefix}_HornL", [(ox - 0.16 * s, oy + 0.05 * s, oz + 0.18 * s), (ox - 0.28 * s, oy + 0.20 * s, oz + 0.42 * s), (ox - 0.26 * s, oy + 0.34 * s, oz + 0.62 * s)], [0.065 * s, 0.045 * s, 0.012 * s], m_horn, verts=10), bone))
    parts.append((add_curved_tube(f"{prefix}_HornR", [(ox + 0.16 * s, oy + 0.05 * s, oz + 0.18 * s), (ox + 0.28 * s, oy + 0.20 * s, oz + 0.42 * s), (ox + 0.26 * s, oy + 0.34 * s, oz + 0.62 * s)], [0.065 * s, 0.045 * s, 0.012 * s], m_horn, verts=10), bone))


def build_boss_cloud_hydra():
    """Massive 3-headed electric-blue cyber-dragon hydra boss with ribbed silver belly scales & glowing cyan plasma maws."""
    reset_scene()
    m_blue = make_pbr_mat(
        "HydraCobalt", (0.20, 0.36, 0.72, 1.0), metallic=0.42, roughness=0.54,
        surface="chitin_scale", normal_strength=0.60, uv_scale=1.8,
    )
    m_silver = make_pbr_mat(
        "HydraScaleSilver", (0.58, 0.68, 0.78, 1.0), metallic=0.72, roughness=0.48,
        surface="armor_panel", normal_strength=0.48, uv_scale=2.0,
    )
    m_horn = make_pbr_mat("HydraHorn", (0.34, 0.40, 0.48, 1.0), metallic=0.65, roughness=0.54)
    m_glow = make_pbr_mat(
        "HydraLightning", (0.24, 0.94, 1.0, 1.0),
        emission_rgba=(0.24, 0.94, 1.0, 1.0), emission_strength=2.3,
    )

    arm = create_armature(
        "CloudHydra",
        [
            ("body", (0, 0, 0.42), (0, 0, 1.35), None),
            ("leg_l", (-0.72, -0.45, 0.48), (-0.98, -0.62, 0.04), "body"),
            ("leg_r", (0.72, -0.45, 0.48), (0.98, -0.62, 0.04), "body"),
            ("leg_bl", (-0.72, 0.50, 0.48), (-0.98, 0.66, 0.04), "body"),
            ("leg_br", (0.72, 0.50, 0.48), (0.98, 0.66, 0.04), "body"),
            ("arm_l", (-0.64, -0.26, 1.15), (-0.96, -0.88, 1.68), "body"),
            ("arm_r", (0.64, -0.26, 1.15), (0.96, -0.88, 1.68), "body"),
        ],
    )
    parts = [
        # Massive armored cobalt dragon body + silver segmented ventral scales + dorsal glowing fins
        (add_sphere("HydraBody", (0, 0.08, 0.76), (0.86, 0.78, 0.56), m_blue, 22, 14), "body"),
        (add_beveled_box("BellyScale1", (0, -0.58, 0.64), (0.54, 0.16, 0.16), m_silver, bevel_width=0.03), "body"),
        (add_beveled_box("BellyScale2", (0, -0.60, 0.84), (0.60, 0.16, 0.16), m_silver, bevel_width=0.03), "body"),
        (add_beveled_box("BellyScale3", (0, -0.54, 1.04), (0.52, 0.16, 0.16), m_silver, bevel_width=0.03), "body"),
        (add_sphere("ChestCore", (0, -0.64, 0.84), (0.14, 0.08, 0.18), m_glow, 10, 8), "body"),
        # 3 sinuous dragon necks with silver throat plates!
        (add_curved_tube("NeckC", [(0, -0.20, 1.04), (0, -0.34, 1.62), (0, -0.68, 2.04)], [0.28, 0.22, 0.18], m_blue, verts=14), "body"),
        (add_curved_tube("NeckL", [(-0.46, -0.16, 1.00), (-0.84, -0.40, 1.44), (-0.94, -0.78, 1.72)], [0.24, 0.18, 0.15], m_blue, verts=12), "arm_l"),
        (add_curved_tube("NeckR", [(0.46, -0.16, 1.00), (0.84, -0.40, 1.44), (0.94, -0.78, 1.72)], [0.24, 0.18, 0.15], m_blue, verts=12), "arm_r"),
        # 4 heavy clawed dragon legs
        (add_capsule("LegFL", (-0.82, -0.48, 0.30), 0.18, 0.42, m_blue, rot=(0.24, -0.32, 0)), "leg_l"),
        (add_capsule("LegFR", (0.82, -0.48, 0.30), 0.18, 0.42, m_blue, rot=(0.24, 0.32, 0)), "leg_r"),
        (add_capsule("LegBL", (-0.82, 0.54, 0.30), 0.18, 0.42, m_blue, rot=(-0.24, -0.32, 0)), "leg_bl"),
        (add_capsule("LegBR", (0.82, 0.54, 0.30), 0.18, 0.42, m_blue, rot=(-0.24, 0.32, 0)), "leg_br"),
    ]
    _add_dragon_head(parts, "body", "HeadC", (0.0, -0.82, 2.08), 1.12, 0.0, m_blue, m_silver, m_horn, m_glow)
    _add_dragon_head(parts, "arm_l", "HeadL", (-0.96, -0.92, 1.74), 0.94, 0.28, m_blue, m_silver, m_horn, m_glow)
    _add_dragon_head(parts, "arm_r", "HeadR", (0.96, -0.92, 1.74), 0.94, -0.28, m_blue, m_silver, m_horn, m_glow)
    mesh = bind_parts_to_bones(arm, parts)
    add_walk_anims(arm, stride_amp=0.38, bob_amp=0.08, four_leg=True)
    export_glb(os.path.join(OUT_DIR, "boss_cloud_hydra.glb"), [arm, mesh])


if __name__ == "__main__":
    print("==> Generating 21 high-detail rigged & animated Enemy/Boss .glb models (Nano Banana lookalikes)...")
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
