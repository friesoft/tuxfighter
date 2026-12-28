use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    BossHazardZone, BossModifier, DefenseGarrison, EnemyAiRole, EnemyAiState, EnemyBase,
    ExplosiveBarrel, GoldenLootBug, MatchStats, PlayerLauncher, RepositoryUpgrades, RollingBomb,
    RunPerkKind, RunPerks, SimConfig, SimFeedback, SimPosition, SimVelocity, SwarmUnit, Team,
    TutorialState, UnitKind, WaveDirector, WavePerkDraft,
};
use crate::endless::EndlessRunState;
use crate::gates::SimRng;
use crate::powerups::ActivePowerUps;

#[derive(bevy::ecs::system::SystemParam)]
pub struct WaveRes<'w> {
    pub time: Res<'w, Time<Fixed>>,
    pub config: Res<'w, SimConfig>,
    pub upgrades: Res<'w, RepositoryUpgrades>,
    pub powerups: Res<'w, ActivePowerUps>,
    pub tutorial: Res<'w, TutorialState>,
    pub endless: Res<'w, EndlessRunState>,
    pub garrison: Res<'w, DefenseGarrison>,
    pub perks: Res<'w, RunPerks>,
    pub rng: ResMut<'w, SimRng>,
    pub director: ResMut<'w, WaveDirector>,
    pub perk_draft: ResMut<'w, WavePerkDraft>,
    pub stats: ResMut<'w, MatchStats>,
}

/// Drives multi-wave stage escalation, tactical enemy formations (Shield Phalanx, Pincer Flank,
/// Blitz Rush), heavy mid-wave Juggernauts (`KernelOgre` / `BloatwareCube`), CVE elites,
/// Explosive Barrels, Golden Loot Bug chases, between-wave Perk Card drafts, and mobile 3D Bosses!
pub fn spawn_enemy_waves(
    mut commands: Commands,
    mut res: WaveRes,
    mut base_q: Query<(&mut EnemyBase, &SimPosition)>,
    mut units_q: Query<(&mut SwarmUnit, &mut SimPosition), Without<EnemyBase>>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let config = &res.config;
    let upgrades = &res.upgrades;
    let powerups = &res.powerups;
    let tutorial = &res.tutorial;
    let endless = &res.endless;
    let garrison = &res.garrison;
    let perks = &res.perks;
    let rng = &mut res.rng;
    let director = &mut res.director;
    let perk_draft = &mut res.perk_draft;
    let stats = &mut res.stats;

    let freeze_mult = if powerups.is_enemies_frozen() {
        0.45
    } else {
        1.0
    };
    let dt = res.time.delta_secs() * freeze_mult;
    let spawn_mult = upgrades.difficulty.spawn_rate_mult();
    let mut enemy_count = units_q
        .iter()
        .filter(|(u, _)| u.team == Team::Enemy)
        .count();

    if director.active {
        let horizon_pos = Vec2::new(0.0, config.enemy_base_z);
        let max_active_enemies = (12 + director.stage_index.min(10)).clamp(14, 22);
        let weapon_adapt_mult = if director.stage_index >= 5 {
            1.0 + (garrison.weapon.tier().saturating_sub(2) as f32 * 0.07).min(0.28)
        } else {
            1.0
        };
        let wave_hp_mult = match director.current_wave {
            1 => director.enemy_hp_scale * 0.72,
            2 => director.enemy_hp_scale * 0.92,
            w => director.enemy_hp_scale * (1.04 + (w.saturating_sub(3) as f32) * 0.16),
        } * weapon_adapt_mult;
        let base_lv = director.enemy_level.max(1);
        let promo_bonus = if director.stage_index >= 3 && director.current_wave >= 3 {
            1_u8
        } else {
            0_u8
        };

        if !director.boss_spawned {
            // Spawn Explosive Red Barrels periodically near enemy waves for chain-reaction fun!
            director.barrel_timer -= dt;
            if director.barrel_timer <= 0.0 {
                director.barrel_timer = rng.0.random_range(7.5..11.0);
                let bx = rng
                    .0
                    .random_range(-(config.lane_half_width - 1.5)..(config.lane_half_width - 1.5));
                commands.spawn((
                    ExplosiveBarrel::default(),
                    SimPosition::new(Vec2::new(bx, config.enemy_base_z + 2.2)),
                ));
            }

            // Spawn the Golden Loot Bug once during Wave 2 for a frantic chase mini-event!
            if !director.loot_bug_spawned
                && director.current_wave >= 2
                && director.wave_elapsed >= 3.0
                && !tutorial.active
            {
                director.loot_bug_spawned = true;
                let dir_x = if rng.0.random_bool(0.5) { 1.0 } else { -1.0 };
                let start_x = -dir_x * (config.lane_half_width - 1.4);
                commands.spawn((
                    GoldenLootBug {
                        dir_x,
                        ..Default::default()
                    },
                    SimPosition::new(Vec2::new(start_x, config.enemy_base_z + 4.5)),
                ));
                stats.last_advisory =
                    Some("GOLDEN LOOT BUG! Blast it for +85c & Weapon Up!".to_string());
                stats.advisory_timer = 3.0;
            }

            director.wave_elapsed += dt;
            if director.wave_elapsed >= director.wave_duration {
                if director.current_wave < director.total_waves {
                    let completed_wave = director.current_wave;
                    director.current_wave += 1;
                    director.wave_elapsed = 0.0;

                    let wave_num = director.current_wave;
                    let total = director.total_waves;
                    let headline = if base_lv >= 2 {
                        format!("WAVE {wave_num}/{total} · LV.{base_lv} — Heavy Hostiles Pushing!")
                    } else {
                        format!("WAVE {wave_num}/{total} — Heavy Hostiles Pushing!")
                    };
                    stats.last_advisory = Some(headline);
                    stats.advisory_timer = 2.6;

                    // Between waves, offer 3 to 5 visual Perk Cards scaling with campaign progression!
                    let should_draft = completed_wave == 1
                        || completed_wave == 2
                        || (director.total_waves >= 8 && completed_wave == 4);
                    if !tutorial.active && should_draft {
                        let pick_count = WavePerkDraft::option_count_for_stage(
                            director.stage_index,
                            endless.active,
                        );
                        let mut pool = RunPerkKind::ALL.to_vec();
                        let mut picks = Vec::with_capacity(pick_count);
                        for _ in 0..pick_count {
                            if pool.is_empty() {
                                break;
                            }
                            let idx = rng.0.random_range(0..pool.len());
                            picks.push(pool.swap_remove(idx));
                        }
                        perk_draft.open(completed_wave, picks);
                    }

                    // Send a guaranteed big heavy enemy pushing down the lane between waves!
                    if enemy_count < max_active_enemies.min(config.max_units_per_team) {
                        enemy_count += 1;
                        let big_kind = if wave_num >= 2 {
                            UnitKind::KernelOgre
                        } else {
                            UnitKind::BloatwareCube
                        };
                        spawn_scaled_enemy(
                            &mut commands,
                            horizon_pos,
                            big_kind,
                            wave_hp_mult * 1.15,
                            base_lv.saturating_add(promo_bonus).min(12),
                            config,
                            &mut rng.0,
                        );
                    }
                } else {
                    // Final wave completed -> Spawn the animated mobile 3D Stage Boss scaled to squad power!
                    director.boss_spawned = true;
                    director.boss_defeated = false;
                    let boss_kind = director.boss_kind;
                    let squad_factor =
                        0.85 + 0.30 * crate::crowd::squad_dps_multiplier(garrison.active_count);
                    let perk_factor = 1.0 + (perks.picked.len() as f32) * 0.12;
                    let boss_hp = (3400.0 + (director.stage_index as f32) * 950.0)
                        * director.enemy_hp_scale
                        * squad_factor
                        * perk_factor;
                    director.boss_hp = boss_hp;
                    director.boss_max_hp = boss_hp;
                    director.boss_shield_hp = 0.0;
                    director.boss_shield_max = 0.0;
                    director.boss_shield_timer = 5.0;
                    director.boss_split_done = false;

                    let mut boss_unit =
                        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Boss(boss_kind), false, 0.0);
                    boss_unit.level = base_lv;
                    boss_unit.hp = boss_hp;
                    boss_unit.max_hp = boss_hp;
                    let spd = boss_unit.speed;
                    commands.spawn((
                        boss_unit,
                        EnemyAiState {
                            role: EnemyAiRole::Vanguard,
                            fire_cooldown: 2.2,
                            strafe_phase: 0.0,
                            boss_phase: 0,
                        },
                        SimPosition::new(Vec2::new(0.0, config.enemy_base_z + 1.2)),
                        SimVelocity(Vec2::new(0.0, spd)),
                    ));
                    enemy_count += 1;

                    let headline = format!("FINAL BOSS: {}!", boss_kind.display_name());
                    stats.last_advisory = Some(headline);
                    stats.advisory_timer = 3.6;
                    feedback.write(SimFeedback::BossSpawned { kind: boss_kind });
                }
            }

            // Regular tactical wave spawns (Shield Phalanx, Pincer Flank, Blitz Rush) with anti-clutter cap
            director.spawn_timer -= dt * spawn_mult.sqrt();
            if director.spawn_timer <= 0.0 {
                if enemy_count >= max_active_enemies {
                    director.spawn_timer = 0.75;
                } else {
                    let speed_up = 1.0 - (director.current_wave.saturating_sub(1) as f32) * 0.04;
                    director.spawn_timer = (director.spawn_interval * speed_up.max(0.72)
                        / spawn_mult.max(0.7))
                    .clamp(2.5, 4.0);
                    let base_count = (director.wave_size
                        + director.current_wave.saturating_sub(1) / 2)
                        .min(8) as f32;
                    let count = ((base_count * spawn_mult.sqrt()).round() as usize)
                        .clamp(3, 8)
                        .min(max_active_enemies.saturating_sub(enemy_count));
                    let formation = rng.0.random_range(0..3_u8);
                    match formation {
                        // Formation 0: Shield Phalanx (armored Vanguard front row, Artillery back row)
                        0 => {
                            let front = (count / 2).max(1);
                            for i in 0..count {
                                if enemy_count >= config.max_units_per_team {
                                    break;
                                }
                                enemy_count += 1;
                                let is_front = i < front;
                                let lane_idx = if is_front { i } else { i - front };
                                let lane_total = if is_front { front } else { count - front };
                                let frac = if lane_total > 1 {
                                    lane_idx as f32 / (lane_total - 1) as f32 - 0.5
                                } else {
                                    0.0
                                };
                                let x = frac * (config.lane_half_width * 1.45);
                                let z = horizon_pos.y + if is_front { 2.0 } else { 0.4 };
                                let (kind, role) = if is_front {
                                    (
                                        if director.current_wave >= 3 && i == 0 {
                                            if director.stage_index >= 9 {
                                                UnitKind::BufferOverflowRam
                                            } else if director.stage_index >= 6 {
                                                UnitKind::RansomwareWarden
                                            } else {
                                                UnitKind::KernelOgre
                                            }
                                        } else if director.stage_index >= 3 && i == 1 {
                                            UnitKind::CryptoMinerRig
                                        } else {
                                            UnitKind::DrmLock
                                        },
                                        EnemyAiRole::Vanguard,
                                    )
                                } else if director.stage_index >= 5 && i % 3 == 0 {
                                    (UnitKind::DnsPoisonSpore, EnemyAiRole::Artillery)
                                } else if director.stage_index >= 2 && i % 2 == 0 {
                                    (UnitKind::PacketSiphonLeech, EnemyAiRole::Artillery)
                                } else {
                                    (UnitKind::TelemetryDrone, EnemyAiRole::Artillery)
                                };
                                let unit_lv = if is_front {
                                    base_lv.saturating_add(promo_bonus).min(12)
                                } else if director.stage_index >= 7 && i % 4 == 0 {
                                    base_lv.saturating_add(1).min(12)
                                } else {
                                    base_lv
                                };
                                spawn_formation_enemy(
                                    &mut commands,
                                    Vec2::new(x, z),
                                    kind,
                                    role,
                                    wave_hp_mult,
                                    unit_lv,
                                    config,
                                    &mut rng.0,
                                );
                            }
                        }
                        // Formation 1: Pincer Flank (left & right edge wings sweeping inward)
                        1 => {
                            for i in 0..count {
                                if enemy_count >= config.max_units_per_team {
                                    break;
                                }
                                enemy_count += 1;
                                let side = if i % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
                                let rank = (i / 2) as f32;
                                let x = side * (config.lane_half_width - 1.2 - rank * 0.45);
                                let z = horizon_pos.y + 0.6 + rank * 1.15;
                                let kind = if i < 2 && director.current_wave >= 2 {
                                    if director.stage_index >= 6 {
                                        UnitKind::BotnetHiveNode
                                    } else {
                                        UnitKind::BloatwareCube
                                    }
                                } else if director.stage_index >= 4 && i % 3 == 0 {
                                    UnitKind::ZeroDaySpecter
                                } else if director.current_wave >= 2 && i % 2 == 1 {
                                    UnitKind::ForkBombImp
                                } else {
                                    UnitKind::TelemetryDrone
                                };
                                let unit_lv = if director.stage_index >= 7 && i % 4 == 0 {
                                    base_lv.saturating_add(1).min(12)
                                } else {
                                    base_lv
                                };
                                spawn_formation_enemy(
                                    &mut commands,
                                    Vec2::new(x, z),
                                    kind,
                                    EnemyAiRole::Flanker,
                                    wave_hp_mult,
                                    unit_lv,
                                    config,
                                    &mut rng.0,
                                );
                            }
                        }
                        // Formation 2: Blitz Rush (staggered diagonal echelon of fast Skirmishers)
                        _ => {
                            for i in 0..count {
                                if enemy_count >= config.max_units_per_team {
                                    break;
                                }
                                enemy_count += 1;
                                let frac = if count > 1 {
                                    i as f32 / (count - 1) as f32 - 0.5
                                } else {
                                    0.0
                                };
                                let x = frac * (config.lane_half_width * 1.55);
                                let z = horizon_pos.y + 0.6 + (i as f32) * 0.55;
                                let kind = if i % 4 == 0 && director.stage_index >= 4 {
                                    UnitKind::ZeroDaySpecter
                                } else if i % 3 == 0 {
                                    UnitKind::DrmLock
                                } else if i % 3 == 1 && director.current_wave >= 2 {
                                    UnitKind::ForkBombImp
                                } else if director.stage_index >= 2 && i % 5 == 2 {
                                    UnitKind::PacketSiphonLeech
                                } else {
                                    UnitKind::TelemetryDrone
                                };
                                let unit_lv = if director.stage_index >= 7 && i % 4 == 0 {
                                    base_lv.saturating_add(1).min(12)
                                } else {
                                    base_lv
                                };
                                spawn_formation_enemy(
                                    &mut commands,
                                    Vec2::new(x, z),
                                    kind,
                                    EnemyAiRole::Skirmisher,
                                    wave_hp_mult,
                                    unit_lv,
                                    config,
                                    &mut rng.0,
                                );
                            }
                        }
                    }
                }
            }

            // Dedicated mid-wave big Juggernaut push so heavy armored units regularly charge through!
            director.juggernaut_timer -= dt;
            if director.juggernaut_timer <= 0.0 {
                director.juggernaut_timer =
                    (13.5 - director.current_wave.saturating_sub(1) as f32 * 0.5).clamp(8.5, 14.0);
                if enemy_count < max_active_enemies.min(config.max_units_per_team) {
                    enemy_count += 1;
                    let roll: f32 = rng.0.random_range(0.0..1.0);
                    let heavy_kind = if director.stage_index >= 9 && roll < 0.30 {
                        UnitKind::BufferOverflowRam
                    } else if director.stage_index >= 7 && roll < 0.50 {
                        UnitKind::RansomwareWarden
                    } else if director.stage_index >= 6 && roll < 0.66 {
                        UnitKind::BotnetHiveNode
                    } else if director.stage_index >= 5 && roll < 0.78 {
                        UnitKind::DnsPoisonSpore
                    } else if director.stage_index >= 3 && roll < 0.88 {
                        UnitKind::CryptoMinerRig
                    } else if director.current_wave == 1 && roll < 0.94 {
                        UnitKind::BloatwareCube
                    } else {
                        UnitKind::KernelOgre
                    };
                    spawn_scaled_enemy(
                        &mut commands,
                        horizon_pos,
                        heavy_kind,
                        wave_hp_mult * 1.1,
                        base_lv.saturating_add(promo_bonus).min(12),
                        config,
                        &mut rng.0,
                    );
                }
            }
        } else if !director.boss_defeated {
            // Boss is active: spawn light escort waves while keeping arena readable!
            director.spawn_timer -= dt;
            if director.spawn_timer <= 0.0 {
                director.spawn_timer = 6.2;
                let escort_count = (director.wave_size / 2).clamp(2, 4);
                for _ in 0..escort_count {
                    if enemy_count >= max_active_enemies.min(config.max_units_per_team) {
                        break;
                    }
                    enemy_count += 1;
                    let kind = if rng.0.random_bool(0.55) {
                        UnitKind::TelemetryDrone
                    } else {
                        UnitKind::DrmLock
                    };
                    spawn_scaled_enemy(
                        &mut commands,
                        horizon_pos,
                        kind,
                        wave_hp_mult,
                        base_lv,
                        config,
                        &mut rng.0,
                    );
                }
            }

            // Trigger stage CVE boss modifier (Heartbleed / Log4Shell) during Boss battle.
            if director.boss_modifier != BossModifier::None {
                director.boss_timer -= dt;
                if director.boss_timer <= 0.0 {
                    director.boss_timer = 10.5;
                    trigger_boss_modifier(
                        director.boss_modifier,
                        &mut commands,
                        config,
                        &mut rng.0,
                        &mut enemy_count,
                        &mut units_q,
                        stats,
                        &mut feedback,
                    );
                }
            }
        }

        // Periodic CVE elite spawn (Root2Shell or Dirty Wrap) while waves or boss are active.
        if !director.boss_defeated {
            director.cve_timer -= dt;
            if director.cve_timer <= 0.0 {
                director.cve_timer = director.cve_interval;
                if enemy_count < max_active_enemies.min(config.max_units_per_team) {
                    enemy_count += 1;
                    let spawn_root2shell = rng.0.random_bool(0.52);
                    let (kind, cve_id, headline) = if spawn_root2shell {
                        (
                            UnitKind::Root2ShellElite,
                            "CVE-2025-55182",
                            "[CVSS 10.0] Root2Shell Elite Incoming!".to_string(),
                        )
                    } else {
                        (
                            UnitKind::DirtyWrapUnpriv,
                            "CVE-2026-145930",
                            "[ADVISORY] Dirty Wrap uid=1000 Spotted!".to_string(),
                        )
                    };
                    spawn_scaled_enemy(
                        &mut commands,
                        horizon_pos,
                        kind,
                        wave_hp_mult,
                        base_lv.saturating_add(promo_bonus).min(12),
                        config,
                        &mut rng.0,
                    );
                    stats.last_advisory = Some(headline.clone());
                    stats.advisory_timer = 3.0;
                    feedback.write(SimFeedback::CveAdvisory {
                        cve_id: cve_id.to_string(),
                        headline,
                    });
                }
            }

            // regreSSHion (CVE-2024-6387) SIGALRM surge wave (capped for readability!).
            director.regresshion_timer -= dt;
            if director.regresshion_timer <= 0.0 {
                director.regresshion_timer = director.regresshion_interval;
                let surge_count = (4 + director.stage_index / 3).clamp(4, 7);
                for _ in 0..surge_count {
                    if enemy_count >= max_active_enemies.min(config.max_units_per_team) {
                        break;
                    }
                    enemy_count += 1;
                    spawn_scaled_enemy(
                        &mut commands,
                        horizon_pos,
                        UnitKind::TelemetryDrone,
                        wave_hp_mult,
                        base_lv,
                        config,
                        &mut rng.0,
                    );
                }
                let headline = "[SIGALRM] regreSSHion Surge Wave!".to_string();
                stats.last_advisory = Some(headline.clone());
                stats.advisory_timer = 2.6;
                feedback.write(SimFeedback::CveAdvisory {
                    cve_id: "CVE-2024-6387".to_string(),
                    headline,
                });
            }
        }

        return;
    }

    // Legacy EnemyBase fallback (used by standalone headless unit tests).
    let Ok((mut base, base_pos)) = base_q.single_mut() else {
        return;
    };

    base.spawn_timer -= dt;
    if base.spawn_timer <= 0.0 {
        base.spawn_timer = base.spawn_interval;
        for _ in 0..base.wave_size {
            if enemy_count >= config.max_units_per_team {
                break;
            }
            enemy_count += 1;
            let roll: f32 = rng.0.random();
            let kind = if roll < 0.55 {
                UnitKind::TelemetryDrone
            } else if roll < 0.85 {
                UnitKind::DrmLock
            } else {
                UnitKind::BloatwareCube
            };
            spawn_scaled_enemy(
                &mut commands,
                base_pos.current,
                kind,
                1.0,
                1,
                config,
                &mut rng.0,
            );
        }
    }

    base.cve_timer -= dt;
    if base.cve_timer <= 0.0 {
        base.cve_timer = base.cve_interval;
        if enemy_count < config.max_units_per_team {
            let spawn_root2shell = rng.0.random_bool(0.5);
            let (kind, cve_id, headline) = if spawn_root2shell {
                (
                    UnitKind::Root2ShellElite,
                    "CVE-2025-55182",
                    "[CVSS 10.0] Root2Shell Elite Incoming!".to_string(),
                )
            } else {
                (
                    UnitKind::DirtyWrapUnpriv,
                    "CVE-2026-145930",
                    "[ADVISORY] Dirty Wrap uid=1000 Spotted!".to_string(),
                )
            };
            spawn_scaled_enemy(
                &mut commands,
                base_pos.current,
                kind,
                1.0,
                1,
                config,
                &mut rng.0,
            );
            stats.last_advisory = Some(headline.clone());
            stats.advisory_timer = 3.2;
            feedback.write(SimFeedback::CveAdvisory {
                cve_id: cve_id.to_string(),
                headline,
            });
        }
    }

    base.regresshion_timer -= dt;
    if base.regresshion_timer <= 0.0 {
        base.regresshion_timer = base.regresshion_interval;
        let surge_count = (base.wave_size + 4).min(12);
        for _ in 0..surge_count {
            if enemy_count >= config.max_units_per_team {
                break;
            }
            enemy_count += 1;
            spawn_scaled_enemy(
                &mut commands,
                base_pos.current,
                UnitKind::TelemetryDrone,
                1.0,
                1,
                config,
                &mut rng.0,
            );
        }
        let headline = "[SIGALRM] regreSSHion Surge Wave!".to_string();
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 2.8;
        feedback.write(SimFeedback::CveAdvisory {
            cve_id: "CVE-2024-6387".to_string(),
            headline,
        });
    }

    if base.boss_modifier != BossModifier::None {
        base.boss_timer -= dt;
        if base.boss_timer <= 0.0 {
            base.boss_timer = 10.5;
            trigger_boss_modifier(
                base.boss_modifier,
                &mut commands,
                config,
                &mut rng.0,
                &mut enemy_count,
                &mut units_q,
                stats,
                &mut feedback,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn trigger_boss_modifier(
    modifier: BossModifier,
    commands: &mut Commands,
    config: &SimConfig,
    rng: &mut rand_chacha::ChaCha8Rng,
    enemy_count: &mut usize,
    units_q: &mut Query<(&mut SwarmUnit, &mut SimPosition), Without<EnemyBase>>,
    stats: &mut MatchStats,
    feedback: &mut MessageWriter<SimFeedback>,
) {
    let trigger_heartbleed = matches!(
        modifier,
        BossModifier::HeartbleedLeak | BossModifier::MultiCveCitadel
    );
    let trigger_log4shell = matches!(
        modifier,
        BossModifier::Log4ShellShockwave | BossModifier::MultiCveCitadel
    );

    if trigger_heartbleed {
        for side in [-1.0_f32, 1.0] {
            for i in 0..2 {
                if *enemy_count >= config.max_units_per_team {
                    break;
                }
                *enemy_count += 1;
                let leak_pos =
                    Vec2::new(side * (config.lane_half_width - 0.6), -4.0 + i as f32 * 1.4);
                let u = SwarmUnit::spawn_stats(
                    Team::Enemy,
                    UnitKind::TelemetryDrone,
                    false,
                    rng.random_range(0.0..std::f32::consts::TAU),
                );
                let speed = u.speed;
                commands.spawn((
                    u,
                    SimPosition::new(leak_pos),
                    SimVelocity(Vec2::new(-side * 1.2, speed)),
                ));
            }
        }
        let headline = "[CVE-2014-0160] Heartbleed Memory Buffer Leak!".to_string();
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 2.8;
        feedback.write(SimFeedback::CveAdvisory {
            cve_id: "CVE-2014-0160".to_string(),
            headline,
        });
    }

    if trigger_log4shell {
        for (mut unit, mut pos) in units_q.iter_mut() {
            if unit.team == Team::Friendly
                && !unit.hardened
                && !matches!(unit.kind, UnitKind::Champion(_))
            {
                unit.hp -= 8.0;
                pos.current.y = (pos.current.y + 2.4).min(config.player_z - 1.2);
            }
        }
        let headline = "[CVE-2021-44228] Log4Shell ${jndi} Shockwave!".to_string();
        stats.last_advisory = Some(headline.clone());
        stats.advisory_timer = 2.8;
        feedback.write(SimFeedback::CveAdvisory {
            cve_id: "CVE-2021-44228".to_string(),
            headline,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_formation_enemy(
    commands: &mut Commands,
    raw_pos: Vec2,
    kind: UnitKind,
    role: EnemyAiRole,
    hp_scale: f32,
    enemy_level: u8,
    config: &SimConfig,
    rng: &mut rand_chacha::ChaCha8Rng,
) {
    let phase = rng.random_range(0.0..std::f32::consts::TAU);
    let mut unit = SwarmUnit::spawn_stats(Team::Enemy, kind, false, phase);
    unit.apply_enemy_level(enemy_level, hp_scale);

    let max_x = (config.lane_half_width - unit.radius - 0.85).max(1.2);
    let pos = Vec2::new(raw_pos.x.clamp(-max_x, max_x), raw_pos.y);
    let speed = unit.speed;
    commands.spawn((
        unit,
        EnemyAiState {
            role,
            fire_cooldown: rng.random_range(2.2..4.4),
            strafe_phase: phase,
            boss_phase: 0,
        },
        SimPosition::new(pos),
        SimVelocity(Vec2::new(0.0, speed)),
    ));
}

fn spawn_scaled_enemy(
    commands: &mut Commands,
    horizon_pos: Vec2,
    kind: UnitKind,
    hp_scale: f32,
    enemy_level: u8,
    config: &SimConfig,
    rng: &mut rand_chacha::ChaCha8Rng,
) {
    let spread = (config.lane_half_width - 1.2).max(2.2);
    let offset_x = rng.random_range(-spread..spread);
    let pos = Vec2::new(
        horizon_pos.x + offset_x,
        horizon_pos.y + 0.6 + rng.random_range(0.0..1.1),
    );
    let role = match kind {
        UnitKind::TelemetryDrone | UnitKind::UafEcho => EnemyAiRole::Skirmisher,
        UnitKind::Root2ShellElite => EnemyAiRole::Artillery,
        _ => EnemyAiRole::Vanguard,
    };
    spawn_formation_enemy(
        commands,
        pos,
        kind,
        role,
        hp_scale,
        enemy_level,
        config,
        rng,
    );
}

/// Spawns and resolves telegraphed, dodgeable Boss Hazard Zones on the player's lane!
/// Steering out of the crimson warning ring before detonation awards a `DODGED! +15` Flow bonus.
#[allow(clippy::too_many_arguments)]
pub fn tick_boss_hazard_zones(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    mut director: ResMut<WaveDirector>,
    mut garrison: ResMut<DefenseGarrison>,
    mut stats: ResMut<MatchStats>,
    launcher_q: Query<&PlayerLauncher>,
    mut zones_q: Query<(Entity, &mut BossHazardZone, &SimPosition)>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let player_x = launcher_q.single().map(|l| l.x).unwrap_or(0.0);
    let squad_pos = Vec2::new(player_x, config.player_z - 0.85);

    // 1. Distinct Stage Boss mechanics + telegraphed crimson strike ring while Boss is alive!
    if director.active && director.boss_spawned && !director.boss_defeated {
        let boss_style = director.stage_index % 3;
        let cadence_mult = if director.enemy_level >= 5 {
            0.78
        } else if director.enemy_level >= 3 {
            0.88
        } else {
            1.0
        };
        director.boss_shield_timer -= dt;

        // Style 1 (Stage 1, 4, 7, 10): Boss Shield Core — burst through to trigger stagger damage!
        if boss_style == 1 && director.boss_shield_hp <= 0.0 && director.boss_shield_timer <= 0.0 {
            director.boss_shield_timer = 11.5 * cadence_mult;
            let shield = (240.0 + director.stage_index as f32 * 45.0) * director.enemy_hp_scale;
            director.boss_shield_hp = shield;
            director.boss_shield_max = shield;
            stats.last_advisory =
                Some("BOSS SHIELD UP! Focus fire to shatter its core!".to_string());
            stats.advisory_timer = 2.6;
        }

        // Style 2 (Stage 2, 5, 8): Rolling Bowling Bombs with clear dodge lanes!
        if boss_style == 2 && director.boss_shield_timer <= 0.0 {
            director.boss_shield_timer = 5.4 * cadence_mult;
            let gap_x = player_x.clamp(-config.lane_half_width + 2.5, config.lane_half_width - 2.5);
            for offset in [-3.4_f32, 3.4] {
                let bx = (gap_x + offset)
                    .clamp(-config.lane_half_width + 1.1, config.lane_half_width - 1.1);
                commands.spawn((
                    RollingBomb::default(),
                    SimPosition::new(Vec2::new(bx, config.enemy_base_z + 2.6)),
                ));
            }
            stats.last_advisory = Some("BOSS BOMBS! Dodge the gaps or shoot them!".to_string());
            stats.advisory_timer = 2.2;
        }

        // Universal Phase 2 climactic surge at <= 50% Boss HP (shield pulse for all, plus clones on Style 0)!
        if !director.boss_split_done
            && director.boss_max_hp > 1.0
            && director.boss_hp > 0.0
            && director.boss_hp <= director.boss_max_hp * 0.50
        {
            director.boss_split_done = true;
            if director.boss_shield_hp <= 0.0 {
                let phase2_shield =
                    (260.0 + director.stage_index as f32 * 50.0) * director.enemy_hp_scale;
                director.boss_shield_hp = phase2_shield;
                director.boss_shield_max = phase2_shield;
            }
            if boss_style == 0 {
                for sx in [-2.6_f32, 2.6] {
                    let mut clone =
                        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, sx);
                    clone.hp *= 0.85 * director.enemy_hp_scale;
                    clone.max_hp = clone.hp;
                    let spd = clone.speed;
                    commands.spawn((
                        clone,
                        SimPosition::new(Vec2::new(sx, -2.0)),
                        SimVelocity(Vec2::new(0.0, spd)),
                    ));
                }
                stats.last_advisory =
                    Some("PHASE 2! Boss Shield + 2 Mini-Bosses joined!".to_string());
            } else {
                stats.last_advisory = Some("PHASE 2! Boss raised an emergency shield!".to_string());
            }
            stats.advisory_timer = 3.0;
        }

        director.juggernaut_timer -= dt;
        if director.juggernaut_timer <= 0.0 && zones_q.iter().len() < 2 {
            director.juggernaut_timer = 5.2 * cadence_mult;
            let clamped_x =
                player_x.clamp(-config.lane_half_width + 2.4, config.lane_half_width - 2.4);
            commands.spawn((
                BossHazardZone {
                    radius: 2.35,
                    fuse_remaining: 1.55,
                    max_fuse: 1.55,
                },
                SimPosition::new(Vec2::new(clamped_x, config.player_z - 0.85)),
            ));
        }
    }

    // 2. Tick active hazard zones -> detonate & reward clean dodges!
    for (ent, mut zone, pos) in &mut zones_q {
        zone.fuse_remaining -= dt;
        if zone.fuse_remaining <= 0.0 {
            let dist = squad_pos.distance(pos.current);
            if dist <= zone.radius + 0.35 && garrison.active_count > 0 {
                if garrison.is_shield_active() {
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: squad_pos,
                        enemy_pos: pos.current,
                        defender_fell: false,
                    });
                } else {
                    let loss = if garrison.hardened_timer > 0.0 { 1 } else { 2 };
                    garrison.active_count = garrison.active_count.saturating_sub(loss).max(1);
                    stats.flow_streak = 0;
                    feedback.write(SimFeedback::DefenderClash {
                        defender_pos: squad_pos,
                        enemy_pos: pos.current,
                        defender_fell: true,
                    });
                }
            } else {
                stats.commits_earned += 15 * stats.flow_mult();
                stats.flow_streak = stats.flow_streak.saturating_add(4);
                feedback.write(SimFeedback::GateTriggered {
                    pos: squad_pos,
                    label: "DODGED! +15".to_string(),
                    positive: true,
                });
            }
            commands.entity(ent).despawn();
        }
    }
}
