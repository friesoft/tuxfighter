"""Generate 6 sculpted, rigged, animated 3D weapon .glb models faithfully matching the
hand-painted Nano Banana weapon portraits.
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
    add_curved_tube,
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
    bone_map["root"].rotation_euler = (
        math.sin(t * math.tau) * 0.04,
        math.cos(t * math.tau) * 0.05,
        0.0,
    )


def build_ping_pistol():
    """Silver-steel & brass sidearm with side cyan target dial and floating holographic reticle ring."""
    reset_scene()
    m_silver = make_pbr_mat(
        "PingSilver", (0.70, 0.74, 0.78, 1.0), metallic=0.82, roughness=0.50,
        surface="brushed_metal", normal_strength=0.40, uv_scale=1.8,
    )
    m_brass = make_pbr_mat(
        "PingBrass", (0.86, 0.68, 0.30, 1.0), metallic=0.80, roughness=0.48,
        surface="brushed_metal", normal_strength=0.35, uv_scale=1.8,
    )
    m_wood = make_pbr_mat(
        "PingWoodGrip", (0.44, 0.30, 0.18, 1.0), roughness=0.78,
        surface="wood_planks", normal_strength=0.35, uv_scale=2.2,
    )
    m_dark = make_pbr_mat("PingDark", (0.18, 0.22, 0.28, 1.0), metallic=0.75, roughness=0.56)
    m_glow = make_pbr_mat(
        "PingCyanGlow", (0.20, 0.90, 1.0, 1.0),
        emission_rgba=(0.20, 0.90, 1.0, 1.0), emission_strength=3.8,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("core", (0.95, 0, 1.12), (1.25, 0, 1.12), "root"),
    ]
    arm = create_armature("ArmPingPistol", bones)

    parts = [
        # Chunky silver-steel upper slide + front iron sight + rear hammer dial
        (add_beveled_box("Slide", (0.08, 0.0, 1.14), (1.16, 0.29, 0.34), m_silver, bevel_width=0.05), "root"),
        (add_beveled_box("FrontSight", (0.56, 0.0, 1.36), (0.14, 0.08, 0.10), m_brass, bevel_width=0.016), "root"),
        (add_beveled_box("RearSight", (-0.34, 0.0, 1.34), (0.12, 0.16, 0.08), m_dark, bevel_width=0.014), "root"),
        (add_cylinder("RearKnob", (-0.54, 0.0, 1.24), 0.065, 0.14, m_brass, verts=12, rot=(0, -0.7, 0)), "root"),
        # Brass muzzle collar + glowing cyan bore
        (add_cylinder("MuzzleBrass", (0.72, 0.0, 1.14), 0.155, 0.18, m_brass, verts=18, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("MuzzleInner", (0.80, 0.0, 1.14), 0.095, 0.08, m_glow, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        # Under-barrel brass laser pod
        (add_cylinder("LaserPod", (0.34, 0.0, 0.88), 0.09, 0.42, m_brass, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("LaserLens", (0.56, 0.0, 0.88), 0.06, 0.06, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        # Silver grip frame + trigger guard + warm wooden grip panels
        (add_beveled_box("GripFrame", (-0.32, 0.0, 0.62), (0.30, 0.22, 0.66), m_silver, rot=(0, 0.28, 0), bevel_width=0.045), "root"),
        (add_beveled_box("GripWood", (-0.32, 0.0, 0.62), (0.22, 0.25, 0.48), m_wood, rot=(0, 0.28, 0), bevel_width=0.030), "root"),
        (add_beveled_box("TriggerGuard", (0.04, 0.0, 0.74), (0.28, 0.10, 0.18), m_silver, bevel_width=0.020), "root"),
        # Side brass-bezel glowing cyan target dials (both sides!)
        (add_cylinder("DialRimL", (0.06, -0.155, 1.10), 0.16, 0.05, m_brass, verts=18, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_torus("DialGlowL", (0.06, -0.182, 1.10), 0.11, 0.018, m_glow, major_seg=18, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_cylinder("DialRimR", (0.06, 0.155, 1.10), 0.16, 0.05, m_brass, verts=18, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_torus("DialGlowR", (0.06, 0.182, 1.10), 0.11, 0.018, m_glow, major_seg=18, minor_seg=6, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_cylinder("SideStripL", (0.34, -0.15, 1.14), 0.026, 0.34, m_glow, verts=8, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("SideStripR", (0.34, 0.15, 1.14), 0.026, 0.34, m_glow, verts=8, rot=(0, math.pi * 0.5, 0)), "root"),
        # Floating cyan holographic ring out in front of muzzle!
        (add_torus("HoloRing", (1.02, 0.0, 1.14), 0.19, 0.022, m_glow, major_seg=22, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "core"),
        (add_sphere("HoloCenter", (1.02, 0.0, 1.14), (0.035, 0.035, 0.035), m_glow, 10, 8), "core"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.12
        bm["core"].scale = (1.0, s, s)
        bm["core"].rotation_euler = (t * math.tau, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_ping_pistol.glb"), [arm, mesh])


def build_sh_blaster():
    """Teal split-fork pulse carbine with glowing emerald plasma canister & optical scope."""
    reset_scene()
    m_teal = make_pbr_mat(
        "ShTealArmor", (0.18, 0.68, 0.66, 1.0), metallic=0.32, roughness=0.58,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.8,
    )
    m_dark = make_pbr_mat(
        "ShGunmetal", (0.18, 0.22, 0.26, 1.0), metallic=0.78, roughness=0.56,
        surface="brushed_metal", normal_strength=0.40, uv_scale=1.8,
    )
    m_glow = make_pbr_mat(
        "ShEmeraldGlow", (0.18, 1.0, 0.58, 1.0),
        emission_rgba=(0.18, 1.0, 0.58, 1.0), emission_strength=4.0,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("mag", (0.12, 0, 1.08), (0.35, 0, 1.08), "root"),
    ]
    arm = create_armature("ArmShBlaster", bones)

    parts = [
        # Main teal receiver + dark skeletonized stock
        (add_beveled_box("Receiver", (-0.16, 0.0, 1.06), (1.02, 0.30, 0.38), m_teal, bevel_width=0.045), "root"),
        (add_beveled_box("StockTop", (-0.98, 0.0, 1.12), (0.68, 0.18, 0.14), m_teal, bevel_width=0.028), "root"),
        (add_beveled_box("StockBot", (-0.98, 0.0, 0.80), (0.62, 0.16, 0.11), m_dark, rot=(0, -0.22, 0), bevel_width=0.022), "root"),
        (add_beveled_box("ButtPlate", (-1.30, 0.0, 0.96), (0.11, 0.22, 0.44), m_dark, bevel_width=0.022), "root"),
        (add_beveled_box("Grip", (-0.54, 0.0, 0.68), (0.22, 0.20, 0.52), m_dark, rot=(0, 0.30, 0), bevel_width=0.032), "root"),
        # Curved forward magazine with emerald charge strip
        (add_beveled_box("Mag", (-0.08, 0.0, 0.64), (0.26, 0.20, 0.50), m_dark, rot=(0, -0.28, 0), bevel_width=0.028), "root"),
        (add_beveled_box("MagGlow", (-0.04, 0.0, 0.64), (0.05, 0.22, 0.34), m_glow, rot=(0, -0.28, 0), bevel_width=0.012), "root"),
        # Signature split-fork twin open front jaws!
        (add_beveled_box("JawUpper", (0.86, 0.0, 1.24), (1.16, 0.24, 0.16), m_teal, bevel_width=0.032), "root"),
        (add_beveled_box("JawLower", (0.86, 0.0, 0.88), (1.16, 0.24, 0.16), m_teal, bevel_width=0.032), "root"),
        (add_cylinder("MuzzleUp", (1.46, 0.0, 1.24), 0.078, 0.12, m_dark, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("MuzzleLo", (1.46, 0.0, 0.88), 0.078, 0.12, m_dark, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        # Emerald glowing plasma canister right inside the mid-receiver chamber!
        (add_cylinder("Canister", (0.20, 0.0, 1.06), 0.135, 0.36, m_glow, verts=16, rot=(0, math.pi * 0.5, 0)), "mag"),
        (add_torus("CanRingF", (0.36, 0.0, 1.06), 0.145, 0.025, m_dark, major_seg=16, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_torus("CanRingB", (0.04, 0.0, 1.06), 0.145, 0.025, m_dark, major_seg=16, minor_seg=6, rot=(0, math.pi * 0.5, 0)), "root"),
        # Top teal optical scope with glowing emerald lenses
        (add_beveled_box("TopRail", (-0.06, 0.0, 1.28), (0.86, 0.14, 0.08), m_dark, bevel_width=0.016), "root"),
        (add_cylinder("Scope", (-0.08, 0.0, 1.44), 0.11, 0.52, m_teal, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("ScopeLensF", (0.18, 0.0, 1.44), 0.088, 0.05, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.10
        bm["mag"].scale = (1.0, s, s)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_sh_blaster.glb"), [arm, mesh])


def build_grep_spread():
    """Brass-and-orange chunky 3-barrel triangular scattergun with glowing amber revolving cylinder drum."""
    reset_scene()
    m_orange = make_pbr_mat(
        "GrepOrange", (0.86, 0.42, 0.14, 1.0), metallic=0.28, roughness=0.58,
        surface="armor_panel", normal_strength=0.42, uv_scale=1.8,
    )
    m_brass = make_pbr_mat(
        "GrepBrass", (0.86, 0.66, 0.28, 1.0), metallic=0.80, roughness=0.48,
        surface="brushed_metal", normal_strength=0.38, uv_scale=1.8,
    )
    m_steel = make_pbr_mat(
        "GrepSteel", (0.34, 0.36, 0.40, 1.0), metallic=0.84, roughness=0.52,
        surface="brushed_metal", normal_strength=0.40, uv_scale=1.8,
    )
    m_wood = make_pbr_mat(
        "GrepWood", (0.44, 0.28, 0.16, 1.0), roughness=0.80,
        surface="wood_planks", normal_strength=0.35, uv_scale=2.2,
    )
    m_glow = make_pbr_mat(
        "GrepAmberGlow", (1.0, 0.64, 0.12, 1.0),
        emission_rgba=(1.0, 0.64, 0.12, 1.0), emission_strength=4.2,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("coils", (-0.12, 0, 1.08), (0.28, 0, 1.08), "root"),
    ]
    arm = create_armature("ArmGrepSpread", bones)

    parts = [
        # Chunky orange rear housing + curved wooden pistol grip + hammer
        (add_beveled_box("FrameBack", (-0.42, 0.0, 1.04), (0.58, 0.42, 0.46), m_orange, bevel_width=0.05), "root"),
        (add_beveled_box("TopBridge", (0.04, 0.0, 1.32), (0.98, 0.36, 0.10), m_orange, bevel_width=0.025), "root"),
        (add_beveled_box("Grip", (-0.64, 0.0, 0.58), (0.28, 0.24, 0.62), m_wood, rot=(0, 0.34, 0), bevel_width=0.04), "root"),
        (add_beveled_box("Pump", (0.46, 0.0, 0.74), (0.56, 0.34, 0.20), m_wood, bevel_width=0.032), "root"),
        (add_beveled_box("TriggerGuard", (-0.18, 0.0, 0.70), (0.26, 0.12, 0.18), m_steel, bevel_width=0.018), "root"),
        # Brass muzzle brace holding triangular 3-barrel cluster!
        (add_beveled_box("MuzzleBrace", (1.06, 0.0, 1.12), (0.18, 0.46, 0.44), m_brass, bevel_width=0.038), "root"),
        # Revolving glowing amber cylinder drum
        (add_cylinder("Drum", (-0.02, 0.0, 1.04), 0.28, 0.44, m_steel, verts=18, rot=(0, math.pi * 0.5, 0)), "coils"),
    ]
    for k in range(6):
        ang = k * (math.tau / 6.0)
        parts.append((
            add_cylinder(
                f"DrumSlot_{k}",
                (-0.02, math.cos(ang) * 0.26, 1.04 + math.sin(ang) * 0.26),
                0.042, 0.30, m_glow, verts=8, rot=(0, math.pi * 0.5, 0),
            ),
            "coils",
        ))
    # Triangular 3-barrel cluster (1 top center + 2 lower side-by-side)
    for idx, (dy, dz) in enumerate([(0.0, 1.24), (-0.145, 1.01), (0.145, 1.01)]):
        parts.append((
            add_cylinder(f"Barrel_{idx}", (0.72, dy, dz), 0.105, 0.92, m_steel, verts=14, rot=(0, math.pi * 0.5, 0)),
            "root",
        ))
        parts.append((
            add_torus(f"MuzzleLip_{idx}", (1.18, dy, dz), 0.102, 0.026, m_brass, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0)),
            "root",
        ))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        bm["coils"].rotation_euler = (t * math.tau, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_grep_spread.glb"), [arm, mesh])


def build_gcc_railgun():
    """Cobalt-blue & silver sleek sniper railgun with 4 glowing blue accel rings & optical scope."""
    reset_scene()
    m_cobalt = make_pbr_mat(
        "GccCobalt", (0.20, 0.44, 0.84, 1.0), metallic=0.38, roughness=0.56,
        surface="armor_panel", normal_strength=0.42, uv_scale=1.8,
    )
    m_silver = make_pbr_mat(
        "GccSilver", (0.68, 0.74, 0.82, 1.0), metallic=0.82, roughness=0.48,
        surface="brushed_metal", normal_strength=0.38, uv_scale=1.8,
    )
    m_dark = make_pbr_mat("GccDark", (0.16, 0.20, 0.28, 1.0), metallic=0.76, roughness=0.56)
    m_glow = make_pbr_mat(
        "GccElectricBlue", (0.24, 0.84, 1.0, 1.0),
        emission_rgba=(0.24, 0.84, 1.0, 1.0), emission_strength=4.2,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("ring_a", (0.36, 0, 1.12), (0.72, 0, 1.12), "root"),
        ("ring_b", (0.72, 0, 1.12), (1.08, 0, 1.12), "root"),
    ]
    arm = create_armature("ArmGccRailgun", bones)

    parts = [
        (add_beveled_box("Chassis", (-0.32, 0.0, 1.08), (1.18, 0.30, 0.36), m_cobalt, bevel_width=0.042), "root"),
        (add_beveled_box("SideTrim", (-0.34, 0.0, 1.16), (0.74, 0.33, 0.14), m_silver, bevel_width=0.024), "root"),
        (add_beveled_box("StockTop", (-1.18, 0.0, 1.14), (0.64, 0.20, 0.16), m_silver, bevel_width=0.026), "root"),
        (add_beveled_box("StockBot", (-1.18, 0.0, 0.82), (0.58, 0.16, 0.11), m_cobalt, rot=(0, -0.22, 0), bevel_width=0.022), "root"),
        (add_beveled_box("ButtPlate", (-1.50, 0.0, 0.98), (0.10, 0.22, 0.42), m_dark, bevel_width=0.022), "root"),
        (add_beveled_box("Grip", (-0.64, 0.0, 0.68), (0.22, 0.18, 0.50), m_cobalt, rot=(0, 0.28, 0), bevel_width=0.032), "root"),
        (add_beveled_box("ShortMag", (-0.18, 0.0, 0.72), (0.28, 0.20, 0.36), m_dark, rot=(0, -0.18, 0), bevel_width=0.024), "root"),
        # Long split electromagnetic twin rails + crackling electric blue core!
        (add_beveled_box("RailUpper", (1.02, 0.0, 1.24), (1.52, 0.16, 0.11), m_cobalt, bevel_width=0.022), "root"),
        (add_beveled_box("RailLower", (1.02, 0.0, 0.98), (1.52, 0.16, 0.11), m_cobalt, bevel_width=0.022), "root"),
        (add_beveled_box("RailCapUp", (1.16, 0.0, 1.24), (1.12, 0.19, 0.05), m_silver, bevel_width=0.012), "root"),
        (add_beveled_box("RailCapLo", (1.16, 0.0, 0.98), (1.12, 0.19, 0.05), m_silver, bevel_width=0.012), "root"),
        (add_cylinder("PlasmaCore", (0.98, 0.0, 1.11), 0.052, 1.48, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        # Large cobalt sniper optical scope on top rail
        (add_cylinder("ScopeMain", (-0.18, 0.0, 1.46), 0.105, 0.72, m_cobalt, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("ScopeBell", (0.20, 0.0, 1.46), 0.14, 0.20, m_cobalt, verts=14, rot=(0, math.pi * 0.5, 0)), "root"),
        (add_cylinder("ScopeLens", (0.30, 0.0, 1.46), 0.115, 0.04, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
    ]
    # 4 concentric glowing magnetic accelerator rings along mid-barrel!
    for idx, rx in enumerate((0.40, 0.58, 0.76, 0.94)):
        bname = "ring_a" if idx < 2 else "ring_b"
        parts.append((
            add_torus(f"AccelRing_{idx}", (rx, 0.0, 1.11), 0.20, 0.032, m_glow, major_seg=16, minor_seg=6, rot=(0, math.pi * 0.5, 0)),
            bname,
        ))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        bm["ring_a"].rotation_euler = (t * math.tau, 0.0, 0.0)
        bm["ring_b"].rotation_euler = (-t * math.tau, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_gcc_railgun.glb"), [arm, mesh])


def build_systemd_minigun():
    """Single 6-barrel steel Gatling cannon with crimson housing, brass handle, ammo belt & glowing amber drum."""
    reset_scene()
    m_crimson = make_pbr_mat(
        "SysCrimson", (0.76, 0.20, 0.16, 1.0), metallic=0.30, roughness=0.58,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.8,
    )
    m_steel = make_pbr_mat(
        "SysSteel", (0.58, 0.62, 0.66, 1.0), metallic=0.84, roughness=0.48,
        surface="brushed_metal", normal_strength=0.40, uv_scale=1.8,
    )
    m_brass = make_pbr_mat(
        "SysBrass", (0.86, 0.68, 0.28, 1.0), metallic=0.80, roughness=0.50,
        surface="brushed_metal", normal_strength=0.35, uv_scale=1.8,
    )
    m_wood = make_pbr_mat("SysWood", (0.44, 0.28, 0.16, 1.0), roughness=0.80)
    m_glow = make_pbr_mat(
        "SysAmberGlow", (1.0, 0.68, 0.14, 1.0),
        emission_rgba=(1.0, 0.68, 0.14, 1.0), emission_strength=4.0,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("rotor", (0.85, 0, 1.08), (1.45, 0, 1.08), "root"),
    ]
    arm = create_armature("ArmSystemdMinigun", bones)

    parts = [
        # Armored crimson-red main receiver housing
        (add_beveled_box("Housing", (-0.18, 0.0, 1.08), (1.04, 0.56, 0.48), m_crimson, bevel_width=0.055), "root"),
        # Rear spade pistol grip + wooden handle
        (add_beveled_box("RearBracket", (-0.82, 0.0, 1.12), (0.30, 0.34, 0.42), m_steel, bevel_width=0.032), "root"),
        (add_beveled_box("SpadeGrip", (-0.98, 0.0, 1.14), (0.18, 0.20, 0.42), m_wood, rot=(0, -0.22, 0), bevel_width=0.030), "root"),
        # Iconic brushed brass top carry handle
        (add_curved_tube(
            "CarryHandle",
            [(-0.34, 0.0, 1.32), (-0.32, 0.0, 1.56), (0.20, 0.0, 1.56), (0.22, 0.0, 1.32)],
            [0.044, 0.050, 0.050, 0.044], m_brass, verts=12,
        ), "root"),
        # Under-slung drum magazine with glowing amber-orange radial ports!
        (add_cylinder("AmmoDrum", (-0.08, 0.0, 0.54), 0.34, 0.48, m_crimson, verts=20, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_cylinder("DrumFaceF", (-0.08, -0.25, 0.54), 0.27, 0.04, m_steel, verts=18, rot=(math.pi * 0.5, 0, 0)), "root"),
        (add_cylinder("DrumFaceB", (-0.08, 0.25, 0.54), 0.27, 0.04, m_steel, verts=18, rot=(math.pi * 0.5, 0, 0)), "root"),
        # Linked brass ammo belt curving from drum into receiver!
        (add_curved_tube(
            "AmmoBelt",
            [(-0.08, -0.24, 0.80), (-0.36, -0.32, 0.86), (-0.42, -0.30, 1.04), (-0.28, -0.26, 1.12)],
            [0.052, 0.058, 0.058, 0.052], m_brass, verts=10,
        ), "root"),
    ]
    for k in range(10):
        ang = k * (math.tau / 10.0)
        parts.append((
            add_sphere(
                f"DrumLED_{k}",
                (-0.08 + math.cos(ang) * 0.19, -0.275, 0.54 + math.sin(ang) * 0.19),
                (0.032, 0.018, 0.032), m_glow, 8, 6,
            ),
            "root",
        ))
    # Single 6-barrel rotating steel Gatling cluster!
    for idx, rx in enumerate((0.56, 1.12)):
        parts.append((
            add_cylinder(f"Clamp_{idx}", (rx, 0.0, 1.08), 0.26, 0.12, m_steel, verts=18, rot=(0, math.pi * 0.5, 0)),
            "rotor",
        ))
    for k in range(6):
        ang = k * (math.tau / 6.0)
        by = math.cos(ang) * 0.165
        bz = 1.08 + math.sin(ang) * 0.165
        parts.append((
            add_cylinder(f"Barrel_{k}", (0.86, by, bz), 0.048, 1.18, m_steel, verts=10, rot=(0, math.pi * 0.5, 0)),
            "rotor",
        ))
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        bm["rotor"].rotation_euler = (t * math.tau * 2.0, 0.0, 0.0)

    add_pose_action(arm, "Idle", 24, 48, idle)
    export_glb(os.path.join(WEAPONS_DIR, "weapon_systemd_minigun.glb"), [arm, mesh])


def build_rmrf_plasma():
    """Royal-purple heavy split-jaw plasma cannon suspending a glowing swirling magenta plasma orb."""
    reset_scene()
    m_purple = make_pbr_mat(
        "RmPurpleArmor", (0.44, 0.24, 0.62, 1.0), metallic=0.34, roughness=0.58,
        surface="armor_panel", normal_strength=0.45, uv_scale=1.8,
    )
    m_dark = make_pbr_mat("RmSlateDark", (0.18, 0.16, 0.24, 1.0), metallic=0.76, roughness=0.54)
    m_glow = make_pbr_mat(
        "RmMagentaPlasma", (0.94, 0.30, 1.0, 1.0),
        emission_rgba=(0.94, 0.30, 1.0, 1.0), emission_strength=4.5,
    )

    bones = [
        ("root", (0, 0, 1.0), (0, 0, 1.5), None),
        ("orb", (0.68, 0, 1.12), (0.68, 0.32, 1.12), "root"),
        ("ring_a", (0.68, 0, 1.12), (1.02, 0, 1.12), "root"),
    ]
    arm = create_armature("ArmRmRfPlasma", bones)

    parts = [
        # Heavy purple & slate chassis + bulky thumbhole grip stock
        (add_beveled_box("Chassis", (-0.36, 0.0, 1.08), (1.18, 0.44, 0.48), m_purple, bevel_width=0.055), "root"),
        (add_beveled_box("Stock", (-1.14, 0.0, 1.00), (0.58, 0.34, 0.44), m_dark, bevel_width=0.045), "root"),
        (add_beveled_box("Grip", (-0.42, 0.0, 0.60), (0.28, 0.22, 0.56), m_dark, rot=(0, 0.22, 0), bevel_width=0.038), "root"),
        (add_beveled_box("TopOptic", (-0.20, 0.0, 1.44), (0.66, 0.24, 0.18), m_purple, bevel_width=0.032), "root"),
        (add_cylinder("OpticGlow", (0.14, 0.0, 1.44), 0.072, 0.06, m_glow, verts=12, rot=(0, math.pi * 0.5, 0)), "root"),
        # Wide open split upper & lower heavy plasma jaws!
        (add_beveled_box("JawUp", (0.82, 0.0, 1.42), (1.08, 0.36, 0.22), m_purple, rot=(0, -0.14, 0), bevel_width=0.042), "root"),
        (add_beveled_box("JawUpGlow", (0.94, 0.0, 1.29), (0.72, 0.22, 0.07), m_glow, rot=(0, -0.14, 0), bevel_width=0.016), "root"),
        (add_beveled_box("JawLo", (0.82, 0.0, 0.80), (1.08, 0.36, 0.22), m_purple, rot=(0, 0.14, 0), bevel_width=0.042), "root"),
        (add_beveled_box("JawLoGlow", (0.94, 0.0, 0.93), (0.72, 0.22, 0.07), m_glow, rot=(0, 0.14, 0), bevel_width=0.016), "root"),
        # Suspended swirling magenta plasma orb + crackling arcs!
        (add_sphere("PlasmaOrb", (0.68, 0.0, 1.11), (0.24, 0.24, 0.24), m_glow, 16, 12), "orb"),
        (add_torus("PlasmaSwirl1", (0.68, 0.0, 1.11), 0.34, 0.030, m_glow, major_seg=18, minor_seg=6, rot=(0.6, math.pi * 0.5, 0.2)), "ring_a"),
        (add_torus("PlasmaSwirl2", (0.68, 0.0, 1.11), 0.38, 0.024, m_glow, major_seg=18, minor_seg=6, rot=(-0.5, 0.3, 0.8)), "ring_a"),
    ]
    mesh = bind_parts_to_bones(arm, parts)

    def idle(bm, t):
        _hover_idle(bm, t)
        s = 1.0 + math.sin(t * math.tau * 2.0) * 0.15
        bm["orb"].scale = (s, s, s)
        bm["ring_a"].rotation_euler = (t * math.tau, math.sin(t * math.tau) * 0.35, 0.0)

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
    print("Generated 6 sculpted, rigged, animated 3D weapon GLB models (Nano Banana lookalikes).")


if __name__ == "__main__":
    main()
