use std::collections::HashMap;

use bevy::gltf::Gltf;
use bevy::prelude::*;
use tuxfighter_sim::components::{BossKind, HeroId, ObstacleKind, UnitKind, WeaponKind};
use tuxfighter_sim::endless::ArenaBiome;

use crate::save::TuxHatStyle;

/// Shared library of Blender-authored, rigged, animated `.glb` models loaded once at startup.
#[derive(Resource, Clone)]
pub struct GltfModelLibrary {
    // 6 FOSS Heroes
    pub hero_tux: Handle<Gltf>,
    pub hero_ferris: Handle<Gltf>,
    pub hero_konqi: Handle<Gltf>,
    pub hero_gopher: Handle<Gltf>,
    pub hero_wilber: Handle<Gltf>,
    pub hero_beastie: Handle<Gltf>,
    // 21 Enemies & Stage Bosses
    pub enemy_drone: Handle<Gltf>,
    pub enemy_drm_lock: Handle<Gltf>,
    pub enemy_bloatware: Handle<Gltf>,
    pub enemy_kernel_ogre: Handle<Gltf>,
    pub enemy_dirty_unpriv: Handle<Gltf>,
    pub enemy_dirty_root: Handle<Gltf>,
    pub enemy_root2shell: Handle<Gltf>,
    pub enemy_uaf_echo: Handle<Gltf>,
    pub enemy_fork_bomb: Handle<Gltf>,
    pub enemy_crypto_miner: Handle<Gltf>,
    pub enemy_ransomware: Handle<Gltf>,
    pub enemy_packet_siphon: Handle<Gltf>,
    pub enemy_zero_day: Handle<Gltf>,
    pub enemy_botnet_hive: Handle<Gltf>,
    pub enemy_buffer_ram: Handle<Gltf>,
    pub enemy_dns_spore: Handle<Gltf>,
    pub boss_spider_mech: Handle<Gltf>,
    pub boss_drm_titan: Handle<Gltf>,
    pub boss_root2shell: Handle<Gltf>,
    pub boss_kernel_vortex: Handle<Gltf>,
    pub boss_cloud_hydra: Handle<Gltf>,
    // 5 Unlockable 3D Tux Hats
    pub hat_sunglasses: Handle<Gltf>,
    pub hat_wizard: Handle<Gltf>,
    pub hat_viking: Handle<Gltf>,
    pub hat_jetpack: Handle<Gltf>,
    pub hat_crown: Handle<Gltf>,
    // 7 Interactive Arena Props
    pub prop_barrel: Handle<Gltf>,
    pub prop_loot_bug: Handle<Gltf>,
    pub prop_rolling_bomb: Handle<Gltf>,
    pub prop_firewall: Handle<Gltf>,
    pub prop_gate_pylon: Handle<Gltf>,
    pub prop_capture_relay: Handle<Gltf>,
    pub prop_cron_gear: Handle<Gltf>,
    // 4 Stage-Specific Destructible Obstacles
    pub obstacle_cryo_rack: Handle<Gltf>,
    pub obstacle_laser_prism: Handle<Gltf>,
    pub obstacle_container_pod: Handle<Gltf>,
    pub obstacle_quantum_pylon: Handle<Gltf>,
    // Modular System Defense Bus Conduit, Gantry, Monolith, Horizon, Showroom Pedestal + 6-Biome Vistas
    pub world_highway: Handle<Gltf>,
    pub world_gantry: Handle<Gltf>,
    pub world_monolith: Handle<Gltf>,
    pub world_horizon: Handle<Gltf>,
    pub world_showroom_pedestal: Handle<Gltf>,
    pub vista_valley: Handle<Gltf>,
    pub vista_cloud: Handle<Gltf>,
    pub vista_foundry: Handle<Gltf>,
    pub vista_abyss: Handle<Gltf>,
    pub vista_citadel: Handle<Gltf>,
    pub vista_quantum: Handle<Gltf>,
    // 18 Stage & Seasonal World Environment Models (borders, animated arches, houses, cars, trees, racks, sky fliers)
    pub border_snow_street: Handle<Gltf>,
    pub border_forest_trail: Handle<Gltf>,
    pub border_warehouse_aisle: Handle<Gltf>,
    pub env_street_arch: Handle<Gltf>,
    pub env_forest_arch: Handle<Gltf>,
    pub env_warehouse_crane: Handle<Gltf>,
    pub env_snow_house: Handle<Gltf>,
    pub env_town_house: Handle<Gltf>,
    pub env_city_car: Handle<Gltf>,
    pub env_forest_tree: Handle<Gltf>,
    pub env_snow_pine: Handle<Gltf>,
    pub env_warehouse_rack: Handle<Gltf>,
    pub env_forklift: Handle<Gltf>,
    pub env_desert_turbine: Handle<Gltf>,
    pub env_port_crane: Handle<Gltf>,
    pub env_halloween_decor: Handle<Gltf>,
    pub env_easter_windmill: Handle<Gltf>,
    pub env_sky_flier: Handle<Gltf>,
    // 6 Animated 3D Weapon Showroom Models
    pub weapon_ping_pistol: Handle<Gltf>,
    pub weapon_sh_blaster: Handle<Gltf>,
    pub weapon_grep_spread: Handle<Gltf>,
    pub weapon_gcc_railgun: Handle<Gltf>,
    pub weapon_systemd_minigun: Handle<Gltf>,
    pub weapon_rmrf_plasma: Handle<Gltf>,
}

impl GltfModelLibrary {
    pub fn hero_handle(&self, hero: HeroId) -> Handle<Gltf> {
        match hero {
            HeroId::CuteTux => self.hero_tux.clone(),
            HeroId::Ferris => self.hero_ferris.clone(),
            HeroId::Konqi => self.hero_konqi.clone(),
            HeroId::Gopher => self.hero_gopher.clone(),
            HeroId::Wilber => self.hero_wilber.clone(),
            HeroId::Beastie => self.hero_beastie.clone(),
        }
    }

    pub fn enemy_handle(&self, kind: UnitKind) -> Handle<Gltf> {
        match kind {
            UnitKind::TelemetryDrone => self.enemy_drone.clone(),
            UnitKind::DrmLock => self.enemy_drm_lock.clone(),
            UnitKind::BloatwareCube => self.enemy_bloatware.clone(),
            UnitKind::KernelOgre => self.enemy_kernel_ogre.clone(),
            UnitKind::DirtyWrapUnpriv => self.enemy_dirty_unpriv.clone(),
            UnitKind::DirtyWrapRoot => self.enemy_dirty_root.clone(),
            UnitKind::Root2ShellElite => self.enemy_root2shell.clone(),
            UnitKind::UafEcho => self.enemy_uaf_echo.clone(),
            UnitKind::ForkBombImp => self.enemy_fork_bomb.clone(),
            UnitKind::CryptoMinerRig => self.enemy_crypto_miner.clone(),
            UnitKind::RansomwareWarden => self.enemy_ransomware.clone(),
            UnitKind::PacketSiphonLeech => self.enemy_packet_siphon.clone(),
            UnitKind::ZeroDaySpecter => self.enemy_zero_day.clone(),
            UnitKind::BotnetHiveNode => self.enemy_botnet_hive.clone(),
            UnitKind::BufferOverflowRam => self.enemy_buffer_ram.clone(),
            UnitKind::DnsPoisonSpore => self.enemy_dns_spore.clone(),
            UnitKind::Boss(BossKind::SpiderMech) => self.boss_spider_mech.clone(),
            UnitKind::Boss(BossKind::DrmTitan) => self.boss_drm_titan.clone(),
            UnitKind::Boss(BossKind::Root2ShellOverlord) => self.boss_root2shell.clone(),
            UnitKind::Boss(BossKind::KernelVortex) => self.boss_kernel_vortex.clone(),
            UnitKind::Boss(BossKind::CloudHydra) => self.boss_cloud_hydra.clone(),
            UnitKind::Champion(hero) => self.hero_handle(hero),
            UnitKind::MiniFerris => self.hero_ferris.clone(),
            _ => self.hero_tux.clone(),
        }
    }

    pub fn obstacle_handle(&self, kind: ObstacleKind) -> Handle<Gltf> {
        match kind {
            ObstacleKind::FirewallBarricade => self.prop_firewall.clone(),
            ObstacleKind::CryoCoolerRack => self.obstacle_cryo_rack.clone(),
            ObstacleKind::LaserPrismWall => self.obstacle_laser_prism.clone(),
            ObstacleKind::ContainerBulkhead => self.obstacle_container_pod.clone(),
            ObstacleKind::QuantumCipherPylon => self.obstacle_quantum_pylon.clone(),
        }
    }

    pub fn hat_handle(&self, hat: TuxHatStyle) -> Option<Handle<Gltf>> {
        match hat {
            TuxHatStyle::None => None,
            TuxHatStyle::Sunglasses => Some(self.hat_sunglasses.clone()),
            TuxHatStyle::WizardHat => Some(self.hat_wizard.clone()),
            TuxHatStyle::VikingHelmet => Some(self.hat_viking.clone()),
            TuxHatStyle::Jetpack => Some(self.hat_jetpack.clone()),
            TuxHatStyle::Crown => Some(self.hat_crown.clone()),
        }
    }

    pub fn biome_vista_handle(&self, biome: ArenaBiome) -> Handle<Gltf> {
        match biome {
            ArenaBiome::KernelForge => self.vista_valley.clone(),
            ArenaBiome::ArcticGlacier => self.vista_cloud.clone(),
            ArenaBiome::NeonWayland => self.vista_foundry.clone(),
            ArenaBiome::ContainerDock => self.vista_abyss.clone(),
            ArenaBiome::MainframeCitadel => self.vista_citadel.clone(),
            ArenaBiome::QuantumBus => self.vista_quantum.clone(),
        }
    }

    pub fn weapon_handle(&self, weapon: WeaponKind) -> Handle<Gltf> {
        match weapon {
            WeaponKind::PingPistol => self.weapon_ping_pistol.clone(),
            WeaponKind::ShPeaShooter => self.weapon_sh_blaster.clone(),
            WeaponKind::GrepTriSpread => self.weapon_grep_spread.clone(),
            WeaponKind::GccRailgun => self.weapon_gcc_railgun.clone(),
            WeaponKind::SystemdMinigun => self.weapon_systemd_minigun.clone(),
            WeaponKind::RmRfPlasma => self.weapon_rmrf_plasma.clone(),
        }
    }
}

/// Maps current campaign stage or endless state to its visual `ArenaBiome`.
pub fn active_arena_biome(
    endless_active: bool,
    endless_biome: ArenaBiome,
    level_index: usize,
) -> ArenaBiome {
    if endless_active {
        endless_biome
    } else {
        ArenaBiome::for_stage(level_index.max(1))
    }
}

/// Returns `true` for hovering/flying enemies that cruise above the deck with grounded shadows.
pub fn is_flying_unit(kind: UnitKind) -> bool {
    matches!(
        kind,
        UnitKind::TelemetryDrone
            | UnitKind::Root2ShellElite
            | UnitKind::UafEcho
            | UnitKind::PacketSiphonLeech
            | UnitKind::ZeroDaySpecter
            | UnitKind::BotnetHiveNode
            | UnitKind::DnsPoisonSpore
            | UnitKind::Boss(BossKind::Root2ShellOverlord | BossKind::KernelVortex)
    )
}

/// Cached `AnimationGraph` handle and named clip-node lookup map for a single `.glb` asset.
pub type CachedAnimGraphEntry = (Handle<AnimationGraph>, HashMap<String, AnimationNodeIndex>);

/// Cached `AnimationGraph` + clip-name lookup per `Gltf` asset so every unit shares one graph.
#[derive(Resource, Default)]
pub struct CachedAnimGraphs {
    pub graphs: HashMap<AssetId<Gltf>, CachedAnimGraphEntry>,
}

pub fn setup_gltf_model_library(mut commands: Commands, asset_server: Res<AssetServer>) {
    let lib = GltfModelLibrary {
        hero_tux: asset_server.load("models/heroes/cute_tux.glb"),
        hero_ferris: asset_server.load("models/heroes/ferris.glb"),
        hero_konqi: asset_server.load("models/heroes/konqi.glb"),
        hero_gopher: asset_server.load("models/heroes/gopher.glb"),
        hero_wilber: asset_server.load("models/heroes/wilber.glb"),
        hero_beastie: asset_server.load("models/heroes/beastie.glb"),
        enemy_drone: asset_server.load("models/enemies/telemetry_drone.glb"),
        enemy_drm_lock: asset_server.load("models/enemies/drm_lock.glb"),
        enemy_bloatware: asset_server.load("models/enemies/bloatware_cube.glb"),
        enemy_kernel_ogre: asset_server.load("models/enemies/kernel_ogre.glb"),
        enemy_dirty_unpriv: asset_server.load("models/enemies/dirty_wrap_unpriv.glb"),
        enemy_dirty_root: asset_server.load("models/enemies/dirty_wrap_root.glb"),
        enemy_root2shell: asset_server.load("models/enemies/root2shell_elite.glb"),
        enemy_uaf_echo: asset_server.load("models/enemies/uaf_echo.glb"),
        enemy_fork_bomb: asset_server.load("models/enemies/fork_bomb_imp.glb"),
        enemy_crypto_miner: asset_server.load("models/enemies/crypto_miner_rig.glb"),
        enemy_ransomware: asset_server.load("models/enemies/ransomware_warden.glb"),
        enemy_packet_siphon: asset_server.load("models/enemies/packet_siphon.glb"),
        enemy_zero_day: asset_server.load("models/enemies/zero_day_specter.glb"),
        enemy_botnet_hive: asset_server.load("models/enemies/botnet_hive_node.glb"),
        enemy_buffer_ram: asset_server.load("models/enemies/buffer_overflow_ram.glb"),
        enemy_dns_spore: asset_server.load("models/enemies/dns_poison_spore.glb"),
        boss_spider_mech: asset_server.load("models/enemies/boss_spider_mech.glb"),
        boss_drm_titan: asset_server.load("models/enemies/boss_drm_titan.glb"),
        boss_root2shell: asset_server.load("models/enemies/boss_root2shell_overlord.glb"),
        boss_kernel_vortex: asset_server.load("models/enemies/boss_kernel_vortex.glb"),
        boss_cloud_hydra: asset_server.load("models/enemies/boss_cloud_hydra.glb"),
        hat_sunglasses: asset_server.load("models/props/hat_sunglasses.glb"),
        hat_wizard: asset_server.load("models/props/hat_wizard.glb"),
        hat_viking: asset_server.load("models/props/hat_viking.glb"),
        hat_jetpack: asset_server.load("models/props/hat_jetpack.glb"),
        hat_crown: asset_server.load("models/props/hat_crown.glb"),
        prop_barrel: asset_server.load("models/props/explosive_barrel.glb"),
        prop_loot_bug: asset_server.load("models/props/golden_loot_bug.glb"),
        prop_rolling_bomb: asset_server.load("models/props/rolling_bomb.glb"),
        prop_firewall: asset_server.load("models/props/firewall_barricade.glb"),
        prop_gate_pylon: asset_server.load("models/props/gate_pylon.glb"),
        prop_capture_relay: asset_server.load("models/props/capture_relay.glb"),
        prop_cron_gear: asset_server.load("models/props/cron_gear.glb"),
        obstacle_cryo_rack: asset_server.load("models/props/obstacle_cryo_rack.glb"),
        obstacle_laser_prism: asset_server.load("models/props/obstacle_laser_prism.glb"),
        obstacle_container_pod: asset_server.load("models/props/obstacle_container_pod.glb"),
        obstacle_quantum_pylon: asset_server.load("models/props/obstacle_quantum_pylon.glb"),
        world_highway: asset_server.load("models/world/highway_segment.glb"),
        world_gantry: asset_server.load("models/world/highway_gantry.glb"),
        world_monolith: asset_server.load("models/world/enemy_monolith.glb"),
        world_horizon: asset_server.load("models/world/horizon_ridge.glb"),
        world_showroom_pedestal: asset_server.load("models/world/showroom_pedestal.glb"),
        vista_valley: asset_server.load("models/world/vista_valley_tower.glb"),
        vista_cloud: asset_server.load("models/world/vista_cloud_island.glb"),
        vista_foundry: asset_server.load("models/world/vista_foundry_gantry.glb"),
        vista_abyss: asset_server.load("models/world/vista_abyss_pylon.glb"),
        vista_citadel: asset_server.load("models/world/vista_citadel_spire.glb"),
        vista_quantum: asset_server.load("models/world/vista_quantum_core.glb"),
        border_snow_street: asset_server.load("models/world/border_snow_street.glb"),
        border_forest_trail: asset_server.load("models/world/border_forest_trail.glb"),
        border_warehouse_aisle: asset_server.load("models/world/border_warehouse_aisle.glb"),
        env_street_arch: asset_server.load("models/world/env_street_arch.glb"),
        env_forest_arch: asset_server.load("models/world/env_forest_arch.glb"),
        env_warehouse_crane: asset_server.load("models/world/env_warehouse_crane.glb"),
        env_snow_house: asset_server.load("models/world/env_snow_house.glb"),
        env_town_house: asset_server.load("models/world/env_town_house.glb"),
        env_city_car: asset_server.load("models/world/env_city_car.glb"),
        env_forest_tree: asset_server.load("models/world/env_forest_tree.glb"),
        env_snow_pine: asset_server.load("models/world/env_snow_pine.glb"),
        env_warehouse_rack: asset_server.load("models/world/env_warehouse_rack.glb"),
        env_forklift: asset_server.load("models/world/env_forklift.glb"),
        env_desert_turbine: asset_server.load("models/world/env_desert_turbine.glb"),
        env_port_crane: asset_server.load("models/world/env_port_crane.glb"),
        env_halloween_decor: asset_server.load("models/world/env_halloween_decor.glb"),
        env_easter_windmill: asset_server.load("models/world/env_easter_windmill.glb"),
        env_sky_flier: asset_server.load("models/world/env_sky_flier.glb"),
        weapon_ping_pistol: asset_server.load("models/weapons/weapon_ping_pistol.glb"),
        weapon_sh_blaster: asset_server.load("models/weapons/weapon_sh_blaster.glb"),
        weapon_grep_spread: asset_server.load("models/weapons/weapon_grep_spread.glb"),
        weapon_gcc_railgun: asset_server.load("models/weapons/weapon_gcc_railgun.glb"),
        weapon_systemd_minigun: asset_server.load("models/weapons/weapon_systemd_minigun.glb"),
        weapon_rmrf_plasma: asset_server.load("models/weapons/weapon_rmrf_plasma.glb"),
    };
    commands.insert_resource(lib);
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    const ALL_GLBS: [&str; 78] = [
        "heroes/cute_tux.glb",
        "heroes/ferris.glb",
        "heroes/konqi.glb",
        "heroes/gopher.glb",
        "heroes/wilber.glb",
        "heroes/beastie.glb",
        "enemies/telemetry_drone.glb",
        "enemies/drm_lock.glb",
        "enemies/bloatware_cube.glb",
        "enemies/kernel_ogre.glb",
        "enemies/dirty_wrap_unpriv.glb",
        "enemies/dirty_wrap_root.glb",
        "enemies/root2shell_elite.glb",
        "enemies/uaf_echo.glb",
        "enemies/fork_bomb_imp.glb",
        "enemies/crypto_miner_rig.glb",
        "enemies/ransomware_warden.glb",
        "enemies/packet_siphon.glb",
        "enemies/zero_day_specter.glb",
        "enemies/botnet_hive_node.glb",
        "enemies/buffer_overflow_ram.glb",
        "enemies/dns_poison_spore.glb",
        "enemies/boss_spider_mech.glb",
        "enemies/boss_drm_titan.glb",
        "enemies/boss_root2shell_overlord.glb",
        "enemies/boss_kernel_vortex.glb",
        "enemies/boss_cloud_hydra.glb",
        "props/hat_sunglasses.glb",
        "props/hat_wizard.glb",
        "props/hat_viking.glb",
        "props/hat_jetpack.glb",
        "props/hat_crown.glb",
        "props/explosive_barrel.glb",
        "props/golden_loot_bug.glb",
        "props/rolling_bomb.glb",
        "props/firewall_barricade.glb",
        "props/gate_pylon.glb",
        "props/capture_relay.glb",
        "props/cron_gear.glb",
        "props/obstacle_cryo_rack.glb",
        "props/obstacle_laser_prism.glb",
        "props/obstacle_container_pod.glb",
        "props/obstacle_quantum_pylon.glb",
        "world/highway_segment.glb",
        "world/highway_gantry.glb",
        "world/enemy_monolith.glb",
        "world/horizon_ridge.glb",
        "world/showroom_pedestal.glb",
        "world/vista_valley_tower.glb",
        "world/vista_cloud_island.glb",
        "world/vista_foundry_gantry.glb",
        "world/vista_abyss_pylon.glb",
        "world/vista_citadel_spire.glb",
        "world/vista_quantum_core.glb",
        "world/border_snow_street.glb",
        "world/border_forest_trail.glb",
        "world/border_warehouse_aisle.glb",
        "world/env_street_arch.glb",
        "world/env_forest_arch.glb",
        "world/env_warehouse_crane.glb",
        "world/env_snow_house.glb",
        "world/env_town_house.glb",
        "world/env_city_car.glb",
        "world/env_forest_tree.glb",
        "world/env_snow_pine.glb",
        "world/env_warehouse_rack.glb",
        "world/env_forklift.glb",
        "world/env_desert_turbine.glb",
        "world/env_port_crane.glb",
        "world/env_halloween_decor.glb",
        "world/env_easter_windmill.glb",
        "world/env_sky_flier.glb",
        "weapons/weapon_ping_pistol.glb",
        "weapons/weapon_sh_blaster.glb",
        "weapons/weapon_grep_spread.glb",
        "weapons/weapon_gcc_railgun.glb",
        "weapons/weapon_systemd_minigun.glb",
        "weapons/weapon_rmrf_plasma.glb",
    ];

    #[test]
    fn all_gltf_models_exist_and_have_valid_glb_header() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models");
        let mut total_bytes: u64 = 0;
        for rel in ALL_GLBS {
            let full = base.join(rel);
            let data = std::fs::read(&full)
                .unwrap_or_else(|e| panic!("missing glTF model {}: {e}", full.display()));
            assert!(
                data.len() >= 12 && &data[0..4] == b"glTF",
                "invalid GLB header in {}",
                full.display()
            );
            total_bytes += data.len() as u64;
        }
        assert!(
            total_bytes < 16 * 1024 * 1024,
            "assets/models exceeds 16 MB budget: {total_bytes} bytes"
        );
    }
}
