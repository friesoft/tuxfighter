use bevy::prelude::*;
use rand::Rng;

use crate::components::{
    CursedCrate, DefenseGarrison, EnemyProjectile, ExplosiveBarrel, MatchStats, PlayerLauncher,
    PowerDownKind, PowerUpCrate, PowerUpKind, Projectile, RepositoryUpgrades, RunPerks, SimConfig,
    SimFeedback, SimPosition, SwarmUnit, Team, ThrownForkBomb, WaveDirector, WeaponCrate,
    WeaponKind,
};
use crate::endless::EndlessRunState;
use crate::gates::SimRng;
use crate::seasons::ActiveSeason;

/// Active timed mid-match power-up buffs AND power-down debuffs.
#[derive(Resource, Debug, Default, Clone)]
pub struct ActivePowerUps {
    pub overclock_secs: f32,
    pub twin_stream_secs: f32,
    pub giant_swarm_secs: f32,
    pub enemy_freeze_secs: f32,
    /// Power-Down debuff: `-40%` fire rate (`MemoryLeak`).
    pub memory_leak_secs: f32,
    /// Power-Down debuff: `-38%` horizontal squad move speed (`KernelLag`).
    pub kernel_lag_secs: f32,
    /// Flow-Streak OVERDRIVE FEVER mode (+60% fire rate, rainbow shots, hype music!).
    pub overdrive_secs: f32,
}

impl ActivePowerUps {
    pub fn fire_rate_multiplier(&self) -> f32 {
        let mut mult = if self.overclock_secs > 0.0 { 1.35 } else { 1.0 };
        if self.overdrive_secs > 0.0 {
            mult *= 1.30;
        }
        if self.memory_leak_secs > 0.0 {
            mult *= 0.60;
        }
        mult
    }

    pub fn move_speed_multiplier(&self) -> f32 {
        let mut mult = if self.kernel_lag_secs > 0.0 {
            0.62
        } else {
            1.0
        };
        if self.overdrive_secs > 0.0 {
            mult *= 1.18;
        }
        mult
    }

    pub fn is_overdrive(&self) -> bool {
        self.overdrive_secs > 0.0
    }

    pub fn has_debuff(&self) -> bool {
        self.memory_leak_secs > 0.0 || self.kernel_lag_secs > 0.0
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
    active.memory_leak_secs = (active.memory_leak_secs - dt).max(0.0);
    active.kernel_lag_secs = (active.kernel_lag_secs - dt).max(0.0);
    active.overdrive_secs = (active.overdrive_secs - dt).max(0.0);
}

/// Steps the player-triggerable Active Energy Shield timers and activates full protection when requested.
pub fn step_active_shield(
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    perks: Res<RunPerks>,
    mut input: ResMut<crate::components::PlayerInputState>,
    mut garrison: ResMut<DefenseGarrison>,
    launcher_q: Query<&PlayerLauncher>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    garrison.shield_active_timer = (garrison.shield_active_timer - dt).max(0.0);
    garrison.shield_cooldown = (garrison.shield_cooldown - dt).max(0.0);

    if input.trigger_shield {
        input.trigger_shield = false;
        if garrison.can_activate_shield() {
            garrison.shield_active_timer =
                DefenseGarrison::SHIELD_DURATION_SECS + perks.shield_duration_bonus();
            garrison.shield_cooldown =
                DefenseGarrison::SHIELD_COOLDOWN_SECS * perks.shield_cooldown_mult();
            let x = launcher_q.single().map(|l| l.x).unwrap_or(0.0);
            feedback.write(SimFeedback::ShieldActivated {
                pos: Vec2::new(x, config.player_z - 0.85),
            });
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ForkBombQueries<'w, 's> {
    pub launcher_q: Query<'w, 's, &'static PlayerLauncher>,
    pub bombs_q: Query<
        'w,
        's,
        (
            Entity,
            &'static mut ThrownForkBomb,
            &'static mut SimPosition,
        ),
        (
            Without<SwarmUnit>,
            Without<ExplosiveBarrel>,
            Without<EnemyProjectile>,
        ),
    >,
    pub units_q: Query<
        'w,
        's,
        (&'static mut SwarmUnit, &'static SimPosition),
        (
            Without<ThrownForkBomb>,
            Without<ExplosiveBarrel>,
            Without<EnemyProjectile>,
        ),
    >,
    pub barrels_q: Query<
        'w,
        's,
        (&'static mut ExplosiveBarrel, &'static SimPosition),
        (
            Without<ThrownForkBomb>,
            Without<SwarmUnit>,
            Without<EnemyProjectile>,
        ),
    >,
    pub enemy_bolts_q: Query<
        'w,
        's,
        (Entity, &'static SimPosition),
        (
            With<EnemyProjectile>,
            Without<ThrownForkBomb>,
            Without<SwarmUnit>,
            Without<ExplosiveBarrel>,
        ),
    >,
}

/// Launches tactical player-thrown Fork-Bombs on click/tap or button press, arcs them toward the
/// target cluster, clears nearby enemy shots, triggers barrels, and splits into cluster sub-bombs!
#[allow(clippy::too_many_arguments)]
pub fn step_tactical_fork_bombs(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    director: Res<WaveDirector>,
    perks: Res<RunPerks>,
    mut input: ResMut<crate::components::PlayerInputState>,
    mut garrison: ResMut<DefenseGarrison>,
    mut q: ForkBombQueries,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    garrison.fork_bomb_cooldown = (garrison.fork_bomb_cooldown - dt).max(0.0);

    let launcher_x = q.launcher_q.single().map(|l| l.x).unwrap_or(0.0);
    let requested_target = if let Some(pos) = input.throw_bomb_target.take() {
        input.throw_bomb_auto = false;
        Some(pos)
    } else if input.throw_bomb_auto {
        input.throw_bomb_auto = false;
        let enemies: Vec<Vec2> = q
            .units_q
            .iter()
            .filter(|(u, _)| u.team == Team::Enemy && u.hp > 0.0)
            .map(|(_, p)| p.current)
            .collect();
        let best = enemies
            .iter()
            .copied()
            .max_by_key(|cand| {
                enemies
                    .iter()
                    .filter(|o| o.distance_squared(*cand) <= 3.6 * 3.6)
                    .count()
            })
            .unwrap_or(Vec2::new(launcher_x, -3.0));
        Some(best)
    } else {
        None
    };

    if let Some(raw_target) = requested_target
        && garrison.can_throw_fork_bomb()
        && garrison.active_count > 0
    {
        let start = Vec2::new(launcher_x, config.player_z - 1.15);
        let max_x = (config.lane_half_width - 0.8).max(1.5);
        let target = Vec2::new(
            raw_target.x.clamp(-max_x, max_x),
            raw_target
                .y
                .clamp(config.enemy_base_z + 1.5, config.player_z - 2.2),
        );
        garrison.fork_bomb_cooldown =
            DefenseGarrison::FORK_BOMB_COOLDOWN_SECS * perks.fork_bomb_cooldown_mult();
        let base_dmg = 115.0
            * crate::crowd::squad_dps_multiplier(garrison.active_count).max(1.15)
            * (1.0 + director.stage_index as f32 * 0.14);
        commands.spawn((
            ThrownForkBomb {
                start,
                target,
                elapsed: 0.0,
                flight_time: 0.46,
                radius: 3.1,
                damage: base_dmg,
                is_secondary: false,
                split_count: perks.fork_bomb_split_count(),
            },
            SimPosition::new(start),
        ));
    }

    let mut detonated: Vec<(Entity, Vec2, f32, f32, bool, u8)> = Vec::new();
    for (ent, mut bomb, mut pos) in &mut q.bombs_q {
        pos.snapshot();
        bomb.elapsed += dt;
        let t = (bomb.elapsed / bomb.flight_time.max(0.05)).clamp(0.0, 1.0);
        pos.current = bomb.start.lerp(bomb.target, t);
        if bomb.elapsed >= bomb.flight_time {
            detonated.push((
                ent,
                bomb.target,
                bomb.radius,
                bomb.damage,
                bomb.is_secondary,
                bomb.split_count,
            ));
        }
    }

    let max_x = (config.lane_half_width - 0.7).max(1.5);
    let mut spent_enemy_bolts: Vec<Entity> = Vec::new();
    for (ent, center, radius, damage, is_secondary, split_count) in detonated {
        let r_sq = radius * radius;
        for (mut unit, upos) in &mut q.units_q {
            if unit.team == Team::Enemy
                && unit.hp > 0.0
                && upos.current.distance_squared(center) <= r_sq
            {
                unit.hp -= damage;
                unit.hit_flash_timer = 0.16;
                if is_secondary {
                    unit.chill_timer = unit.chill_timer.max(1.4);
                }
            }
        }
        for (mut barrel, bpos) in &mut q.barrels_q {
            if barrel.hp > 0.0 && bpos.current.distance_squared(center) <= r_sq {
                barrel.hp = 0.0;
            }
        }
        for (bolt_ent, bpos) in &q.enemy_bolts_q {
            if bpos.current.distance_squared(center) <= r_sq
                && !spent_enemy_bolts.contains(&bolt_ent)
            {
                spent_enemy_bolts.push(bolt_ent);
            }
        }
        feedback.write(SimFeedback::ForkBombDetonated {
            pos: center,
            radius,
            secondary: is_secondary,
        });

        if !is_secondary && split_count > 0 {
            let spread = 2.65_f32;
            for i in 0..split_count {
                let ang = (i as f32 / split_count as f32) * std::f32::consts::TAU
                    + std::f32::consts::FRAC_PI_4;
                let sub_target = Vec2::new(
                    (center.x + ang.cos() * spread).clamp(-max_x, max_x),
                    (center.y + ang.sin() * spread)
                        .clamp(config.enemy_base_z + 1.4, config.player_z - 2.0),
                );
                commands.spawn((
                    ThrownForkBomb {
                        start: center,
                        target: sub_target,
                        elapsed: 0.0,
                        flight_time: 0.24,
                        radius: 2.1,
                        damage: damage * 0.62,
                        is_secondary: true,
                        split_count: 0,
                    },
                    SimPosition::new(center),
                ));
            }
        }
        commands.entity(ent).try_despawn();
    }
    for bolt_ent in spent_enemy_bolts {
        commands.entity(bolt_ent).try_despawn();
    }
}

/// Scrolls rare Package Crates down the vertical highway and immediately smashes & VANISHES them
/// when shot by a Tux Squad plasma bolt OR touched by the Tux Squad (or a friendly Champion).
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
    projectiles_q: Query<(Entity, &Projectile, &SimPosition), Without<PowerUpCrate>>,
    mut units_q: Query<
        (&mut SwarmUnit, &SimPosition),
        (Without<PowerUpCrate>, Without<Projectile>),
    >,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let dur_mult = upgrades.powerup_duration_mult() * endless.powerup_duration_mult();
    let golden_egg = season.modifiers().golden_egg_bonus;
    let mut triggered: Vec<(PowerUpKind, Vec2)> = Vec::new();
    let mut spent_bolts: Vec<Entity> = Vec::new();
    let mut active_crates = 0_usize;

    let squad_pos = launcher_q
        .single()
        .ok()
        .map(|l| Vec2::new(l.x, config.player_z - 0.85));
    let squad_r = garrison.squad_collision_radius();

    for (crate_entity, mut crate_comp, mut crate_pos) in &mut crates_q {
        crate_pos.snapshot();
        crate_pos.current.y += 2.35 * dt;
        if crate_pos.current.y > config.player_z + 2.4 {
            commands.entity(crate_entity).despawn();
            continue;
        }

        let mut collected = false;

        // 1. Direct contact with the unified Tux Squad -> instant collect & vanish!
        if let Some(spos) = squad_pos
            && garrison.active_count > 0
        {
            let hit_r = squad_r + crate_comp.radius + 0.35;
            if spos.distance_squared(crate_pos.current) <= hit_r * hit_r {
                crate_comp.hp = 0.0;
                collected = true;
            }
        }

        // 2. Shot by plasma munition bolts -> cracks open cleanly & vanishes!
        if !collected {
            for (bolt_ent, bolt, bolt_pos) in &projectiles_q {
                if spent_bolts.contains(&bolt_ent) {
                    continue;
                }
                let hit_r = bolt.radius + crate_comp.radius + 0.28;
                if crate_pos.current.distance_squared(bolt_pos.current) <= hit_r * hit_r {
                    crate_comp.hp = 0.0;
                    spent_bolts.push(bolt_ent);
                    collected = true;
                    break;
                }
            }
        }

        // 3. Contact with friendly Champions / SwarmUnits -> instant collect & vanish!
        if !collected {
            for (unit, unit_pos) in &units_q {
                if unit.team != Team::Friendly || unit.hp <= 0.0 {
                    continue;
                }
                let hit_r = unit.radius + crate_comp.radius + 0.35;
                if unit_pos.current.distance_squared(crate_pos.current) <= hit_r * hit_r {
                    crate_comp.hp = 0.0;
                    collected = true;
                    break;
                }
            }
        }

        if collected || crate_comp.hp <= 0.0 {
            triggered.push((crate_comp.kind, crate_pos.current));
            commands.entity(crate_entity).despawn();
        } else {
            active_crates += 1;
        }
    }

    for bolt_ent in spent_bolts {
        commands.entity(bolt_ent).despawn();
    }

    // Rare mid-match power-up supply drops (no spam!).
    if squad_pos.is_some() {
        garrison.supply_drop_timer -= dt;
        if garrison.supply_drop_timer <= 0.0 {
            garrison.supply_drop_timer = 24.5;
            if active_crates < 1 {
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
                    SimPosition::new(Vec2::new(x, config.enemy_base_z + 3.0)),
                ));
            }
        }
    }

    for (kind, pos) in triggered {
        stats.crates_opened += 1;
        match kind {
            PowerUpKind::NiceOverclock => active.overclock_secs = 4.5 * dur_mult,
            PowerUpKind::TeeTwinStream => active.twin_stream_secs = 4.5 * dur_mult,
            PowerUpKind::ChmodGiant => {
                active.giant_swarm_secs = 4.5 * dur_mult;
                garrison.active_count = (garrison.active_count + 2).min(garrison.max_slots);
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.max_hp *= 1.25;
                        unit.hp *= 1.25;
                    }
                }
            }
            PowerUpKind::LivepatchDrop => {
                garrison.hardened_timer = garrison.hardened_timer.max(6.5);
                garrison.active_count = (garrison.active_count + 1).min(garrison.max_slots);
                for (mut unit, _) in &mut units_q {
                    if unit.team == Team::Friendly {
                        unit.hardened = true;
                    }
                }
                if let Some(spos) = squad_pos {
                    feedback.write(SimFeedback::DefenderDeployed { pos: spos });
                }
            }
            PowerUpKind::IptablesFreeze => active.enemy_freeze_secs = 3.5 * dur_mult,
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
                        if unit.team == Team::Enemy && upos.current.distance_squared(target) <= 20.0
                        {
                            unit.hp -= 150.0;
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
            stats.last_advisory = Some(format!("GOLDEN EGG! +45 Commits & {}", kind.label()));
        } else {
            stats.last_advisory = Some(format!("POWER-UP: {}", kind.label()));
        }
        stats.advisory_timer = 2.4;
        feedback.write(SimFeedback::PowerUpActivated { kind, pos });
    }
}

/// Scrolls mid-run Weapon Crates (weak & strong Linux weaponry) AND Cursed Power-Down Crates!
/// - Weapon Crates: collect by touching OR shooting -> equips the weapon immediately & vanishes!
/// - Cursed Crates: dodge or SHOOT DOWN cleanly (48 HP) for +15 Commits — touching inflicts a debuff!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn resolve_weapon_and_cursed_crates(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    upgrades: Res<RepositoryUpgrades>,
    mut rng: ResMut<SimRng>,
    mut garrison: ResMut<DefenseGarrison>,
    mut active: ResMut<ActivePowerUps>,
    launcher_q: Query<&PlayerLauncher>,
    mut weapon_q: Query<(Entity, &mut WeaponCrate, &mut SimPosition), Without<CursedCrate>>,
    mut cursed_q: Query<(Entity, &mut CursedCrate, &mut SimPosition), Without<WeaponCrate>>,
    projectiles_q: Query<
        (Entity, &Projectile, &SimPosition),
        (Without<WeaponCrate>, Without<CursedCrate>),
    >,
    mut stats: ResMut<MatchStats>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    let squad_pos = launcher_q
        .single()
        .ok()
        .map(|l| Vec2::new(l.x, config.player_z - 0.85));
    let squad_r = garrison.squad_collision_radius();
    let mut spent_bolts: Vec<Entity> = Vec::new();

    // 1. Scrolling Weapon Crates (equip on touch OR shoot -> vanish!).
    let mut active_weapon_crates = 0_usize;
    for (ent, mut wc, mut pos) in &mut weapon_q {
        pos.snapshot();
        pos.current.y += 2.4 * dt;
        if pos.current.y > config.player_z + 2.4 {
            commands.entity(ent).despawn();
            continue;
        }

        let mut collected = false;
        if let Some(spos) = squad_pos
            && garrison.active_count > 0
        {
            let hit_r = squad_r + wc.radius + 0.35;
            if spos.distance_squared(pos.current) <= hit_r * hit_r {
                collected = true;
            }
        }
        if !collected {
            for (bolt_ent, bolt, bolt_pos) in &projectiles_q {
                if spent_bolts.contains(&bolt_ent) {
                    continue;
                }
                let hit_r = bolt.radius + wc.radius + 0.28;
                if pos.current.distance_squared(bolt_pos.current) <= hit_r * hit_r {
                    wc.hp -= bolt.damage;
                    spent_bolts.push(bolt_ent);
                    if wc.hp <= 0.0 {
                        collected = true;
                        break;
                    }
                }
            }
        }

        if collected {
            garrison.weapon = wc.kind;
            if !stats.stage_weapons.contains(&wc.kind) {
                stats.stage_weapons.push(wc.kind);
            }
            stats.crates_opened += 1;
            stats.last_advisory = Some(format!("WEAPON: {}", wc.kind.hud_label()));
            stats.advisory_timer = 2.6;
            feedback.write(SimFeedback::WeaponEquipped {
                kind: wc.kind,
                pos: pos.current,
            });
            commands.entity(ent).despawn();
        } else {
            active_weapon_crates += 1;
        }
    }

    // 2. Scrolling Cursed Power-Down Crates (shoot down safely for bonus Commits, or touch = debuff!).
    let mut active_cursed_crates = 0_usize;
    for (ent, mut cc, mut pos) in &mut cursed_q {
        pos.snapshot();
        pos.current.y += 2.55 * dt;
        if pos.current.y > config.player_z + 2.4 {
            commands.entity(ent).despawn();
            continue;
        }

        let mut destroyed_by_fire = false;
        for (bolt_ent, bolt, bolt_pos) in &projectiles_q {
            if spent_bolts.contains(&bolt_ent) {
                continue;
            }
            let hit_r = bolt.radius + cc.radius + 0.28;
            if pos.current.distance_squared(bolt_pos.current) <= hit_r * hit_r {
                cc.hp -= bolt.damage;
                spent_bolts.push(bolt_ent);
                feedback.write(SimFeedback::ProjectileHit {
                    pos: pos.current,
                    positive: true,
                });
                if cc.hp <= 0.0 {
                    destroyed_by_fire = true;
                    break;
                }
            }
        }

        if destroyed_by_fire {
            stats.commits_earned += 15;
            stats.last_advisory = Some("CURSED CRATE PURGED! +15 Commits".to_string());
            stats.advisory_timer = 2.0;
            commands.entity(ent).despawn();
            continue;
        }

        if let Some(spos) = squad_pos
            && garrison.active_count > 0
        {
            let hit_r = squad_r + cc.radius + 0.25;
            if spos.distance_squared(pos.current) <= hit_r * hit_r {
                let debuff_mult = upgrades.debuff_duration_mult();
                match cc.kind {
                    PowerDownKind::MemoryLeak => active.memory_leak_secs = 7.0 * debuff_mult,
                    PowerDownKind::DowngradeWeapon => {
                        garrison.weapon = garrison.weapon.downgrade();
                    }
                    PowerDownKind::KernelLag => active.kernel_lag_secs = 6.5 * debuff_mult,
                    PowerDownKind::ForkShrink => {
                        garrison.active_count = garrison.active_count.saturating_sub(3).max(1);
                    }
                }
                stats.powerdowns_hit = stats.powerdowns_hit.saturating_add(1);
                stats.flow_streak = 0;
                stats.last_advisory = Some(cc.kind.advisory_label().to_string());
                stats.advisory_timer = 2.8;
                feedback.write(SimFeedback::PowerDownHit {
                    kind: cc.kind,
                    pos: pos.current,
                });
                commands.entity(ent).despawn();
                continue;
            }
        }

        active_cursed_crates += 1;
    }

    for bolt_ent in spent_bolts {
        commands.entity(bolt_ent).despawn();
    }

    // 3. Periodic mid-run spawns during active matches.
    if squad_pos.is_some() {
        garrison.weapon_drop_timer -= dt;
        if garrison.weapon_drop_timer <= 0.0 {
            garrison.weapon_drop_timer = 15.5 * upgrades.weapon_drop_interval_mult();
            if active_weapon_crates < 1 {
                let kind = roll_midrun_weapon(&mut rng.0, garrison.weapon);
                let x = rng
                    .0
                    .random_range(-(config.lane_half_width - 1.9)..(config.lane_half_width - 1.9));
                commands.spawn((
                    WeaponCrate {
                        kind,
                        hp: 26.0,
                        max_hp: 26.0,
                        radius: 0.82,
                    },
                    SimPosition::new(Vec2::new(x, config.enemy_base_z + 2.4)),
                ));
            }
        }

        garrison.cursed_drop_timer -= dt;
        if garrison.cursed_drop_timer <= 0.0 {
            garrison.cursed_drop_timer = 13.5;
            if active_cursed_crates < 1 {
                let cursed_kinds = [
                    PowerDownKind::MemoryLeak,
                    PowerDownKind::DowngradeWeapon,
                    PowerDownKind::KernelLag,
                    PowerDownKind::ForkShrink,
                ];
                let kind = cursed_kinds[rng.0.random_range(0..cursed_kinds.len())];
                let x = rng
                    .0
                    .random_range(-(config.lane_half_width - 1.9)..(config.lane_half_width - 1.9));
                commands.spawn((
                    CursedCrate {
                        kind,
                        hp: 48.0,
                        max_hp: 48.0,
                        radius: 0.82,
                    },
                    SimPosition::new(Vec2::new(x, config.enemy_base_z + 2.4)),
                ));
            }
        }
    }
}

fn roll_midrun_weapon(rng: &mut rand_chacha::ChaCha8Rng, current: WeaponKind) -> WeaponKind {
    for _ in 0..4 {
        let roll: f32 = rng.random();
        let candidate = if roll < 0.22 {
            WeaponKind::PingPistol
        } else if roll < 0.50 {
            WeaponKind::GrepTriSpread
        } else if roll < 0.74 {
            WeaponKind::GccRailgun
        } else if roll < 0.90 {
            WeaponKind::SystemdMinigun
        } else {
            WeaponKind::RmRfPlasma
        };
        if candidate != current {
            return candidate;
        }
    }
    WeaponKind::GrepTriSpread
}

/// Spawns periodic civilian cars in active road lanes and handles the dedicated rescue button
/// that safely sidelines them to the road shoulder for bonus Coins, Ultimate charge, and a Tux.
#[allow(clippy::too_many_arguments)]
pub fn step_civilian_cars(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    config: Res<SimConfig>,
    tutorial: Res<crate::components::TutorialState>,
    mut input: ResMut<crate::components::PlayerInputState>,
    mut rng: ResMut<SimRng>,
    mut director: ResMut<crate::components::CivilianCarDirector>,
    mut garrison: ResMut<DefenseGarrison>,
    mut launcher_q: Query<&mut crate::components::PlayerLauncher>,
    mut stats: ResMut<MatchStats>,
    mut cars_q: Query<(
        Entity,
        &mut crate::components::CivilianCar,
        &mut SimPosition,
        &mut crate::components::SimVelocity,
    )>,
    mut feedback: MessageWriter<SimFeedback>,
) {
    let dt = time.delta_secs();
    if stats.elapsed_secs + 0.25 < director.last_elapsed || stats.elapsed_secs < 0.05 {
        director.spawn_timer = 10.0;
    }
    director.last_elapsed = stats.elapsed_secs;

    if tutorial.active {
        input.rescue_car = false;
        return;
    }

    if input.rescue_car {
        input.rescue_car = false;
        let mut target: Option<(Entity, f32)> = None;
        for (ent, car, pos, _) in &cars_q {
            if car.rescuing {
                continue;
            }
            if target.is_none_or(|(_, best_y)| pos.current.y > best_y) {
                target = Some((ent, pos.current.y));
            }
        }
        if let Some((ent, _)) = target
            && let Ok((_, mut car, pos, _)) = cars_q.get_mut(ent)
        {
            car.rescuing = true;
            car.sideline_side = if pos.current.x < 0.0 { -1.0 } else { 1.0 };
            car.steer_progress = 0.0;
            let commits = 25 + u32::from(car.passengers) * 10;
            stats.commits_earned = stats.commits_earned.saturating_add(commits);
            stats.civilians_rescued = stats
                .civilians_rescued
                .saturating_add(u32::from(car.passengers));
            if let Ok(mut launcher) = launcher_q.single_mut() {
                launcher.ultimate_charge =
                    (launcher.ultimate_charge + 18.0).min(launcher.ultimate_max);
            }
            if garrison.active_count < garrison.max_slots {
                garrison.active_count += 1;
            }
            feedback.write(SimFeedback::CivilianCarRescued {
                pos: pos.current,
                passengers: car.passengers,
                commits,
            });
        }
    }

    let mut has_active_lane_car = false;
    for (ent, mut car, mut pos, mut vel) in &mut cars_q {
        pos.snapshot();
        car.hit_flash = (car.hit_flash - dt).max(0.0);
        if car.rescuing {
            car.steer_progress = (car.steer_progress + dt * 1.45).min(1.0);
            let target_x = car.sideline_side * (config.lane_half_width + 3.0);
            let vx = ((target_x - pos.current.x) * 4.5).clamp(-13.5, 13.5);
            let vz = car.speed_z + 5.5;
            vel.0 = Vec2::new(vx, vz);
            pos.current += vel.0 * dt;
        } else {
            has_active_lane_car = true;
            vel.0 = Vec2::new(0.0, car.speed_z);
            pos.current += vel.0 * dt;
        }

        if pos.current.y > config.player_z + 4.5 {
            commands.entity(ent).despawn();
        }
    }

    if !has_active_lane_car {
        director.spawn_timer -= dt;
        if director.spawn_timer <= 0.0 {
            director.spawn_timer = 15.0 + rng.0.random_range(0.0..6.0);
            let max_lane_x = (config.lane_half_width - 2.0).max(1.0);
            let lane_options = [-3.6_f32, 0.0_f32, 3.6_f32];
            let lane_x = lane_options[rng.0.random_range(0..lane_options.len())]
                .clamp(-max_lane_x, max_lane_x);
            let passengers = rng.0.random_range(1_u8..=3_u8);
            commands.spawn((
                crate::components::CivilianCar {
                    half_extents: Vec2::new(1.15, 2.05),
                    speed_z: 4.5,
                    rescuing: false,
                    sideline_side: 1.0,
                    steer_progress: 0.0,
                    passengers,
                    blocked_shots: 0,
                    hit_flash: 0.0,
                },
                SimPosition::new(Vec2::new(lane_x, config.enemy_base_z + 1.5)),
                crate::components::SimVelocity(Vec2::new(0.0, 4.5)),
            ));
        }
    }
}
