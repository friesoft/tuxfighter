use bevy::prelude::*;
use tuxfighter_sim::components::{DefenderSentinel, DefenseGarrison, SimPosition};

use super::animations::GltfScenePending;
use super::assets::{
    BattleRenderAssets, FunArenaVisualAttached, OrbitDroneVisual, SyncedLeadAccessoryState,
    TuxLeadAccessory,
};
use super::gltf_assets::GltfModelLibrary;

/// Attaches and animates Blender glTF 3D models for Explosive Red Barrels, the Golden Loot Bug,
/// Boss Rolling Bombs, and Orbiting Mini-Drones (`OrbitDrones` perk)!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn attach_and_sync_fun_visuals(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<tuxfighter_sim::components::SimConfig>,
    perks: Res<tuxfighter_sim::components::RunPerks>,
    assets: Res<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    launcher_q: Query<&tuxfighter_sim::components::PlayerLauncher>,
    new_barrels: Query<
        (
            Entity,
            &tuxfighter_sim::components::ExplosiveBarrel,
            &SimPosition,
        ),
        Without<FunArenaVisualAttached>,
    >,
    mut active_barrels: Query<
        (
            &tuxfighter_sim::components::ExplosiveBarrel,
            &SimPosition,
            &mut Transform,
        ),
        (
            With<FunArenaVisualAttached>,
            Without<tuxfighter_sim::components::GoldenLootBug>,
            Without<tuxfighter_sim::components::RollingBomb>,
            Without<OrbitDroneVisual>,
        ),
    >,
    new_bugs: Query<
        (
            Entity,
            &tuxfighter_sim::components::GoldenLootBug,
            &SimPosition,
        ),
        Without<FunArenaVisualAttached>,
    >,
    mut active_bugs: Query<
        (
            &tuxfighter_sim::components::GoldenLootBug,
            &SimPosition,
            &mut Transform,
        ),
        (
            With<FunArenaVisualAttached>,
            Without<tuxfighter_sim::components::ExplosiveBarrel>,
            Without<tuxfighter_sim::components::RollingBomb>,
            Without<OrbitDroneVisual>,
        ),
    >,
    new_bombs: Query<
        (
            Entity,
            &tuxfighter_sim::components::RollingBomb,
            &SimPosition,
        ),
        Without<FunArenaVisualAttached>,
    >,
    mut active_bombs: Query<
        (&SimPosition, &mut Transform),
        (
            With<tuxfighter_sim::components::RollingBomb>,
            With<FunArenaVisualAttached>,
            Without<tuxfighter_sim::components::ExplosiveBarrel>,
            Without<tuxfighter_sim::components::GoldenLootBug>,
            Without<OrbitDroneVisual>,
        ),
    >,
    mut drones_q: Query<
        (Entity, &OrbitDroneVisual, &mut Transform),
        (
            Without<tuxfighter_sim::components::ExplosiveBarrel>,
            Without<tuxfighter_sim::components::GoldenLootBug>,
            Without<tuxfighter_sim::components::RollingBomb>,
        ),
    >,
) {
    let elapsed = time.elapsed_secs();

    // 1. Explosive Red Barrels (Blender sculpted drum)
    for (ent, _barrel, pos) in &new_barrels {
        commands.entity(ent).try_insert((
            FunArenaVisualAttached,
            GltfScenePending {
                gltf: gltf_lib.prop_barrel.clone(),
                scale: Vec3::splat(1.25),
                offset: Vec3::ZERO,
                initial_clip: "",
                initial_speed: 1.0,
            },
            Transform::from_xyz(pos.current.x, 0.02, pos.current.y),
            Visibility::default(),
        ));
    }
    for (barrel, pos, mut tf) in &mut active_barrels {
        let pulse =
            1.0 + (elapsed * 9.0).sin() * 0.05 + if barrel.hit_timer > 0.0 { 0.14 } else { 0.0 };
        tf.translation = Vec3::new(pos.current.x, 0.02, pos.current.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 0.85);
        tf.scale = Vec3::splat(pulse);
    }

    // 2. Golden Loot Bug (rigged + animated wings & scurrying legs!)
    for (ent, _bug, pos) in &new_bugs {
        commands.entity(ent).try_insert((
            FunArenaVisualAttached,
            GltfScenePending {
                gltf: gltf_lib.prop_loot_bug.clone(),
                scale: Vec3::splat(1.55),
                offset: Vec3::ZERO,
                initial_clip: "Move",
                initial_speed: 1.8,
            },
            Transform::from_xyz(pos.current.x, 0.25, pos.current.y),
            Visibility::default(),
        ));
    }
    for (bug, pos, mut tf) in &mut active_bugs {
        let hop = (elapsed * 12.0).sin().abs() * 0.24;
        let hit_pop = if bug.hit_timer > 0.0 { 1.22 } else { 1.0 };
        tf.translation = Vec3::new(pos.current.x, 0.22 + hop, pos.current.y);
        tf.rotation = Quat::from_rotation_y(if bug.dir_x > 0.0 { -1.35 } else { 1.35 });
        tf.scale = Vec3::splat(hit_pop);
    }

    // 3. Boss Rolling Bowling Bombs
    for (ent, _bomb, pos) in &new_bombs {
        commands.entity(ent).try_insert((
            FunArenaVisualAttached,
            GltfScenePending {
                gltf: gltf_lib.prop_rolling_bomb.clone(),
                scale: Vec3::splat(1.35),
                offset: Vec3::new(0.0, -0.58, 0.0),
                initial_clip: "",
                initial_speed: 1.0,
            },
            Transform::from_xyz(pos.current.x, 0.78, pos.current.y),
            Visibility::default(),
        ));
    }
    for (pos, mut tf) in &mut active_bombs {
        tf.translation = Vec3::new(pos.current.x, 0.78, pos.current.y);
        tf.rotation = Quat::from_rotation_x(elapsed * 8.5);
    }

    // 4. Orbiting Mini-Drones (`OrbitDrones` perk)
    let wanted = perks.drone_count();
    let existing = drones_q.iter().len();
    if existing < wanted {
        for idx in existing..wanted {
            commands
                .spawn((
                    OrbitDroneVisual(idx),
                    Transform::from_xyz(0.0, 1.4, config.player_z - 1.0),
                    Visibility::default(),
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(assets.unit_head_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_scarf.clone()),
                        Transform::from_scale(Vec3::splat(0.75)),
                    ));
                    p.spawn((
                        Mesh3d(assets.halo_torus_mesh.clone()),
                        MeshMaterial3d(assets.mat_hardened_halo.clone()),
                        Transform::from_scale(Vec3::splat(0.62)),
                    ));
                });
        }
    } else if existing > wanted {
        for (ent, d, _) in &drones_q {
            if d.0 >= wanted {
                commands.entity(ent).try_despawn();
            }
        }
    }

    let squad_x = launcher_q.single().map(|l| l.x).unwrap_or(0.0);
    let count_f = wanted.max(1) as f32;
    for (_, drone, mut tf) in &mut drones_q {
        let angle = perks.orbit_angle + (drone.0 as f32 / count_f) * std::f32::consts::TAU;
        let rx = angle.cos() * 2.5;
        let rz = angle.sin() * 1.9;
        let bob = (elapsed * 6.0 + drone.0 as f32).sin() * 0.16;
        tf.translation = Vec3::new(squad_x + rx, 1.45 + bob, config.player_z - 0.9 + rz);
        tf.rotation = Quat::from_rotation_y(-angle);
    }
}

/// Syncs unlockable sculpted 3D Tux Hats (`Cool Shades`, `Wizard Hat`, `Viking Helmet`, `Turbo Jetpack`,
/// `Royal Crown`) and the Commander Tux Evolution Crown (when Squad >= 8 Tuxes) onto the lead Hero!
#[allow(clippy::too_many_arguments)]
pub fn sync_tux_commander_and_hats(
    mut commands: Commands,
    profile: Res<crate::save::SaveProfile>,
    garrison: Res<DefenseGarrison>,
    assets: Res<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    mut synced: Local<SyncedLeadAccessoryState>,
    defenders_q: Query<(Entity, &DefenderSentinel)>,
    accessories_q: Query<Entity, With<TuxLeadAccessory>>,
) {
    let lead = defenders_q
        .iter()
        .find(|(_, d)| d.slot_index == 0)
        .map(|(e, _)| e);
    let commander = garrison.active_count >= 8;
    let hat = profile.active_hat;

    if synced.lead_entity == lead && synced.hat == hat && synced.commander == commander {
        return;
    }

    for acc in &accessories_q {
        commands.entity(acc).try_despawn();
    }

    synced.lead_entity = lead;
    synced.hat = hat;
    synced.commander = commander;

    let Some(lead_ent) = lead else {
        return;
    };

    commands.entity(lead_ent).with_children(|p| {
        if commander {
            p.spawn((
                TuxLeadAccessory,
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_xyz(0.0, 1.42, -0.02).with_scale(Vec3::new(0.62, 1.35, 0.62)),
            ));
        }

        if let Some(gltf) = gltf_lib.hat_handle(hat) {
            let offset = match hat {
                crate::save::TuxHatStyle::Sunglasses => Vec3::new(0.0, 1.05, 0.0),
                crate::save::TuxHatStyle::Jetpack => Vec3::new(0.0, 0.56, -0.36),
                crate::save::TuxHatStyle::WizardHat => Vec3::new(0.0, 1.24, 0.0),
                crate::save::TuxHatStyle::VikingHelmet => Vec3::new(0.0, 1.18, 0.0),
                crate::save::TuxHatStyle::Crown => Vec3::new(0.0, 1.32, 0.0),
                crate::save::TuxHatStyle::None => Vec3::ZERO,
            };
            p.spawn((
                TuxLeadAccessory,
                GltfScenePending {
                    gltf,
                    scale: Vec3::splat(1.12),
                    offset,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::default(),
                Visibility::default(),
            ));
        }
    });
}

#[derive(Component)]
pub struct CivilianCarVisualAttached;

#[derive(Component)]
pub struct CivilianCarBeacon;

/// Attaches the Blender city car glTF model plus a pulsing overhead rescue beacon ring to
/// in-lane `CivilianCar` entities, banking and rotating smoothly when sidelined to the shoulder.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn attach_and_sync_civilian_car_visuals(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<BattleRenderAssets>,
    gltf_lib: Res<GltfModelLibrary>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut beacon_mats: Local<Option<(Handle<StandardMaterial>, Handle<StandardMaterial>)>>,
    new_cars: Query<
        (
            Entity,
            &tuxfighter_sim::components::CivilianCar,
            &SimPosition,
        ),
        Without<CivilianCarVisualAttached>,
    >,
    mut active_cars: Query<
        (
            &tuxfighter_sim::components::CivilianCar,
            &SimPosition,
            &tuxfighter_sim::components::SimVelocity,
            &mut Transform,
            &Children,
        ),
        With<CivilianCarVisualAttached>,
    >,
    mut beacons_q: Query<
        (&mut MeshMaterial3d<StandardMaterial>, &mut Transform),
        (With<CivilianCarBeacon>, Without<CivilianCarVisualAttached>),
    >,
) {
    let (mat_alert, mat_safe) = beacon_mats.get_or_insert_with(|| {
        let alert = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.14),
            emissive: LinearRgba::rgb(1.6, 0.85, 0.08),
            unlit: true,
            ..default()
        });
        let safe = materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.96, 0.56),
            emissive: LinearRgba::rgb(0.20, 1.4, 0.65),
            unlit: true,
            ..default()
        });
        (alert, safe)
    });

    for (ent, _car, pos) in &new_cars {
        commands
            .entity(ent)
            .try_insert((
                CivilianCarVisualAttached,
                GltfScenePending {
                    gltf: gltf_lib.env_city_car.clone(),
                    scale: Vec3::splat(1.18),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(pos.current.x, 0.02, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    CivilianCarBeacon,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(mat_alert.clone()),
                    Transform::from_xyz(0.0, 2.35, 0.0).with_scale(Vec3::new(1.5, 1.0, 1.5)),
                ));
            });
    }

    let elapsed = time.elapsed_secs();
    let pulse = 1.0 + (elapsed * 7.5).sin() * 0.18;
    for (car, pos, vel, mut tf, children) in &mut active_cars {
        let yaw = vel.0.x.atan2(vel.0.y.max(0.5));
        let bank = if car.rescuing {
            -(vel.0.x / 13.5).clamp(-1.0, 1.0) * 0.16
        } else {
            0.0
        };
        let flash_scale = if car.hit_flash > 0.0 { 1.05 } else { 1.0 };
        let bounce = if car.rescuing {
            (elapsed * 14.0).sin().abs() * 0.08
        } else {
            (elapsed * 5.0).sin().abs() * 0.03
        };
        tf.translation = Vec3::new(pos.current.x, 0.02 + bounce, pos.current.y);
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank);
        tf.scale = Vec3::splat(flash_scale);

        for child in children.iter() {
            if let Ok((mut mat, mut btf)) = beacons_q.get_mut(child) {
                mat.0 = if car.rescuing {
                    mat_safe.clone()
                } else {
                    mat_alert.clone()
                };
                btf.scale = if car.rescuing {
                    Vec3::new(1.25, 1.0, 1.25)
                } else {
                    Vec3::new(1.55 * pulse, 1.0, 1.55 * pulse)
                };
                btf.translation.y = 2.35 + (elapsed * 5.0).sin() * 0.12;
            }
        }
    }
}
