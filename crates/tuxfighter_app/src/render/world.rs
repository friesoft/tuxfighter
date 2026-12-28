use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::prelude::*;
use tuxfighter_sim::components::{
    BossHazardZone, CaptureRelay, DefenseGarrison, EnemyBase, Gate, GateKind, MatchState,
    MatchStats, SimPosition, Team,
};
use tuxfighter_sim::endless::EndlessRunState;
use tuxfighter_sim::heroes::HeroLoadout;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use super::animations::GltfScenePending;
use super::assets::{
    AmbientMote, BattleRenderAssets, BattleSceneVisual, BossHazardVisualAttached,
    DefenderShieldVisual, GatePaneVisual, GateSignVisual, LaneNeonRail, LauncherHatAnchor,
    LowerTerrainPlane, MonolithHpFillVisual, RelayCoreVisual, RotatingOrnament, ScrollingDecor,
};
use super::gltf_assets::GltfModelLibrary;
use super::models::spawn_seasonal_tux_hat;
use super::units::{gate_banner_spec, get_or_create_gate_sign_material};
use crate::camera::{KeyDirectionalLight, MainBattleCamera};

/// 10 wildly distinct 3D world themes mapped across Campaign Stages 0-15, Endless cycles,
/// and seasonal events so every stage feels like a genuinely different place!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorldTheme {
    SnowyStreet,
    LushForest,
    IndustrialWarehouse,
    HarborTown,
    CyberMetro,
    CryoGlacier,
    VolcanicFoundry,
    ShippingPort,
    SolarCanyon,
    QuantumCitadel,
}

impl WorldTheme {
    pub fn resolve(level_index: usize, endless_active: bool, season: SeasonId) -> Self {
        if endless_active {
            return match level_index % 10 {
                0 => Self::SnowyStreet,
                1 => Self::LushForest,
                2 => Self::IndustrialWarehouse,
                3 => Self::HarborTown,
                4 => Self::CyberMetro,
                5 => Self::CryoGlacier,
                6 => Self::VolcanicFoundry,
                7 => Self::ShippingPort,
                8 => Self::SolarCanyon,
                _ => Self::QuantumCitadel,
            };
        }
        match level_index {
            0..=1 => match season {
                SeasonId::Christmas => Self::SnowyStreet,
                SeasonId::NewYear => Self::CyberMetro,
                _ => Self::LushForest,
            },
            2 => Self::IndustrialWarehouse,
            3 => Self::SnowyStreet,
            4 => Self::HarborTown,
            5 => Self::CyberMetro,
            6 => Self::CryoGlacier,
            7 => Self::VolcanicFoundry,
            8 => Self::ShippingPort,
            9 => Self::SolarCanyon,
            10 => Self::QuantumCitadel,
            11 => Self::LushForest,
            12 => Self::IndustrialWarehouse,
            13 => Self::ShippingPort,
            14 => Self::VolcanicFoundry,
            _ => Self::QuantumCitadel,
        }
    }

    /// Ground-level worlds sit flush on continuous natural/concrete terrain with no elevated gap
    /// or glowing sci-fi edge rails.
    pub fn is_ground_level(self) -> bool {
        matches!(
            self,
            Self::SnowyStreet
                | Self::LushForest
                | Self::IndustrialWarehouse
                | Self::HarborTown
                | Self::ShippingPort
                | Self::SolarCanyon
        )
    }

    fn has_sky_fliers(self, season: SeasonId) -> bool {
        matches!(
            self,
            Self::LushForest
                | Self::SnowyStreet
                | Self::HarborTown
                | Self::SolarCanyon
                | Self::ShippingPort
        ) || matches!(season, SeasonId::Halloween | SeasonId::Easter)
    }
}

/// Tags all swappable borders, overhead arches, near/far props, traffic, and sky fliers.
#[derive(Component)]
pub struct WorldEnvironmentDecor;

/// Ambient cruising cars/forklifts running along side lanes flanking the active combat zone.
#[derive(Component)]
pub struct EnvTraffic {
    pub speed: f32,
    pub z_min: f32,
    pub z_max: f32,
    pub base_x: f32,
    pub base_y: f32,
    pub phase: f32,
}

/// Wing-flapping birds/bats/drones circling overhead in banked curved sky paths.
#[derive(Component)]
pub struct EnvSkyFlier {
    pub center_x: f32,
    pub center_y: f32,
    pub center_z: f32,
    pub radius_x: f32,
    pub radius_z: f32,
    pub speed: f32,
    pub phase: f32,
}

/// Gentle living secondary sway/bob motion layered on top of rigged Blender clip animations.
#[derive(Component)]
pub struct EnvBobSway {
    pub base_y: f32,
    pub bob_amp: f32,
    pub bob_speed: f32,
    pub sway_amp: f32,
    pub sway_speed: f32,
    pub phase: f32,
    pub base_yaw: f32,
}

#[derive(Resource, Default)]
pub struct ActiveWorldEnvironmentState {
    pub horizon_spawned: bool,
    pub key: Option<(WorldTheme, SeasonId, usize)>,
}

type WorldPropSpec = (Handle<bevy::gltf::Gltf>, &'static str, f32, bool);

fn border_spec(theme: WorldTheme, lib: &GltfModelLibrary) -> Handle<bevy::gltf::Gltf> {
    match theme {
        WorldTheme::SnowyStreet | WorldTheme::HarborTown => lib.border_snow_street.clone(),
        WorldTheme::LushForest | WorldTheme::SolarCanyon => lib.border_forest_trail.clone(),
        WorldTheme::IndustrialWarehouse | WorldTheme::ShippingPort => {
            lib.border_warehouse_aisle.clone()
        }
        WorldTheme::CyberMetro
        | WorldTheme::CryoGlacier
        | WorldTheme::VolcanicFoundry
        | WorldTheme::QuantumCitadel => lib.world_highway.clone(),
    }
}

fn arch_spec(
    theme: WorldTheme,
    lib: &GltfModelLibrary,
) -> (Handle<bevy::gltf::Gltf>, &'static str) {
    match theme {
        WorldTheme::SnowyStreet | WorldTheme::HarborTown => (lib.env_street_arch.clone(), "Sway"),
        WorldTheme::LushForest => (lib.env_forest_arch.clone(), "Sway"),
        WorldTheme::IndustrialWarehouse | WorldTheme::ShippingPort => {
            (lib.env_warehouse_crane.clone(), "Idle")
        }
        WorldTheme::CyberMetro
        | WorldTheme::CryoGlacier
        | WorldTheme::VolcanicFoundry
        | WorldTheme::SolarCanyon
        | WorldTheme::QuantumCitadel => (lib.world_gantry.clone(), ""),
    }
}

/// Returns 3 distinct near-layer animated models `(gltf, clip, scale_mult, gentle_sway)` per world
/// with seasonal hero props injected when Christmas, Halloween, or Easter is active.
fn theme_near_props(
    theme: WorldTheme,
    season: SeasonId,
    lib: &GltfModelLibrary,
) -> [WorldPropSpec; 3] {
    let base: [WorldPropSpec; 3] = match theme {
        WorldTheme::SnowyStreet => [
            (lib.env_snow_house.clone(), "Idle", 1.05, false),
            (lib.env_snow_pine.clone(), "Sway", 1.15, true),
            (lib.env_town_house.clone(), "Idle", 0.95, false),
        ],
        WorldTheme::LushForest => [
            (lib.env_forest_tree.clone(), "Sway", 1.25, true),
            (lib.env_easter_windmill.clone(), "Idle", 0.92, false),
            (lib.env_forest_tree.clone(), "Sway", 1.00, true),
        ],
        WorldTheme::IndustrialWarehouse => [
            (lib.env_warehouse_rack.clone(), "Idle", 1.12, false),
            (lib.env_port_crane.clone(), "Idle", 0.88, false),
            (lib.env_warehouse_rack.clone(), "Idle", 0.96, false),
        ],
        WorldTheme::HarborTown => [
            (lib.env_town_house.clone(), "Idle", 1.08, false),
            (lib.env_port_crane.clone(), "Idle", 0.92, false),
            (lib.env_forest_tree.clone(), "Sway", 1.02, true),
        ],
        WorldTheme::CyberMetro => [
            (lib.vista_valley.clone(), "", 1.05, false),
            (lib.env_desert_turbine.clone(), "Idle", 0.95, false),
            (lib.vista_foundry.clone(), "", 0.95, false),
        ],
        WorldTheme::CryoGlacier => [
            (lib.env_snow_pine.clone(), "Sway", 1.20, true),
            (lib.vista_cloud.clone(), "", 1.02, false),
            (lib.env_snow_house.clone(), "Idle", 0.96, false),
        ],
        WorldTheme::VolcanicFoundry => [
            (lib.vista_foundry.clone(), "", 1.12, false),
            (lib.env_desert_turbine.clone(), "Idle", 1.04, false),
            (lib.env_port_crane.clone(), "Idle", 0.92, false),
        ],
        WorldTheme::ShippingPort => [
            (lib.env_port_crane.clone(), "Idle", 1.12, false),
            (lib.env_warehouse_rack.clone(), "Idle", 1.00, false),
            (lib.vista_abyss.clone(), "", 1.00, false),
        ],
        WorldTheme::SolarCanyon => [
            (lib.env_desert_turbine.clone(), "Idle", 1.22, false),
            (lib.env_easter_windmill.clone(), "Idle", 0.94, false),
            (lib.vista_valley.clone(), "", 0.96, false),
        ],
        WorldTheme::QuantumCitadel => [
            (lib.vista_quantum.clone(), "", 1.10, false),
            (lib.vista_citadel.clone(), "", 1.05, false),
            (lib.env_desert_turbine.clone(), "Idle", 0.92, false),
        ],
    };

    match season {
        SeasonId::Christmas => [
            (lib.env_snow_house.clone(), "Idle", 1.08, false),
            (lib.env_snow_pine.clone(), "Sway", 1.22, true),
            base[2].clone(),
        ],
        SeasonId::Halloween => [
            (lib.env_halloween_decor.clone(), "Idle", 1.12, true),
            base[0].clone(),
            (lib.env_forest_tree.clone(), "Sway", 1.08, true),
        ],
        SeasonId::Easter => [
            (lib.env_easter_windmill.clone(), "Idle", 1.10, false),
            (lib.env_forest_tree.clone(), "Sway", 1.10, true),
            base[0].clone(),
        ],
        SeasonId::NewYear | SeasonId::KernelDay | SeasonId::None => base,
    }
}

fn theme_far_props(
    theme: WorldTheme,
    season: SeasonId,
    lib: &GltfModelLibrary,
) -> [WorldPropSpec; 2] {
    let base = match theme {
        WorldTheme::SnowyStreet => [
            (lib.env_snow_pine.clone(), "Sway", 1.9, true),
            (lib.env_snow_house.clone(), "Idle", 1.65, false),
        ],
        WorldTheme::LushForest => [
            (lib.env_forest_tree.clone(), "Sway", 2.0, true),
            (lib.env_easter_windmill.clone(), "Idle", 1.7, false),
        ],
        WorldTheme::IndustrialWarehouse | WorldTheme::ShippingPort => [
            (lib.env_port_crane.clone(), "Idle", 1.85, false),
            (lib.vista_abyss.clone(), "", 1.75, false),
        ],
        WorldTheme::HarborTown => [
            (lib.env_town_house.clone(), "Idle", 1.65, false),
            (lib.env_port_crane.clone(), "Idle", 1.75, false),
        ],
        WorldTheme::CyberMetro => [
            (lib.vista_valley.clone(), "", 1.85, false),
            (lib.vista_foundry.clone(), "", 1.75, false),
        ],
        WorldTheme::CryoGlacier => [
            (lib.vista_cloud.clone(), "", 1.85, false),
            (lib.env_snow_pine.clone(), "Sway", 1.9, true),
        ],
        WorldTheme::VolcanicFoundry => [
            (lib.vista_foundry.clone(), "", 1.95, false),
            (lib.vista_citadel.clone(), "", 1.75, false),
        ],
        WorldTheme::SolarCanyon => [
            (lib.env_desert_turbine.clone(), "Idle", 2.0, false),
            (lib.vista_valley.clone(), "", 1.8, false),
        ],
        WorldTheme::QuantumCitadel => [
            (lib.vista_quantum.clone(), "", 1.9, false),
            (lib.vista_citadel.clone(), "", 1.85, false),
        ],
    };
    match season {
        SeasonId::Christmas => [
            (lib.env_snow_pine.clone(), "Sway", 2.0, true),
            (lib.env_snow_house.clone(), "Idle", 1.7, false),
        ],
        SeasonId::Halloween => [
            (lib.env_halloween_decor.clone(), "Idle", 1.75, true),
            base[0].clone(),
        ],
        SeasonId::Easter => [
            (lib.env_easter_windmill.clone(), "Idle", 1.8, false),
            base[0].clone(),
        ],
        SeasonId::NewYear | SeasonId::KernelDay | SeasonId::None => base,
    }
}

/// Spawns distant horizon ridge once and dynamically rebuilds the entire themed 3D world
/// (borders, animated overhead arches, near & far landmarks, cruising traffic, and sky fliers)
/// whenever the active stage world theme or seasonal event changes.
#[allow(clippy::too_many_arguments)]
pub fn sync_biome_vista_scenery(
    mut commands: Commands,
    config: Res<tuxfighter_sim::components::SimConfig>,
    endless: Res<EndlessRunState>,
    stats: Res<MatchStats>,
    season: Res<ActiveSeason>,
    gltf_lib: Res<GltfModelLibrary>,
    mut env_state: Local<ActiveWorldEnvironmentState>,
    old_env_q: Query<Entity, With<WorldEnvironmentDecor>>,
) {
    if !env_state.horizon_spawned {
        env_state.horizon_spawned = true;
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

    let theme = WorldTheme::resolve(stats.level_index, endless.active, season.season);
    let stage_variant = stats.level_index % 3;
    let target_key = (theme, season.season, stage_variant);
    if env_state.key == Some(target_key) {
        return;
    }
    env_state.key = Some(target_key);

    for ent in &old_env_q {
        commands.entity(ent).despawn();
    }

    let width_scale = (config.lane_half_width * 2.0 + 0.6) / 14.4;
    let ground_level = theme.is_ground_level();
    let near_y = if ground_level { -0.35 } else { -1.4 };
    let far_y = if ground_level { -0.35 } else { -5.6 };

    const IS_PURE_WEBGL2: bool = cfg!(all(
        target_arch = "wasm32",
        feature = "webgl2",
        not(feature = "webgpu")
    ));

    // 1. Modular scrolling side border segments framing the unobstructed combat lane.
    let border_gltf = border_spec(theme, &gltf_lib);
    let (border_count, border_start, border_step) = if IS_PURE_WEBGL2 {
        (8_usize, -52.0_f32, 10.5_f32)
    } else {
        (11_usize, -58.0_f32, 8.0_f32)
    };
    for i in 0..border_count {
        let z = border_start + (i as f32) * border_step;
        commands.spawn((
            BattleSceneVisual,
            WorldEnvironmentDecor,
            ScrollingDecor {
                speed: 7.2,
                z_min: -58.0,
                z_max: 30.0,
            },
            GltfScenePending {
                gltf: border_gltf.clone(),
                scale: Vec3::new(width_scale, 1.0, 1.0),
                offset: Vec3::ZERO,
                initial_clip: "",
                initial_speed: 1.0,
            },
            Transform::from_xyz(0.0, 0.0, z),
            Visibility::default(),
        ));
    }

    // 2. Scrolling animated overhead arches with center clearance y >= 6.5.
    let (arch_gltf, arch_clip) = arch_spec(theme, &gltf_lib);
    let arch_zs: &[f32] = if IS_PURE_WEBGL2 {
        &[-46.0, -22.0, 2.0]
    } else {
        &[-50.0, -30.0, -10.0, 10.0]
    };
    let effective_arch_clip = if IS_PURE_WEBGL2 { "" } else { arch_clip };
    for &z in arch_zs {
        commands.spawn((
            BattleSceneVisual,
            WorldEnvironmentDecor,
            ScrollingDecor {
                speed: 7.2,
                z_min: -54.0,
                z_max: 26.0,
            },
            GltfScenePending {
                gltf: arch_gltf.clone(),
                scale: Vec3::new(width_scale, 1.0, 1.0),
                offset: Vec3::ZERO,
                initial_clip: effective_arch_clip,
                initial_speed: 0.9,
            },
            Transform::from_xyz(0.0, 0.0, z),
            Visibility::default(),
        ));
    }

    // 3. Near scenery layer cycling distinct landmarks + seasonal heroes.
    let near_palette = theme_near_props(theme, season.season, &gltf_lib);
    let near_count = if IS_PURE_WEBGL2 { 4_usize } else { 6_usize };
    let near_step = if IS_PURE_WEBGL2 { 14.5_f32 } else { 9.8_f32 };
    for i in 0..near_count {
        let z = -34.0 + (i as f32) * near_step;
        for (side_idx, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let pick = (i + side_idx + stage_variant) % near_palette.len();
            let (ref gltf, clip, scale_mult, gentle_sway) = near_palette[pick];
            let effective_clip = if IS_PURE_WEBGL2 { "" } else { clip };
            let vx = side * (config.lane_half_width + 7.5 + ((i + side_idx) % 2) as f32 * 2.5);
            let scale = (0.88 + ((i * 7 + side_idx * 3) % 4) as f32 * 0.11) * scale_mult;
            let yaw = if side > 0.0 {
                -std::f32::consts::FRAC_PI_2 + (i as f32) * 0.24
            } else {
                std::f32::consts::FRAC_PI_2 - (i as f32) * 0.24
            };
            let phase = (i as f32) * 1.17 + (side_idx as f32) * 2.1;
            let mut entity = commands.spawn((
                BattleSceneVisual,
                WorldEnvironmentDecor,
                ScrollingDecor {
                    speed: 6.2,
                    z_min: -36.0,
                    z_max: 24.0,
                },
                GltfScenePending {
                    gltf: gltf.clone(),
                    scale: Vec3::splat(scale),
                    offset: Vec3::ZERO,
                    initial_clip: effective_clip,
                    initial_speed: 0.85 + ((i + side_idx) % 3) as f32 * 0.14,
                },
                Transform::from_xyz(vx, near_y, z).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ));
            if gentle_sway {
                entity.insert(EnvBobSway {
                    base_y: near_y,
                    bob_amp: 0.0,
                    bob_speed: 0.0,
                    sway_amp: 0.035,
                    sway_speed: 1.45 + (i % 3) as f32 * 0.22,
                    phase,
                    base_yaw: yaw,
                });
            }
        }
    }

    // 4. Far parallax backdrop layer (skipped on pure WebGL2 where narrow mobile viewports clip it).
    if !IS_PURE_WEBGL2 {
        let far_palette = theme_far_props(theme, season.season, &gltf_lib);
        for i in 0..4_usize {
            let z = -38.0 + (i as f32) * 15.0;
            for (side_idx, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
                let pick = (i + side_idx) % far_palette.len();
                let (ref gltf, clip, scale_mult, gentle_sway) = far_palette[pick];
                let vx = side * (config.lane_half_width + 17.8 + (i % 2) as f32 * 6.0);
                let scale = (0.95 + ((i * 5 + side_idx * 2) % 3) as f32 * 0.12) * scale_mult;
                let yaw = if side > 0.0 { -0.9 } else { 0.9 } + (i as f32) * 0.35;
                let phase = (i as f32) * 0.9 + (side_idx as f32) * 1.7;
                let mut entity = commands.spawn((
                    BattleSceneVisual,
                    WorldEnvironmentDecor,
                    ScrollingDecor {
                        speed: 3.2,
                        z_min: -42.0,
                        z_max: 24.0,
                    },
                    GltfScenePending {
                        gltf: gltf.clone(),
                        scale: Vec3::splat(scale),
                        offset: Vec3::ZERO,
                        initial_clip: clip,
                        initial_speed: 0.72 + (i % 2) as f32 * 0.18,
                    },
                    Transform::from_xyz(vx, far_y, z).with_rotation(Quat::from_rotation_y(yaw)),
                    Visibility::default(),
                ));
                if gentle_sway {
                    entity.insert(EnvBobSway {
                        base_y: far_y,
                        bob_amp: 0.0,
                        bob_speed: 0.0,
                        sway_amp: 0.025,
                        sway_speed: 1.15,
                        phase,
                        base_yaw: yaw,
                    });
                }
            }
        }
    }

    // 5. Cruising animated side traffic (forklifts on concrete warehouse/port aprons only;
    // SnowyStreet and HarborTown keep cars off the snowdrifts and coastal sidelines).
    let traffic_spec = match theme {
        WorldTheme::IndustrialWarehouse | WorldTheme::ShippingPort => {
            Some((gltf_lib.env_forklift.clone(), 4_usize, 0.96_f32))
        }
        _ => None,
    };
    if let Some((vehicle_gltf, count, v_scale)) = traffic_spec {
        let road_y = -0.35_f32;
        for i in 0..count {
            let side = if i % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
            let lane_x = side * (config.lane_half_width + 4.35);
            let oncoming = side < 0.0;
            let speed = if oncoming {
                12.5 + (i % 3) as f32 * 2.2
            } else {
                -(7.8 + (i % 2) as f32 * 1.9)
            };
            let z_span = 76.0_f32;
            let z = -48.0 + ((i as f32) / (count as f32)) * z_span;
            // env_city_car and env_forklift face Blender -Y -> Bevy +Z.
            let yaw = if speed >= 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            commands.spawn((
                BattleSceneVisual,
                WorldEnvironmentDecor,
                EnvTraffic {
                    speed,
                    z_min: -48.0,
                    z_max: 28.0,
                    base_x: lane_x,
                    base_y: road_y,
                    phase: (i as f32) * 1.63,
                },
                GltfScenePending {
                    gltf: vehicle_gltf.clone(),
                    scale: Vec3::splat(v_scale),
                    offset: Vec3::ZERO,
                    initial_clip: "Drive",
                    initial_speed: if oncoming { 1.35 } else { 0.95 },
                },
                Transform::from_xyz(lane_x, road_y, z).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ));
        }
    }

    // 6. Wing-flapping ambient sky fliers cruising high overhead along banked curved orbits.
    if theme.has_sky_fliers(season.season) {
        for i in 0..5_usize {
            let fi = i as f32;
            let center_x = -8.0 + fi * 4.0;
            let center_y = 8.0 + ((fi * 2.1).sin().abs()) * 4.6;
            let center_z = -18.0 - ((fi * 1.7).cos().abs()) * 18.0;
            commands.spawn((
                BattleSceneVisual,
                WorldEnvironmentDecor,
                NotShadowCaster,
                EnvSkyFlier {
                    center_x,
                    center_y,
                    center_z,
                    radius_x: 7.5 + (i % 3) as f32 * 2.6,
                    radius_z: 6.0 + (i % 2) as f32 * 3.5,
                    speed: 0.42 + (i % 3) as f32 * 0.14,
                    phase: fi * 1.28,
                },
                GltfScenePending {
                    gltf: gltf_lib.env_sky_flier.clone(),
                    scale: Vec3::splat(0.75 + (i % 3) as f32 * 0.18),
                    offset: Vec3::ZERO,
                    initial_clip: "Fly",
                    initial_speed: 1.1 + (i % 2) as f32 * 0.25,
                },
                Transform::from_xyz(center_x, center_y, center_z),
                Visibility::default(),
            ));
        }
    }
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct WorldAnimQueries<'w, 's> {
    pub decor_q: Query<
        'w,
        's,
        (
            &'static ScrollingDecor,
            Option<&'static EnvBobSway>,
            &'static mut Transform,
        ),
        (
            Without<AmbientMote>,
            Without<EnvTraffic>,
            Without<EnvSkyFlier>,
        ),
    >,
    pub motes_q: Query<
        'w,
        's,
        (&'static AmbientMote, &'static mut Transform),
        (
            Without<ScrollingDecor>,
            Without<EnvTraffic>,
            Without<EnvSkyFlier>,
        ),
    >,
    pub traffic_q: Query<
        'w,
        's,
        (&'static EnvTraffic, &'static mut Transform),
        (
            Without<ScrollingDecor>,
            Without<AmbientMote>,
            Without<EnvSkyFlier>,
        ),
    >,
    pub fliers_q: Query<
        'w,
        's,
        (&'static mut EnvSkyFlier, &'static mut Transform),
        (
            Without<ScrollingDecor>,
            Without<AmbientMote>,
            Without<EnvTraffic>,
        ),
    >,
}

/// Continuously scrolls the stage deck UVs, lower terrain parallax, flanking landmarks,
/// ambient motes, cruising traffic, soaring sky fliers, and gentle living secondary sway.
pub fn animate_scrolling_world(
    time: Res<Time>,
    state: Res<State<MatchState>>,
    showcase: Res<tuxfighter_sim::components::ShowcasePause>,
    mut assets: ResMut<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut q: WorldAnimQueries,
) {
    if showcase.active {
        return;
    }
    let speed_mult = match *state.get() {
        MatchState::Playing => 1.0,
        MatchState::Title => 0.35,
        _ => return,
    };
    let dt = time.delta_secs() * speed_mult;
    let elapsed = time.elapsed_secs();

    // Scroll stage floor texture smoothly toward the player (+Z / -V in texture space).
    assets.deck_scroll_v = (assets.deck_scroll_v + dt * 0.56).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, -assets.deck_scroll_v))
            * Affine2::from_scale(Vec2::new(1.0, 5.76));
    }

    // Slower parallax scroll on the vast surrounding world terrain plane.
    let t_scale = assets.terrain_uv_scale;
    assets.terrain_scroll_v =
        (assets.terrain_scroll_v + dt * 0.16 * (t_scale / 6.0)).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_lower_terrain) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, -assets.terrain_scroll_v))
            * Affine2::from_scale(Vec2::new(t_scale, t_scale));
    }

    // Stream cyan -O3 SpeedPad arrow chevrons briskly forward (-Z / +V in texture space).
    assets.speed_scroll_v = (assets.speed_scroll_v + dt * 1.35).rem_euclid(1.0);
    if let Some(mut mat) = materials.get_mut(&assets.mat_speed_pad) {
        mat.uv_transform = Affine2::from_translation(Vec2::new(0.0, assets.speed_scroll_v));
    }

    // Scroll borders, arches & both depth layers of world landmarks with optional living sway.
    for (decor, sway_opt, mut tf) in &mut q.decor_q {
        tf.translation.z += decor.speed * dt;
        if tf.translation.z > decor.z_max {
            let span = decor.z_max - decor.z_min;
            tf.translation.z -= span;
        }
        if let Some(sway) = sway_opt {
            let wave = (elapsed * sway.sway_speed + sway.phase).sin();
            if sway.bob_amp > 0.0 {
                tf.translation.y =
                    sway.base_y + (elapsed * sway.bob_speed + sway.phase).sin() * sway.bob_amp;
            }
            tf.rotation =
                Quat::from_rotation_y(sway.base_yaw) * Quat::from_rotation_z(wave * sway.sway_amp);
        }
    }

    // Drive cruising cars/forklifts along flanking side lanes with slight suspension bounce.
    for (veh, mut tf) in &mut q.traffic_q {
        tf.translation.z += veh.speed * dt;
        let span = veh.z_max - veh.z_min;
        if tf.translation.z > veh.z_max {
            tf.translation.z -= span;
        } else if tf.translation.z < veh.z_min {
            tf.translation.z += span;
        }
        tf.translation.x = veh.base_x;
        let bounce = ((elapsed * 14.0 + veh.phase).sin().abs()) * 0.025;
        tf.translation.y = veh.base_y + bounce;
    }

    // Drive soaring wing-flapping sky fliers in smooth banked elliptical orbits overhead.
    for (mut flier, mut tf) in &mut q.fliers_q {
        flier.phase = (flier.phase + dt * flier.speed).rem_euclid(std::f32::consts::TAU);
        let ang = flier.phase;
        let nx = flier.center_x + ang.cos() * flier.radius_x;
        let nz = flier.center_z + ang.sin() * flier.radius_z;
        let ny = flier.center_y + (ang * 2.0).sin() * 0.75;
        let vx = -ang.sin() * flier.radius_x;
        let vz = ang.cos() * flier.radius_z;
        let yaw = vx.atan2(vz);
        let bank = ang.cos() * 0.28;
        tf.translation = Vec3::new(nx, ny, nz);
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank);
    }

    // Drift & bob ambient floating biome motes (snow, embers, spores, fireflies, stardust).
    for (mote, mut tf) in &mut q.motes_q {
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

#[derive(SystemParam)]
pub struct ArenaThemeQueries<'w, 's> {
    pub cam_q:
        Query<'w, 's, (&'static mut Camera, &'static mut DistanceFog), With<MainBattleCamera>>,
    pub key_light_q: Query<'w, 's, &'static mut DirectionalLight, With<KeyDirectionalLight>>,
    pub hat_anchor_q: Query<'w, 's, (Entity, Option<&'static Children>), With<LauncherHatAnchor>>,
    pub terrain_plane_q: Query<'w, 's, &'static mut Transform, With<LowerTerrainPlane>>,
    pub neon_rails_q: Query<'w, 's, &'static mut Visibility, With<LaneNeonRail>>,
}

fn lerp_srgb(a: Color, b: Color, t: f32) -> Color {
    let ca = a.to_srgba();
    let cb = b.to_srgba();
    Color::srgb(
        ca.red + (cb.red - ca.red) * t,
        ca.green + (cb.green - ca.green) * t,
        ca.blue + (cb.blue - ca.blue) * t,
    )
}

/// Dynamically updates deck & terrain textures, material response, ground elevation, neon rails,
/// sky/fog atmosphere, directional sunlight, ambient motes, crates, and seasonal Tux hat across
/// all 10 wildly distinct `WorldTheme` environments and seasonal events.
#[allow(clippy::too_many_arguments)]
pub fn sync_arena_theme(
    mut commands: Commands,
    season: Res<ActiveSeason>,
    endless: Res<EndlessRunState>,
    stats: Res<MatchStats>,
    mut assets: ResMut<BattleRenderAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_applied: Local<Option<(WorldTheme, SeasonId, bool)>>,
    mut q: ArenaThemeQueries,
) {
    let theme = WorldTheme::resolve(stats.level_index, endless.active, season.season);
    let key = (theme, season.season, endless.active);
    if !season.is_changed()
        && !endless.is_changed()
        && !stats.is_changed()
        && *last_applied == Some(key)
    {
        return;
    }
    *last_applied = Some(key);

    // (deck_tint, rail_rgb, rail_emissive, sky_rgb, terrain_tint, sun_rgb, sun_lux)
    let (
        mut deck_rgb,
        mut rail_rgb,
        mut rail_emissive,
        mut sky_rgb,
        mut terrain_rgb,
        mut sun_rgb,
        mut sun_lux,
    ) = match theme {
        WorldTheme::SnowyStreet => (
            Color::srgb(0.72, 0.78, 0.86),
            Color::srgb(0.96, 0.24, 0.28),
            LinearRgba::rgb(1.2, 0.22, 0.28),
            Color::srgb(0.42, 0.54, 0.70),
            Color::srgb(0.68, 0.76, 0.85),
            Color::srgb(0.96, 0.97, 1.0),
            7_800.0_f32,
        ),
        WorldTheme::LushForest => (
            Color::srgb(0.66, 0.70, 0.62),
            Color::srgb(0.32, 0.94, 0.56),
            LinearRgba::rgb(0.35, 1.25, 0.60),
            Color::srgb(0.34, 0.54, 0.70),
            Color::srgb(0.28, 0.48, 0.25),
            Color::srgb(1.0, 0.97, 0.88),
            9_000.0,
        ),
        WorldTheme::IndustrialWarehouse => (
            Color::srgb(0.62, 0.63, 0.62),
            Color::srgb(1.0, 0.72, 0.16),
            LinearRgba::rgb(1.5, 0.95, 0.16),
            Color::srgb(0.20, 0.22, 0.26),
            Color::srgb(0.34, 0.35, 0.37),
            Color::srgb(1.0, 0.93, 0.80),
            8_000.0,
        ),
        WorldTheme::HarborTown => (
            Color::srgb(0.68, 0.66, 0.62),
            Color::srgb(0.26, 0.86, 0.98),
            LinearRgba::rgb(0.30, 1.2, 1.6),
            Color::srgb(0.36, 0.52, 0.68),
            Color::srgb(0.36, 0.45, 0.36),
            Color::srgb(1.0, 0.95, 0.86),
            8_600.0,
        ),
        WorldTheme::CyberMetro => (
            Color::srgb(0.26, 0.22, 0.38),
            Color::srgb(0.96, 0.32, 0.98),
            LinearRgba::rgb(1.6, 0.28, 1.7),
            Color::srgb(0.06, 0.04, 0.14),
            Color::srgb(0.16, 0.12, 0.26),
            Color::srgb(0.96, 0.88, 1.0),
            7_200.0,
        ),
        WorldTheme::CryoGlacier => (
            Color::srgb(0.34, 0.46, 0.60),
            Color::srgb(0.46, 0.96, 1.0),
            LinearRgba::rgb(0.50, 1.5, 2.0),
            Color::srgb(0.10, 0.20, 0.32),
            Color::srgb(0.22, 0.34, 0.46),
            Color::srgb(0.92, 0.98, 1.0),
            7_800.0,
        ),
        WorldTheme::VolcanicFoundry => (
            Color::srgb(0.34, 0.22, 0.22),
            Color::srgb(1.0, 0.44, 0.12),
            LinearRgba::rgb(1.9, 0.60, 0.15),
            Color::srgb(0.14, 0.05, 0.04),
            Color::srgb(0.24, 0.12, 0.10),
            Color::srgb(1.0, 0.82, 0.68),
            7_800.0,
        ),
        WorldTheme::ShippingPort => (
            Color::srgb(0.48, 0.52, 0.58),
            Color::srgb(1.0, 0.62, 0.16),
            LinearRgba::rgb(1.6, 0.85, 0.16),
            Color::srgb(0.26, 0.34, 0.44),
            Color::srgb(0.18, 0.26, 0.36),
            Color::srgb(1.0, 0.92, 0.82),
            8_200.0,
        ),
        WorldTheme::SolarCanyon => (
            Color::srgb(0.70, 0.55, 0.40),
            Color::srgb(1.0, 0.82, 0.24),
            LinearRgba::rgb(1.6, 1.15, 0.24),
            Color::srgb(0.56, 0.42, 0.30),
            Color::srgb(0.58, 0.40, 0.24),
            Color::srgb(1.0, 0.92, 0.76),
            9_400.0,
        ),
        WorldTheme::QuantumCitadel => (
            Color::srgb(0.24, 0.34, 0.32),
            Color::srgb(0.28, 1.0, 0.72),
            LinearRgba::rgb(0.35, 1.65, 1.15),
            Color::srgb(0.04, 0.10, 0.12),
            Color::srgb(0.12, 0.22, 0.20),
            Color::srgb(0.95, 1.0, 0.92),
            8_000.0,
        ),
    };

    // Blend seasonal atmosphere cleanly while preserving each stage's distinct architecture & layout.
    match season.season {
        SeasonId::Christmas => {
            deck_rgb = lerp_srgb(deck_rgb, Color::srgb(0.72, 0.78, 0.86), 0.55);
            terrain_rgb = lerp_srgb(terrain_rgb, Color::srgb(0.68, 0.75, 0.84), 0.65);
            sky_rgb = lerp_srgb(sky_rgb, Color::srgb(0.14, 0.22, 0.38), 0.50);
            rail_rgb = Color::srgb(0.95, 0.18, 0.24);
            rail_emissive = LinearRgba::rgb(1.4, 0.20, 0.26);
            sun_rgb = lerp_srgb(sun_rgb, Color::srgb(0.92, 0.96, 1.0), 0.45);
        }
        SeasonId::Halloween => {
            deck_rgb = lerp_srgb(deck_rgb, Color::srgb(0.30, 0.20, 0.36), 0.45);
            terrain_rgb = lerp_srgb(terrain_rgb, Color::srgb(0.20, 0.14, 0.26), 0.50);
            sky_rgb = lerp_srgb(sky_rgb, Color::srgb(0.10, 0.04, 0.16), 0.65);
            rail_rgb = Color::srgb(1.0, 0.46, 0.10);
            rail_emissive = LinearRgba::rgb(1.6, 0.58, 0.10);
            sun_rgb = lerp_srgb(sun_rgb, Color::srgb(1.0, 0.78, 0.58), 0.55);
            sun_lux *= 0.80;
        }
        SeasonId::Easter => {
            deck_rgb = lerp_srgb(deck_rgb, Color::srgb(0.72, 0.78, 0.70), 0.35);
            terrain_rgb = lerp_srgb(terrain_rgb, Color::srgb(0.42, 0.62, 0.38), 0.45);
            sky_rgb = lerp_srgb(sky_rgb, Color::srgb(0.44, 0.62, 0.78), 0.45);
            rail_rgb = Color::srgb(1.0, 0.72, 0.86);
            rail_emissive = LinearRgba::rgb(1.25, 0.60, 0.92);
            sun_rgb = Color::srgb(1.0, 0.98, 0.90);
            sun_lux = sun_lux.max(8_800.0);
        }
        SeasonId::NewYear => {
            sky_rgb = lerp_srgb(sky_rgb, Color::srgb(0.05, 0.06, 0.16), 0.55);
            rail_rgb = Color::srgb(1.0, 0.84, 0.24);
            rail_emissive = LinearRgba::rgb(1.8, 1.32, 0.22);
        }
        SeasonId::KernelDay => {
            rail_rgb = Color::srgb(1.0, 0.82, 0.18);
            rail_emissive = LinearRgba::rgb(1.6, 1.2, 0.20);
            sun_rgb = lerp_srgb(sun_rgb, Color::srgb(1.0, 0.96, 0.84), 0.40);
        }
        SeasonId::None => {}
    }

    let ground_level = theme.is_ground_level();
    let desired_deck_tex = if season.season == SeasonId::Christmas
        && (ground_level || matches!(theme, WorldTheme::CryoGlacier))
        && theme != WorldTheme::IndustrialWarehouse
    {
        assets.deck_tex_snow_street.clone()
    } else {
        match theme {
            WorldTheme::SnowyStreet => assets.deck_tex_snow_street.clone(),
            WorldTheme::LushForest => assets.deck_tex_forest.clone(),
            WorldTheme::IndustrialWarehouse | WorldTheme::ShippingPort => {
                assets.deck_tex_warehouse.clone()
            }
            WorldTheme::HarborTown => assets.deck_tex_cobble.clone(),
            WorldTheme::CryoGlacier => assets.deck_tex_cryo.clone(),
            WorldTheme::CyberMetro | WorldTheme::QuantumCitadel => assets.deck_tex_optical.clone(),
            WorldTheme::VolcanicFoundry | WorldTheme::SolarCanyon => {
                assets.deck_tex_default.clone()
            }
        }
    };
    let use_natural_terrain = ground_level || season.season == SeasonId::Christmas;
    let desired_terrain_tex = if use_natural_terrain {
        assets.terrain_tex_natural.clone()
    } else {
        assets.terrain_tex_cyber.clone()
    };

    let use_plain_deck_surface =
        ground_level || (season.season == SeasonId::Christmas && theme == WorldTheme::CryoGlacier);
    if let Some(mut mat) = materials.get_mut(&assets.mat_deck) {
        mat.base_color = deck_rgb;
        if mat.base_color_texture.as_ref() != Some(&desired_deck_tex) {
            mat.base_color_texture = Some(desired_deck_tex);
        }
        if use_plain_deck_surface {
            mat.normal_map_texture = None;
            mat.metallic_roughness_texture = None;
            mat.metallic = 0.04;
            mat.perceptual_roughness = 0.90;
        } else {
            mat.normal_map_texture = Some(assets.deck_normal_cyber.clone());
            mat.metallic_roughness_texture = Some(assets.deck_mr_cyber.clone());
            mat.metallic = 1.0;
            mat.perceptual_roughness = 1.0;
        }
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_rail) {
        mat.base_color = rail_rgb;
        mat.emissive = rail_emissive;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_pillar_body) {
        mat.base_color = terrain_rgb;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_lower_terrain) {
        mat.base_color = terrain_rgb;
        if mat.base_color_texture.as_ref() != Some(&desired_terrain_tex) {
            mat.base_color_texture = Some(desired_terrain_tex);
        }
        if use_natural_terrain {
            mat.normal_map_texture = Some(assets.terrain_normal_natural.clone());
            mat.emissive = LinearRgba::BLACK;
            mat.metallic = 0.02;
            mat.perceptual_roughness = 0.92;
            mat.reflectance = 0.22;
            assets.terrain_uv_scale = 2.0;
        } else {
            mat.normal_map_texture = Some(assets.terrain_normal_cyber.clone());
            mat.emissive = rail_emissive * 0.08;
            mat.metallic = 0.32;
            mat.perceptual_roughness = 0.62;
            mat.reflectance = 0.24;
            assets.terrain_uv_scale = 6.0;
        }
    }

    let target_terrain_y = if ground_level { -0.36 } else { -7.8 };
    for mut tf in &mut q.terrain_plane_q {
        tf.translation.y = target_terrain_y;
    }
    let rail_vis = if ground_level {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    for mut vis in &mut q.neon_rails_q {
        if *vis != rail_vis {
            *vis = rail_vis;
        }
    }

    if let Some(mut mat) = materials.get_mut(&assets.mat_sky_orb) {
        let (orb_col, orb_em) = match season.season {
            SeasonId::Christmas => (Color::srgb(0.84, 0.94, 1.0), LinearRgba::rgb(1.0, 1.4, 2.0)),
            SeasonId::Easter => (
                Color::srgb(1.0, 0.88, 0.94),
                LinearRgba::rgb(1.4, 0.95, 1.3),
            ),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.56, 0.16),
                LinearRgba::rgb(1.8, 0.72, 0.14),
            ),
            SeasonId::NewYear | SeasonId::KernelDay => (
                Color::srgb(1.0, 0.90, 0.44),
                LinearRgba::rgb(1.8, 1.3, 0.42),
            ),
            SeasonId::None => (
                sun_rgb,
                rail_emissive * 0.75 + LinearRgba::rgb(0.45, 0.45, 0.45),
            ),
        };
        mat.base_color = orb_col;
        mat.emissive = orb_em;
    }
    if let Some(mut mat) = materials.get_mut(&assets.mat_ambient_mote) {
        let (mote_col, mote_em) = match season.season {
            SeasonId::Christmas => (
                Color::srgb(0.88, 0.93, 0.98),
                LinearRgba::rgb(1.0, 1.2, 1.5),
            ),
            SeasonId::Halloween => (
                Color::srgb(1.0, 0.62, 0.22),
                LinearRgba::rgb(1.6, 0.70, 0.14),
            ),
            _ => match theme {
                WorldTheme::SnowyStreet | WorldTheme::CryoGlacier => (
                    Color::srgb(0.88, 0.93, 0.98),
                    LinearRgba::rgb(0.95, 1.15, 1.45),
                ),
                WorldTheme::LushForest => (
                    Color::srgb(0.92, 0.94, 0.52),
                    LinearRgba::rgb(1.05, 1.15, 0.30),
                ),
                WorldTheme::VolcanicFoundry => (
                    Color::srgb(1.0, 0.52, 0.16),
                    LinearRgba::rgb(1.65, 0.62, 0.14),
                ),
                _ => (rail_rgb, rail_emissive * 0.90),
            },
        };
        mat.base_color = mote_col;
        mat.emissive = mote_em;
    }
    if let Ok(mut light) = q.key_light_q.single_mut() {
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
    if let Ok((mut cam, mut fog)) = q.cam_q.single_mut() {
        cam.clear_color = ClearColorConfig::Custom(sky_rgb);
        fog.color = sky_rgb;
    }

    if season.is_changed()
        && let Ok((anchor, children)) = q.hat_anchor_q.single()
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
