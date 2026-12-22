use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::{
    EnemyBase, Gate, GateKind, LaneObstacle, MatchStats, PlayerLauncher, PowerUpCrate, PowerUpKind,
    SimConfig, SimPosition,
};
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
pub struct LevelDef {
    pub name: String,
    pub base_name: String,
    pub base_hp: f32,
    pub wave_interval: f32,
    pub wave_size: u16,
    pub cve_interval: f32,
    pub regresshion_interval: f32,
    pub gates: Vec<GateSpec>,
    pub obstacles: Vec<ObstacleSpec>,
    pub crates: Vec<PowerUpCrateSpec>,
}

impl LevelDef {
    pub fn parse_ron(source: &str) -> Result<Self, ron::error::SpannedError> {
        ron::from_str(source)
    }

    /// Built-in Stage 1 ("apt-get Siege") showcasing multiplier gates, Livepatch, XZ Trojan gate,
    /// sliding iptables firewall, and Power-Up crates.
    pub fn stage_one() -> Self {
        Self {
            name: "Stage 01: Kernel Bootstrap".to_string(),
            base_name: "Closed-Source Monolith v1.0".to_string(),
            base_hp: 900.0,
            wave_interval: 2.6,
            wave_size: 4,
            cve_interval: 12.0,
            regresshion_interval: 20.0,
            gates: vec![
                GateSpec {
                    id: 0,
                    kind: GateKind::Multiply(2),
                    pos: [-3.2, 6.5],
                    half_width: 2.1,
                    sway_amplitude: 1.4,
                    sway_speed: 1.1,
                    phase: 0.0,
                },
                GateSpec {
                    id: 1,
                    kind: GateKind::Add(4),
                    pos: [3.2, 6.5],
                    half_width: 2.0,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                },
                GateSpec {
                    id: 2,
                    kind: GateKind::Livepatch,
                    pos: [-3.8, -0.5],
                    half_width: 1.9,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                },
                GateSpec {
                    id: 3,
                    kind: GateKind::Subtract(2),
                    pos: [3.5, -0.5],
                    half_width: 1.9,
                    sway_amplitude: 1.6,
                    sway_speed: 1.3,
                    phase: 1.2,
                },
                GateSpec {
                    id: 4,
                    kind: GateKind::Multiply(3),
                    pos: [0.0, -7.5],
                    half_width: 2.3,
                    sway_amplitude: 2.6,
                    sway_speed: 1.35,
                    phase: 0.7,
                },
                GateSpec {
                    id: 5,
                    kind: GateKind::TrojanXz {
                        disguised_mult: 3,
                        cleansed: false,
                    },
                    pos: [4.2, -5.0],
                    half_width: 1.6,
                    sway_amplitude: 0.0,
                    sway_speed: 0.0,
                    phase: 0.0,
                },
            ],
            obstacles: vec![LaneObstacleSpec::iptables_bar(0.0, 2.5, 2.0, 0.9)],
            crates: vec![
                PowerUpCrateSpec {
                    kind: PowerUpKind::TeeTwinStream,
                    pos: [-4.6, 3.0],
                    hp: 45.0,
                },
                PowerUpCrateSpec {
                    kind: PowerUpKind::NiceOverclock,
                    pos: [4.5, -3.0],
                    hp: 55.0,
                },
            ],
        }
    }
}

struct LaneObstacleSpec;

impl LaneObstacleSpec {
    fn iptables_bar(x: f32, y: f32, sway_amp: f32, sway_speed: f32) -> ObstacleSpec {
        ObstacleSpec {
            pos: [x, y],
            half_extents: [1.5, 0.45],
            sway_amplitude: sway_amp,
            sway_speed,
            phase: 0.0,
        }
    }
}

/// Spawns all entities for a level into the simulation world.
pub fn spawn_level(
    commands: &mut Commands,
    level: &LevelDef,
    config: &SimConfig,
    stats: &mut MatchStats,
    powerups: &mut ActivePowerUps,
) {
    *stats = MatchStats {
        level_index: 1,
        ..Default::default()
    };
    *powerups = ActivePowerUps::default();

    commands.spawn(PlayerLauncher::default());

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
}
