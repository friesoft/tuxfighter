use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::units::{BossKind, Team};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateKind {
    Multiply(u16),
    Add(u16),
    Subtract(u16),
    Divide(u16),
    Livepatch,
    /// Disguised XZ Backdoor (`CVE-2024-3094`) gate; spawns backdoor enemies unless cleansed.
    TrojanXz {
        disguised_mult: u16,
        cleansed: bool,
    },
}

impl GateKind {
    pub fn label(self, repainted_friendly: bool) -> String {
        if repainted_friendly {
            return match self {
                GateKind::Subtract(n) => format!("+{n} CANVAS"),
                GateKind::Divide(n) => format!("x{n} CANVAS"),
                _ => self.label(false),
            };
        }
        match self {
            GateKind::Multiply(n) => format!("| fork x{n}"),
            GateKind::Add(n) => format!("--jobs +{n}"),
            GateKind::Subtract(n) => format!("rm -rf -{n}"),
            GateKind::Divide(n) => format!("OOM /{n}"),
            GateKind::Livepatch => "LIVEPATCH".to_string(),
            GateKind::TrojanXz {
                disguised_mult,
                cleansed,
            } => {
                if cleansed {
                    format!("PATCHED x{disguised_mult}")
                } else {
                    format!("| xz x{disguised_mult}?")
                }
            }
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Gate {
    pub id: u8,
    pub kind: GateKind,
    pub half_width: f32,
    pub depth: f32,
    pub origin_x: f32,
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
    /// Downward vertical scroll speed (+Z units/sec). Set > 0 for scrolling lane runner gates.
    pub scroll_speed: f32,
    /// Damage accumulated from player plasma bolts (upgrades red/add gates & cleanses XZ gates).
    pub hit_accumulator: f32,
    /// Optional row pair group ID (> 0) so picking left/right gate cleanly vanishes its paired sibling.
    pub row_group: u16,
    /// > 0.0 when Cute Tux + Wilber's Open Canvas temporarily flips red gates friendly.
    pub repainted_timer: f32,
    /// Brief visual pulse timer when shot or triggered.
    pub pulse_timer: f32,
    /// Crossing counter used by the Endless `--mirror-gates` mutator to flip polarity.
    pub trigger_count: u16,
}

/// Multi-wave stage pacing & animated mobile Final Boss director (replaces the old static pillar).
#[derive(Resource, Debug, Clone)]
pub struct WaveDirector {
    pub active: bool,
    pub stage_index: usize,
    pub current_wave: u16,
    pub total_waves: u16,
    pub wave_duration: f32,
    pub wave_elapsed: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub wave_size: u16,
    pub juggernaut_timer: f32,
    pub cve_timer: f32,
    pub cve_interval: f32,
    pub regresshion_timer: f32,
    pub regresshion_interval: f32,
    pub enemy_hp_scale: f32,
    pub enemy_level: u8,
    pub boss_kind: BossKind,
    pub boss_modifier: BossModifier,
    pub boss_timer: f32,
    pub boss_spawned: bool,
    pub boss_defeated: bool,
    pub boss_hp: f32,
    pub boss_max_hp: f32,
    pub boss_shield_hp: f32,
    pub boss_shield_max: f32,
    pub boss_shield_timer: f32,
    pub boss_split_done: bool,
    pub loot_bug_spawned: bool,
    pub barrel_timer: f32,
}

impl Default for WaveDirector {
    fn default() -> Self {
        Self {
            active: false,
            stage_index: 1,
            current_wave: 1,
            total_waves: 6,
            wave_duration: 14.5,
            wave_elapsed: 0.0,
            spawn_timer: 0.9,
            spawn_interval: 3.4,
            wave_size: 4,
            juggernaut_timer: 10.5,
            cve_timer: 15.0,
            cve_interval: 17.0,
            regresshion_timer: 26.0,
            regresshion_interval: 28.0,
            enemy_hp_scale: 1.0,
            enemy_level: 1,
            boss_kind: BossKind::SpiderMech,
            boss_modifier: BossModifier::None,
            boss_timer: 9.0,
            boss_spawned: false,
            boss_defeated: false,
            boss_hp: 0.0,
            boss_max_hp: 1.0,
            boss_shield_hp: 0.0,
            boss_shield_max: 0.0,
            boss_shield_timer: 7.0,
            boss_split_done: false,
            loot_bug_spawned: false,
            barrel_timer: 6.5,
        }
    }
}

impl WaveDirector {
    /// Returns overall stage progress `[0.0, 1.0]` during regular waves before the Boss spawns.
    pub fn wave_progress(&self) -> f32 {
        let total = self.total_waves.max(1) as f32;
        let done_waves = self.current_wave.saturating_sub(1) as f32;
        let cur_frac = (self.wave_elapsed / self.wave_duration.max(1.0)).clamp(0.0, 1.0);
        ((done_waves + cur_frac) / total).clamp(0.0, 1.0)
    }
}

/// Biome- and stage-specific destructible obstacle archetypes with unique breach effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ObstacleKind {
    #[default]
    FirewallBarricade,
    CryoCoolerRack,
    LaserPrismWall,
    ContainerBulkhead,
    QuantumCipherPylon,
}

/// Solid armored barricade inside the lane: BLOCKS player shots (unlike translucent
/// pass-through Gates) and can be destroyed by focused fire with a live 3D HP bar & shatter VFX!
#[derive(Component, Debug, Clone)]
pub struct LaneObstacle {
    pub kind: ObstacleKind,
    pub half_extents: Vec2,
    pub origin_x: f32,
    pub sway_amplitude: f32,
    pub sway_speed: f32,
    pub phase: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub hit_timer: f32,
}

/// Rotating `cron` gear obstacle that deflects passing swarms radially.
#[derive(Component, Debug, Clone)]
pub struct CronGear {
    pub radius: f32,
    pub spin_speed: f32,
    pub angle: f32,
}

/// `-O3` Overclock speed strip accelerating friendly units passing across it.
#[derive(Component, Debug, Clone)]
pub struct SpeedPad {
    pub half_extents: Vec2,
    pub boost_mult: f32,
}

/// Intermediate relay tower; capturing it converts it to spawn friendly Mini-Tux reinforcements.
#[derive(Component, Debug, Clone)]
pub struct CaptureRelay {
    pub owner: Team,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub spawn_timer: f32,
    pub fire_timer: f32,
    pub hit_timer: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BossModifier {
    #[default]
    None,
    /// CVE-2014-0160: leaks flanking enemy units from left/right memory-buffer edges.
    HeartbleedLeak,
    /// CVE-2021-44228: periodic `${jndi:...}` shockwave knocking back unhardened units.
    Log4ShellShockwave,
    /// Final Citadel: alternates Heartbleed leaks & Log4Shell shockwaves.
    MultiCveCitadel,
}

#[derive(Component, Debug, Clone)]
pub struct EnemyBase {
    pub name: String,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub wave_size: u16,
    pub cve_timer: f32,
    pub cve_interval: f32,
    pub regresshion_timer: f32,
    pub regresshion_interval: f32,
    pub boss_modifier: BossModifier,
    pub boss_timer: f32,
}

/// Telegraphed dodgeable Boss attack zone on the deck — steer your Tux Squad out before detonation!
#[derive(Component, Debug, Clone)]
pub struct BossHazardZone {
    pub radius: f32,
    pub fuse_remaining: f32,
    pub max_fuse: f32,
}

/// Explosive red barrel placed near enemy waves — shooting it triggers a massive chain-reaction blast!
#[derive(Component, Debug, Clone)]
pub struct ExplosiveBarrel {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub blast_radius: f32,
    pub hit_timer: f32,
}

impl Default for ExplosiveBarrel {
    fn default() -> Self {
        Self {
            hp: 42.0,
            max_hp: 42.0,
            radius: 0.85,
            blast_radius: 4.8,
            hit_timer: 0.0,
        }
    }
}

/// Fast golden loot bug that zig-zags across the lane mid-stage — chase & blast it for bonus Commits + Weapon Upgrade!
#[derive(Component, Debug, Clone)]
pub struct GoldenLootBug {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub ttl: f32,
    pub dir_x: f32,
    pub hit_timer: f32,
}

impl Default for GoldenLootBug {
    fn default() -> Self {
        Self {
            hp: 115.0,
            max_hp: 115.0,
            radius: 0.72,
            ttl: 8.5,
            dir_x: 1.0,
            hit_timer: 0.0,
        }
    }
}

/// Rolling spiked Boss bowling-ball bomb — dodge through the gaps or shoot it down for bonus Commits!
#[derive(Component, Debug, Clone)]
pub struct RollingBomb {
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub speed: f32,
}

impl Default for RollingBomb {
    fn default() -> Self {
        Self {
            hp: 55.0,
            max_hp: 55.0,
            radius: 0.82,
            speed: 7.4,
        }
    }
}

/// Player-thrown tactical cluster Fork-Bomb arcing to a target coordinate and splitting on detonation.
#[derive(Component, Debug, Clone)]
pub struct ThrownForkBomb {
    pub start: Vec2,
    pub target: Vec2,
    pub elapsed: f32,
    pub flight_time: f32,
    pub radius: f32,
    pub damage: f32,
    pub is_secondary: bool,
    pub split_count: u8,
}
