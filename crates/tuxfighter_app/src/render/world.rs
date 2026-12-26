use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    BossHazardZone, CaptureRelay, DefenseGarrison, EnemyBase, Gate, GateKind, MatchState,
    MatchStats, SimPosition, Team,
};
use tuxfighter_sim::endless::{ArenaBiome, EndlessRunState};
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use super::animations::GltfScenePending;
use super::assets::{
    AmbientMote, BattleRenderAssets, BattleSceneVisual, BossHazardVisualAttached,
    DefenderShieldVisual, GatePaneVisual, GateSignVisual, LauncherHatAnchor, MonolithHpFillVisual,
    RelayCoreVisual, RotatingOrnament, ScrollingDecor,
};
use super::gltf_assets::{GltfModelLibrary, active_arena_biome};
use super::models::spawn_seasonal_tux_hat;
use super::units::{gate_banner_spec, get_or_create_gate_sign_material};
use crate::camera::{KeyDirectionalLight, MainBattleCamera};

#[derive(Component)]
pub struct BiomeVistaDecor;

#[derive(Resource, Default)]
pub struct ActiveVistaBiomeState {
    pub spawned: bool,
    pub biome: Option<ArenaBiome>,
}

/// Spawns modular scrolling open-center `highway_segment.glb` viaduct frames, overhead
/// `highway_gantry.glb` arches, sweeping `horizon_ridge.glb` skyline backdrop, and 2-depth-layer
/// flanking 5-biome 3D scenic vistas, cleanly swapping vistas whenever the active biome changes.
#[allow(clippy::too_many_arguments)]
pub fn sync_biome_vista_scenery(
    mut commands: Commands,
    config: Res<tuxfighter_sim::components::SimConfig>,
    endless: Res<EndlessRunState>,
    stats: Res<MatchStats>,
    gltf_lib: Res<GltfModelLibrary>,
    mut vista_state: Local<ActiveVistaBiomeState>,
    old_vistas_q: Query<Entity, With<BiomeVistaDecor>>,
) {
    // 1. Spawn modular open-center cyber-viaduct frames, overhead gantries & horizon skyline once.
    if !vista_state.spawned {
        vista_state.spawned = true;
        let width_scale = (config.lane_half_width * 2.0 + 0.6) / 14.4;
        for i in 0..11 {
            let z = -58.0 + (i as f32) * 8.0;
            commands.spawn((
                BattleSceneVisual,
                ScrollingDecor {
                    speed: 7.2,
                    z_min: -58.0,
                    z_max: 30.0,
                },
                GltfScenePending {
                    gltf: gltf_lib.world_highway.clone(),
                    scale: Vec3::new(width_scale, 1.0, 1.0),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(0.0, 0.0, z),
                Visibility::default(),
            ));
        }

        // 4 overhead cyber-bridge gantry arches scrolling smoothly along the extended viaduct.
        for z in [-50.0_f32, -30.0, -10.0, 10.0] {
            commands.spawn((
                BattleSceneVisual,
                ScrollingDecor {
                    speed: 7.2,
                    z_min: -54.0,
                    z_max: 26.0,
                },
                GltfScenePending {
                    gltf: gltf_lib.world_gantry.clone(),
                    scale: Vec3::new(width_scale, 1.0, 1.0),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(0.0, 0.0, z),
                Visibility::default(),
            ));
        }

        // Sweeping distant skyline/mountain megastructure silhouette far behind the extended highway.
        commands.spawn((
            BattleSceneVisual,
            GltfScenePending {
                gltf: gltf_lib.world_horizon.clone(),
                scale: Vec3::new(2.8, 1.6, 1.4),
                offset: Vec3::ZERO,
                initial_clip: "",
                initial_speed: 1.0,
            },
            Transform::from_xyz(0.0, -8.2, -72.0),
            Visibility::default(),
        ));
    }

    // 2. Swap 2 depth layers of left/right flanking 3D biome landmarks whenever ArenaBiome changes.
    let target_biome = active_arena_biome(endless.active, endless.biome, stats.level_index);
    if vista_state.biome == Some(target_biome) {
        return;
    }
    vista_state.biome = Some(target_biome);

    for ent in &old_vistas_q {
        commands.entity(ent).despawn();
    }

    let vista_gltf = gltf_lib.biome_vista_handle(target_biome);
    // Near depth layer flanking the highway viaduct.
    for i in 0..6 {
        let z = -32.0 + (i as f32) * 9.5;
        for side in [-1.0_f32, 1.0] {
            let vx = side * (config.lane_half_width + 6.8 + (i % 2) as f32 * 2.4);
            let scale = 0.85 + ((i * 7 + if side > 0.0 { 3 } else { 1 }) % 4) as f32 * 0.14;
            let yaw = if side > 0.0 {
                -std::f32::consts::FRAC_PI_2 + (i as f32) * 0.35
            } else {
                std::f32::consts::FRAC_PI_2 - (i as f32) * 0.35
            };
            commands.spawn((
                BattleSceneVisual,
                BiomeVistaDecor,
                ScrollingDecor {
                    speed: 6.2,
                    z_min: -34.0,
                    z_max: 24.0,
                },
                GltfScenePending {
                    gltf: vista_gltf.clone(),
                    scale: Vec3::splat(scale),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(vx, -1.4, z).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ));
        }
    }

    // Far parallax silhouette layer rising out of the lower digital terrain!
    for i in 0..4 {
        let z = -36.0 + (i as f32) * 14.5;
        for side in [-1.0_f32, 1.0] {
            let vx = side * (config.lane_half_width + 17.5 + (i % 2) as f32 * 6.0);
            let scale = 1.65 + ((i * 5 + if side > 0.0 { 2 } else { 0 }) % 4) as f32 * 0.16;
            let yaw = if side > 0.0 { -0.9 } else { 0.9 } + (i as f32) * 0.4;
            commands.spawn((
                BattleSceneVisual,
                BiomeVistaDecor,
                ScrollingDecor {
                    speed: 3.2,
                    z_min: -40.0,
                    z_max: 24.0,
                },
                GltfScenePending {
                    gltf: vista_gltf.clone(),
                    scale: Vec3::splat(scale),
                    offset: Vec3::ZERO,
                    initial_clip: "",
                    initial_speed: 1.0,
                },
                Transform::from_xyz(vx, -5.6, z).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ));
        }
    }
}

/// Continuously scrolls the cyber-highway deck UVs, lower digital terrain parallax, flanking
/// biome vistas, and ambient floating motes whenever playing (and cruises gently on Title!).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate_scrolling_world(
    time: Res<Time>,
    state: Res<State<MatchState>>,
    showcase: Res<tuxfighter_sim::components::ShowcasePause>,
    mut assets: ResMut<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut decor_q: Query<(&ScrollingDecor, &mut Transform), Without<AmbientMote>>,
    mut motes_q: Query<(&AmbientMote, &mut Transform), Without<ScrollingDecor>>,
) {
    if showcase.active {
        return;
    }
    let speed_mult = match *state.get() {
        MatchState::Playing => 1.0,
        MatchState::Title => 0.32,
        _ => return,
    };
    let dt = time.delta_secs() * speed_mult;
    let elapsed = time.elapsed_secs();

    // Scroll highway floor texture smoothly toward the player (+Z / -V in texture space).
    assets.deck_scroll_v = (assets.deck_scroll_v + dt * 0.56).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, -assets.deck_scroll_v))
            * Affine2::from_scale(Vec2::new(1.0, 5.76));
    }

    // Slower parallax scroll on the vast lower world terrain plane beneath the viaduct.
    assets.terrain_scroll_v = (assets.terrain_scroll_v + dt * 0.16).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_lower_terrain) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, -assets.terrain_scroll_v))
            * Affine2::from_scale(Vec2::new(6.0, 6.0));
    }

    // Scroll viaduct frames, gantries & both layers of biome vistas smoothly down the lane.
    for (decor, mut tf) in &mut decor_q {
        tf.translation.z += decor.speed * dt;
        if tf.translation.z > decor.z_max {
            let span = decor.z_max - decor.z_min;
            tf.translation.z -= span;
        }
    }

    // Drift & bob ambient floating biome motes (snow, embers, spores, fireflies, stardust).
    for (mote, mut tf) in &mut motes_q {
        tf.translation.z += mote.speed * dt;
        if tf.translation.z > 24.0 {
            tf.translation.z -= 58.0;
        }
        tf.translation.x = mote.base_x + (elapsed * 0.7 + mote.phase).sin() * mote.drift_x;
        tf.translation.y = mote.base_y + (elapsed * 1.15 + mote.phase * 1.3).cos() * mote.bob_y;
    }
}

/// Syncs gate curtains + overhead 3D text signs (updating live when shot/upgraded or repainted),
/// Capture Relay cores, Squad Livepatch Halos, rotating ornaments, and Monolith HP bar.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_dynamic_materials(
    time: Res<Time>,
    mut assets: ResMut<BattleRenderAssets>,
    loadout: Res<HeroLoadout>,
    garrison: Res<DefenseGarrison>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    gates_q: Query<(&Gate, &Children)>,
    relays_q: Query<(&CaptureRelay, &Children)>,
    base_q: Query<&EnemyBase>,
    mut pane_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<GatePaneVisual>,
            Without<RelayCoreVisual>,
            Without<GateSignVisual>,
        ),
    >,
    mut sign_q: Query<
        (&mut GateSignVisual, &mut MeshMaterial3d<StandardMaterial>),
        (Without<GatePaneVisual>, Without<RelayCoreVisual>),
    >,
    mut relay_core_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (
            With<RelayCoreVisual>,
            Without<GatePaneVisual>,
            Without<GateSignVisual>,
        ),
    >,
    mut halo_vis_q: Query<&mut Visibility, With<DefenderShieldVisual>>,
    mut hp_fill_q: Query<&mut Transform, (With<MonolithHpFillVisual>, Without<RotatingOrnament>)>,
    mut rot_q: Query<(&RotatingOrnament, &mut Transform), Without<MonolithHpFillVisual>>,
) {
    let dt = time.delta_secs();
    for (rot, mut tf) in &mut rot_q {
        tf.rotate_y(rot.speed * dt);
    }

    if let Ok(base) = base_q.single()
        && let Ok(mut tf) = hp_fill_q.single_mut()
    {
        let frac = (base.hp / base.max_hp.max(1.0)).clamp(0.0, 1.0);
        tf.scale.x = frac.max(0.001);
        tf.translation.x = -2.32 * (1.0 - frac);
    }

    let reveal_trojans = loadout.modifiers().reveal_trojans;
    for (gate, children) in &gates_q {
        let desired = if gate.repainted_timer > 0.0 {
            assets.mat_gate_positive.clone()
        } else {
            match gate.kind {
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
            }
        };

        let (label, accent, bg) = gate_banner_spec(gate, reveal_trojans);
        let expected_key = format!(
            "{label}|{:02x}{:02x}{:02x}",
            accent[0], accent[1], accent[2]
        );

        for child in children.iter() {
            if let Ok(mut mat) = pane_q.get_mut(child)
                && mat.0 != desired
            {
                mat.0 = desired.clone();
            }
            if let Ok((mut sign, mut mat)) = sign_q.get_mut(child)
                && sign.cached_key != expected_key
            {
                let (new_key, new_mat) = get_or_create_gate_sign_material(
                    &mut assets,
                    &mut images,
                    &mut materials,
                    &label,
                    accent,
                    bg,
                );
                sign.cached_key = new_key;
                mat.0 = new_mat;
            }
        }
    }

    for (relay, children) in &relays_q {
        let desired = if relay.owner == Team::Friendly {
            assets.mat_relay_friendly.clone()
        } else {
            assets.mat_relay_enemy.clone()
        };
        for child in children.iter() {
            if let Ok(mut mat) = relay_core_q.get_mut(child)
                && mat.0 != desired
            {
                mat.0 = desired.clone();
            }
        }
    }

    let show_halos = if garrison.hardened_timer > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut vis in &mut halo_vis_q {
        if *vis != show_halos {
            *vis = show_halos;
        }
    }
}

/// Dynamically updates the textured PBR arena deck tint, glowing rails, crate colors, camera sky,
/// Dynamically updates the textured PBR arena deck tint, glowing rails, roadside pillars,
/// crate colors, camera sky, atmospheric distance fog, directional key light, and Tux hat
/// across 5 distinct Campaign Biomes (Stages 1-10), Endless Biomes, and Seasonal events!
#[allow(clippy::too_many_arguments)]
pub fn sync_arena_theme(
    mut commands: Commands,
    season: Res<ActiveSeason>,
    endless: Res<EndlessRunState>,
    stats: Res<MatchStats>,
    assets: Res<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cam_q: Query<(&mut Camera, &mut DistanceFog), With<MainBattleCamera>>,
    mut key_light_q: Query<&mut DirectionalLight, With<KeyDirectionalLight>>,
    hat_anchor_q: Query<(Entity, Option<&Children>), With<LauncherHatAnchor>>,
) {
    if !season.is_changed() && !endless.is_changed() && !stats.is_changed() {
        return;
    }

    let (deck_rgb, rail_rgb, rail_emissive, sky_rgb, pillar_rgb, sun_rgb, sun_lux) =
        match season.season {
            SeasonId::Christmas => (
                Color::srgb(0.36, 0.44, 0.56),
                Color::srgb(0.95, 0.16, 0.22),
                LinearRgba::rgb(2.4, 0.25, 0.35),
                Color::srgb(0.05, 0.10, 0.20),
                Color::srgb(0.18, 0.24, 0.36),
                Color::srgb(0.94, 0.96, 1.0),
                17_000.0,
            ),
            SeasonId::NewYear => (
                Color::srgb(0.19, 0.21, 0.34),
                Color::srgb(1.0, 0.84, 0.24),
                LinearRgba::rgb(3.0, 2.2, 0.32),
                Color::srgb(0.04, 0.05, 0.14),
                Color::srgb(0.16, 0.16, 0.28),
                Color::srgb(1.0, 0.95, 0.82),
                16_500.0,
            ),
            SeasonId::Easter => (
                Color::srgb(0.28, 0.44, 0.34),
                Color::srgb(1.0, 0.72, 0.86),
                LinearRgba::rgb(2.0, 0.95, 1.45),
                Color::srgb(0.10, 0.18, 0.26),
                Color::srgb(0.22, 0.34, 0.28),
                Color::srgb(1.0, 0.98, 0.90),
                18_500.0,
            ),
            SeasonId::Halloween => (
                Color::srgb(0.24, 0.17, 0.33),
                Color::srgb(1.0, 0.44, 0.10),
                LinearRgba::rgb(2.8, 0.95, 0.12),
                Color::srgb(0.07, 0.03, 0.12),
                Color::srgb(0.16, 0.10, 0.22),
                Color::srgb(1.0, 0.84, 0.72),
                14_500.0,
            ),
            SeasonId::KernelDay => (
                Color::srgb(0.22, 0.29, 0.40),
                Color::srgb(1.0, 0.82, 0.18),
                LinearRgba::rgb(2.6, 1.95, 0.28),
                Color::srgb(0.05, 0.09, 0.18),
                Color::srgb(0.16, 0.22, 0.32),
                Color::srgb(1.0, 0.97, 0.88),
                17_500.0,
            ),
            SeasonId::None if endless.active => match endless.biome {
                ArenaBiome::KernelForge => (
                    Color::srgb(0.22, 0.27, 0.38),
                    Color::srgb(0.18, 0.84, 1.0),
                    LinearRgba::rgb(0.45, 2.0, 3.0),
                    Color::srgb(0.05, 0.08, 0.16),
                    Color::srgb(0.14, 0.18, 0.26),
                    Color::srgb(1.0, 0.97, 0.92),
                    16_500.0,
                ),
                ArenaBiome::ArcticGlacier => (
                    Color::srgb(0.28, 0.40, 0.52),
                    Color::srgb(0.48, 0.96, 1.0),
                    LinearRgba::rgb(0.75, 2.4, 3.2),
                    Color::srgb(0.06, 0.13, 0.22),
                    Color::srgb(0.20, 0.30, 0.42),
                    Color::srgb(0.92, 0.97, 1.0),
                    18_500.0,
                ),
                ArenaBiome::NeonWayland => (
                    Color::srgb(0.22, 0.17, 0.36),
                    Color::srgb(0.94, 0.26, 0.98),
                    LinearRgba::rgb(2.6, 0.40, 2.8),
                    Color::srgb(0.06, 0.04, 0.15),
                    Color::srgb(0.16, 0.12, 0.28),
                    Color::srgb(0.96, 0.88, 1.0),
                    15_500.0,
                ),
                ArenaBiome::ContainerDock => (
                    Color::srgb(0.25, 0.28, 0.32),
                    Color::srgb(1.0, 0.64, 0.16),
                    LinearRgba::rgb(2.4, 1.25, 0.20),
                    Color::srgb(0.06, 0.08, 0.11),
                    Color::srgb(0.20, 0.22, 0.26),
                    Color::srgb(1.0, 0.92, 0.82),
                    17_000.0,
                ),
                ArenaBiome::MainframeCitadel => (
                    Color::srgb(0.25, 0.18, 0.25),
                    Color::srgb(1.0, 0.24, 0.36),
                    LinearRgba::rgb(2.8, 0.35, 0.48),
                    Color::srgb(0.08, 0.04, 0.08),
                    Color::srgb(0.20, 0.14, 0.18),
                    Color::srgb(1.0, 0.90, 0.88),
                    16_000.0,
                ),
                ArenaBiome::QuantumBus => (
                    Color::srgb(0.22, 0.34, 0.32),
                    Color::srgb(0.28, 1.0, 0.72),
                    LinearRgba::rgb(0.55, 2.8, 1.85),
                    Color::srgb(0.03, 0.09, 0.10),
                    Color::srgb(0.12, 0.22, 0.22),
                    Color::srgb(0.95, 1.0, 0.90),
                    18_500.0,
                ),
            },
            // 6 Hand-Crafted 3D System Defense Conduit Biomes across Stages 1-15 (plus Stage 0 Warm-Up)!
            SeasonId::None => match stats.level_index {
                // Stages 0-2: Boot Bus — cool slate motherboard conduit & cyan rails!
                0..=2 => (
                    Color::srgb(0.32, 0.40, 0.54),
                    Color::srgb(0.22, 0.92, 1.0),
                    LinearRgba::rgb(0.45, 2.2, 3.2),
                    Color::srgb(0.08, 0.18, 0.34),
                    Color::srgb(0.20, 0.32, 0.48),
                    Color::srgb(1.0, 0.98, 0.92),
                    19_500.0,
                ),
                // Stages 3-4: Cryo Cache — frost-blue coolant conduits!
                3..=4 => (
                    Color::srgb(0.34, 0.44, 0.56),
                    Color::srgb(0.46, 0.96, 1.0),
                    LinearRgba::rgb(0.85, 2.5, 3.4),
                    Color::srgb(0.06, 0.14, 0.24),
                    Color::srgb(0.20, 0.32, 0.44),
                    Color::srgb(0.92, 0.98, 1.0),
                    19_000.0,
                ),
                // Stages 5-6: Optic Spine — obsidian fiber waveguides with neon magenta-cyan!
                5..=6 => (
                    Color::srgb(0.30, 0.24, 0.44),
                    Color::srgb(0.96, 0.32, 0.98),
                    LinearRgba::rgb(2.8, 0.45, 2.9),
                    Color::srgb(0.07, 0.04, 0.16),
                    Color::srgb(0.18, 0.13, 0.30),
                    Color::srgb(0.96, 0.88, 1.0),
                    17_000.0,
                ),
                // Stages 7-8: Container Dock — heavy industrial amber-steel bays!
                7..=8 => (
                    Color::srgb(0.30, 0.31, 0.35),
                    Color::srgb(1.0, 0.62, 0.16),
                    LinearRgba::rgb(2.8, 1.35, 0.22),
                    Color::srgb(0.08, 0.09, 0.12),
                    Color::srgb(0.22, 0.24, 0.28),
                    Color::srgb(1.0, 0.90, 0.78),
                    17_500.0,
                ),
                // Stages 9-10: Kernel Citadel — crimson-gold armored citadel core!
                9..=10 => (
                    Color::srgb(0.34, 0.24, 0.30),
                    Color::srgb(1.0, 0.30, 0.38),
                    LinearRgba::rgb(3.0, 0.45, 0.52),
                    Color::srgb(0.09, 0.04, 0.08),
                    Color::srgb(0.24, 0.16, 0.20),
                    Color::srgb(1.0, 0.92, 0.88),
                    18_000.0,
                ),
                // Stages 11-12: Quantum Bus — emerald-gold superconducting optical bus!
                11..=12 => (
                    Color::srgb(0.26, 0.38, 0.36),
                    Color::srgb(0.28, 1.0, 0.72),
                    LinearRgba::rgb(0.55, 2.8, 1.90),
                    Color::srgb(0.03, 0.10, 0.12),
                    Color::srgb(0.14, 0.24, 0.24),
                    Color::srgb(0.95, 1.0, 0.92),
                    19_500.0,
                ),
                // Stages 13-14: High-Voltage Cryo/Citadel Overdrive!
                13..=14 => (
                    Color::srgb(0.30, 0.34, 0.48),
                    Color::srgb(1.0, 0.78, 0.24),
                    LinearRgba::rgb(3.1, 2.1, 0.36),
                    Color::srgb(0.05, 0.06, 0.18),
                    Color::srgb(0.22, 0.24, 0.36),
                    Color::srgb(1.0, 0.96, 0.86),
                    20_500.0,
                ),
                // Stage 15+: Quantum Core Apex!
                _ => (
                    Color::srgb(0.28, 0.40, 0.38),
                    Color::srgb(1.0, 0.86, 0.28),
                    LinearRgba::rgb(3.2, 2.4, 0.48),
                    Color::srgb(0.04, 0.11, 0.14),
                    Color::srgb(0.16, 0.28, 0.26),
                    Color::srgb(1.0, 0.98, 0.90),
                    21_000.0,
                ),
            },
        };

    let biome = active_arena_biome(endless.active, endless.biome, stats.level_index);
    let desired_deck_tex = match biome {
        ArenaBiome::ArcticGlacier => assets.deck_tex_cryo.clone(),
        ArenaBiome::NeonWayland | ArenaBiome::QuantumBus => assets.deck_tex_optical.clone(),
        _ => assets.deck_tex_default.clone(),
    };
    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.base_color = deck_rgb;
        if mat.base_color_texture.as_ref() != Some(&desired_deck_tex) {
            mat.base_color_texture = Some(desired_deck_tex);
        }
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_rail) {
        mat.base_color = rail_rgb;
        mat.emissive = rail_emissive;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_pillar_body) {
        mat.base_color = pillar_rgb;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_lower_terrain) {
        mat.base_color = pillar_rgb;
        mat.emissive = rail_emissive * 0.08;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_sky_orb) {
        let (orb_col, orb_em) = match season.season {
            SeasonId::Christmas => (Color::srgb(0.84, 0.94, 1.0), LinearRgba::rgb(2.0, 2.8, 4.2)),
            SeasonId::Easter => (Color::srgb(1.0, 0.88, 0.94), LinearRgba::rgb(2.8, 1.9, 2.6)),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.56, 0.16),
                LinearRgba::rgb(3.6, 1.4, 0.25),
            ),
            SeasonId::NewYear | SeasonId::KernelDay => (
                Color::srgb(1.0, 0.90, 0.44),
                LinearRgba::rgb(3.6, 2.6, 0.85),
            ),
            SeasonId::None => (
                sun_rgb,
                rail_emissive * 0.9 + LinearRgba::rgb(0.8, 0.8, 0.8),
            ),
        };
        mat.base_color = orb_col;
        mat.emissive = orb_em;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_ambient_mote) {
        let (mote_col, mote_em) = match season.season {
            SeasonId::Christmas => (Color::srgb(0.94, 0.98, 1.0), LinearRgba::rgb(2.4, 2.8, 3.4)),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.62, 0.22),
                LinearRgba::rgb(3.2, 1.4, 0.25),
            ),
            _ => (rail_rgb, rail_emissive * 1.15),
        };
        mat.base_color = mote_col;
        mat.emissive = mote_em;
    }
    if let Ok(mut light) = key_light_q.single_mut() {
        light.color = sun_rgb;
        light.illuminance = sun_lux;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_crate) {
        let (crate_rgb, crate_emissive) = match season.season {
            SeasonId::Christmas => (
                Color::srgb(0.95, 0.16, 0.22),
                LinearRgba::rgb(2.0, 0.25, 0.30),
            ),
            SeasonId::Easter => (
                Color::srgb(1.0, 0.84, 0.25),
                LinearRgba::rgb(2.2, 1.6, 0.28),
            ),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.46, 0.10),
                LinearRgba::rgb(2.2, 0.80, 0.10),
            ),
            SeasonId::NewYear | SeasonId::KernelDay => (
                Color::srgb(1.0, 0.85, 0.28),
                LinearRgba::rgb(2.2, 1.6, 0.28),
            ),
            SeasonId::None => (
                Color::srgb(0.24, 0.94, 0.72),
                LinearRgba::rgb(0.25, 1.35, 0.95),
            ),
        };
        mat.base_color = crate_rgb;
        mat.emissive = crate_emissive;
    }
    if let Ok((mut cam, mut fog)) = cam_q.single_mut() {
        cam.clear_color = ClearColorConfig::Custom(sky_rgb);
        fog.color = sky_rgb;
    }

    if season.is_changed()
        && let Ok((anchor, children)) = hat_anchor_q.single()
    {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(anchor).with_children(|parent| {
            spawn_seasonal_tux_hat(parent, &assets, Vec3::ZERO, 1.48, season.season);
        });
    }
}

/// Marker for the inner growing fuse-fill disc inside a telegraphed boss AoE hazard zone.
#[derive(Component)]
pub struct BossHazardFillDisc;

/// Attaches and animates clean pulsing crimson danger discs on the deck for telegraphed Boss strikes,
/// with an inner bright fill disc expanding from 15% -> 100% as the fuse expires!
#[allow(clippy::type_complexity)]
pub fn sync_boss_hazard_visuals(
    mut commands: Commands,
    assets: Res<BattleRenderAssets>,
    new_zones: Query<(Entity, &BossHazardZone, &SimPosition), Without<BossHazardVisualAttached>>,
    mut active_zones: Query<
        (&BossHazardZone, &mut Transform),
        (With<BossHazardVisualAttached>, Without<BossHazardFillDisc>),
    >,
    mut fill_q: Query<(&ChildOf, &mut Transform), With<BossHazardFillDisc>>,
    zones_lookup: Query<&BossHazardZone>,
) {
    for (ent, zone, pos) in &new_zones {
        commands
            .entity(ent)
            .insert((
                BossHazardVisualAttached,
                NotShadowCaster,
                Mesh3d(assets.hazard_disc_mesh.clone()),
                MeshMaterial3d(assets.mat_gate_negative.clone()),
                Transform::from_xyz(pos.current.x, 0.05, pos.current.y).with_scale(Vec3::new(
                    zone.radius * 2.0,
                    1.0,
                    zone.radius * 2.0,
                )),
            ))
            .with_children(|parent| {
                parent.spawn((
                    BossHazardFillDisc,
                    NotShadowCaster,
                    Mesh3d(assets.hazard_disc_mesh.clone()),
                    MeshMaterial3d(assets.mat_enemy_visor.clone()),
                    Transform::from_xyz(0.0, 0.025, 0.0).with_scale(Vec3::new(0.15, 1.4, 0.15)),
                ));
            });
    }

    for (zone, mut tf) in &mut active_zones {
        let frac = 1.0 - (zone.fuse_remaining / zone.max_fuse.max(0.1)).clamp(0.0, 1.0);
        let pulse = 1.0 + (frac * std::f32::consts::TAU * 4.0).sin() * 0.04;
        let s = zone.radius * 2.0 * pulse;
        tf.scale = Vec3::new(s, 0.8 + frac * 0.4, s);
    }

    for (parent, mut tf) in &mut fill_q {
        if let Ok(zone) = zones_lookup.get(parent.parent()) {
            let frac = 1.0 - (zone.fuse_remaining / zone.max_fuse.max(0.1)).clamp(0.0, 1.0);
            let inner = 0.15 + 0.85 * frac;
            tf.scale = Vec3::new(inner, 1.4 + frac * 0.8, inner);
        }
    }
}

/// Shows and pulses the translucent 3D energy shield dome around the player squad while Shield is active.
pub fn sync_squad_shield_dome(
    time: Res<Time>,
    garrison: Res<DefenseGarrison>,
    mut dome_q: Query<
        (&mut Visibility, &mut Transform),
        With<super::assets::SquadShieldDomeVisual>,
    >,
) {
    let active = garrison.is_shield_active();
    let elapsed = time.elapsed_secs();
    for (mut vis, mut tf) in &mut dome_q {
        let desired = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != desired {
            *vis = desired;
        }
        if active {
            let r = (garrison.active_count as f32).sqrt() * 0.55 + 0.85;
            let base_s = (r / 1.15).clamp(1.0, 2.35);
            let pulse = 1.0 + (elapsed * 9.0).sin() * 0.035;
            tf.scale = Vec3::new(
                base_s * pulse,
                0.68 * base_s.min(1.65) * pulse,
                base_s * pulse,
            );
        }
    }
}

/// Keeps Cute Tux's 3D Hero Scarf material synced live with the player's equipped cosmetic style!
pub fn sync_tux_scarf_material(
    profile: Res<crate::save::SaveProfile>,
    assets: Res<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !profile.is_changed() {
        return;
    }
    let (base, emissive) = profile.active_scarf.colors();
    if let Some(mut mat) = materials.get_mut(&assets.mat_tux_scarf) {
        mat.base_color = base;
        mat.emissive = emissive;
    }
}
