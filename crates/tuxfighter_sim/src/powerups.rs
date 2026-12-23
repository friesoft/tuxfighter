use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    DefenderSentinel, DefenseGarrison, MatchStats, PlayerLauncher, PowerUpCrate, PowerUpKind,
    RepositoryUpgrades, SimConfig, SimFeedback, SimPosition, SwarmUnit, Team,
};
use crate::endless::EndlessRunState;
use crate::gates::SimRng;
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

/// Friendly units colliding with battlefield Package Crates immediately smash & collect them so
/// used power-ups cleanly vanish with a burst animation. Also periodically scrolls fresh supply
/// drops down the vertical lane during longer battles.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn resolve_powerup_crates(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    upgrades: Res<RepositoryUpgrades>,
    endless: Res<EndlessRunState>,
    season: Res<ActiveSeason>,
    mut rng: ResMut<SimRng>,
    mut garrison: ResMut<DefenseGarrison>,
    mut active: ResMut<ActivePowerUps>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    mut crates_q: Query<(Entity, &mut PowerUpCrate, &mut SimPosition)>,
    mut units_q: Query<(&mut SwarmUnit, &SimPosition), Without<PowerUpCrate>>,
    defenders_q: Query<&DefenderSentinel>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let dur_mult = upgrades.powerup_duration_mult() * endless.powerup_duration_mult();
    let golden_egg = season.modifiers().golden_egg_bonus;
    let mut triggered: Vec<(PowerUpKind, Vec2)> = Vec::new();
    let mut active_crates = 0_usize;

    for (crate_entity, mut crate_comp, mut crate_pos) in &mut crates_q {
        crate_pos.snapshot();
        // Gently scroll crates down the vertical lane so power-ups feel alive & moving.
        crate_pos.current.y += 0.42 * dt;
        if crate_pos.current.y > config.player_z - 2.6 {
            commands.entity(crate_entity).despawn();
            continue;
        }

        let mut collected = false;
        for (unit, unit_pos) in &units_q {
            if unit.team != Team::Friendly || unit.hp <= 0.0 {
                continue;
            }
            let dist_sq = unit_pos.current.distance_squared(crate_pos.current);
            let hit_r = unit.radius + crate_comp.radius + 0.35;
            if dist_sq <= hit_r * hit_r {
                crate_comp.hp = 0.0;
                collected = true;
                break;
            }
        }

        if collected || crate_comp.hp <= 0.0 {
            triggered.push((crate_comp.kind, crate_pos.current));
            commands.entity(crate_entity).despawn();
        } else {
            active_crates += 1;
        }
    }

    // Periodic scrolling supply drop down the vertical cyber highway during active battles.
    garrison.supply_drop_timer -= dt;
    if garrison.supply_drop_timer <= 0.0 {
        garrison.supply_drop_timer = 15.0;
        if active_crates < 2 {
            let kinds = [
                PowerUpKind::NiceOverclock,
                PowerUpKind::TeeTwinStream,
                PowerUpKind::ChmodGiant,
                PowerUpKind::LivepatchDrop,
                PowerUpKind::IptablesFreeze,
                PowerUpKind::KillallPing,
            ];
            let kind = kinds[rng.0.random_range(0..kinds.len())];
            let x = rng
                .0
                .random_range(-(config.lane_half_width - 1.8)..(config.lane_half_width - 1.8));
            commands.spawn((
                PowerUpCrate {
                    kind,
                    hp: 1.0,
                    max_hp: 1.0,
                    radius: 0.78,
                },
                SimPosition::new(Vec2::new(x, config.enemy_base_z + 5.0)),
            ));
        }
    }

    let mut occupied = vec![false; garrison.max_slots];
    for d in &defenders_q {
        if d.slot_index < occupied.len() {
            occupied[d.slot_index] = true;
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
                // Livepatch supply crate also deploys a fresh Defender Sentinel if a slot is open!
                if let Some(slot) = DefenseGarrison::pick_open_slot(&occupied, garrison.max_slots) {
                    occupied[slot] = true;
                    let def_pos = DefenseGarrison::slot_position(slot, garrison.max_slots, &config);
                    commands.spawn((DefenderSentinel::new(slot, true), SimPosition::new(def_pos)));
                    feedback.write(SimFeedback::DefenderDeployed { pos: def_pos });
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

        // Every collected crate also accelerates Defender Garrison build-up!
        garrison.reinforce_progress = garrison.reinforce_progress.saturating_add(3);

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
