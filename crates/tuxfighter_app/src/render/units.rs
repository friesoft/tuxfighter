use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    CaptureRelay, CronGear, CursedCrate, DefenderSentinel, EnemyBase, Gate, GateKind, HeroId,
    LaneObstacle, PowerUpCrate, Projectile, SimPosition, SpeedPad, SwarmUnit, Team, ThrownForkBomb,
    UnitKind, WeaponCrate, WeaponKind,
};
use tuxfighter_sim::heroes::HeroLoadout;

use super::animations::GltfScenePending;
use super::assets::{
    BaseVisualAttached, BattleRenderAssets, BoltOuterGlow, CrateVisualAttached,
    CursedCrateVisualAttached, DefenderShieldVisual, DefenderVisualAttached, ForkBombTargetRing,
    ForkBombVisualAttached, GatePaneVisual, GateSignVisual, GateVisualAttached, GearVisualAttached,
    MonolithHpFillVisual, ObstacleHpFillVisual, ObstacleVisualAttached, OverclockedBoltVisual,
    ProjectileVisualAttached, RelayCoreVisual, RelayHaloVisual, RelayHpBarRoot, RelayHpFillVisual,
    RelaySignVisual, RelayVisualAttached, RotatingOrnament, SpawnPopAnim, SpeedPadVisualAttached,
    UnitHpFillVisual, UnitVisualAttached, WeaponCrateVisualAttached,
};
use super::gltf_assets::{GltfModelLibrary, is_flying_unit};
use crate::textures::make_gate_banner_texture;

const IS_PURE_WEBGL2: bool = cfg!(all(
    target_arch = "wasm32",
    feature = "webgl2",
    not(feature = "webgpu")
));

pub(crate) fn gate_banner_spec(gate: &Gate, reveal_trojans: bool) -> (String, [u8; 4], [u8; 4]) {
    let repainted = gate.repainted_timer > 0.0;
    let label = gate.kind.label(repainted);
    let compact = label
        .replace("| fork ", "")
        .replace("--jobs ", "")
        .replace("rm -rf ", "")
        .replace("OOM ", "")
        .replace("| xz ", "XZ ");

    if repainted {
        return (
            format!("^ {compact}"),
            [70, 230, 255, 255],
            [10, 36, 58, 245],
        );
    }
    match gate.kind {
        GateKind::Multiply(_) | GateKind::Add(_) => (
            format!("^ {compact}"),
            [56, 212, 255, 255],
            [10, 32, 56, 245],
        ),
        GateKind::Subtract(_) | GateKind::Divide(_) => (
            format!("! {compact}"),
            [255, 72, 90, 255],
            [56, 12, 22, 245],
        ),
        GateKind::Livepatch => (
            format!("+ {compact}"),
            [255, 214, 64, 255],
            [54, 40, 10, 245],
        ),
        GateKind::TrojanXz { cleansed, .. } => {
            if cleansed {
                (
                    format!("^ {compact}"),
                    [72, 245, 168, 255],
                    [10, 46, 36, 245],
                )
            } else if reveal_trojans {
                (
                    format!("! {compact}"),
                    [255, 72, 90, 255],
                    [56, 12, 22, 245],
                )
            } else {
                (compact, [68, 232, 138, 255], [12, 42, 30, 245])
            }
        }
    }
}

pub(crate) fn get_or_create_gate_sign_material(
    assets: &mut BattleRenderAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    label: &str,
    accent: [u8; 4],
    bg: [u8; 4],
) -> (String, Handle<StandardMaterial>) {
    let cache_key = format!(
        "{label}|{:02x}{:02x}{:02x}",
        accent[0], accent[1], accent[2]
    );
    if let Some(existing) = assets.gate_sign_cache.get(&cache_key) {
        return (cache_key, existing.clone());
    }
    let tex = images.add(make_gate_banner_texture(label, accent, bg));
    let mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    assets
        .gate_sign_cache
        .insert(cache_key.clone(), mat.clone());
    (cache_key, mat)
}

/// Attaches Blender glTF sculpted/animated 3D models, readable 3D gate signs, and fortress HP bars
/// to newly spawned simulation entities.
#[allow(clippy::too_many_arguments)]
pub fn attach_sim_visuals(
    mut commands: Commands,
    mut assets: ResMut<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    loadout: Res<HeroLoadout>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new_units: Query<(Entity, &SwarmUnit, &SimPosition), Without<UnitVisualAttached>>,
    new_gates: Query<(Entity, &Gate, &SimPosition), Without<GateVisualAttached>>,
    new_obstacles: Query<(Entity, &LaneObstacle, &SimPosition), Without<ObstacleVisualAttached>>,
    new_crates: Query<(Entity, &PowerUpCrate, &SimPosition), Without<CrateVisualAttached>>,
    new_gears: Query<(Entity, &CronGear, &SimPosition), Without<GearVisualAttached>>,
    new_pads: Query<(Entity, &SpeedPad, &SimPosition), Without<SpeedPadVisualAttached>>,
    new_relays: Query<(Entity, &CaptureRelay, &SimPosition), Without<RelayVisualAttached>>,
    new_bases: Query<(Entity, &EnemyBase, &SimPosition), Without<BaseVisualAttached>>,
    new_defenders: Query<
        (Entity, &DefenderSentinel, &SimPosition),
        Without<DefenderVisualAttached>,
    >,
) {
    let reveal_trojans = loadout.modifiers().reveal_trojans;

    for (entity, unit, pos) in &new_units {
        let is_friendly = unit.team == Team::Friendly;
        let gltf = if is_friendly {
            match unit.kind {
                UnitKind::MiniFerris | UnitKind::Champion(HeroId::Ferris) => {
                    gltf_lib.hero_handle(HeroId::Ferris)
                }
                UnitKind::Champion(hero) => gltf_lib.hero_handle(hero),
                _ => gltf_lib.hero_handle(loadout.primary),
            }
        } else {
            gltf_lib.enemy_handle(unit.kind)
        };
        let flying = !is_friendly && is_flying_unit(unit.kind);
        let init_clip = if is_friendly { "Run" } else { "Move" };
        let start_y = if flying { 1.05 } else { 0.04 };

        let mut ec = commands.entity(entity);
        ec.try_insert((
            UnitVisualAttached,
            SpawnPopAnim {
                age: 0.0,
                duration: 0.24,
            },
            GltfScenePending {
                gltf,
                scale: Vec3::ONE,
                offset: Vec3::ZERO,
                initial_clip: init_clip,
                initial_speed: (unit.speed / 3.8).clamp(0.85, 1.65),
            },
            Transform::from_xyz(pos.current.x, start_y, pos.current.y),
            Visibility::default(),
        ));

        ec.with_children(|parent| {
            // Soft contact shadow disc (pulled down to the deck for flying air units!)
            let base_scale = match unit.kind {
                UnitKind::Boss(_) => 2.55,
                UnitKind::Champion(_) => 2.25,
                UnitKind::KernelOgre => 1.92,
                UnitKind::BufferOverflowRam => 1.78,
                UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot => 1.65,
                UnitKind::RansomwareWarden => 1.62,
                UnitKind::BotnetHiveNode => 1.56,
                UnitKind::CryptoMinerRig => 1.48,
                UnitKind::CompiledTank | UnitKind::BloatwareCube => 1.38,
                UnitKind::PacketSiphonLeech
                | UnitKind::ZeroDaySpecter
                | UnitKind::DnsPoisonSpore => 1.15,
                UnitKind::ForkBombImp => 0.92,
                UnitKind::DirtyWrapUnpriv | UnitKind::UafEcho => 0.82,
                _ => 1.06,
            };
            let shadow_y = if flying { -1.02 / base_scale } else { -0.01 };
            parent.spawn((
                NotShadowCaster,
                Mesh3d(assets.shadow_disc_mesh.clone()),
                MeshMaterial3d(assets.mat_contact_shadow.clone()),
                Transform::from_xyz(0.0, shadow_y, 0.0).with_scale(Vec3::splat(1.05)),
            ));

            if is_friendly && unit.hardened {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0),
                ));
            } else if !is_friendly && unit.level >= 2 {
                let halo_mat = match unit.level {
                    2 => assets.mat_rail.clone(),
                    3 => assets.mat_bolt_gold.clone(),
                    _ => assets.mat_enemy_root2shell.clone(),
                };
                parent.spawn((
                    EnemyArmorHalo,
                    NotShadowCaster,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(halo_mat),
                    Transform::from_xyz(0.0, 0.09, 0.0).with_scale(Vec3::splat(1.12)),
                    if unit.armor_shield > 0.0 {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                ));
            }

            let is_heavy = matches!(
                unit.kind,
                UnitKind::KernelOgre
                    | UnitKind::BufferOverflowRam
                    | UnitKind::BotnetHiveNode
                    | UnitKind::RansomwareWarden
                    | UnitKind::CryptoMinerRig
            );
            let show_leveled_bar = !is_friendly
                && !matches!(unit.kind, UnitKind::Boss(_))
                && (unit.level >= 4 || (!IS_PURE_WEBGL2 && unit.level >= 3));
            if is_heavy || show_leveled_bar {
                let bar_y = if is_heavy { 1.92 } else { 1.48 };
                let bar_scale_x = if is_heavy { 1.0 } else { 0.72 };
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_hp_bg_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, bar_y, 0.0).with_scale(Vec3::new(
                        bar_scale_x,
                        1.0,
                        1.0,
                    )),
                ));
                parent.spawn((
                    NotShadowCaster,
                    UnitHpFillVisual {
                        half_width: 0.71 * bar_scale_x,
                    },
                    Mesh3d(assets.unit_hp_fill_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, bar_y, -0.03).with_scale(Vec3::new(
                        bar_scale_x,
                        1.0,
                        1.0,
                    )),
                ));
            } else if matches!(unit.kind, UnitKind::Boss(_)) {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_hp_bg_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 2.25, 0.0).with_scale(Vec3::new(1.45, 1.35, 1.0)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    UnitHpFillVisual { half_width: 1.03 },
                    Mesh3d(assets.unit_hp_fill_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 2.25, -0.04).with_scale(Vec3::new(1.45, 1.35, 1.0)),
                ));
            }
        });
    }

    for (entity, gate, pos) in &new_gates {
        let width = gate.half_width * 2.0;
        let pane_mat = match gate.kind {
            GateKind::Multiply(_) | GateKind::Add(_) => assets.mat_gate_positive.clone(),
            GateKind::Subtract(_) | GateKind::Divide(_) => assets.mat_gate_negative.clone(),
            GateKind::Livepatch => assets.mat_gate_livepatch.clone(),
            GateKind::TrojanXz { cleansed, .. } => {
                if cleansed {
                    assets.mat_gate_positive.clone()
                } else if reveal_trojans {
                    assets.mat_gate_negative.clone()
                } else {
                    assets.mat_gate_trojan.clone()
                }
            }
        };

        let (label, accent, bg) = gate_banner_spec(gate, reveal_trojans);
        let (sign_key, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            &label,
            accent,
            bg,
        );

        let sign_w = (width * 0.94).clamp(2.4, 4.6);

        commands
            .entity(entity)
            .try_insert((
                GateVisualAttached,
                Transform::from_xyz(pos.current.x, 1.05, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    NotShadowCaster,
                    GatePaneVisual,
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(pane_mat.clone()),
                    Transform::from_scale(Vec3::new(width, 2.0, 0.10)),
                ));
                // Crisp high-contrast overhead signboard tilted toward the player camera!
                parent.spawn((
                    NotShadowCaster,
                    GateSignVisual {
                        cached_key: sign_key,
                    },
                    Mesh3d(assets.unit_quad_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 1.38, 0.12)
                        .with_rotation(Quat::from_rotation_x(-0.34))
                        .with_scale(Vec3::new(sign_w, sign_w * 0.32, 1.0)),
                ));
                for side in [-1.0_f32, 1.0] {
                    parent.spawn((
                        GltfScenePending {
                            gltf: gltf_lib.prop_gate_pylon.clone(),
                            scale: Vec3::ONE,
                            offset: Vec3::new(0.0, -1.05, 0.0),
                            initial_clip: "",
                            initial_speed: 1.0,
                        },
                        Transform::from_xyz(side * gate.half_width, 0.0, 0.0),
                        Visibility::default(),
                    ));
                }
            });
    }

    // SOLID destructible armored barricade walls: sculpted Blender firewall barricade + floating
    // 3D HP bar (unmistakably SOLID vs translucent energy Gates!).
    for (entity, obs, pos) in &new_obstacles {
        let w = obs.half_extents.x * 2.0;
        let d = obs.half_extents.y * 2.0;
        let hp_w = (w * 0.92).clamp(1.6, 3.2);

        commands
            .entity(entity)
            .try_insert((
                ObstacleVisualAttached,
                GltfScenePending {
                    gltf: gltf_lib.obstacle_handle(obs.kind),
                    scale: Vec3::new((w / 2.6).max(0.65), 1.15, (d / 0.72).max(0.95)),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                // Floating 3D world-space Health Bar above the destructible wall!
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 1.92, 0.08).with_scale(Vec3::new(
                        hp_w + 0.12,
                        0.20,
                        0.08,
                    )),
                ));
                parent.spawn((
                    NotShadowCaster,
                    ObstacleHpFillVisual {
                        half_width: hp_w * 0.5,
                    },
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 1.92, 0.12).with_scale(Vec3::new(hp_w, 0.14, 0.11)),
                ));
            });
    }

    for (entity, _, pos) in &new_crates {
        commands
            .entity(entity)
            .try_insert((
                CrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.85, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_crate.clone()),
                ));
                parent.spawn((
                    RotatingOrnament { speed: -2.2 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(0.55)),
                ));
            });
    }

    for (entity, gear, pos) in &new_gears {
        commands.entity(entity).try_insert((
            GearVisualAttached,
            GltfScenePending {
                gltf: gltf_lib.prop_cron_gear.clone(),
                scale: Vec3::splat(gear.radius),
                offset: Vec3::ZERO,
                initial_clip: "",
                initial_speed: 1.0,
            },
            Transform::from_xyz(pos.current.x, 0.50, pos.current.y),
            Visibility::default(),
        ));
    }

    for (entity, pad, pos) in &new_pads {
        let pad_w = pad.half_extents.x * 2.0;
        let pad_d = pad.half_extents.y * 2.0;
        let (_, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            "BOOST +50%",
            [72, 240, 255, 255],
            [8, 28, 52, 245],
        );
        commands
            .entity(entity)
            .try_insert((
                SpeedPadVisualAttached,
                Transform::from_xyz(pos.current.x, 0.04, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(assets.mat_speed_pad.clone()),
                    Transform::from_scale(Vec3::new(pad_w, 0.05, pad_d)),
                ));
                for side in [-1.0_f32, 1.0_f32] {
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.unit_cube_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_cyan.clone()),
                        Transform::from_xyz(side * pad.half_extents.x, 0.08, 0.0)
                            .with_scale(Vec3::new(0.14, 0.16, pad_d)),
                    ));
                }
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_quad_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 0.36, -pad.half_extents.y - 0.18)
                        .with_rotation(Quat::from_rotation_x(-0.65))
                        .with_scale(Vec3::new(pad_w.max(2.2), 0.72, 1.0)),
                ));
            });
    }

    for (entity, relay, pos) in &new_relays {
        let is_friendly = relay.owner == Team::Friendly;
        let core_mat = if is_friendly {
            assets.mat_relay_friendly.clone()
        } else {
            assets.mat_relay_enemy.clone()
        };
        let orb_scale = (relay.radius * 0.52) / 0.36;
        let hp_w = 2.2_f32;
        let (sign_label, accent, bg) = if is_friendly {
            ("ALLY TURRET", [72, 240, 255, 255], [8, 30, 56, 248])
        } else {
            ("CAPTURE", [255, 92, 118, 255], [56, 10, 22, 248])
        };
        let (sign_key, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            sign_label,
            accent,
            bg,
        );
        let hp_vis = if is_friendly {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        commands
            .entity(entity)
            .try_insert((
                RelayVisualAttached,
                GltfScenePending {
                    gltf: gltf_lib.prop_capture_relay.clone(),
                    scale: Vec3::splat((relay.radius / 1.05).clamp(0.85, 1.35)),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    RelayCoreVisual,
                    Mesh3d(assets.unit_body_mesh.clone()),
                    MeshMaterial3d(core_mat.clone()),
                    Transform::from_xyz(0.0, 2.6, 0.0).with_scale(Vec3::splat(orb_scale)),
                ));
                parent.spawn((
                    RelayHaloVisual,
                    RotatingOrnament { speed: 3.2 },
                    NotShadowCaster,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(core_mat),
                    Transform::from_xyz(0.0, 2.6, 0.0)
                        .with_rotation(Quat::from_rotation_x(0.45))
                        .with_scale(Vec3::splat(1.45)),
                ));
                parent.spawn((
                    RelayHpBarRoot,
                    NotShadowCaster,
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 3.65, 0.08).with_scale(Vec3::new(
                        hp_w + 0.12,
                        0.22,
                        0.08,
                    )),
                    hp_vis,
                ));
                parent.spawn((
                    RelayHpFillVisual {
                        half_width: hp_w * 0.5,
                    },
                    NotShadowCaster,
                    Mesh3d(assets.unit_cube_mesh.clone()),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 3.65, 0.12).with_scale(Vec3::new(hp_w, 0.15, 0.11)),
                    hp_vis,
                ));
                parent.spawn((
                    RelaySignVisual {
                        cached_key: sign_key,
                    },
                    NotShadowCaster,
                    Mesh3d(assets.unit_quad_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 4.25, 0.10)
                        .with_rotation(Quat::from_rotation_x(-0.28))
                        .with_scale(Vec3::new(2.6, 0.72, 1.0)),
                ));
            });
    }

    for (entity, base, pos) in &new_bases {
        let core_mesh = meshes.add(Sphere::new(base.radius * 0.58).mesh().uv(28, 20));
        let ring_mesh = meshes.add(
            Torus::new(base.radius * 0.92, base.radius * 1.04)
                .mesh()
                .minor_resolution(14)
                .major_resolution(36),
        );
        let hp_bg_mesh = meshes.add(Cuboid::new(4.8, 0.34, 0.10));
        let hp_fill_mesh = meshes.add(Cuboid::new(4.64, 0.24, 0.14));

        commands
            .entity(entity)
            .try_insert((
                BaseVisualAttached,
                GltfScenePending {
                    gltf: gltf_lib.world_monolith.clone(),
                    scale: Vec3::splat((base.radius / 2.6).clamp(0.85, 1.35)),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(pos.current.x, 0.0, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(core_mesh),
                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                    Transform::from_xyz(0.0, 4.85, 0.0),
                ));
                parent.spawn((
                    RotatingOrnament { speed: 1.4 },
                    Mesh3d(ring_mesh),
                    MeshMaterial3d(assets.mat_monolith_core.clone()),
                    Transform::from_xyz(0.0, 4.85, 0.0).with_rotation(Quat::from_rotation_x(0.45)),
                ));
                // Floating 3D world-space Monolith Health Bar!
                parent.spawn((
                    Mesh3d(hp_bg_mesh),
                    MeshMaterial3d(assets.mat_hp_bg.clone()),
                    Transform::from_xyz(0.0, 6.75, 0.5),
                ));
                parent.spawn((
                    MonolithHpFillVisual,
                    Mesh3d(hp_fill_mesh),
                    MeshMaterial3d(assets.mat_hp_fill.clone()),
                    Transform::from_xyz(0.0, 6.75, 0.54),
                ));
            });
    }

    // Unified Hero Squad members marching together at the bottom firing plasma bolts!
    for (entity, defender, pos) in &new_defenders {
        let phase = (defender.slot_index as f32) * 1.15;
        let start_y = if defender.deploy_timer > 0.0 {
            3.2
        } else {
            0.04
        };
        let init_clip = if defender.lunge_timer > 0.0 {
            "Attack"
        } else {
            "Run"
        };
        commands
            .entity(entity)
            .try_insert((
                DefenderVisualAttached,
                GltfScenePending {
                    gltf: gltf_lib.hero_handle(loadout.primary),
                    scale: Vec3::splat(1.06),
                    offset: Vec3::ZERO,
                    initial_clip: init_clip,
                    initial_speed: 1.15 + (phase.sin() * 0.06),
                },
                Transform::from_xyz(pos.current.x, start_y, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                // Grounded contact shadow disc beneath every hero in the squad.
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.shadow_disc_mesh.clone()),
                    MeshMaterial3d(assets.mat_contact_shadow.clone()),
                    Transform::from_xyz(0.0, -0.01, 0.0).with_scale(Vec3::splat(1.02)),
                ));
                // Golden Livepatch Halo ring (only visible when Livepatch Shield is active!).
                parent.spawn((
                    DefenderShieldVisual,
                    NotShadowCaster,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::splat(1.15)),
                    Visibility::Hidden,
                ));
            });
    }
}

/// Attaches sleek, distinct 3D weapon shots for each mid-run weapon AND crimson/magenta
/// telegraphed enemy counter-fire bolts!
/// - `ping`: glowing sonar pulse ring
/// - `sh` / `grep` / `systemd`: tapered glowing plasma-spear dart with pointed nose & white-hot core
/// - `gcc -O3 Railgun`: golden hypersonic rail beam with shockwave collar ring
/// - `rm -rf Plasma`: blazing plasma core orb with fast-spinning energy ring
pub fn attach_projectile_visuals(
    mut commands: Commands,
    assets: Res<BattleRenderAssets>,
    new_bolts: Query<(Entity, &Projectile, &SimPosition), Without<ProjectileVisualAttached>>,
    new_enemy_bolts: Query<
        (
            Entity,
            &tuxfighter_sim::components::EnemyProjectile,
            &SimPosition,
        ),
        Without<ProjectileVisualAttached>,
    >,
) {
    for (entity, ebolt, pos) in &new_enemy_bolts {
        let s = if ebolt.is_boss_shot { 1.35 } else { 1.12 };
        commands
            .entity(entity)
            .try_insert((
                ProjectileVisualAttached,
                Transform::from_xyz(pos.current.x, 0.94, pos.current.y).with_scale(Vec3::splat(s)),
                Visibility::default(),
            ))
            .with_children(|parent| match ebolt.attack_kind {
                tuxfighter_sim::components::EnemyAttackKind::DroneLaser => {
                    // Elongated crimson-orange laser bolt + white-hot core + swept fins
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.82, 1.85, 0.82)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(0.75, 1.45, 0.75)),
                    ));
                    for side in [-1.0_f32, 1.0_f32] {
                        parent.spawn((
                            NotShadowCaster,
                            Mesh3d(assets.enemy_cube_mesh.clone()),
                            MeshMaterial3d(assets.mat_bolt_ferris.clone()),
                            Transform::from_xyz(side * 0.17, 0.0, 0.22)
                                .with_rotation(Quat::from_rotation_y(side * 0.42))
                                .with_scale(Vec3::new(0.24, 0.05, 0.42)),
                        ));
                    }
                }
                tuxfighter_sim::components::EnemyAttackKind::GlitchSpear => {
                    // Sharp dark-obsidian & neon-magenta double-pointed crystal lance
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.hat_cone_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.34)
                            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.56, 1.45, 0.56)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.hat_cone_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.34)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.46, 1.15, 0.46)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: 16.0 },
                        Mesh3d(assets.enemy_cube_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(
                            std::f32::consts::FRAC_PI_4,
                        ))
                        .with_scale(Vec3::new(0.32, 0.32, 0.14)),
                    ));
                }
                tuxfighter_sim::components::EnemyAttackKind::BossPlasma => {
                    // Blazing crimson-gold molten core orb + white center + 3 orbiting molten shards
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.plasma_orb_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                        Transform::from_scale(Vec3::splat(1.25)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.unit_beak_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_scale(Vec3::splat(1.45)),
                    ));
                    for i in 0..3 {
                        let a = (i as f32) * std::f32::consts::TAU / 3.0;
                        parent.spawn((
                            NotShadowCaster,
                            RotatingOrnament { speed: 12.0 },
                            Mesh3d(assets.enemy_cube_mesh.clone()),
                            MeshMaterial3d(assets.mat_bolt_gold.clone()),
                            Transform::from_xyz(a.cos() * 0.48, a.sin() * 0.16, a.sin() * 0.48)
                                .with_rotation(
                                    Quat::from_rotation_x(0.6) * Quat::from_rotation_z(0.5),
                                )
                                .with_scale(Vec3::new(0.24, 0.12, 0.32)),
                        ));
                    }
                }
                tuxfighter_sim::components::EnemyAttackKind::ShieldBreaker => {
                    // Gold-crimson barbed armor-piercing lance + spinning amber breaker halo ring
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.hat_cone_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_gold.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.44)
                            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.68, 1.55, 0.68)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(assets.mat_enemy_visor.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.16)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.95, 1.45, 0.95)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        RotatingOrnament { speed: 15.0 },
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(assets.mat_hardened_halo.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.04)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(0.76)),
                    ));
                }
            });
    }

    for (entity, bolt, pos) in &new_bolts {
        let outer_mat = if bolt.overclocked {
            assets.mat_bolt_gold.clone()
        } else {
            match bolt.weapon {
                WeaponKind::PingPistol => assets.mat_bolt_ping.clone(),
                WeaponKind::GrepTriSpread => assets.mat_bolt_grep.clone(),
                WeaponKind::GccRailgun => assets.mat_bolt_gold.clone(),
                WeaponKind::SystemdMinigun => assets.mat_bolt_systemd.clone(),
                WeaponKind::RmRfPlasma => assets.mat_bolt_plasma.clone(),
                WeaponKind::ShPeaShooter => {
                    if bolt.hardened {
                        assets.mat_bolt_gold.clone()
                    } else if bolt.ferris_bolt {
                        assets.mat_bolt_ferris.clone()
                    } else {
                        assets.mat_bolt_cyan.clone()
                    }
                }
            }
        };
        let mut ec = commands.entity(entity);
        ec.try_insert((
            ProjectileVisualAttached,
            Transform::from_xyz(pos.current.x, 0.92, pos.current.y),
            Visibility::default(),
        ));
        if bolt.overclocked {
            ec.try_insert(OverclockedBoltVisual);
        }
        ec.with_children(|parent| {
            if bolt.overclocked && !IS_PURE_WEBGL2 {
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 16.0 },
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_bolt_cyan.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.56)),
                ));
            }
            if IS_PURE_WEBGL2 {
                match bolt.weapon {
                    WeaponKind::PingPistol => {
                        // Flat hollow sonar ripple ring
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.halo_torus_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_scale(Vec3::new(0.68, 0.30, 0.68)),
                        ));
                    }
                    WeaponKind::ShPeaShooter => {
                        // Short chunky rounded energy pill
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.bolt_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_rotation(Quat::from_rotation_x(
                                std::f32::consts::FRAC_PI_2,
                            ))
                            .with_scale(Vec3::new(1.28, 0.62, 1.28)),
                        ));
                    }
                    WeaponKind::GrepTriSpread => {
                        // Wide swept V-chevron energy crescent
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.chevron_blade_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_scale(Vec3::new(1.28, 1.0, 1.18)),
                        ));
                    }
                    WeaponKind::GccRailgun => {
                        // Ultra-long, razor-thin hypersonic lance + shockwave collar ring
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.bolt_mesh.clone()),
                            MeshMaterial3d(outer_mat.clone()),
                            Transform::from_rotation(Quat::from_rotation_x(
                                std::f32::consts::FRAC_PI_2,
                            ))
                            .with_scale(Vec3::new(0.62, 2.55, 0.62)),
                        ));
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.halo_torus_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_xyz(0.0, 0.0, -0.45)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::splat(0.46)),
                        ));
                    }
                    WeaponKind::SystemdMinigun => {
                        // Compact 4-fin spinning diamond tracer dart
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.minigun_dart_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_scale(Vec3::new(1.15, 1.15, 1.22)),
                        ));
                    }
                    WeaponKind::RmRfPlasma => {
                        // Oversized explosive nova orb + spinning tilted gyro ring
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            Mesh3d(assets.plasma_orb_mesh.clone()),
                            MeshMaterial3d(outer_mat.clone()),
                            Transform::from_scale(Vec3::splat(1.38)),
                        ));
                        parent.spawn((
                            NotShadowCaster,
                            BoltOuterGlow,
                            RotatingOrnament { speed: 14.0 },
                            Mesh3d(assets.halo_torus_mesh.clone()),
                            MeshMaterial3d(outer_mat),
                            Transform::from_rotation(Quat::from_rotation_x(0.78))
                                .with_scale(Vec3::splat(0.96)),
                        ));
                    }
                }
                return;
            }
            match bolt.weapon {
                WeaponKind::PingPistol => {
                    // Flat hollow sonar ripple ring + dark silhouette rim + tiny center core
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_scale(Vec3::new(0.78, 0.28, 0.78)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_scale(Vec3::new(0.68, 0.30, 0.68)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.unit_pupil_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_scale(Vec3::splat(2.4)),
                    ));
                }
                WeaponKind::ShPeaShooter => {
                    // Short, chunky rounded energy pill with dark outline sleeve & compact bright core
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(1.46, 0.70, 1.46)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(1.28, 0.62, 1.28)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(1.05, 0.50, 1.05)),
                    ));
                }
                WeaponKind::GrepTriSpread => {
                    // Wide swept V-chevron energy crescent + dark backing silhouette + white-hot ridge
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.chevron_blade_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_xyz(0.0, -0.04, 0.03)
                            .with_scale(Vec3::new(1.42, 0.95, 1.30)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.chevron_blade_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_scale(Vec3::new(1.28, 1.0, 1.18)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_xyz(0.0, 0.05, -0.18)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.65, 0.52, 0.65)),
                    ));
                }
                WeaponKind::GccRailgun => {
                    // Ultra-long, razor-thin hypersonic spear lance + sharp tip + shockwave collar
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(0.78, 2.65, 0.78)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.bolt_mesh.clone()),
                        MeshMaterial3d(outer_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(0.62, 2.55, 0.62)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.hat_cone_mesh.clone()),
                        MeshMaterial3d(outer_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -1.42)
                            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.62, 1.38, 0.62)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(0.55, 2.62, 0.55)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_xyz(0.0, 0.0, -0.45)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(0.46)),
                    ));
                }
                WeaponKind::SystemdMinigun => {
                    // Compact sharp 4-fin spinning diamond tracer dart + thin bright tracer core
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.minigun_dart_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_scale(Vec3::new(1.28, 1.28, 1.30)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.minigun_dart_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_scale(Vec3::new(1.15, 1.15, 1.22)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.bolt_core_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        ))
                        .with_scale(Vec3::new(0.55, 0.95, 0.55)),
                    ));
                }
                WeaponKind::RmRfPlasma => {
                    // Oversized explosive nova orb + bright inner core + twin counter-tilted gyro rings
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        Mesh3d(assets.plasma_orb_mesh.clone()),
                        MeshMaterial3d(outer_mat.clone()),
                        Transform::from_scale(Vec3::splat(1.38)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        Mesh3d(assets.unit_beak_mesh.clone()),
                        MeshMaterial3d(assets.mat_bolt_core.clone()),
                        Transform::from_scale(Vec3::splat(1.45)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        RotatingOrnament { speed: 14.0 },
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(outer_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(0.78))
                            .with_scale(Vec3::splat(0.96)),
                    ));
                    parent.spawn((
                        NotShadowCaster,
                        BoltOuterGlow,
                        RotatingOrnament { speed: -12.0 },
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(outer_mat),
                        Transform::from_rotation(Quat::from_rotation_z(0.78))
                            .with_scale(Vec3::splat(1.06)),
                    ));
                }
            }
        });
    }
}

/// Attaches distinct 3D Weapon Crates & Cursed Power-Down Crates with crisp floating 3D signboards
/// so players can instantly read whether a drop is a strong weapon, weak pistol, or dangerous curse!
#[allow(clippy::too_many_arguments)]
pub fn attach_pickup_visuals(
    mut commands: Commands,
    mut assets: ResMut<BattleRenderAssets>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new_weapons: Query<(Entity, &WeaponCrate, &SimPosition), Without<WeaponCrateVisualAttached>>,
    new_cursed: Query<(Entity, &CursedCrate, &SimPosition), Without<CursedCrateVisualAttached>>,
) {
    for (entity, wc, pos) in &new_weapons {
        let (accent, bg) = match wc.kind {
            WeaponKind::PingPistol => ([150, 200, 255, 255], [18, 28, 48, 245]),
            WeaponKind::GrepTriSpread => ([72, 255, 152, 255], [12, 46, 30, 245]),
            WeaponKind::GccRailgun => ([255, 224, 82, 255], [52, 38, 10, 245]),
            WeaponKind::SystemdMinigun => ([208, 130, 255, 255], [40, 14, 58, 245]),
            WeaponKind::RmRfPlasma => ([255, 96, 168, 255], [58, 10, 32, 245]),
            WeaponKind::ShPeaShooter => ([72, 224, 255, 255], [10, 34, 56, 245]),
        };
        let sign_text = format!("GET: {}", wc.kind.sign_label());
        let (_, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            &sign_text,
            accent,
            bg,
        );
        let ring_mat = match wc.kind {
            WeaponKind::RmRfPlasma => assets.mat_bolt_plasma.clone(),
            WeaponKind::SystemdMinigun => assets.mat_bolt_systemd.clone(),
            WeaponKind::GccRailgun => assets.mat_hardened_halo.clone(),
            WeaponKind::GrepTriSpread => assets.mat_bolt_grep.clone(),
            _ => assets.mat_rail.clone(),
        };
        commands
            .entity(entity)
            .try_insert((
                WeaponCrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.90, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                // Glowing ground beacon halo so players spot weapon drops immediately!
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 2.2 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(ring_mat.clone()),
                    Transform::from_xyz(0.0, -0.78, 0.0).with_scale(Vec3::splat(1.22)),
                ));
                parent.spawn((
                    RotatingOrnament { speed: 1.9 },
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_weapon_crate.clone()),
                    Transform::from_scale(Vec3::splat(0.92)),
                ));
                // Spinning miniature 3D blaster barrel silhouette hovering above the crate!
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: -3.2 },
                    Mesh3d(assets.bolt_mesh.clone()),
                    MeshMaterial3d(ring_mat.clone()),
                    Transform::from_xyz(0.0, 0.85, 0.0)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(1.5, 1.35, 1.5)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_quad_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 1.66, 0.14)
                        .with_rotation(Quat::from_rotation_x(-0.36))
                        .with_scale(Vec3::new(2.75 * 1.18, 0.88 * 1.18, 1.0)),
                ));
            });
    }

    for (entity, cc, pos) in &new_cursed {
        let (_, sign_mat) = get_or_create_gate_sign_material(
            &mut assets,
            &mut images,
            &mut materials,
            cc.kind.sign_label(),
            [255, 76, 112, 255],
            [64, 8, 22, 248],
        );
        commands
            .entity(entity)
            .try_insert((
                CursedCrateVisualAttached,
                Transform::from_xyz(pos.current.x, 0.90, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    RotatingOrnament { speed: -2.6 },
                    Mesh3d(assets.crate_box_mesh.clone()),
                    MeshMaterial3d(assets.mat_cursed_crate.clone()),
                ));
                parent.spawn((
                    RotatingOrnament { speed: 3.4 },
                    Mesh3d(assets.crate_ring_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_root2shell.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(0.65)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_quad_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 1.48, 0.12)
                        .with_rotation(Quat::from_rotation_x(-0.36))
                        .with_scale(Vec3::new(2.75, 0.88, 1.0)),
                ));
            });
    }
}

/// Ground ring marker shown beneath leveled enemies (LV.2+) while their blast-resistant armor shield holds.
#[derive(Component)]
pub struct EnemyArmorHalo;

/// Continuously updates floating 3D world-space health bars above heavy/leveled enemies, `Boss`es,
/// and destructible solid `LaneObstacle` barricades, and hides shattered `EnemyArmorHalo` rings!
#[allow(clippy::type_complexity)]
pub fn sync_unit_hp_bars(
    time: Res<Time>,
    units_q: Query<(&SwarmUnit, &Children)>,
    mut obs_q: Query<
        (&LaneObstacle, &Children, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<UnitHpFillVisual>,
            Without<ObstacleHpFillVisual>,
        ),
    >,
    mut hp_q: Query<(&UnitHpFillVisual, &mut Transform), Without<ObstacleHpFillVisual>>,
    mut armor_halo_q: Query<&mut Visibility, With<EnemyArmorHalo>>,
    mut obs_hp_q: Query<(&ObstacleHpFillVisual, &mut Transform), Without<UnitHpFillVisual>>,
) {
    let t = time.elapsed_secs();
    for (unit, children) in &units_q {
        let frac = (unit.hp / unit.max_hp.max(1.0)).clamp(0.0, 1.0);
        for child in children.iter() {
            if let Ok((bar, mut tf)) = hp_q.get_mut(child) {
                let base_scale_x = (bar.half_width / 0.71).clamp(0.5, 1.6);
                tf.scale.x = (base_scale_x * frac).max(0.001);
                tf.translation.x = bar.half_width * (1.0 - frac);
            } else if let Ok(mut vis) = armor_halo_q.get_mut(child) {
                *vis = if unit.armor_shield > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }

    for (obs, children, mut obs_tf) in &mut obs_q {
        let frac = (obs.hp / obs.max_hp.max(1.0)).clamp(0.0, 1.0);
        // 3-stage wall damage feedback: crisp hit recoil + critical pulse below 35% HP!
        let hit_kick = (obs.hit_timer / 0.14).clamp(0.0, 1.0);
        let crit_pulse = if frac < 0.35 {
            1.0 + (t * 22.0).sin() * 0.06
        } else if frac < 0.65 {
            1.0 + (t * 10.0).sin() * 0.02
        } else {
            1.0
        };
        obs_tf.scale = Vec3::new(
            crit_pulse * (1.0 + hit_kick * 0.07),
            (1.0 - hit_kick * 0.08).max(0.85),
            crit_pulse * (1.0 - hit_kick * 0.10),
        );
        for child in children.iter() {
            if let Ok((bar, mut tf)) = obs_hp_q.get_mut(child) {
                tf.scale.x = (bar.half_width * 2.0 * frac).max(0.001);
                tf.translation.x = -bar.half_width * (1.0 - frac);
            }
        }
    }
}

/// Attaches glowing spinning orange-cyan shells & ground target reticle rings for player-thrown
/// Fork-Bombs and animates them along high parabolic arcs until detonation.
#[allow(clippy::type_complexity)]
pub fn attach_and_sync_fork_bomb_visuals(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<BattleRenderAssets>,
    new_bombs_q: Query<(Entity, &ThrownForkBomb, &SimPosition), Without<ForkBombVisualAttached>>,
    mut bombs_q: Query<
        (Entity, &ThrownForkBomb, &SimPosition, &mut Transform),
        Without<ForkBombTargetRing>,
    >,
    mut rings_q: Query<(Entity, &ForkBombTargetRing, &mut Transform), Without<ThrownForkBomb>>,
) {
    for (entity, bomb, pos) in &new_bombs_q {
        let s = if bomb.is_secondary { 0.72 } else { 1.18 };
        commands
            .entity(entity)
            .try_insert((
                ForkBombVisualAttached,
                Transform::from_xyz(pos.current.x, 0.72, pos.current.y).with_scale(Vec3::splat(s)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.plasma_orb_mesh.clone()),
                    MeshMaterial3d(assets.mat_bolt_ferris.clone()),
                    Transform::from_scale(Vec3::splat(1.15)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    Mesh3d(assets.unit_head_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_pupil.clone()),
                    Transform::from_scale(Vec3::splat(0.66)),
                ));
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 12.0 },
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_bolt_cyan.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(0.85))
                        .with_scale(Vec3::splat(1.22)),
                ));
            });

        if !bomb.is_secondary {
            commands.spawn((
                ForkBombTargetRing {
                    owner: entity,
                    radius: bomb.radius,
                },
                NotShadowCaster,
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_bolt_ferris.clone()),
                Transform::from_xyz(bomb.target.x, 0.08, bomb.target.y).with_scale(Vec3::new(
                    bomb.radius * 0.95,
                    0.16,
                    bomb.radius * 0.95,
                )),
            ));
        }
    }

    let elapsed = time.elapsed_secs();
    for (_, bomb, pos, mut tf) in &mut bombs_q {
        let t = (bomb.elapsed / bomb.flight_time.max(0.05)).clamp(0.0, 1.0);
        let peak = if bomb.is_secondary { 2.0 } else { 4.2 };
        let y = 0.55 + (t * std::f32::consts::PI).sin() * peak;
        tf.translation = Vec3::new(pos.current.x, y, pos.current.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 8.5) * Quat::from_rotation_x(elapsed * 6.2);
    }

    let pulse = 0.92 + (elapsed * 18.0).sin() * 0.08;
    for (ring_ent, ring, mut tf) in &mut rings_q {
        if bombs_q.get(ring.owner).is_err() {
            commands.entity(ring_ent).try_despawn();
            continue;
        }
        let s = ring.radius * 0.96 * pulse;
        tf.scale = Vec3::new(s, 0.16, s);
    }
}

/// Transforms bolts that cross a `-O3` SpeedPad mid-flight into blazing gold-and-cyan super-bolts,
/// and syncs live `CaptureRelay` HP bars, recoil pulses, orbital halo rings, and status signs!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_relay_and_overclock_visuals(
    mut commands: Commands,
    time: Res<Time>,
    mut assets: ResMut<BattleRenderAssets>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    new_overclocked: Query<
        (Entity, &Projectile, &Children),
        (
            With<ProjectileVisualAttached>,
            Without<OverclockedBoltVisual>,
        ),
    >,
    relays_q: Query<(&CaptureRelay, &Children)>,
    mut bolt_glow_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<BoltOuterGlow>,
            Without<RelayHaloVisual>,
            Without<RelaySignVisual>,
        ),
    >,
    mut relay_core_q: Query<
        &mut Transform,
        (
            With<RelayCoreVisual>,
            Without<RelayHaloVisual>,
            Without<RelayHpFillVisual>,
        ),
    >,
    mut relay_halo_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Transform),
        (
            With<RelayHaloVisual>,
            Without<BoltOuterGlow>,
            Without<RelaySignVisual>,
            Without<RelayCoreVisual>,
            Without<RelayHpFillVisual>,
        ),
    >,
    mut relay_hp_bg_q: Query<&mut Visibility, (With<RelayHpBarRoot>, Without<RelayHpFillVisual>)>,
    mut relay_hp_fill_q: Query<
        (&RelayHpFillVisual, &mut Transform, &mut Visibility),
        (
            Without<RelayHpBarRoot>,
            Without<RelayCoreVisual>,
            Without<RelayHaloVisual>,
        ),
    >,
    mut relay_sign_q: Query<
        (&mut RelaySignVisual, &mut MeshMaterial3d<StandardMaterial>),
        (Without<BoltOuterGlow>, Without<RelayHaloVisual>),
    >,
) {
    // 1. Mid-flight overclock transformation when a bolt crosses a SpeedPad!
    for (ent, bolt, children) in &new_overclocked {
        if !bolt.overclocked {
            continue;
        }
        let mut ec = commands.entity(ent);
        ec.try_insert(OverclockedBoltVisual);
        if !IS_PURE_WEBGL2 {
            ec.with_children(|parent| {
                parent.spawn((
                    NotShadowCaster,
                    RotatingOrnament { speed: 16.0 },
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_bolt_cyan.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::splat(0.56)),
                ));
            });
        }
        for child in children.iter() {
            if let Ok(mut mat) = bolt_glow_q.get_mut(child) {
                mat.0 = assets.mat_bolt_gold.clone();
            }
        }
    }

    // 2. Live CaptureRelay HP bar, recoil pulse, orbital ring, and CAPTURE -> ALLY TURRET sign!
    let elapsed = time.elapsed_secs();
    for (relay, children) in &relays_q {
        let is_friendly = relay.owner == Team::Friendly;
        let hit_pop = (relay.hit_timer / 0.16).clamp(0.0, 1.0);
        let idle_pulse = if is_friendly {
            1.0 + (elapsed * 5.0).sin() * 0.06
        } else {
            1.0 + (elapsed * 3.0).sin() * 0.03
        };
        let orb_base = (relay.radius * 0.52) / 0.36;
        let core_scale = orb_base * (idle_pulse + hit_pop * 0.24);
        let desired_mat = if is_friendly {
            assets.mat_relay_friendly.clone()
        } else {
            assets.mat_relay_enemy.clone()
        };
        let hp_frac = (relay.hp / relay.max_hp.max(1.0)).clamp(0.0, 1.0);
        let hp_vis = if is_friendly {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        let (sign_label, accent, bg) = if is_friendly {
            ("ALLY TURRET", [72, 240, 255, 255], [8, 30, 56, 248])
        } else {
            ("CAPTURE", [255, 92, 118, 255], [56, 10, 22, 248])
        };
        let expected_key = format!(
            "{sign_label}|{:02x}{:02x}{:02x}",
            accent[0], accent[1], accent[2]
        );

        for child in children.iter() {
            if let Ok(mut tf) = relay_core_q.get_mut(child) {
                tf.scale = Vec3::splat(core_scale);
            }
            if let Ok((mut mat, mut tf)) = relay_halo_q.get_mut(child) {
                if mat.0 != desired_mat {
                    mat.0 = desired_mat.clone();
                }
                tf.scale = Vec3::splat((1.45 + hit_pop * 0.35) * idle_pulse);
            }
            if let Ok(mut vis) = relay_hp_bg_q.get_mut(child) {
                *vis = hp_vis;
            }
            if let Ok((bar, mut tf, mut vis)) = relay_hp_fill_q.get_mut(child) {
                *vis = hp_vis;
                tf.scale.x = (bar.half_width * 2.0 * hp_frac).max(0.001);
                tf.translation.x = -bar.half_width * (1.0 - hp_frac);
            }
            if let Ok((mut sign, mut mat)) = relay_sign_q.get_mut(child)
                && sign.cached_key != expected_key
            {
                let (new_key, new_mat) = get_or_create_gate_sign_material(
                    &mut assets,
                    &mut images,
                    &mut materials,
                    sign_label,
                    accent,
                    bg,
                );
                sign.cached_key = new_key;
                mat.0 = new_mat;
            }
        }
    }
}
