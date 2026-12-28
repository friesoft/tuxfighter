use bevy::prelude::*;

use crate::components::{
    BossKind, DefenseGarrison, EnemyAiRole, EnemyAiState, EnemyAttackKind, EnemyProjectile,
    MatchState, MatchStats, PlayerLauncher, RepositoryUpgrades, SimConfig, SimFeedback,
    SimPosition, SimVelocity, SwarmUnit, Team, UnitKind,
};
use crate::powerups::ActivePowerUps;

/// Drives tactical enemy steering (evasive weaving around the player's fire line),
/// telegraphed counter-fire bolts from Drones/Elites/Bosses, and Boss 66% / 33% phase splits!
#[allow(clippy::too_many_arguments)]
pub fn step_enemy_ai_and_counterfire(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    upgrades: Res<RepositoryUpgrades>,
    powerups: Res<ActivePowerUps>,
    launcher_q: Query<&PlayerLauncher>,
    mut enemies_q: Query<(
        &mut SwarmUnit,
        &mut SimPosition,
        &mut SimVelocity,
        Option<&mut EnemyAiState>,
    )>,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let Ok(launcher) = launcher_q.single() else {
        return;
    };
    let player_x = launcher.x;
    let cf_mult = upgrades.difficulty.counterfire_rate_mult();
    let freeze_mult = if powerups.is_enemies_frozen() {
        0.45
    } else {
        1.0
    };

    let mut escort_spawns: Vec<(UnitKind, Vec2, f32, EnemyAiRole)> = Vec::new();
    let mut fired_bolts: Vec<(Vec2, Vec2, f32, bool, EnemyAttackKind, bool)> = Vec::new();
    let mut hazard_spawns: Vec<(Vec2, f32, f32)> = Vec::new();
    let alive_enemy_count = enemies_q
        .iter()
        .filter(|(u, _, _, _)| u.team == Team::Enemy && u.hp > 0.0)
        .count();

    for (mut unit, mut pos, mut vel, ai_opt) in &mut enemies_q {
        if unit.team != Team::Enemy || unit.hp <= 0.0 {
            continue;
        }
        let Some(mut ai) = ai_opt else {
            continue;
        };

        let chill_mult = if unit.chill_timer > 0.0 { 0.50 } else { 1.0 };
        let eff_dt = dt * freeze_mult * chill_mult;
        let lv_extra = unit.level.saturating_sub(1) as f32;
        let special_rate_mult = (1.0 + 0.07 * lv_extra).min(1.40);
        let max_x = (config.lane_half_width - unit.radius - 0.85).max(1.2);
        let in_combat_lane =
            pos.current.y > config.enemy_base_z + 2.0 && pos.current.y < config.player_z - 3.5;

        // 0. Unique per-archetype passive & active abilities!
        if in_combat_lane {
            match unit.kind {
                UnitKind::PacketSiphonLeech => {
                    unit.hp = (unit.hp + 8.0 * eff_dt).min(unit.max_hp);
                }
                UnitKind::ZeroDaySpecter => {
                    unit.special_cooldown -= eff_dt * special_rate_mult;
                    if unit.special_cooldown <= 0.0 {
                        unit.special_cooldown = 3.4;
                        let side = if pos.current.x > player_x { 1.0 } else { -1.0 };
                        let next_x = pos.current.x - side * 2.8;
                        pos.current.x = if next_x.abs() > max_x {
                            (pos.current.x + side * 2.8).clamp(-max_x, max_x)
                        } else {
                            next_x
                        };
                        unit.attack_anim_timer = 0.38;
                        fired_bolts.push((
                            pos.current + Vec2::new(0.0, 0.6),
                            Vec2::new(0.0, 12.2),
                            0.34,
                            false,
                            EnemyAttackKind::GlitchSpear,
                            false,
                        ));
                        feedback.write(SimFeedback::EnemyFired {
                            pos: pos.current + Vec2::new(0.0, 0.6),
                            kind: EnemyAttackKind::GlitchSpear,
                        });
                    }
                }
                UnitKind::BotnetHiveNode => {
                    unit.special_cooldown -= eff_dt * special_rate_mult;
                    if unit.special_cooldown <= 0.0 {
                        unit.special_cooldown = 5.5;
                        if alive_enemy_count + escort_spawns.len() < config.max_units_per_team {
                            unit.attack_anim_timer = 0.42;
                            let off = if (elapsed * 3.0).sin() >= 0.0 {
                                1.15
                            } else {
                                -1.15
                            };
                            escort_spawns.push((
                                UnitKind::TelemetryDrone,
                                Vec2::new(
                                    (pos.current.x + off).clamp(-max_x, max_x),
                                    pos.current.y + 0.85,
                                ),
                                0.0,
                                EnemyAiRole::Flanker,
                            ));
                        }
                    }
                }
                UnitKind::BufferOverflowRam => {
                    if pos.current.y > config.player_z - 12.0 {
                        vel.0.y = unit.speed * 1.55 * freeze_mult * chill_mult;
                    }
                }
                UnitKind::DnsPoisonSpore => {
                    unit.special_cooldown -= eff_dt * special_rate_mult;
                    if unit.special_cooldown <= 0.0 {
                        unit.special_cooldown = 4.8;
                        unit.attack_anim_timer = 0.45;
                        let target_x =
                            (player_x + (elapsed * 2.1).sin() * 1.2).clamp(-max_x, max_x);
                        let target_z = (config.player_z - 1.1).max(pos.current.y + 2.0);
                        hazard_spawns.push((Vec2::new(target_x, target_z), 2.0, 1.9));
                    }
                }
                _ => {}
            }
        }

        // 1. Tactical lateral steering for Flankers, Skirmishers & Artillery
        if in_combat_lane {
            match ai.role {
                EnemyAiRole::Flanker => {
                    let dx_fire = pos.current.x - player_x;
                    let dodge_dir = if pos.current.x.abs() > max_x - 0.65 {
                        -pos.current.x.signum()
                    } else if dx_fire.abs() < 2.6 {
                        if dx_fire >= 0.0 { 1.0 } else { -1.0 }
                    } else {
                        (elapsed * 2.2 + ai.strafe_phase).sin().signum()
                    };
                    let weave = (elapsed * 2.8 + ai.strafe_phase).sin() * 1.15;
                    let target_vx = (dodge_dir * 2.25 + weave) * freeze_mult * chill_mult;
                    vel.0.x = vel.0.x * 0.7 + target_vx * 0.3;
                    pos.current.x = (pos.current.x + target_vx * dt * 0.65).clamp(-max_x, max_x);
                }
                EnemyAiRole::Skirmisher => {
                    let dx_fire = pos.current.x - player_x;
                    let evade = if pos.current.x.abs() > max_x - 0.65 {
                        -pos.current.x.signum() * 1.85
                    } else if dx_fire.abs() < 2.4 {
                        (if dx_fire >= 0.0 { 1.0 } else { -1.0 }) * 1.85
                    } else {
                        0.0
                    };
                    let weave = (elapsed * 3.6 + ai.strafe_phase).sin() * 1.75;
                    let target_vx = (evade + weave) * freeze_mult * chill_mult;
                    vel.0.x = target_vx;
                    pos.current.x = (pos.current.x + target_vx * dt * 0.55).clamp(-max_x, max_x);
                }
                EnemyAiRole::Artillery => {
                    let desired_side = if ai.strafe_phase.sin() >= 0.0 {
                        (config.lane_half_width * 0.45).min(max_x)
                    } else {
                        -(config.lane_half_width * 0.45).min(max_x)
                    };
                    let target_vx = ((desired_side - pos.current.x).clamp(-1.8, 1.8))
                        * freeze_mult
                        * chill_mult;
                    vel.0.x = target_vx;
                    pos.current.x = (pos.current.x + target_vx * dt * 0.35).clamp(-max_x, max_x);
                }
                EnemyAiRole::Vanguard => {}
            }
        }

        // 2. Telegraphed enemy counter-fire from Drones, Elites, Shield Breakers & signature Boss volleys
        let (base_cd, bolt_speed, bolt_radius, is_boss, attack_kind, is_breaker) = match unit.kind {
            UnitKind::TelemetryDrone | UnitKind::PacketSiphonLeech => {
                (4.2, 10.2, 0.30, false, EnemyAttackKind::DroneLaser, false)
            }
            UnitKind::Root2ShellElite => {
                (3.2, 11.8, 0.38, false, EnemyAttackKind::GlitchSpear, false)
            }
            UnitKind::CryptoMinerRig | UnitKind::RansomwareWarden => {
                (3.6, 11.2, 0.38, false, EnemyAttackKind::ShieldBreaker, true)
            }
            UnitKind::Boss(BossKind::KernelVortex | BossKind::CloudHydra) => {
                let phase_boost = 1.0 - (ai.boss_phase as f32) * 0.16;
                (
                    2.3 * phase_boost,
                    12.8,
                    0.46,
                    true,
                    EnemyAttackKind::ShieldBreaker,
                    true,
                )
            }
            UnitKind::Boss(_) => {
                let phase_boost = 1.0 - (ai.boss_phase as f32) * 0.16;
                (
                    2.4 * phase_boost,
                    12.6,
                    0.48,
                    true,
                    EnemyAttackKind::BossPlasma,
                    false,
                )
            }
            _ => (0.0, 0.0, 0.0, false, EnemyAttackKind::DroneLaser, false),
        };
        if base_cd > 0.0
            && pos.current.y > config.enemy_base_z + 2.0
            && pos.current.y < config.player_z - 4.5
        {
            let fire_rate_mult = (1.0 + 0.08 * lv_extra).min(1.45);
            ai.fire_cooldown -= eff_dt * cf_mult * fire_rate_mult;
            if ai.fire_cooldown <= 0.0 {
                ai.fire_cooldown = base_cd;
                unit.attack_anim_timer = 0.45;
                let muzzle_origin = pos.current + Vec2::new(0.0, 0.72);
                let to_player =
                    Vec2::new(player_x - pos.current.x, config.player_z - pos.current.y);
                let dir = to_player.normalize_or(Vec2::Y);
                let base_vel = Vec2::new((dir.x * bolt_speed).clamp(-5.2, 5.2), bolt_speed);

                match unit.kind {
                    UnitKind::Boss(BossKind::SpiderMech) => {
                        for side in [-0.95_f32, 0.95] {
                            let origin = muzzle_origin + Vec2::new(side, 0.0);
                            fired_bolts.push((
                                origin,
                                base_vel,
                                bolt_radius * 0.88,
                                true,
                                EnemyAttackKind::DroneLaser,
                                false,
                            ));
                            feedback.write(SimFeedback::EnemyFired {
                                pos: origin,
                                kind: EnemyAttackKind::DroneLaser,
                            });
                        }
                    }
                    UnitKind::Boss(BossKind::Root2ShellOverlord) => {
                        for spread_x in [-2.4_f32, 0.0, 2.4] {
                            let vel_vec = Vec2::new(
                                (base_vel.x + spread_x).clamp(-6.8, 6.8),
                                bolt_speed * 0.96,
                            );
                            fired_bolts.push((
                                muzzle_origin,
                                vel_vec,
                                bolt_radius * 0.85,
                                true,
                                EnemyAttackKind::GlitchSpear,
                                false,
                            ));
                        }
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: EnemyAttackKind::GlitchSpear,
                        });
                    }
                    UnitKind::Boss(BossKind::KernelVortex) => {
                        for spread_x in [-2.6_f32, 0.0, 2.6] {
                            let vel_vec = Vec2::new(
                                (base_vel.x + spread_x).clamp(-7.0, 7.0),
                                bolt_speed * 0.96,
                            );
                            fired_bolts.push((
                                muzzle_origin,
                                vel_vec,
                                bolt_radius * 0.86,
                                true,
                                EnemyAttackKind::ShieldBreaker,
                                true,
                            ));
                        }
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: EnemyAttackKind::ShieldBreaker,
                        });
                    }
                    UnitKind::Boss(BossKind::CloudHydra) => {
                        for side in [-1.1_f32, 1.1] {
                            let origin = muzzle_origin + Vec2::new(side, 0.0);
                            fired_bolts.push((
                                origin,
                                base_vel,
                                bolt_radius * 0.84,
                                true,
                                EnemyAttackKind::DroneLaser,
                                false,
                            ));
                        }
                        fired_bolts.push((
                            muzzle_origin,
                            base_vel * 1.05,
                            bolt_radius * 0.92,
                            true,
                            EnemyAttackKind::ShieldBreaker,
                            true,
                        ));
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: EnemyAttackKind::ShieldBreaker,
                        });
                    }
                    UnitKind::TelemetryDrone | UnitKind::PacketSiphonLeech if unit.level >= 3 => {
                        for spread_x in [-1.05_f32, 1.05] {
                            let vel_vec =
                                Vec2::new((base_vel.x + spread_x).clamp(-6.2, 6.2), bolt_speed);
                            fired_bolts.push((
                                muzzle_origin,
                                vel_vec,
                                bolt_radius,
                                is_boss,
                                attack_kind,
                                is_breaker,
                            ));
                        }
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: attack_kind,
                        });
                    }
                    UnitKind::Root2ShellElite
                    | UnitKind::CryptoMinerRig
                    | UnitKind::RansomwareWarden
                        if unit.level >= 4 =>
                    {
                        for spread_x in [-1.35_f32, 1.35] {
                            let vel_vec = Vec2::new(
                                (base_vel.x + spread_x).clamp(-6.8, 6.8),
                                bolt_speed * 1.08,
                            );
                            fired_bolts.push((
                                muzzle_origin,
                                vel_vec,
                                bolt_radius,
                                is_boss,
                                attack_kind,
                                is_breaker,
                            ));
                        }
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: attack_kind,
                        });
                    }
                    _ => {
                        fired_bolts.push((
                            muzzle_origin,
                            base_vel,
                            bolt_radius,
                            is_boss,
                            attack_kind,
                            is_breaker,
                        ));
                        feedback.write(SimFeedback::EnemyFired {
                            pos: muzzle_origin,
                            kind: attack_kind,
                        });
                    }
                }
            }
        }

        // 3. Boss 66% and 33% HP phase escalations spawning flanker escorts!
        if let UnitKind::Boss(boss_kind) = unit.kind {
            let hp_frac = (unit.hp / unit.max_hp.max(1.0)).clamp(0.0, 1.0);
            let (flank_a, flank_b, vanguard) = match boss_kind {
                BossKind::KernelVortex => (
                    UnitKind::ZeroDaySpecter,
                    UnitKind::PacketSiphonLeech,
                    UnitKind::RansomwareWarden,
                ),
                BossKind::CloudHydra => (
                    UnitKind::ForkBombImp,
                    UnitKind::PacketSiphonLeech,
                    UnitKind::CryptoMinerRig,
                ),
                _ => (
                    UnitKind::TelemetryDrone,
                    UnitKind::TelemetryDrone,
                    UnitKind::DrmLock,
                ),
            };
            if ai.boss_phase == 0 && hp_frac <= 0.66 {
                ai.boss_phase = 1;
                stats.last_advisory = Some("BOSS PHASE 2 — ESCORT FLANK!".to_string());
                stats.advisory_timer = 2.8;
                feedback.write(SimFeedback::CveAdvisory {
                    cve_id: "BOSS-P2".to_string(),
                    headline: "BOSS PHASE 2 — ESCORT FLANK!".to_string(),
                });
                escort_spawns.push((
                    flank_a,
                    Vec2::new(
                        (pos.current.x - 2.6).clamp(-max_x, max_x),
                        pos.current.y + 0.6,
                    ),
                    unit.max_hp * 0.045,
                    EnemyAiRole::Flanker,
                ));
                escort_spawns.push((
                    flank_b,
                    Vec2::new(
                        (pos.current.x + 2.6).clamp(-max_x, max_x),
                        pos.current.y + 0.6,
                    ),
                    unit.max_hp * 0.045,
                    EnemyAiRole::Flanker,
                ));
                escort_spawns.push((
                    vanguard,
                    Vec2::new(pos.current.x.clamp(-max_x, max_x), pos.current.y + 1.2),
                    unit.max_hp * 0.065,
                    EnemyAiRole::Vanguard,
                ));
            } else if ai.boss_phase == 1 && hp_frac <= 0.33 {
                ai.boss_phase = 2;
                stats.last_advisory = Some("BOSS ENRAGED — PHASE 3!".to_string());
                stats.advisory_timer = 2.8;
                feedback.write(SimFeedback::CveAdvisory {
                    cve_id: "BOSS-P3".to_string(),
                    headline: "BOSS ENRAGED — PHASE 3!".to_string(),
                });
                escort_spawns.push((
                    flank_a,
                    Vec2::new(
                        (pos.current.x - 3.2).clamp(-max_x, max_x),
                        pos.current.y + 0.8,
                    ),
                    unit.max_hp * 0.05,
                    EnemyAiRole::Flanker,
                ));
                escort_spawns.push((
                    flank_b,
                    Vec2::new(
                        (pos.current.x + 3.2).clamp(-max_x, max_x),
                        pos.current.y + 0.8,
                    ),
                    unit.max_hp * 0.05,
                    EnemyAiRole::Flanker,
                ));
                escort_spawns.push((
                    vanguard,
                    Vec2::new(pos.current.x.clamp(-max_x, max_x), pos.current.y + 1.4),
                    unit.max_hp * 0.08,
                    EnemyAiRole::Vanguard,
                ));
            }
        }
    }

    for (origin, velocity, radius, is_boss_shot, attack_kind, shield_breaker) in fired_bolts {
        commands.spawn((
            EnemyProjectile {
                radius,
                lifetime: 3.6,
                is_boss_shot,
                attack_kind,
                shield_breaker,
            },
            SimPosition::new(origin),
            SimVelocity(velocity),
        ));
    }

    for (hpos, radius, fuse) in hazard_spawns {
        commands.spawn((
            crate::components::BossHazardZone {
                radius,
                fuse_remaining: fuse,
                max_fuse: fuse,
            },
            SimPosition::new(hpos),
        ));
    }

    for (idx, (kind, spawn_pos, hp_override, role)) in escort_spawns.into_iter().enumerate() {
        let mut escort = SwarmUnit::spawn_stats(Team::Enemy, kind, false, idx as f32 * 1.4);
        let scaled_hp = hp_override.max(escort.max_hp * 0.85);
        escort.hp = scaled_hp;
        escort.max_hp = scaled_hp;
        let spd = escort.speed;
        commands.spawn((
            escort,
            EnemyAiState {
                role,
                fire_cooldown: 2.8 + idx as f32 * 0.6,
                strafe_phase: idx as f32 * 2.1,
                boss_phase: 0,
            },
            SimPosition::new(spawn_pos),
            SimVelocity(Vec2::new(0.0, spd)),
        ));
    }
}

/// Moves enemy counter-fire projectiles `+Z` toward the player's Tux Squad and resolves hits
/// (Shield Breaker bolts drain active shield/hardened timers on impact!).
#[allow(clippy::too_many_arguments)]
pub fn step_enemy_projectiles(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut garrison: ResMut<DefenseGarrison>,
    launcher_q: Query<&PlayerLauncher>,
    mut bolts_q: Query<(Entity, &mut EnemyProjectile, &mut SimPosition, &SimVelocity)>,
    mut cars_q: Query<
        (&mut crate::components::CivilianCar, &SimPosition),
        Without<EnemyProjectile>,
    >,
    mut next_state: ResMut<NextState<MatchState>>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let squad_pos = launcher_q
        .single()
        .ok()
        .map(|l| Vec2::new(l.x, config.player_z - 0.85));
    let squad_r = garrison.squad_collision_radius();

    for (ent, mut bolt, mut pos, vel) in &mut bolts_q {
        pos.snapshot();
        pos.current += vel.0 * dt;
        bolt.lifetime -= dt;

        if bolt.lifetime <= 0.0 || pos.current.y > config.player_z + 2.5 {
            commands.entity(ent).despawn();
            continue;
        }

        let mut blocked_by_car = false;
        for (mut car, cpos) in &mut cars_q {
            if car.rescuing {
                continue;
            }
            if crate::combat::segment_aabb_hit(
                pos.previous,
                pos.current,
                cpos.current,
                car.half_extents,
                bolt.radius,
            ) {
                car.hit_flash = 0.18;
                car.blocked_shots = car.blocked_shots.saturating_add(1);
                feedback.write(SimFeedback::ProjectileHit {
                    pos: pos.current,
                    positive: true,
                });
                commands.entity(ent).despawn();
                blocked_by_car = true;
                break;
            }
        }
        if blocked_by_car {
            continue;
        }

        if let Some(spos) = squad_pos
            && garrison.active_count > 0
        {
            let hit_r = squad_r + bolt.radius;
            if spos.distance_squared(pos.current) <= hit_r * hit_r {
                commands.entity(ent).despawn();
                if garrison.is_shield_active() || garrison.hardened_timer > 0.0 {
                    if bolt.shield_breaker {
                        garrison.shield_active_timer =
                            (garrison.shield_active_timer - 1.8).max(0.0);
                        garrison.hardened_timer = (garrison.hardened_timer - 1.8).max(0.0);
                    }
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: spos,
                        enemy_pos: pos.current,
                        defender_fell: false,
                    });
                } else {
                    garrison.active_count = garrison.active_count.saturating_sub(1);
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: spos,
                        enemy_pos: pos.current,
                        defender_fell: true,
                    });
                    if garrison.active_count == 0 {
                        next_state.set(MatchState::KernelPanic);
                    }
                }
            }
        }
    }
}
