"""Generate 6 sculpted, rigged, animated 3D weapon .glb models for TuxFighter's
unified 3D Showroom & Weapon Unlock Popup.
"""

import math
import os
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from common import (
    add_beveled_box,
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

WEAPONS_DIR = os.path.abspath(os.path.join(SCRIPT_DIR, "../../assets/models/weapons"))


def _hover_idle(bone_map, t, base_z=0.0):
    bone_map["root"].location = (0.0, 0.0, base_z + math.sin(t * math.tau) * 0.07)
    bone_map["root"].rotation_euler = (math.sin(t * math.tau) * 0.04, math.cos(t * math.tau) * 0.05, 0.0)


def build_ping_pistol():
    """Sleek cyan cyber sidearm with pulsing barrel core."""
    reset_scene()
    m_body = make_pbr_mat(
        "PingBody", (0.14, 0.19, 0.28, 1.0), metallic=0.80, roughness=0.28,
        surface="brushed_metal", normal_strength=0.40, uv_scale=1.6,
    )
    m_trim = make_pbr_mat("PingTrim", (0.72, 0.80, 0.90, 1.0), metallic=0.90, roughness=0.20)
    m_glow = make_pbr_mat(
        "PingGlow", (0.18, 0.92, 1.0, 1.0),
        emission_rgba=(0.18, 0.92, 1.0, 1.0), emission_strength=3.8,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("core", (0.28, 0, 1.12), (0.65, 0, 1.12), "root"),
    ]
    arm = create_armature("ArmPingPistol", bones)

    parts = [
        (add_beveled_box("Slide", (0.10, 0.0, 1.12), (1.18, 0.28, 0.30), m_body, bevel_width=0.04), "root"),
        (add_beveled_box("UnderFrame", (0.14, 0.0, 0.92), (0.86, 0.22, 0.16), m_trim, bevel_width=0.025), "root"),
        (add_beveled_box("Grip", (-0.34, 0.0, 0.62), (0.28, 0.20, 0.66), m_body, rot=(0, 0.26, 0), bevel_width=0.04), "root"),
        (add_cylinder("Muzzle", (0.76, 0.0, 1.12), 0.11, 0.24, m_trim, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("Sight", (-0.28, 0.0, 1.30), 0.05, 0.12, m_glow, verts=8), "root"),
        (add_beveled_box("MagCap", (-0.43, 0.0, 0.29), (0.31, 0.22, 0.08), m_glow, rot=(0, 0.26, 0), bevel_width=0.015), "root"),
        (add_cylinder("CoreStrip", (0.22, 0.0, 1.12), 0.07, 0.72, m_glow, verts=10, rot=(0, math.pi * 0.5, 0)), "core"),
        (add_torus("PulseRing", (0.64, 0.0, 1.12), 0.15, 0.03, m_glow, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "core"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.14
        bm["core"].scale = (1.0, s, s)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_ping_pistol.glb"), [arm, mesh])


def build_sh_blaster():
    """Tactical pulse carbine with glowing cyan energy magazine and cooling fins."""
    reset_scene()
    m_body = make_pbr_mat(
        "ShBody", (0.13, 0.18, 0.28, 1.0), metallic=0.82, roughness=0.28,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_steel = make_pbr_mat("ShSteel", (0.68, 0.76, 0.88, 1.0), metallic=0.90, roughness=0.22)
    m_glow = make_pbr_mat(
        "ShGlow", (0.24, 0.88, 1.0, 1.0),
        emission_rgba=(0.24, 0.88, 1.0, 1.0), emission_strength=3.8,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("mag", (0.05, 0, 0.76), (0.05, 0, 0.45), "root"),
    ]
    arm = create_armature("ArmShBlaster", bones)

    parts = [
        (add_beveled_box("Receiver", (0.0, 0.0, 1.08), (1.35, 0.30, 0.34), m_body, bevel_width=0.04), "root"),
        (add_beveled_box("Stock", (-0.96, 0.0, 1.00), (0.62, 0.22, 0.24), m_body, bevel_width=0.03), "root"),
        (add_beveled_box("ButtPlate", (-1.28, 0.0, 0.96), (0.10, 0.24, 0.40), m_steel, bevel_width=0.02), "root"),
        (add_beveled_box("Grip", (-0.42, 0.0, 0.66), (0.24, 0.20, 0.56), m_body, rot=(0, 0.28, 0), bevel_width=0.03), "root"),
        (add_cylinder("Barrel", (0.98, 0.0, 1.10), 0.095, 0.72, m_steel, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_beveled_box("RailTop", (0.14, 0.0, 1.31), (1.05, 0.16, 0.10), m_steel, bevel_width=0.02), "root"),
        (add_cylinder("Scope", (-0.06, 0.0, 1.46), 0.11, 0.54, m_body, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("ScopeLens", (0.21, 0.0, 1.46), 0.085, 0.05, m_glow, verts=10, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("MuzzleGlow", (1.34, 0.0, 1.10), 0.12, 0.12, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("MagCell", (0.16, 0.0, 0.72), 0.11, 0.48, m_glow, verts=10, rot=(0, -0.18, 0)), "mag"),
        (add_beveled_box("MagGuard", (0.16, 0.0, 0.48), (0.26, 0.24, 0.10), m_steel, bevel_width=0.02), "mag"),
    ]
    for fx in [0.76, 0.94, 1.12]:
        parts.append((add_torus(f"Fin_{fx}", (fx, 0.0, 1.10), 0.14, 0.026, m_glow, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "root"))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.08
        bm["mag"].scale = (s, s, 1.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_sh_blaster.glb"), [arm, mesh])


def build_grep_spread():
    """Triple-barrel fan shotgun with pulsing emerald coils."""
    reset_scene()
    m_body = make_pbr_mat(
        "GrepBody", (0.11, 0.20, 0.17, 1.0), metallic=0.78, roughness=0.30,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_steel = make_pbr_mat("GrepSteel", (0.72, 0.80, 0.78, 1.0), metallic=0.88, roughness=0.22)
    m_glow = make_pbr_mat(
        "GrepGlow", (0.22, 1.0, 0.54, 1.0),
        emission_rgba=(0.22, 1.0, 0.54, 1.0), emission_strength=3.8,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("coils", (0.72, 0, 1.08), (1.15, 0, 1.08), "root"),
    ]
    arm = create_armature("ArmGrepSpread", bones)

    parts = [
        (add_beveled_box("Body", (-0.12, 0.0, 1.06), (1.18, 0.42, 0.36), m_body, bevel_width=0.045), "root"),
        (add_beveled_box("Stock", (-0.98, 0.0, 0.96), (0.64, 0.28, 0.28), m_body, rot=(0, -0.10, 0), bevel_width=0.035), "root"),
        (add_beveled_box("Grip", (-0.50, 0.0, 0.64), (0.26, 0.22, 0.54), m_body, rot=(0, 0.25, 0), bevel_width=0.035), "root"),
        (add_beveled_box("Pump", (0.38, 0.0, 0.82), (0.54, 0.34, 0.20), m_steel, bevel_width=0.03), "root"),
    ]
    for dy, yaw in [(-0.20, -0.12), (0.0, 0.0), (0.20, 0.12)]:
        parts.append((
            add_cylinder(f"Barrel_{dy}", (0.86, dy, 1.10), 0.095, 0.98, m_steel, verts=12, rot=(0, math.pi * 0.5, yaw)),
            "root",
        ))
        parts.append((
            add_torus(f"Coil_{dy}", (1.18, dy * 1.18, 1.10), 0.12, 0.028, m_glow, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, yaw)),
            "coils",
        ))
    parts.append((add_sphere("CenterOrb", (0.48, 0.0, 1.10), (0.18, 0.18, 0.18), m_glow, 12, 8), "coils"))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.11
        bm["coils"].scale = (1.0, s, s)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_grep_spread.glb"), [arm, mesh])


def build_gcc_railgun():
    """Elongated twin-rail electromagnetic rifle with glowing golden magnetic rings."""
    reset_scene()
    m_body = make_pbr_mat(
        "GccBody", (0.16, 0.16, 0.22, 1.0), metallic=0.84, roughness=0.26,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_gold = make_pbr_mat("GccGold", (0.94, 0.72, 0.20, 1.0), metallic=0.92, roughness=0.20)
    m_glow = make_pbr_mat(
        "GccGlow", (1.0, 0.86, 0.26, 1.0),
        emission_rgba=(1.0, 0.86, 0.26, 1.0), emission_strength=4.0,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("ring_a", (0.58, 0, 1.12), (0.95, 0, 1.12), "root"),
        ("ring_b", (1.12, 0, 1.12), (1.48, 0, 1.12), "root"),
    ]
    arm = create_armature("ArmGccRailgun", bones)

    parts = [
        (add_beveled_box("Chassis", (-0.28, 0.0, 1.08), (1.28, 0.34, 0.38), m_body, bevel_width=0.04), "root"),
        (add_beveled_box("Stock", (-1.18, 0.0, 1.02), (0.68, 0.24, 0.26), m_body, bevel_width=0.03), "root"),
        (add_beveled_box("Grip", (-0.54, 0.0, 0.66), (0.24, 0.20, 0.56), m_body, rot=(0, 0.26, 0), bevel_width=0.03), "root"),
        (add_beveled_box("RailUpper", (0.92, 0.0, 1.24), (1.42, 0.14, 0.10), m_gold, bevel_width=0.02), "root"),
        (add_beveled_box("RailLower", (0.92, 0.0, 0.98), (1.42, 0.14, 0.10), m_gold, bevel_width=0.02), "root"),
        (add_cylinder("BeamCore", (0.90, 0.0, 1.11), 0.055, 1.38, m_glow, verts=10, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("Scope", (-0.18, 0.0, 1.44), 0.10, 0.72, m_body, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("ScopeGlow", (0.18, 0.0, 1.44), 0.08, 0.06, m_glow, verts=10, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_torus("MagRingA", (0.62, 0.0, 1.11), 0.24, 0.035, m_glow, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "ring_a"),
        (add_torus("MagRingB", (1.16, 0.0, 1.11), 0.22, 0.035, m_glow, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "ring_b"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        bm["ring_a"].rotation_euler = (t * math.tau, 0.0, 0.0)
        bm["ring_b"].rotation_euler = (-t * math.tau, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_gcc_railgun.glb"), [arm, mesh])


def build_systemd_minigun():
    """Twin violet rotary Gatling cannon with continuously spinning barrels."""
    reset_scene()
    m_body = make_pbr_mat(
        "SysBody", (0.18, 0.14, 0.28, 1.0), metallic=0.82, roughness=0.28,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_steel = make_pbr_mat("SysSteel", (0.72, 0.72, 0.84, 1.0), metallic=0.92, roughness=0.20)
    m_glow = make_pbr_mat(
        "SysGlow", (0.80, 0.42, 1.0, 1.0),
        emission_rgba=(0.80, 0.42, 1.0, 1.0), emission_strength=3.8,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("rotor_l", (0.78, -0.24, 1.04), (1.38, -0.24, 1.04), "root"),
        ("rotor_r", (0.78, 0.24, 1.04), (1.38, 0.24, 1.04), "root"),
    ]
    arm = create_armature("ArmSystemdMinigun", bones)

    parts = [
        (add_beveled_box("Housing", (-0.18, 0.0, 1.06), (1.16, 0.78, 0.46), m_body, bevel_width=0.05), "root"),
        (add_cylinder("Drum", (-0.28, 0.0, 0.68), 0.28, 0.56, m_body, verts=14, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_torus("DrumGlow", (-0.28, 0.0, 0.68), 0.29, 0.03, m_glow, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_beveled_box("TopHandle", (-0.12, 0.0, 1.44), (0.64, 0.14, 0.08), m_steel, bevel_width=0.02), "root"),
        (add_cylinder("HPostF", (0.16, 0.0, 1.34), 0.05, 0.18, m_steel, verts=8), "root"),
        (add_cylinder("HPostB", (-0.40, 0.0, 1.34), 0.05, 0.18, m_steel, verts=8), "root"),
    ]
    for side_name, dy in [("rotor_l", -0.24), ("rotor_r", 0.24)]:
        parts.append((
            add_torus(f"Clamp_{side_name}", (1.16, dy, 1.04), 0.16, 0.03, m_glow, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, 0)),
            side_name,
        ))
        for k in range(4):
            a = k * (math.tau / 4.0)
            by = dy + math.cos(a) * 0.11
            bz = 1.04 + math.sin(a) * 0.11
            parts.append((
                add_cylinder(f"B_{side_name}_{k}", (0.94, by, bz), 0.042, 1.18, m_steel, verts=8, rot=(0, math.pi * 0.5, 0)),
                side_name,
            ))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        bm["rotor_l"].rotation_euler = (t * math.tau * 2.0, 0.0, 0.0)
        bm["rotor_r"].rotation_euler = (-t * math.tau * 2.0, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_systemd_minigun.glb"), [arm, mesh])


def build_rmrf_plasma():
    """Crimson-magenta heavy plasma cannon with orbiting containment rings and core orb."""
    reset_scene()
    m_body = make_pbr_mat(
        "RmBody", (0.20, 0.10, 0.18, 1.0), metallic=0.80, roughness=0.28,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.6,
    )
    m_trim = make_pbr_mat("RmTrim", (0.86, 0.28, 0.44, 1.0), metallic=0.72, roughness=0.26)
    m_glow = make_pbr_mat(
        "RmGlow", (1.0, 0.30, 0.62, 1.0),
        emission_rgba=(1.0, 0.30, 0.62, 1.0), emission_strength=4.2,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("ring_a", (0.72, 0, 1.10), (1.05, 0, 1.10), "root"),
        ("ring_b", (0.72, 0, 1.10), (0.72, 0, 1.45), "root"),
        ("orb", (0.72, 0, 1.10), (0.72, 0.35, 1.10), "root"),
    ]
    arm = create_armature("ArmRmRfPlasma", bones)

    parts = [
        (add_beveled_box("Frame", (-0.34, 0.0, 1.08), (1.36, 0.48, 0.50), m_body, bevel_width=0.06), "root"),
        (add_beveled_box("Shoulder", (-1.12, 0.0, 1.12), (0.58, 0.38, 0.40), m_trim, bevel_width=0.04), "root"),
        (add_beveled_box("Grip", (-0.42, 0.0, 0.60), (0.28, 0.24, 0.56), m_body, rot=(0, 0.22, 0), bevel_width=0.04), "root"),
        (add_cone("Nozzle", (1.16, 0.0, 1.10), 0.36, 0.26, 0.42, m_trim, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_torus("MuzzleGlow", (1.34, 0.0, 1.10), 0.26, 0.04, m_glow, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_sphere("PlasmaCore", (0.72, 0.0, 1.10), (0.26, 0.26, 0.26), m_glow, 14, 10), "orb"),
        (add_torus("ContainA", (0.72, 0.0, 1.10), 0.44, 0.04, m_glow, major_seg=16, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "ring_a"),
        (add_torus("ContainB", (0.72, 0.0, 1.10), 0.50, 0.036, m_trim, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0.4)), "ring_b"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.14
        bm["orb"].scale = (s, s, s)
        bm["ring_a"].rotation_euler = (t * math.tau, math.sin(t * math.tau) * 0.3, 0.0)
        bm["ring_b"].rotation_euler = (0.0, -t * math.tau, 0.4)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_rmrf_plasma.glb"), [arm, mesh])


def main():
    os.makedirs(WEAPONS_DIR, exist_ok=True)
    build_ping_pistol()
    build_sh_blaster()
    build_grep_spread()
    build_gcc_railgun()
    build_systemd_minigun()
    build_rmrf_plasma()
    print("Generated 6 sculpted, rigged, animated 3D weapon GLB models.")


if __name__ == "__main__":
    main()
