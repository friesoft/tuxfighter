use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::{
    DefenseGarrison, Gate, GateKind, HeroId, MatchStats, PlayerInputState, PlayerLauncher,
    SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team, UnitKind,
};
use crate::endless::{EndlessRunState, KernelModule};

/// Active Primary + optional Partner Hero selected by the player.
#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct HeroLoadout {
    pub primary: HeroId,
    pub partner: Option<HeroId>,
    pub unlocked_heroes: Vec<HeroId>,
}

impl Default for HeroLoadout {
    fn default() -> Self {
        Self {
            primary: HeroId::CuteTux,
            partner: Some(HeroId::Ferris),
            unlocked_heroes: vec![HeroId::CuteTux, HeroId::Ferris],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TeamUpKind {
    RustInTheKernel,
    GoroutineForkBomb,
    WaylandPlasmaSurge,
    OpenCanvas,
    ZeroCopyDaemonBlitz,
    UpstreamMerge,
}

impl TeamUpKind {
    pub fn for_pair(primary: HeroId, partner: Option<HeroId>) -> Option<Self> {
        let partner = partner?;
        if primary == partner {
            return None;
        }
        let pair = (primary, partner);
        Some(match pair {
            (HeroId::CuteTux, HeroId::Ferris) | (HeroId::Ferris, HeroId::CuteTux) => {
                TeamUpKind::RustInTheKernel
            }
            (HeroId::CuteTux, HeroId::Gopher) | (HeroId::Gopher, HeroId::CuteTux) => {
                TeamUpKind::GoroutineForkBomb
            }
            (HeroId::CuteTux, HeroId::Konqi) | (HeroId::Konqi, HeroId::CuteTux) => {
                TeamUpKind::WaylandPlasmaSurge
            }
            (HeroId::CuteTux, HeroId::Wilber) | (HeroId::Wilber, HeroId::CuteTux) => {
                TeamUpKind::OpenCanvas
            }
            (HeroId::Ferris, HeroId::Beastie) | (HeroId::Beastie, HeroId::Ferris) => {
                TeamUpKind::ZeroCopyDaemonBlitz
            }
            _ => TeamUpKind::UpstreamMerge,
        })
    }

    pub fn display_name(self) -> &'static str {
        match self {
            TeamUpKind::RustInTheKernel => "Rust in the Kernel",
            TeamUpKind::GoroutineForkBomb => "Goroutine Fork Bomb",
            TeamUpKind::WaylandPlasmaSurge => "Wayland Plasma Surge",
            TeamUpKind::OpenCanvas => "Open Canvas",
            TeamUpKind::ZeroCopyDaemonBlitz => "Zero-Copy Daemon Blitz",
            TeamUpKind::UpstreamMerge => "Upstream Merge",
        }
    }
}

/// Passive bonuses derived from the equipped Hero + Partner Team-Up.
#[derive(Debug, Clone, Copy)]
pub struct LoadoutModifiers {
    pub fire_rate_mult: f32,
    pub speed_mult: f32,
    pub charge_mult: f32,
    pub memory_safe: bool,
    pub spawn_hardened: bool,
    pub reveal_trojans: bool,
    pub team_up: Option<TeamUpKind>,
}

impl HeroLoadout {
    pub fn modifiers(&self) -> LoadoutModifiers {
        let mut mods = LoadoutModifiers {
            fire_rate_mult: 1.0,
            speed_mult: 1.0,
            charge_mult: 1.0,
            memory_safe: false,
            spawn_hardened: false,
            reveal_trojans: false,
            team_up: TeamUpKind::for_pair(self.primary, self.partner),
        };

        let mut apply_hero = |hero: HeroId, scale: f32| match hero {
            HeroId::CuteTux => mods.charge_mult += 0.12 * scale,
            HeroId::Ferris => mods.memory_safe = true,
            HeroId::Konqi => mods.speed_mult += 0.14 * scale,
            HeroId::Gopher => mods.fire_rate_mult += 0.16 * scale,
            HeroId::Wilber => mods.reveal_trojans = true,
            HeroId::Beastie => {
                mods.fire_rate_mult += 0.08 * scale;
                mods.speed_mult += 0.08 * scale;
            }
        };

        apply_hero(self.primary, 1.0);
        if let Some(partner) = self.partner {
            apply_hero(partner, 0.5);
        }

        if let Some(team_up) = mods.team_up {
            match team_up {
                TeamUpKind::RustInTheKernel => {
                    mods.memory_safe = true;
                    mods.spawn_hardened = true;
                }
                TeamUpKind::GoroutineForkBomb => {
                    mods.fire_rate_mult += 0.15;
                }
                TeamUpKind::WaylandPlasmaSurge => {
                    mods.speed_mult += 0.10;
                }
                TeamUpKind::OpenCanvas => {
                    mods.reveal_trojans = true;
                }
                TeamUpKind::ZeroCopyDaemonBlitz => {
                    mods.speed_mult += 0.18;
                }
                TeamUpKind::UpstreamMerge => {
                    mods.charge_mult += 0.20;
                }
            }
        }

        mods
    }

    pub fn swarm_unit_kind(&self) -> UnitKind {
        match self.primary {
            HeroId::Ferris => UnitKind::MiniFerris,
            HeroId::Konqi | HeroId::Beastie => UnitKind::RollingTux,
            HeroId::CuteTux | HeroId::Gopher | HeroId::Wilber => UnitKind::MiniTux,
        }
    }
}

/// Triggers the primary Hero Champion or Duo Team-Up Ultimate when charged.
#[allow(clippy::too_many_arguments)]
pub fn handle_ultimate_trigger(
    mut commands: Commands,
    mut input: ResMut<PlayerInputState>,
    loadout: Res<HeroLoadout>,
    endless: Res<EndlessRunState>,
    config: Res<SimConfig>,
    mut garrison: ResMut<DefenseGarrison>,
    mut launcher_q: Query<&mut PlayerLauncher>,
    mut units_q: Query<(&mut SwarmUnit, &mut SimPosition)>,
    mut gates_q: Query<&mut Gate>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    if !input.trigger_ultimate {
        return;
    }
    input.trigger_ultimate = false;

    let Ok(mut launcher) = launcher_q.single_mut() else {
        return;
    };
    if launcher.ultimate_charge < launcher.ultimate_max {
        return;
    }
    launcher.ultimate_charge = 0.0;
    launcher.recoil = 1.0;

    let spawn_pos = Vec2::new(launcher.x, config.player_z - 2.6);
    let mods = loadout.modifiers();
    stats.teamup_activations += 1;

    // Launch the Partner Hero (or Primary Champion if solo) as an active combat assist mate!
    let active_mate = loadout.partner.unwrap_or(loadout.primary);
    let mut champ =
        SwarmUnit::spawn_stats(Team::Friendly, UnitKind::Champion(active_mate), true, 0.0);
    champ.speed *= mods.speed_mult * endless.speed_mult();
    champ.max_hp *= endless.hp_mult();
    champ.hp = champ.max_hp;
    commands.spawn((
        champ,
        SimPosition::new(spawn_pos),
        SimVelocity(Vec2::new(0.0, -3.5)),
    ));
    stats.friendly_spawned += 1;

    // Trigger Team-Up Duo effect if a partner is equipped.
    if let Some(team_up) = mods.team_up {
        match team_up {
            TeamUpKind::RustInTheKernel => {
                garrison.hardened_timer = garrison.hardened_timer.max(12.0);
                garrison.active_count = (garrison.active_count + 4).min(garrison.max_slots);
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.hardened = true;
                        unit.hp = (unit.hp + 20.0).min(unit.max_hp * 1.35);
                    }
                }
            }
            TeamUpKind::GoroutineForkBomb => {
                garrison.active_count = (garrison.active_count + 6).min(garrison.max_slots);
                feedback.write(SimFeedback::DefenderDeployed { pos: spawn_pos });
            }
            TeamUpKind::WaylandPlasmaSurge => {
                // Cleanse all Trojan XZ gates and knock back enemies.
                for mut gate in &mut gates_q {
                    if let GateKind::TrojanXz {
                        ref mut cleansed, ..
                    } = gate.kind
                    {
                        *cleansed = true;
                        gate.pulse_timer = 0.6;
                    }
                }
                for (mut unit, mut pos) in &mut units_q {
                    if unit.team == Team::Enemy && unit.hp > 0.0 {
                        let applied = unit.hp.min(35.0);
                        unit.hp -= 35.0;
                        stats.teamup_damage_dealt += applied;
                        if unit.hp <= 0.0 {
                            stats.teamup_kills += 1;
                        }
                        pos.current.y = (pos.current.y - 2.2).max(config.enemy_base_z + 1.0);
                    }
                }
            }
            TeamUpKind::OpenCanvas => {
                // Repaint all red hazard gates into friendly green gates for 5 seconds!
                for mut gate in &mut gates_q {
                    if matches!(gate.kind, GateKind::Subtract(_) | GateKind::Divide(_)) {
                        gate.repainted_timer = 5.0;
                        gate.pulse_timer = 0.6;
                    }
                }
            }
            TeamUpKind::ZeroCopyDaemonBlitz => {
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.speed *= 1.35;
                        unit.dps *= 1.35;
                    }
                }
            }
            TeamUpKind::UpstreamMerge => {
                let primary_champ = SwarmUnit::spawn_stats(
                    Team::Friendly,
                    UnitKind::Champion(loadout.primary),
                    true,
                    1.5,
                );
                commands.spawn((
                    primary_champ,
                    SimPosition::new(Vec2::new(
                        (launcher.x + 1.4)
                            .clamp(-config.lane_half_width + 1.0, config.lane_half_width - 1.0),
                        config.player_z - 2.6,
                    )),
                    SimVelocity(Vec2::new(0.0, -3.5)),
                ));
                stats.friendly_spawned += 1;
            }
        }

        // Endless Kernel Module: DoubleSudo triggers a second shockwave & Rolling Tux squad!
        let double_sudo_stacks = endless.module_count(KernelModule::DoubleSudo);
        if double_sudo_stacks > 0 {
            let shock_dmg = 28.0 * double_sudo_stacks as f32;
            for (mut unit, mut pos) in &mut units_q {
                if unit.team == Team::Enemy && unit.hp > 0.0 {
                    let applied = unit.hp.min(shock_dmg);
                    unit.hp -= shock_dmg;
                    stats.teamup_damage_dealt += applied;
                    if unit.hp <= 0.0 {
                        stats.teamup_kills += 1;
                    }
                    pos.current.y = (pos.current.y - 1.8).max(config.enemy_base_z + 1.0);
                }
            }
            for offset in [-1.5_f32, 0.0, 1.5] {
                let x = (launcher.x + offset)
                    .clamp(-config.lane_half_width + 0.6, config.lane_half_width - 0.6);
                let u = SwarmUnit::spawn_stats(Team::Friendly, UnitKind::RollingTux, true, offset);
                commands.spawn((
                    u,
                    SimPosition::new(Vec2::new(x, config.player_z - 0.9)),
                    SimVelocity(Vec2::new(0.0, -6.8)),
                ));
                stats.friendly_spawned += 1;
            }
        }

        let headline = format!("TEAM-UP: {}!", team_up.display_name());
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 3.2;
        feedback.write(SimFeedback::TeamUpUnleashed {
            title: headline,
            team_up: Some(team_up),
        });
    } else {
        let headline = format!("SUDO CHAMPION: {}!", loadout.primary.display_name());
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 2.6;
        feedback.write(SimFeedback::TeamUpUnleashed {
            title: headline,
            team_up: None,
        });
    }
}
