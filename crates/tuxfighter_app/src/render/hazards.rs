use bevy::prelude::*;
use tuxfighter_sim::components::{DefenderSentinel, DefenseGarrison, SimPosition};

use super::assets::{
    BattleRenderAssets, FunArenaVisualAttached, OrbitDroneVisual, SyncedLeadAccessoryState,
    TuxLeadAccessory,
};

/// Attaches and animates 3D meshes for Explosive Red Barrels, the Golden Loot Bug, Boss Rolling
/// Bombs, and Orbiting Mini-Drones (`OrbitDrones` perk)!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn attach_and_sync_fun_visuals(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<tuxfighter_sim::components::SimConfig>,
    perks: Res<tuxfighter_sim::components::RunPerks>,
    assets: Res<BattleRenderAssets>,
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

    // 1. Explosive Red Barrels (glowing crimson drum + hazard band + warning cap)
    for (ent, _barrel, pos) in &new_barrels {
        commands
            .entity(ent)
            .insert((
                FunArenaVisualAttached,
                Transform::from_xyz(pos.current.x, 0.72, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.unit_body_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_negative.clone()),
                    Transform::from_scale(Vec3::new(1.35, 1.65, 1.35)),
                ));
                p.spawn((
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.08, 0.0).with_scale(Vec3::new(1.15, 1.6, 1.15)),
                ));
                p.spawn((
                    Mesh3d(assets.unit_head_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_beak.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0).with_scale(Vec3::splat(0.65)),
                ));
            });
    }
    for (barrel, pos, mut tf) in &mut active_barrels {
        let pulse =
            1.0 + (elapsed * 9.0).sin() * 0.06 + if barrel.hit_timer > 0.0 { 0.16 } else { 0.0 };
        tf.translation = Vec3::new(pos.current.x, 0.72, pos.current.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 1.4);
        tf.scale = Vec3::splat(pulse);
    }

    // 2. Golden Loot Bug (shimmering gold beetle + spinning halo)
    for (ent, _bug, pos) in &new_bugs {
        commands
            .entity(ent)
            .insert((
                FunArenaVisualAttached,
                Transform::from_xyz(pos.current.x, 0.65, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.unit_body_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_scale(Vec3::new(1.45, 0.95, 1.65)),
                ));
                p.spawn((
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_beak.clone()),
                    Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::splat(0.95)),
                ));
            });
    }
    for (bug, pos, mut tf) in &mut active_bugs {
        let hop = (elapsed * 16.0).sin().abs() * 0.28;
        let hit_pop = if bug.hit_timer > 0.0 { 1.22 } else { 1.0 };
        tf.translation = Vec3::new(pos.current.x, 0.60 + hop, pos.current.y);
        tf.rotation = Quat::from_rotation_y(if bug.dir_x > 0.0 { 1.2 } else { -1.2 });
        tf.scale = Vec3::splat(hit_pop);
    }

    // 3. Boss Rolling Bowling Bombs
    for (ent, _bomb, pos) in &new_bombs {
        commands
            .entity(ent)
            .insert((
                FunArenaVisualAttached,
                Transform::from_xyz(pos.current.x, 0.78, pos.current.y),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(assets.unit_head_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_scale(Vec3::splat(2.35)),
                ));
                p.spawn((
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_negative.clone()),
                    Transform::from_scale(Vec3::splat(1.45)),
                ));
            });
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
                commands.entity(ent).despawn();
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

/// Syncs unlockable 3D Tux Hats (`Cool Shades`, `Wizard Hat`, `Viking Helmet`, `Turbo Jetpack`,
/// `Royal Crown`) and the Commander Tux Evolution Crown (when Squad >= 8 Tuxes) onto the lead Tux!
#[allow(clippy::too_many_arguments)]
pub fn sync_tux_commander_and_hats(
    mut commands: Commands,
    profile: Res<crate::save::SaveProfile>,
    garrison: Res<DefenseGarrison>,
    assets: Res<BattleRenderAssets>,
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
        commands.entity(acc).despawn();
    }

    synced.lead_entity = lead;
    synced.hat = hat;
    synced.commander = commander;

    let Some(lead_ent) = lead else {
        return;
    };

    commands.entity(lead_ent).with_children(|p| {
        // Commander Tux Evolution golden crown halo when squad reaches 8+ Tuxes!
        if commander {
            p.spawn((
                TuxLeadAccessory,
                Mesh3d(assets.halo_torus_mesh.clone()),
                MeshMaterial3d(assets.mat_hardened_halo.clone()),
                Transform::from_xyz(0.0, 0.88, -0.02).with_scale(Vec3::new(0.62, 1.35, 0.62)),
            ));
        }

        // Equipped unlockable 3D Tux Hat / Gear!
        match hat {
            crate::save::TuxHatStyle::None => {}
            crate::save::TuxHatStyle::Sunglasses => {
                for side in [-1.0_f32, 1.0] {
                    p.spawn((
                        TuxLeadAccessory,
                        Mesh3d(assets.unit_body_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_pupil.clone()),
                        Transform::from_xyz(side * 0.10, 0.49, -0.34)
                            .with_scale(Vec3::new(0.32, 0.16, 0.08)),
                    ));
                }
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.unit_beak_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.50, -0.34).with_scale(Vec3::new(0.85, 0.12, 0.18)),
                ));
            }
            crate::save::TuxHatStyle::WizardHat => {
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_scarf.clone()),
                    Transform::from_xyz(0.0, 0.68, -0.02).with_scale(Vec3::new(0.75, 0.35, 0.75)),
                ));
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.unit_beak_mesh.clone()),
                    MeshMaterial3d(assets.mat_tux_scarf.clone()),
                    Transform::from_xyz(0.0, 0.96, -0.02)
                        .with_rotation(Quat::from_rotation_x(-1.45))
                        .with_scale(Vec3::new(1.5, 1.6, 2.2)),
                ));
            }
            crate::save::TuxHatStyle::VikingHelmet => {
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.unit_head_mesh.clone()),
                    MeshMaterial3d(assets.mat_monolith.clone()),
                    Transform::from_xyz(0.0, 0.62, -0.02).with_scale(Vec3::new(1.18, 0.58, 1.12)),
                ));
                for side in [-1.0_f32, 1.0] {
                    p.spawn((
                        TuxLeadAccessory,
                        Mesh3d(assets.unit_beak_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_belly.clone()),
                        Transform::from_xyz(side * 0.34, 0.72, -0.02)
                            .with_rotation(Quat::from_rotation_z(-side * 0.75))
                            .with_scale(Vec3::new(0.65, 1.4, 0.65)),
                    ));
                }
            }
            crate::save::TuxHatStyle::Jetpack => {
                for side in [-1.0_f32, 1.0] {
                    p.spawn((
                        TuxLeadAccessory,
                        Mesh3d(assets.unit_body_mesh.clone()),
                        MeshMaterial3d(assets.mat_monolith.clone()),
                        Transform::from_xyz(side * 0.16, 0.08, 0.36)
                            .with_scale(Vec3::new(0.32, 0.68, 0.32)),
                    ));
                    p.spawn((
                        TuxLeadAccessory,
                        Mesh3d(assets.unit_head_mesh.clone()),
                        MeshMaterial3d(assets.mat_tux_scarf.clone()),
                        Transform::from_xyz(side * 0.16, -0.22, 0.38)
                            .with_scale(Vec3::new(0.28, 0.48, 0.28)),
                    ));
                }
            }
            crate::save::TuxHatStyle::Crown => {
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.halo_torus_mesh.clone()),
                    MeshMaterial3d(assets.mat_hardened_halo.clone()),
                    Transform::from_xyz(0.0, 0.74, -0.02).with_scale(Vec3::new(0.55, 1.45, 0.55)),
                ));
                p.spawn((
                    TuxLeadAccessory,
                    Mesh3d(assets.unit_head_mesh.clone()),
                    MeshMaterial3d(assets.mat_gate_negative.clone()),
                    Transform::from_xyz(0.0, 0.84, -0.20).with_scale(Vec3::splat(0.26)),
                ));
            }
        }
    });
}
