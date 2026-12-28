use bevy::prelude::*;
use tuxfighter_sim::components::{
    CronGear, DefenderSentinel, EnemyBase, Gate, LaneObstacle, MatchState, PlayerLauncher,
    PowerUpCrate, Projectile, SimConfig, SimPosition, SwarmUnit, Team, UnitKind,
};
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::render::{
    EnemyLimb, LauncherCommanderVisual, SpawnPopAnim, TuxFlipper, TuxFoot, is_flying_unit,
};

/// Marker on visual root entities synchronized with `PlayerLauncher` (the Tux Squad halo + Partner).
#[derive(Component)]
pub struct LauncherVisual;

/// Smoothly interpolates simulation transforms and drives rich procedural 3D animations
/// every render frame (60 / 90 / 120 / 144 / 240+ FPS) using `Time<Fixed>::overstep_fraction()`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interpolate_battle_transforms(
    fixed_time: Res<Time<Fixed>>,
    real_time: Res<Time>,
    state: Res<State<MatchState>>,
    config: Res<SimConfig>,
    powerups: Res<ActivePowerUps>,
    launcher_q: Query<&PlayerLauncher>,
    mut launcher_vis_q: Query<
        &mut Transform,
        (
            With<LauncherVisual>,
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<EnemyBase>,
            Without<CronGear>,
            Without<DefenderSentinel>,
            Without<LauncherCommanderVisual>,
        ),
    >,
    mut projectiles_q: Query<
        (
            &Projectile,
            &SimPosition,
            &tuxfighter_sim::components::SimVelocity,
            &mut Transform,
        ),
        (
            Without<SwarmUnit>,
            Without<DefenderSentinel>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<CronGear>,
            Without<LauncherVisual>,
        ),
    >,
    mut units_q: Query<
        (
            &SwarmUnit,
            &SimPosition,
            &mut Transform,
            Option<&mut SpawnPopAnim>,
        ),
        (Without<Projectile>, Without<DefenderSentinel>),
    >,
    mut defenders_q: Query<
        (&DefenderSentinel, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<PowerUpCrate>,
            Without<CronGear>,
            Without<LauncherVisual>,
            Without<LauncherCommanderVisual>,
        ),
    >,
    mut gates_q: Query<
        (&Gate, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<LaneObstacle>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
    mut obs_q: Query<
        (&LaneObstacle, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
    mut gears_q: Query<
        (&CronGear, &SimPosition, &mut Transform),
        (
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<DefenderSentinel>,
        ),
    >,
    mut crates_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<PowerUpCrate>,
            Without<SwarmUnit>,
            Without<Projectile>,
            Without<Gate>,
            Without<LaneObstacle>,
            Without<CronGear>,
            Without<DefenderSentinel>,
        ),
    >,
) {
    let alpha = fixed_time.overstep_fraction();
    let elapsed = real_time.elapsed_secs();
    let dt = real_time.delta_secs();
    let is_victory = *state.get() == MatchState::Victory;

    let mut squad_vx = 0.0_f32;
    let mut squad_recoil = 0.0_f32;
    if let Ok(launcher) = launcher_q.single() {
        let x = launcher.previous_x + (launcher.x - launcher.previous_x) * alpha;
        squad_vx = (launcher.x - launcher.previous_x) * 4.5;
        squad_recoil = launcher.recoil;
        if let Ok(mut tf) = launcher_vis_q.single_mut() {
            tf.translation = Vec3::new(x, 0.06, config.player_z - 0.85);
            tf.rotation = Quat::from_rotation_y(elapsed * 0.8);
        }
    }

    // 1. Interpolate glowing weapon shots with distinct per-weapon flight motion & silhouette scaling!
    for (bolt, sim_pos, vel, mut tf) in &mut projectiles_q {
        use tuxfighter_sim::components::WeaponKind;
        let p = sim_pos.interpolated(alpha);
        tf.translation = Vec3::new(p.x, 0.88, p.y);
        let yaw = (-vel.0.x).atan2(-vel.0.y);
        tf.rotation = match bolt.weapon {
            WeaponKind::SystemdMinigun => {
                Quat::from_rotation_y(yaw) * Quat::from_rotation_z(elapsed * 24.0 + p.x * 3.0)
            }
            _ => Quat::from_rotation_y(yaw),
        };
        let giant_s = if bolt.giant { 1.38 } else { 1.0 };
        let oc_scale = if bolt.overclocked {
            Vec3::new(1.22, 1.22, 1.55)
        } else {
            Vec3::ONE
        };
        tf.scale = match bolt.weapon {
            WeaponKind::GccRailgun => Vec3::new(0.92, 0.92, 1.48) * giant_s * oc_scale,
            WeaponKind::RmRfPlasma => {
                let pulse = 1.0 + (elapsed * 18.0 + p.x).sin() * 0.14;
                Vec3::splat(1.36 * pulse * giant_s) * oc_scale
            }
            WeaponKind::PingPistol => {
                let pulse = 1.0 + (elapsed * 22.0 + p.y).sin() * 0.16;
                Vec3::new(pulse, 0.72, pulse) * giant_s * oc_scale
            }
            WeaponKind::GrepTriSpread => Vec3::new(1.12, 0.95, 1.0) * giant_s * oc_scale,
            WeaponKind::SystemdMinigun | WeaponKind::ShPeaShooter => {
                Vec3::splat(giant_s) * oc_scale
            }
        };
    }

    // 2. Interpolate Enemy units, Heavy KernelOgres, Mobile 3D Bosses & Hero Champions.
    //    Walking/stomping units stay planted cleanly on the deck while skeletal clips drive their
    //    stride; flying air units hover at y=0.95..1.25 with gentle flight bob & banking roll!
    let giant_mult = if powerups.is_giant_swarm() { 1.25 } else { 1.0 };
    for (unit, sim_pos, mut tf, pop_opt) in &mut units_q {
        let p = sim_pos.interpolated(alpha);
        let is_boss = matches!(unit.kind, UnitKind::Boss(_));
        let is_friendly = unit.team == Team::Friendly;
        let flying = !is_friendly && is_flying_unit(unit.kind);
        let hover_phase = elapsed * if is_boss { 2.6 } else { 4.2 } + unit.anim_phase;
        let hover_bob = if flying {
            hover_phase.sin() * if is_boss { 0.16 } else { 0.12 }
        } else {
            0.0
        };
        let bank_tilt = if flying {
            (hover_phase * 0.85).cos() * 0.08
        } else {
            0.0
        };

        let strength_scale = 1.0 + ((unit.strength.saturating_sub(1)) as f32 * 0.08).min(0.65);
        let team_boost = if is_friendly { giant_mult } else { 1.0 };
        let base_scale = match unit.kind {
            UnitKind::Boss(_) => 2.55,
            UnitKind::Champion(_) => 2.25,
            UnitKind::KernelOgre => 1.92,
            UnitKind::BufferOverflowRam => 1.78,
            UnitKind::Root2ShellElite | UnitKind::DirtyWrapRoot => 1.65,
            UnitKind::RansomwareWarden => 1.62,
            UnitKind::BotnetHiveNode => 1.56,
            UnitKind::CryptoMinerRig => 1.48,
            UnitKind::CompiledTank | UnitKind::BloatwareCube => 1.38,
            UnitKind::PacketSiphonLeech | UnitKind::ZeroDaySpecter | UnitKind::DnsPoisonSpore => {
                1.15
            }
            UnitKind::ForkBombImp => 0.92,
            UnitKind::DirtyWrapUnpriv | UnitKind::UafEcho => 0.82,
            _ => 1.06,
        };

        let mut pop_vec = Vec3::ONE;
        if let Some(mut pop) = pop_opt
            && pop.age < pop.duration
        {
            pop.age = (pop.age + dt).min(pop.duration);
            let t = (pop.age / pop.duration).clamp(0.0, 1.0);
            let ease =
                1.0 - (1.0 - t).powi(3) + (t * std::f32::consts::PI).sin() * 0.22 * (1.0 - t);
            let squash = 1.0 + (t * std::f32::consts::TAU).sin() * 0.14 * (1.0 - t);
            pop_vec = Vec3::new(ease * squash, ease / squash.max(0.5), ease * squash);
        }

        let level_scale = if !is_friendly && !matches!(unit.kind, UnitKind::Boss(_)) {
            1.0 + (unit.level.saturating_sub(1) as f32).min(4.0) * 0.065
        } else {
            1.0
        };
        let s = base_scale * strength_scale * team_boost * level_scale;
        let (atk_z, atk_y, atk_pitch, atk_squash, hit_x) =
            if is_friendly && unit.attack_anim_timer > 0.0 {
                let frac = (unit.attack_anim_timer / 0.32).clamp(0.0, 1.0);
                let punch = (frac * std::f32::consts::PI).sin();
                (
                    -punch * 0.55,
                    punch * 0.26,
                    punch * 0.24,
                    Vec3::new(1.0 + punch * 0.14, 1.0 + punch * 0.10, 1.0 + punch * 0.16),
                    0.0,
                )
            } else if !is_friendly {
                let (e_z, e_pitch) = if unit.attack_anim_timer > 0.0 {
                    let frac = (unit.attack_anim_timer / 0.45).clamp(0.0, 1.0);
                    let lunge = (frac * std::f32::consts::PI).sin();
                    (lunge * 0.24, lunge * 0.24)
                } else {
                    (0.0, 0.0)
                };
                let (e_squash, e_shake) = if unit.hit_flash_timer > 0.0 {
                    let frac = (unit.hit_flash_timer / 0.12).clamp(0.0, 1.0);
                    let sxz = 1.0 + 0.16 * frac;
                    let sy = 1.0 - 0.16 * frac;
                    let shake = (elapsed * 95.0 + unit.anim_phase).sin() * 0.07 * frac;
                    (Vec3::new(sxz, sy, sxz), shake)
                } else {
                    (Vec3::ONE, 0.0)
                };
                (e_z, 0.0, e_pitch, e_squash, e_shake)
            } else {
                (0.0, 0.0, 0.0, Vec3::ONE, 0.0)
            };

        let ground_y = if flying { 1.05 + hover_bob } else { 0.03 };
        tf.translation = Vec3::new(p.x + hit_x, ground_y + atk_y, p.y + atk_z);
        // glTF exports Blender -Y forward to +Z; rotate friendly units by PI to face up-lane (-Z).
        let yaw = if is_friendly {
            std::f32::consts::PI
        } else {
            0.0
        };
        tf.rotation = Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(atk_pitch)
            * Quat::from_rotation_z(bank_tilt);
        tf.scale = pop_vec * atk_squash * s;
    }

    // 3. Animate Unified Hero Squad members: organic staggered waddle-march hop & hustle lean,
    //    steering yaw & banking roll, sky drop-in bounce, per-Tux firing recoil, intercept lunge & hit shake!
    let _ = (squad_vx, squad_recoil);
    for (member, sim_pos, mut tf) in &mut defenders_q {
        let p = sim_pos.interpolated(alpha);
        let phase = (member.slot_index as f32) * 1.15;
        let cadence = 10.6 + ((member.slot_index % 5) as f32 - 2.0) * 0.42;
        let member_vx = ((sim_pos.current.x - sim_pos.previous.x)
            / fixed_time.timestep().as_secs_f32().max(0.008))
        .clamp(-14.0, 14.0);
        let member_bank = (member_vx * 0.042).clamp(-0.24, 0.24);
        let steer_yaw = (-member_vx * 0.024).clamp(-0.20, 0.20);
        let fire_frac = (member.fire_recoil / 0.24).clamp(0.0, 1.0);
        let recoil_pop = (fire_frac * std::f32::consts::PI).sin();

        let (drop_y, squash_y, squash_xz) = if member.deploy_timer > 0.0 {
            let frac = (member.deploy_timer / 0.55).clamp(0.0, 1.0);
            if frac > 0.35 {
                let fall = ((frac - 0.35) / 0.65).powi(2);
                (fall * 3.2, 1.0 + fall * 0.20, 1.0 - fall * 0.10)
            } else {
                let rebound = (frac / 0.35 * std::f32::consts::PI).sin();
                (0.0, 1.0 - rebound * 0.22, 1.0 + rebound * 0.18)
            }
        } else {
            (0.0, 1.0, 1.0)
        };

        let lunge_offset = if member.lunge_timer > 0.0 {
            let frac = (member.lunge_timer / 0.26).clamp(0.0, 1.0);
            let punch = (frac * std::f32::consts::PI).sin();
            let dir = (member.lunge_target - p).clamp_length_max(1.5);
            Vec3::new(dir.x * punch * 0.65, punch * 0.22, dir.y * punch * 0.65)
        } else {
            Vec3::ZERO
        };

        let shake_x = if member.hit_timer > 0.0 {
            (elapsed * 65.0 + phase).sin() * 0.16 * (member.hit_timer / 0.25)
        } else {
            0.0
        };

        let march_phase = elapsed * cadence + phase;
        let (march_hop, waddle_roll, hustle_lean) = if is_victory {
            ((elapsed * 7.8 + phase).sin().abs() * 0.35, 0.0, 0.0)
        } else {
            (
                march_phase.sin().abs() * 0.09,
                march_phase.cos() * 0.085,
                0.11 + (march_phase * 2.0).sin() * 0.025,
            )
        };

        tf.translation = Vec3::new(
            p.x + lunge_offset.x + shake_x,
            0.04 + march_hop + drop_y + lunge_offset.y,
            p.y + lunge_offset.z + fire_frac * 0.15,
        );
        if is_victory {
            tf.rotation = Quat::from_rotation_y(elapsed * 3.2 + phase);
        } else {
            let glance = (elapsed * 1.8 + phase).sin() * 0.05;
            tf.rotation = Quat::from_rotation_y(std::f32::consts::PI + steer_yaw + glance)
                * Quat::from_rotation_z(member_bank + waddle_roll)
                * Quat::from_rotation_x(hustle_lean - fire_frac * 0.18);
        }
        let s = if powerups.is_giant_swarm() { 1.18 } else { 1.0 };
        let recoil_sy = 1.0 - recoil_pop * 0.10;
        let recoil_sxz = 1.0 + recoil_pop * 0.08;
        tf.scale = Vec3::new(
            squash_xz * recoil_sxz * s,
            squash_y * recoil_sy * s,
            squash_xz * recoil_sxz * s,
        );
    }

    for (gate, sim_pos, mut tf) in &mut gates_q {
        let p = sim_pos.interpolated(alpha);
        let pulse = 1.0 + gate.pulse_timer * 0.55;
        let width_pop = 1.0 + gate.pulse_timer * 0.12;
        tf.translation = Vec3::new(p.x, 1.05, p.y);
        tf.scale = Vec3::new(width_pop, pulse, 1.0);
    }

    for (obs, sim_pos, mut tf) in &mut obs_q {
        let p = sim_pos.interpolated(alpha);
        let shake_x = if obs.hit_timer > 0.0 {
            (elapsed * 70.0).sin() * 0.14 * (obs.hit_timer / 0.14)
        } else {
            0.0
        };
        let squash = if obs.hit_timer > 0.0 {
            1.0 - (obs.hit_timer / 0.14) * 0.06
        } else {
            1.0
        };
        tf.translation = Vec3::new(p.x + shake_x, 0.0, p.y);
        tf.scale = Vec3::new(1.0 + (1.0 - squash), squash, 1.0);
    }

    for (gear, sim_pos, mut tf) in &mut gears_q {
        tf.translation = Vec3::new(sim_pos.current.x, 0.55, sim_pos.current.y);
        tf.rotation = Quat::from_rotation_y(elapsed * gear.spin_speed);
    }

    for (sim_pos, mut tf) in &mut crates_q {
        let p = sim_pos.interpolated(alpha);
        let bob = (elapsed * 3.6 + p.x).sin() * 0.16;
        let pulse = 1.0 + (elapsed * 5.0 + p.x).sin() * 0.05;
        tf.translation = Vec3::new(p.x, 0.88 + bob, p.y);
        tf.rotation = Quat::from_rotation_y(elapsed * 2.1);
        tf.scale = Vec3::splat(pulse);
    }
}

/// Animates every Cute Tux's flapping flippers, webbed feet, AND enemy mech stomping limbs!
#[allow(clippy::type_complexity)]
pub fn animate_character_limbs(
    time: Res<Time>,
    mut flippers_q: Query<(&TuxFlipper, &mut Transform), (Without<TuxFoot>, Without<EnemyLimb>)>,
    mut feet_q: Query<(&TuxFoot, &mut Transform), (Without<TuxFlipper>, Without<EnemyLimb>)>,
    mut enemy_limbs_q: Query<(&EnemyLimb, &mut Transform), (Without<TuxFlipper>, Without<TuxFoot>)>,
) {
    let t = time.elapsed_secs();
    for (flipper, mut tf) in &mut flippers_q {
        let flap = (t * 11.5 + flipper.phase).sin() * 0.36;
        tf.rotation = Quat::from_rotation_z(flipper.side * (0.56 + flap))
            * Quat::from_rotation_x(flap * 0.35);
        tf.translation.y = flipper.base_y + flap.abs() * 0.03;
    }
    for (foot, mut tf) in &mut feet_q {
        let kick = (t * 12.5
            + foot.phase
            + if foot.side > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            })
        .sin();
        tf.translation.z = foot.base_z + kick * 0.06;
        tf.rotation = Quat::from_rotation_y(-foot.side * 0.26) * Quat::from_rotation_x(kick * 0.28);
    }
    for (limb, mut tf) in &mut enemy_limbs_q {
        let stride = (t * 9.5
            + limb.phase
            + if limb.side > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            })
        .sin();
        tf.translation.z = limb.base_z + stride * 0.08;
        tf.rotation = Quat::from_rotation_x(stride * 0.34);
    }
}

/// Smoothly interpolates and bobs scrolling Weapon Crates & Cursed Power-Down Crates!
#[allow(clippy::type_complexity)]
pub fn interpolate_pickup_crates(
    fixed_time: Res<Time<Fixed>>,
    real_time: Res<Time>,
    mut weapon_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<tuxfighter_sim::components::WeaponCrate>,
            Without<tuxfighter_sim::components::CursedCrate>,
        ),
    >,
    mut cursed_q: Query<
        (&SimPosition, &mut Transform),
        (
            With<tuxfighter_sim::components::CursedCrate>,
            Without<tuxfighter_sim::components::WeaponCrate>,
            Without<tuxfighter_sim::components::EnemyProjectile>,
        ),
    >,
    mut enemy_bolts_q: Query<
        (
            &tuxfighter_sim::components::EnemyProjectile,
            &SimPosition,
            &tuxfighter_sim::components::SimVelocity,
            &mut Transform,
        ),
        (
            Without<tuxfighter_sim::components::WeaponCrate>,
            Without<tuxfighter_sim::components::CursedCrate>,
        ),
    >,
) {
    let alpha = fixed_time.overstep_fraction();
    let elapsed = real_time.elapsed_secs();

    for (sim_pos, mut tf) in &mut weapon_q {
        let p = sim_pos.interpolated(alpha);
        let bob = (elapsed * 3.8 + p.x).sin() * 0.16;
        tf.translation = Vec3::new(p.x, 0.90 + bob, p.y);
    }
    for (sim_pos, mut tf) in &mut cursed_q {
        let p = sim_pos.interpolated(alpha);
        let bob = (elapsed * 5.2 + p.x).sin() * 0.14;
        let pulse = 1.0 + (elapsed * 7.5 + p.x).sin() * 0.06;
        tf.translation = Vec3::new(p.x, 0.90 + bob, p.y);
        tf.scale = Vec3::splat(pulse);
    }
    for (ebolt, sim_pos, vel, mut tf) in &mut enemy_bolts_q {
        let p = sim_pos.interpolated(alpha);
        let yaw = (-vel.0.x).atan2(-vel.0.y);
        let base_s = if ebolt.is_boss_shot { 1.35 } else { 1.12 };
        tf.translation = Vec3::new(p.x, 0.92, p.y);
        match ebolt.attack_kind {
            tuxfighter_sim::components::EnemyAttackKind::DroneLaser => {
                let pulse = 1.0 + (elapsed * 24.0 + p.y).sin() * 0.09;
                tf.rotation = Quat::from_rotation_y(yaw);
                tf.scale = Vec3::new(base_s * pulse, base_s, base_s * (1.0 + 0.10 * pulse));
            }
            tuxfighter_sim::components::EnemyAttackKind::GlitchSpear => {
                let roll = elapsed * 9.5 + p.x;
                let pulse = 1.0 + (elapsed * 18.0 + p.x).sin() * 0.08;
                tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
                tf.scale = Vec3::splat(base_s * pulse);
            }
            tuxfighter_sim::components::EnemyAttackKind::BossPlasma => {
                let pulse = 1.0 + (elapsed * 16.0 + p.x).sin() * 0.14;
                tf.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_z((elapsed * 6.0).sin() * 0.28);
                tf.scale = Vec3::splat(base_s * pulse);
            }
            tuxfighter_sim::components::EnemyAttackKind::ShieldBreaker => {
                let pulse = 1.0 + (elapsed * 22.0 + p.y).sin() * 0.12;
                let roll = elapsed * 13.5 + p.x;
                tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
                tf.scale = Vec3::new(base_s * 1.12 * pulse, base_s * 1.12, base_s * 1.24 * pulse);
            }
        }
    }
}
