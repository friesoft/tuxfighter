use std::collections::HashMap;

use bevy::gltf::Gltf;
use bevy::prelude::*;
use tuxfighter_sim::components::{BossKind, HeroId, UnitKind};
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
    // 11 Enemies & Stage Bosses
    pub enemy_drone: Handle<Gltf>,
    pub enemy_drm_lock: Handle<Gltf>,
    pub enemy_bloatware: Handle<Gltf>,
    pub enemy_kernel_ogre: Handle<Gltf>,
    pub enemy_dirty_unpriv: Handle<Gltf>,
    pub enemy_dirty_root: Handle<Gltf>,
    pub enemy_root2shell: Handle<Gltf>,
    pub enemy_uaf_echo: Handle<Gltf>,
    pub boss_spider_mech: Handle<Gltf>,
    pub boss_drm_titan: Handle<Gltf>,
    pub boss_root2shell: Handle<Gltf>,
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
    // Modular Highway Viaduct, Gantry, Monolith, Horizon, Showroom Pedestal + 5-Biome Scenic Vistas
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
            UnitKind::Boss(BossKind::SpiderMech) => self.boss_spider_mech.clone(),
            UnitKind::Boss(BossKind::DrmTitan) => self.boss_drm_titan.clone(),
            UnitKind::Boss(BossKind::Root2ShellOverlord) => self.boss_root2shell.clone(),
            UnitKind::Champion(hero) => self.hero_handle(hero),
            UnitKind::MiniFerris => self.hero_ferris.clone(),
            _ => self.hero_tux.clone(),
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
            | UnitKind::Boss(BossKind::Root2ShellOverlord)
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
        boss_spider_mech: asset_server.load("models/enemies/boss_spider_mech.glb"),
        boss_drm_titan: asset_server.load("models/enemies/boss_drm_titan.glb"),
        boss_root2shell: asset_server.load("models/enemies/boss_root2shell_overlord.glb"),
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
    };
    commands.insert_resource(lib);
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    const ALL_GLBS: [&str; 39] = [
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
        "enemies/boss_spider_mech.glb",
        "enemies/boss_drm_titan.glb",
        "enemies/boss_root2shell_overlord.glb",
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
