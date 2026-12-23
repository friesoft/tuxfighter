use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::{
    BossModifier, CaptureRelay, CronGear, DefenderSentinel, DefenseGarrison, EnemyBase, Gate,
    GateKind, HeroId, LaneObstacle, MatchStats, PlayerLauncher, PowerUpCrate, PowerUpKind,
    RepositoryUpgrades, SimConfig, SimPosition, SpeedPad, Team,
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

/// Embedded RON campaign & registries so all 10 stages and metadata load identically on
/// Linux, Windows, WebGPU WASM, and Android APK/AAB with zero filesystem path issues.
const CAMPAIGN_RON: [&str; 10] = [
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

/// Spawns all entities for a stage into the simulation world.
#[allow(clippy::too_many_arguments)]
pub fn spawn_level(
    commands: &mut Commands,
    level_index_1based: usize,
    level: &LevelDef,
    config: &SimConfig,
    upgrades: &RepositoryUpgrades,
    garrison: &mut DefenseGarrison,
    stats: &mut MatchStats,
    powerups: &mut ActivePowerUps,
) {
    *stats = MatchStats {
        level_index: level_index_1based,
        stage_name: level.name.clone(),
        boss_stage: level.boss_modifier != BossModifier::None,
        ..Default::default()
    };
    *powerups = ActivePowerUps::default();
    *garrison = DefenseGarrison::default();

    commands.spawn(PlayerLauncher::default());

    // Spawn the initial frontline Defender Tux Sentinels protecting the defense perimeter!
    let initial_count = upgrades.starting_defenders().min(garrison.max_slots);
    let mut occupied = vec![false; garrison.max_slots];
    for _ in 0..initial_count {
        if let Some(slot) = DefenseGarrison::pick_open_slot(&occupied, garrison.max_slots) {
            occupied[slot] = true;
            let pos = DefenseGarrison::slot_position(slot, garrison.max_slots, config);
            commands.spawn((DefenderSentinel::new(slot, true), SimPosition::new(pos)));
            garrison.active_count += 1;
        }
    }

    commands.spawn((
        EnemyBase {
            name: level.base_name.clone(),
            hp: level.base_hp,
            max_hp: level.base_hp,
            radius: 2.2,
            spawn_timer: 1.2,
            spawn_interval: level.wave_interval,
            wave_size: level.wave_size,
            cve_timer: level.cve_interval,
            cve_interval: level.cve_interval,
            regresshion_timer: level.regresshion_interval,
            regresshion_interval: level.regresshion_interval,
            boss_modifier: level.boss_modifier,
            boss_timer: 9.0,
        },
        SimPosition::new(Vec2::new(0.0, config.enemy_base_z)),
    ));

    for g in &level.gates {
        commands.spawn((
            Gate {
                id: g.id,
                kind: g.kind,
                half_width: g.half_width,
                depth: 0.6,
                origin_x: g.pos[0],
                sway_amplitude: g.sway_amplitude,
                sway_speed: g.sway_speed,
                phase: g.phase,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(g.pos[0], g.pos[1])),
        ));
    }

    for obs in &level.obstacles {
        commands.spawn((
            LaneObstacle {
                half_extents: Vec2::new(obs.half_extents[0], obs.half_extents[1]),
                origin_x: obs.pos[0],
                sway_amplitude: obs.sway_amplitude,
                sway_speed: obs.sway_speed,
                phase: obs.phase,
            },
            SimPosition::new(Vec2::new(obs.pos[0], obs.pos[1])),
        ));
    }

    for c in &level.crates {
        commands.spawn((
            PowerUpCrate {
                kind: c.kind,
                hp: c.hp,
                max_hp: c.hp,
                radius: 0.72,
            },
            SimPosition::new(Vec2::new(c.pos[0], c.pos[1])),
        ));
    }

    for gear in &level.cron_gears {
        commands.spawn((
            CronGear {
                radius: gear.radius,
                spin_speed: gear.spin_speed,
                angle: 0.0,
            },
            SimPosition::new(Vec2::new(gear.pos[0], gear.pos[1])),
        ));
    }

    for pad in &level.speed_pads {
        commands.spawn((
            SpeedPad {
                half_extents: Vec2::new(pad.half_extents[0], pad.half_extents[1]),
                boost_mult: pad.boost_mult,
            },
            SimPosition::new(Vec2::new(pad.pos[0], pad.pos[1])),
        ));
    }

    for relay in &level.relays {
        commands.spawn((
            CaptureRelay {
                owner: Team::Enemy,
                hp: relay.max_hp,
                max_hp: relay.max_hp,
                radius: 1.05,
                spawn_timer: 3.5,
            },
            SimPosition::new(Vec2::new(relay.pos[0], relay.pos[1])),
        ));
    }
}
