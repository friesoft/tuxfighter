use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::{
    BossKind, BossModifier, CaptureRelay, CronGear, DefenderSentinel, DefenseGarrison, Gate,
    GateKind, HeroId, LaneObstacle, MatchStats, ObstacleKind, PlayerLauncher, PowerUpKind,
    RepositoryUpgrades, SimConfig, SimPosition, SpeedPad, Team, WaveDirector,
};
use crate::heroes::TeamUpKind;
use crate::powerups::ActivePowerUps;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateSpec {
    pub id: u8,
    pub kind: GateKind,
    pub pos: [f32; 2],
    pub half_width: f32,
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObstacleSpec {
    #[serde(default)]
    pub kind: ObstacleKind,
    pub pos: [f32; 2],
    pub half_extents: [f32; 2],
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerUpCrateSpec {
    pub kind: PowerUpKind,
    pub pos: [f32; 2],
    pub hp: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronGearSpec {
    pub pos: [f32; 2],
    pub radius: f32,
    pub spin_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeedPadSpec {
    pub pos: [f32; 2],
    pub half_extents: [f32; 2],
    pub boost_mult: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelaySpec {
    pub pos: [f32; 2],
    pub max_hp: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelDef {
    pub name: String,
    pub base_name: String,
    pub base_hp: f32,
    pub wave_interval: f32,
    pub wave_size: u16,
    pub cve_interval: f32,
    pub regresshion_interval: f32,
    #[serde(default)]
    pub boss_modifier: BossModifier,
    pub gates: Vec<GateSpec>,
    #[serde(default)]
    pub obstacles: Vec<ObstacleSpec>,
    #[serde(default)]
    pub crates: Vec<PowerUpCrateSpec>,
    #[serde(default)]
    pub cron_gears: Vec<CronGearSpec>,
    #[serde(default)]
    pub speed_pads: Vec<SpeedPadSpec>,
    #[serde(default)]
    pub relays: Vec<RelaySpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroMeta {
    pub id: HeroId,
    pub title: String,
    pub tagline: String,
    pub unlock_cost: u32,
    pub accent_rgb: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamUpMeta {
    pub kind: TeamUpKind,
    pub pair: (HeroId, HeroId),
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CveMeta {
    pub cve_id: String,
    pub codename: String,
    pub cvss: f32,
    pub summary: String,
    pub counterplay: String,
}

/// Embedded RON campaign & registries so all 15 stages and metadata load identically on
/// Linux, Windows, WebGPU WASM, and Android APK/AAB with zero filesystem path issues.
const CAMPAIGN_RON: [&str; 15] = [
    include_str!("../../../assets/levels/level_01.ron"),
    include_str!("../../../assets/levels/level_02.ron"),
    include_str!("../../../assets/levels/level_03.ron"),
    include_str!("../../../assets/levels/level_04.ron"),
    include_str!("../../../assets/levels/level_05.ron"),
    include_str!("../../../assets/levels/level_06.ron"),
    include_str!("../../../assets/levels/level_07.ron"),
    include_str!("../../../assets/levels/level_08.ron"),
    include_str!("../../../assets/levels/level_09.ron"),
    include_str!("../../../assets/levels/level_10.ron"),
    include_str!("../../../assets/levels/level_11.ron"),
    include_str!("../../../assets/levels/level_12.ron"),
    include_str!("../../../assets/levels/level_13.ron"),
    include_str!("../../../assets/levels/level_14.ron"),
    include_str!("../../../assets/levels/level_15.ron"),
];

const HEROES_RON: &str = include_str!("../../../assets/heroes.ron");
const TEAMUPS_RON: &str = include_str!("../../../assets/teamups.ron");
const CVES_RON: &str = include_str!("../../../assets/cves.ron");

#[derive(Resource, Debug, Clone)]
pub struct CampaignCatalog {
    pub levels: Vec<LevelDef>,
    pub heroes: Vec<HeroMeta>,
    pub teamups: Vec<TeamUpMeta>,
    pub cves: Vec<CveMeta>,
}

impl Default for CampaignCatalog {
    fn default() -> Self {
        Self::load_embedded().expect("embedded RON campaign & registries must be valid")
    }
}

impl CampaignCatalog {
    pub fn load_embedded() -> Result<Self, ron::error::SpannedError> {
        let mut levels = Vec::with_capacity(CAMPAIGN_RON.len());
        for src in CAMPAIGN_RON {
            levels.push(LevelDef::parse_ron(src)?);
        }
        let heroes: Vec<HeroMeta> = ron::from_str(HEROES_RON)?;
        let teamups: Vec<TeamUpMeta> = ron::from_str(TEAMUPS_RON)?;
        let cves: Vec<CveMeta> = ron::from_str(CVES_RON)?;
        Ok(Self {
            levels,
            heroes,
            teamups,
            cves,
        })
    }

    pub fn stage(&self, zero_based_index: usize) -> &LevelDef {
        let clamped = zero_based_index.min(self.levels.len().saturating_sub(1));
        &self.levels[clamped]
    }
}

impl LevelDef {
    pub fn parse_ron(source: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(source)
    }

    pub fn stage_one() -> Self {
        Self::parse_ron(CAMPAIGN_RON[0]).expect("level_01.ron must parse")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CampaignActInfo {
    pub act_number: u8,
    pub roman: &'static str,
    pub sector_name: &'static str,
    pub mission_goal: &'static str,
    pub final_stage: usize,
}

/// Returns the overarching Campaign Act & mission objective for a 1-based stage index.
pub fn campaign_act_for_stage(stage_1based: usize) -> CampaignActInfo {
    match stage_1based {
        0..=3 => CampaignActInfo {
            act_number: 1,
            roman: "I",
            sector_name: "Boot Highway",
            mission_goal: "Break the Perimeter Lock",
            final_stage: 3,
        },
        4..=6 => CampaignActInfo {
            act_number: 2,
            roman: "II",
            sector_name: "Cryo Data Center",
            mission_goal: "Stop the Supply-Chain Breach",
            final_stage: 6,
        },
        7..=9 => CampaignActInfo {
            act_number: 3,
            roman: "III",
            sector_name: "Neon Mainframe",
            mission_goal: "Purge the Memory Corruptors",
            final_stage: 9,
        },
        10..=12 => CampaignActInfo {
            act_number: 4,
            roman: "IV",
            sector_name: "Container Dockyard",
            mission_goal: "Shatter the Walled Garden",
            final_stage: 12,
        },
        13..=15 => CampaignActInfo {
            act_number: 5,
            roman: "V",
            sector_name: "Quantum Citadel",
            mission_goal: "Defeat the Cloud Hydra & Free the System",
            final_stage: 15,
        },
        _ => CampaignActInfo {
            act_number: 6,
            roman: "∞",
            sector_name: "Endless Overdrive",
            mission_goal: "Defend the Liberated Network Against Apex Ranks",
            final_stage: 15,
        },
    }
}

/// Spawns all entities for a stage into the simulation world.
#[allow(clippy::too_many_arguments)]
pub fn spawn_level(
    commands: &mut Commands,
    level_index_1based: usize,
    level: &LevelDef,
    config: &SimConfig,
    upgrades: &RepositoryUpgrades,
    garrison: &mut DefenseGarrison,
    director: &mut WaveDirector,
    stats: &mut MatchStats,
    powerups: &mut ActivePowerUps,
) {
    *stats = MatchStats {
        level_index: level_index_1based,
        stage_name: level.name.clone(),
        boss_stage: true,
        ..Default::default()
    };
    *powerups = ActivePowerUps::default();
    *garrison = DefenseGarrison::default();
    garrison.active_count = 0;
    if upgrades.active_distro == crate::components::DistroKind::Ubuntu {
        garrison.reinforce_threshold = 12;
    }
    if level_index_1based == 1 {
        // Friendly Stage 1 onboarding: early weapon crate at 6.5s & delayed first Power-Down!
        garrison.weapon_drop_timer = 6.5 * upgrades.weapon_drop_interval_mult();
        garrison.cursed_drop_timer = 21.0;
        garrison.gate_wave_timer = 5.5;
    } else {
        garrison.weapon_drop_timer = 9.5 * upgrades.weapon_drop_interval_mult();
        garrison.gate_wave_timer = 5.5;
    }

    // Configure multi-wave stage progression (~95-145s stages) culminating in an animated mobile 3D Boss!
    // Every stage ramps gently on Wave 1 so players can build their squad before intense mid/late waves.
    let total_waves = (5 + level_index_1based as u16).clamp(6, 10);
    let base_hp_scale = match level_index_1based {
        1 => 0.68,
        2 => 0.92,
        3 => 1.15,
        n => {
            let d = (n - 3) as f32;
            1.15 + d * 0.28 + d * d * 0.032
        }
    };
    let enemy_hp_scale = base_hp_scale * upgrades.enemy_hp_mult();
    let enemy_level = crate::components::SwarmUnit::base_enemy_level_for_stage(level_index_1based);
    stats.last_advisory = Some(if level_index_1based >= 16 {
        format!(
            "ENDLESS STAGE {:02} · Apex Enemies LV.{}!",
            level_index_1based, enemy_level
        )
    } else {
        let act = campaign_act_for_stage(level_index_1based);
        if enemy_level >= 2 {
            format!(
                "ACT {} ({:02}/15): {} · Enemies LV.{} (ARMORED!)",
                act.roman, level_index_1based, act.mission_goal, enemy_level
            )
        } else {
            format!(
                "ACT {} ({:02}/15): {}",
                act.roman, level_index_1based, act.mission_goal
            )
        }
    });
    stats.advisory_timer = 3.4;
    *director = WaveDirector {
        active: true,
        stage_index: level_index_1based,
        current_wave: 1,
        total_waves,
        wave_duration: 14.0,
        wave_elapsed: 0.0,
        spawn_timer: if level_index_1based == 1 { 1.8 } else { 1.35 },
        spawn_interval: if level_index_1based == 1 {
            3.7
        } else {
            (level.wave_interval * 0.98).clamp(2.5, 4.0)
        },
        wave_size: if level_index_1based == 1 {
            3
        } else {
            (level.wave_size + 1).clamp(4, 7)
        },
        juggernaut_timer: if level_index_1based == 1 { 19.0 } else { 14.5 },
        cve_timer: if level_index_1based == 1 {
            22.0
        } else {
            (level.cve_interval * 0.95).clamp(16.5, 22.0)
        },
        cve_interval: (level.cve_interval * 0.95).clamp(14.0, 21.0),
        regresshion_timer: (level.regresshion_interval * 0.90).clamp(22.0, 32.0),
        regresshion_interval: (level.regresshion_interval * 0.90).clamp(24.0, 34.0),
        enemy_hp_scale,
        enemy_level,
        boss_kind: BossKind::for_stage(level_index_1based),
        boss_modifier: level.boss_modifier,
        boss_timer: 9.5,
        boss_spawned: false,
        boss_defeated: false,
        boss_hp: 0.0,
        boss_max_hp: 1.0,
        ..Default::default()
    };

    commands.spawn(PlayerLauncher::default());

    // Spawn the initial unified Cute Tux Squad marching at the bottom of the vertical lane!
    let initial_count = upgrades
        .starting_defenders()
        .min(garrison.max_visible_squad);
    for slot in 0..initial_count {
        let pos = DefenseGarrison::slot_position(slot, initial_count, config);
        commands.spawn((DefenderSentinel::new(slot, true), SimPosition::new(pos)));
        garrison.active_count += 1;
    }

    // Horizon stays open and scrolling — NO static monolith pillar at the top!
    // Spawn only ONE clean initial scrolling gate pair so the lane stays uncluttered.
    for (idx, g) in level.gates.iter().take(2).enumerate() {
        let start_x = if idx == 0 { -3.35 } else { 3.35 };
        commands.spawn((
            Gate {
                id: g.id,
                kind: g.kind,
                half_width: 2.55,
                depth: 0.78,
                origin_x: start_x,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 2.65,
                hit_accumulator: 0.0,
                row_group: 1,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(start_x, config.enemy_base_z + 4.5)),
        ));
    }

    // Keep static barriers minimal (at most 1 solid destructible barricade) so bigger enemies & dodging shine!
    if let Some(obs) = level.obstacles.first() {
        let wall_hp = (180.0 * enemy_hp_scale).round();
        commands.spawn((
            LaneObstacle {
                kind: obs.kind,
                half_extents: Vec2::new(
                    obs.half_extents[0].min(1.45),
                    obs.half_extents[1].min(0.55),
                ),
                origin_x: obs.pos[0],
                sway_amplitude: obs.sway_amplitude,
                sway_speed: obs.sway_speed,
                phase: obs.phase,
                hp: wall_hp,
                max_hp: wall_hp,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(obs.pos[0], obs.pos[1])),
        ));
    } else if let Some(gear) = level.cron_gears.first() {
        commands.spawn((
            CronGear {
                radius: gear.radius.min(1.0),
                spin_speed: gear.spin_speed,
                angle: 0.0,
            },
            SimPosition::new(Vec2::new(gear.pos[0], gear.pos[1])),
        ));
    }

    // No free starting power-up crates — power-ups are rare mid-run drops!

    for pad in level.speed_pads.iter().take(1) {
        commands.spawn((
            SpeedPad {
                half_extents: Vec2::new(pad.half_extents[0], pad.half_extents[1]),
                boost_mult: pad.boost_mult,
            },
            SimPosition::new(Vec2::new(pad.pos[0], pad.pos[1])),
        ));
    }

    for relay in level.relays.iter().take(1) {
        commands.spawn((
            CaptureRelay {
                owner: Team::Enemy,
                hp: relay.max_hp * 1.4,
                max_hp: relay.max_hp * 1.4,
                radius: 1.05,
                spawn_timer: 5.5,
                fire_timer: 0.55,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(relay.pos[0], relay.pos[1])),
        ));
    }
}
