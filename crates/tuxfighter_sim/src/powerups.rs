use bevy::prelude::*;

use crate::components::{
    MatchStats, PlayerLauncher, PowerUpCrate, PowerUpKind, RepositoryUpgrades, SimFeedback,
    SimPosition, SwarmUnit, Team,
};
use crate::endless::EndlessRunState;
use crate::seasons::ActiveSeason;

/// Active timed mid-match power-up buffs.
#[derive(Resource, Debug, Default, Clone)]
pub struct ActivePowerUps {
    pub overclock_secs: f32,
    pub twin_stream_secs: f32,
    pub giant_swarm_secs: f32,
    pub enemy_freeze_secs: f32,
}

impl ActivePowerUps {
    pub fn fire_rate_multiplier(&self) -> f32 {
        if self.overclock_secs > 0.0 { 2.0 } else { 1.0 }
    }

    pub fn is_twin_stream(&self) -> bool {
        self.twin_stream_secs > 0.0
    }

    pub fn is_giant_swarm(&self) -> bool {
        self.giant_swarm_secs > 0.0
    }

    pub fn is_enemies_frozen(&self) -> bool {
        self.enemy_freeze_secs > 0.0
    }
}

pub fn tick_powerups(time: Res<Time<Fixed>>, mut active: ResMut<ActivePowerUps>) {
    let dt = time.delta_secs();
    active.overclock_secs = (active.overclock_secs - dt).max(0.0);
    active.twin_stream_secs = (active.twin_stream_secs - dt).max(0.0);
    active.giant_swarm_secs = (active.giant_swarm_secs - dt).max(0.0);
    active.enemy_freeze_secs = (active.enemy_freeze_secs - dt).max(0.0);
}

/// Friendly units colliding with battlefield Package Crates smash them open for Power-Ups.
#[allow(clippy::too_many_arguments)]
pub fn resolve_powerup_crates(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    upgrades: Res<RepositoryUpgrades>,
    endless: Res<EndlessRunState>,
    season: Res<ActiveSeason>,
    mut active: ResMut<ActivePowerUps>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    mut crates_q: Query<(Entity, &mut PowerUpCrate, &SimPosition)>,
    mut units_q: Query<(&mut SwarmUnit, &SimPosition)>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let dur_mult = upgrades.powerup_duration_mult() * endless.powerup_duration_mult();
    let golden_egg = season.modifiers().golden_egg_bonus;
    let mut triggered: Vec<(PowerUpKind, Vec2)> = Vec::new();

    for (crate_entity, mut crate_comp, crate_pos) in &mut crates_q {
        for (unit, unit_pos) in &units_q {
            if unit.team != Team::Friendly {
                continue;
            }
            let dist_sq = unit_pos.current.distance_squared(crate_pos.current);
            let hit_r = unit.radius + crate_comp.radius;
            if dist_sq <= hit_r * hit_r {
                crate_comp.hp -= unit.effective_dps() * dt * 2.2;
            }
        }

        if crate_comp.hp <= 0.0 {
            triggered.push((crate_comp.kind, crate_pos.current));
            commands.entity(crate_entity).despawn();
        }
    }

    for (kind, pos) in triggered {
        stats.crates_opened += 1;
        match kind {
            PowerUpKind::NiceOverclock => active.overclock_secs = 6.0 * dur_mult,
            PowerUpKind::TeeTwinStream => active.twin_stream_secs = 7.0 * dur_mult,
            PowerUpKind::ChmodGiant => {
                active.giant_swarm_secs = 6.0 * dur_mult;
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.max_hp *= 1.35;
                        unit.hp *= 1.35;
                    }
                }
            }
            PowerUpKind::LivepatchDrop => {
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.hardened = true;
                    }
                }
            }
            PowerUpKind::IptablesFreeze => active.enemy_freeze_secs = 4.5 * dur_mult,
            PowerUpKind::KillallPing => {
                let mut sum = Vec2::ZERO;
                let mut count = 0.0;
                for (unit, upos) in &units_q {
                    if unit.team == Team::Enemy {
                        sum += upos.current;
                        count += 1.0;
                    }
                }
                if count > 0.0 {
                    let target = sum / count;
                    for (mut unit, upos) in &mut units_q {
                        if unit.team == Team::Enemy && upos.current.distance_squared(target) <= 16.0
                        {
                            unit.hp -= 120.0;
                        }
                    }
                }
            }
        }

        if golden_egg {
            stats.commits_earned += 45;
            if let Ok(mut launcher) = launcher_q.single_mut() {
                launcher.ultimate_charge =
                    (launcher.ultimate_charge + 35.0).min(launcher.ultimate_max);
            }
            stats.last_advisory = Some(format!("GOLDEN EGG BONUS! +45 Commits & {}", kind.label()));
        } else {
            stats.last_advisory = Some(format!("POWER-UP: {}", kind.label()));
        }
        stats.advisory_timer = 2.6;
        feedback.write(SimFeedback::PowerUpActivated { kind, pos });
    }
}
