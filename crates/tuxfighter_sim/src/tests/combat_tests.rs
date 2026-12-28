use super::*;

#[test]
fn piercing_railgun_and_explosive_plasma_splash_damage() {
    let mut app = test_app();

    // 1. Piercing gcc -O3 rail slug punches through front enemy AND hits rear enemy!
    let front = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(-3.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let rear = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(-3.0, 0.5)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let start_hp = app.world().get::<SwarmUnit>(front).unwrap().hp;
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::GccRailgun,
            damage: 40.0,
            radius: 0.35,
            speed: 42.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 2,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(-3.0, 2.5)),
        SimVelocity(Vec2::new(0.0, -42.0)),
    ));
    for _ in 0..4 {
        step_fixed(&mut app);
    }
    assert!(app.world().get::<SwarmUnit>(front).unwrap().hp < start_hp);
    assert!(app.world().get::<SwarmUnit>(rear).unwrap().hp < start_hp);

    // 2. Explosive rm -rf plasma orb splashes nearby bystander enemy!
    let direct = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(3.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let bystander = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(4.6, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::RmRfPlasma,
            damage: 60.0,
            radius: 0.48,
            speed: 26.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 2.55,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(3.0, 2.4)),
        SimVelocity(Vec2::new(0.0, -26.0)),
    ));
    step_fixed(&mut app);
    assert!(app.world().get::<SwarmUnit>(direct).unwrap().hp < start_hp);
    assert!(
        app.world().get::<SwarmUnit>(bystander).unwrap().hp < start_hp,
        "rm -rf Plasma Cannon must deal AoE splash damage to nearby enemies"
    );
}

#[test]
fn solid_wall_blocks_shots_and_can_be_destroyed_and_showcase_pauses_sim() {
    use crate::components::{LaneObstacle, ShowcaseKind};

    let mut app = test_app();
    let wall = app
        .world_mut()
        .spawn((
            LaneObstacle {
                kind: crate::components::ObstacleKind::FirewallBarricade,
                half_extents: Vec2::new(1.4, 0.5),
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                hp: 50.0,
                max_hp: 50.0,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(0.0, 2.0)),
        ))
        .id();
    let shielded_enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 0.5)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let enemy_start_hp = app.world().get::<SwarmUnit>(shielded_enemy).unwrap().hp;

    // First bolt (30 dmg) is BLOCKED by the solid wall — enemy behind it takes 0 damage!
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 30.0,
            radius: 0.28,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, 2.6)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    step_fixed(&mut app);
    assert_eq!(app.world().get::<LaneObstacle>(wall).unwrap().hp, 20.0);
    assert_eq!(
        app.world().get::<SwarmUnit>(shielded_enemy).unwrap().hp,
        enemy_start_hp,
        "Solid wall must block shots from hitting enemies behind it"
    );

    // Second bolt (30 dmg) destroys the wall completely!
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 30.0,
            radius: 0.28,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, 2.6)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    step_fixed(&mut app);
    assert!(
        app.world().get_entity(wall).is_err(),
        "Destroyed solid wall must despawn"
    );

    // ShowcasePause freezes FixedUpdate elapsed time until dismissed.
    let before_elapsed = app.world().resource::<MatchStats>().elapsed_secs;
    app.world_mut()
        .resource_mut::<ShowcasePause>()
        .trigger(ShowcaseKind::Weapon(WeaponKind::RmRfPlasma), 5.0);
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<MatchStats>().elapsed_secs,
        before_elapsed,
        "ShowcasePause must freeze wave simulation"
    );
}

#[test]
fn defenders_intercept_breaching_enemies_and_prevent_instant_loss() {
    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 3;

    // First breaching heavy enemy takes down 2 Tuxes from the unified squad instead of instant KernelPanic!
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.8)),
        SimVelocity(Vec2::new(0.0, 4.0)),
    ));

    step_fixed(&mut app);
    app.update();

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Playing,
        "Unified Tux Squad must absorb clash and shrink instead of instant KernelPanic"
    );
    assert_eq!(app.world().resource::<DefenseGarrison>().active_count, 1);

    // When the last Tux in the squad is taken down (0 remaining), KernelPanic triggers!
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.8)),
        SimVelocity(Vec2::new(0.0, 4.0)),
    ));
    step_fixed(&mut app);
    app.update();

    assert_eq!(app.world().resource::<DefenseGarrison>().active_count, 0);
    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::KernelPanic
    );
}

#[test]
fn scrolling_gate_multiplies_squad_and_vanishes_and_bolts_hit_enemies() {
    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 4;

    let gate_x2 = app
        .world_mut()
        .spawn((
            Gate {
                id: 10,
                kind: GateKind::Multiply(2),
                half_width: 2.5,
                depth: 0.8,
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 2.5,
                hit_accumulator: 0.0,
                row_group: 7,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
        ))
        .id();
    let sibling_gate = app
        .world_mut()
        .spawn((
            Gate {
                id: 11,
                kind: GateKind::Subtract(3),
                half_width: 2.5,
                depth: 0.8,
                origin_x: 4.5,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 2.5,
                hit_accumulator: 0.0,
                row_group: 7,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(4.5, config.player_z - 0.85)),
        ))
        .id();

    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
            SimPosition::new(Vec2::new(-4.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let start_hp = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 25.0,
            radius: 0.3,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(-4.0, 2.3)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));

    step_fixed(&mut app);

    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        8,
        "x2 gate must double the unified Tux Squad from 4 -> 8"
    );
    assert!(
        app.world().get_entity(gate_x2).is_err(),
        "Applied x2 gate must vanish immediately"
    );
    assert!(
        app.world().get_entity(sibling_gate).is_err(),
        "Paired sibling gate in the same choice row must vanish cleanly"
    );
    let after_hp = app
        .world()
        .get::<SwarmUnit>(enemy)
        .map(|u| u.hp)
        .unwrap_or(0.0);
    assert!(
        after_hp < start_hp,
        "Swept plasma munition bolt must reliably damage enemies anywhere in the lane"
    );
}

#[test]
fn teamup_mate_actively_attacks_enemies_and_tracks_damage_stats() {
    let mut app = test_app();
    app.world_mut().spawn((
        PlayerLauncher {
            x: 0.0,
            ultimate_charge: 100.0,
            ultimate_max: 100.0,
            ..Default::default()
        },
        SimPosition::new(Vec2::new(0.0, 12.0)),
    ));
    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
            SimPosition::new(Vec2::new(1.5, 4.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    // Trigger Team-Up Ultimate (default CuteTux + Ferris duo).
    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .trigger_ultimate = true;
    step_fixed(&mut app);

    assert_eq!(app.world().resource::<MatchStats>().teamup_activations, 1);

    // Step ~1.8s: Ferris mate should hunt the enemy, fire aimed support bolts, animate, and deal damage.
    let mut saw_attack_anim = false;
    for _ in 0..108 {
        step_fixed(&mut app);
        let mut q = app.world_mut().query::<&SwarmUnit>();
        for u in q.iter(app.world()) {
            if u.team == Team::Friendly
                && matches!(u.kind, UnitKind::Champion(HeroId::Ferris))
                && u.attack_anim_timer > 0.0
            {
                saw_attack_anim = true;
            }
        }
    }

    let stats = app.world().resource::<MatchStats>();
    assert!(
        saw_attack_anim,
        "Team-Up mate should visibly trigger attack animations when attacking"
    );
    assert!(
        stats.teamup_damage_dealt >= 20.0,
        "Team-Up mate should deal meaningful support damage (got {})",
        stats.teamup_damage_dealt
    );
    let enemy_hp = app
        .world()
        .get::<SwarmUnit>(enemy)
        .map(|u| u.hp)
        .unwrap_or(0.0);
    assert!(
        enemy_hp < 145.0,
        "Enemy should have taken damage from Team-Up mate (hp={enemy_hp})"
    );
}

#[test]
fn barrels_loot_bug_and_upgrading_gates_work() {
    let mut app = test_app();

    // 1. Explosive Barrel chain reaction blasts nearby enemies & neighboring barrel!
    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
            SimPosition::new(Vec2::new(0.8, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    app.world_mut().spawn((
        crate::components::ExplosiveBarrel::default(),
        SimPosition::new(Vec2::new(0.0, 0.0)),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::RmRfPlasma,
            damage: 60.0,
            radius: 0.4,
            speed: 26.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, 0.2)),
        SimVelocity(Vec2::new(0.0, -26.0)),
    ));
    step_fixed(&mut app);
    assert!(
        app.world().get::<SwarmUnit>(enemy).is_none(),
        "Explosive barrel blast (340 dmg) should wipe out nearby BloatwareCube (240 hp)"
    );

    // 2. Catching Golden Loot Bug awards bonus Commits and upgrades weapon 1 tier!
    app.world_mut().resource_mut::<DefenseGarrison>().weapon = WeaponKind::PingPistol;
    app.world_mut().spawn((
        crate::components::GoldenLootBug {
            hp: 20.0,
            ..Default::default()
        },
        SimPosition::new(Vec2::new(2.0, 2.0)),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::PingPistol,
            damage: 30.0,
            radius: 0.3,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(2.0, 2.2)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().weapon,
        WeaponKind::ShPeaShooter
    );
    assert!(app.world().resource::<MatchStats>().commits_earned >= 85);

    // 3. Shootable +4 Gate requires sustained hits to promote to x2 (never instant on 1 bolt!).
    let gate_ent = app
        .world_mut()
        .spawn((
            Gate {
                id: 99,
                row_group: 99,
                kind: GateKind::Add(4),
                half_width: 1.5,
                depth: 0.5,
                origin_x: -2.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 0.0,
                pulse_timer: 0.0,
                repainted_timer: 0.0,
                hit_accumulator: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(-2.0, 4.0)),
        ))
        .id();
    let spawn_gate_bolt = |world: &mut World| {
        world.spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 250.0,
                radius: 0.3,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
                overclocked: false,
            },
            SimPosition::new(Vec2::new(-2.0, 4.2)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ));
    };
    spawn_gate_bolt(app.world_mut());
    step_fixed(&mut app);
    assert_eq!(
        app.world().get::<Gate>(gate_ent).unwrap().kind,
        GateKind::Add(4),
        "A single bolt must NOT instantly promote a +4 Gate into x2!"
    );
    for _ in 0..3 {
        spawn_gate_bolt(app.world_mut());
        step_fixed(&mut app);
    }
    assert_eq!(
        app.world().get::<Gate>(gate_ent).unwrap().kind,
        GateKind::Multiply(2)
    );
}

#[test]
fn enemy_flanker_steers_away_from_player_fire_line() {
    use crate::components::{EnemyAiRole, EnemyAiState};

    let mut app = test_app();
    app.world_mut().spawn(PlayerLauncher {
        x: 0.0,
        fire_cooldown: 99.0,
        ..Default::default()
    });
    let flanker = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
            EnemyAiState {
                role: EnemyAiRole::Flanker,
                fire_cooldown: 99.0,
                strafe_phase: 0.0,
                boss_phase: 0,
            },
            SimPosition::new(Vec2::new(0.25, 0.0)),
            SimVelocity(Vec2::new(0.0, 5.0)),
        ))
        .id();

    for _ in 0..12 {
        step_fixed(&mut app);
    }

    let x_after = app.world().get::<SimPosition>(flanker).unwrap().current.x;
    assert!(
        x_after.abs() > 0.35,
        "Flanker directly in front of player fire line should evade laterally (got x={x_after})"
    );
}

#[test]
fn enemy_counterfire_damages_squad_and_respects_livepatch_shield() {
    use crate::components::{EnemyAttackKind, EnemyProjectile};

    // 1. Without Livepatch Shield: enemy bolt hitting the squad knocks out 1 Tux.
    let mut app = test_app();
    app.world_mut().spawn(PlayerLauncher {
        x: 0.0,
        fire_cooldown: 99.0,
        ..Default::default()
    });
    {
        let mut g = app.world_mut().resource_mut::<DefenseGarrison>();
        g.active_count = 4;
        g.hardened_timer = 0.0;
    }
    let squad_z = app.world().resource::<SimConfig>().player_z - 0.85;
    app.world_mut().spawn((
        EnemyProjectile {
            radius: 0.35,
            lifetime: 2.0,
            is_boss_shot: false,
            attack_kind: EnemyAttackKind::DroneLaser,
            shield_breaker: false,
        },
        SimPosition::new(Vec2::new(0.0, squad_z - 0.1)),
        SimVelocity(Vec2::new(0.0, 10.0)),
    ));
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        3,
        "Unshielded Tux squad must lose 1 member to enemy counter-fire"
    );

    // 2. With Livepatch Shield active: enemy bolt is deflected harmlessly.
    {
        let mut g = app.world_mut().resource_mut::<DefenseGarrison>();
        g.hardened_timer = 5.0;
    }
    app.world_mut().spawn((
        EnemyProjectile {
            radius: 0.35,
            lifetime: 2.0,
            is_boss_shot: true,
            attack_kind: EnemyAttackKind::BossPlasma,
            shield_breaker: false,
        },
        SimPosition::new(Vec2::new(0.0, squad_z - 0.1)),
        SimVelocity(Vec2::new(0.0, 12.0)),
    ));
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        3,
        "Livepatch Shield must deflect enemy counter-fire harmlessly"
    );
}

#[test]
fn squad_dps_scales_with_diminishing_returns_and_difficulty_tiers_scale() {
    use crate::components::DifficultyMode;
    use crate::crowd::squad_dps_multiplier;

    let dps_1 = squad_dps_multiplier(1);
    let dps_8 = squad_dps_multiplier(8);
    let dps_24 = squad_dps_multiplier(24);
    assert!(dps_8 > dps_1 && dps_24 > dps_8);
    // Diminishing returns: jumping 3x from 8 -> 24 yields far less than a 3x multiplier!
    assert!(
        dps_24 / dps_8 < 1.5,
        "squad_dps_multiplier must exhibit diminishing returns ({dps_8} -> {dps_24})"
    );

    assert!(DifficultyMode::Relaxed.enemy_hp_mult() < DifficultyMode::Standard.enemy_hp_mult());
    assert!(DifficultyMode::Standard.enemy_hp_mult() < DifficultyMode::RootMode.enemy_hp_mult());
    assert!(DifficultyMode::Relaxed.spawn_rate_mult() < DifficultyMode::RootMode.spawn_rate_mult());
    assert!(
        DifficultyMode::Relaxed.counterfire_rate_mult()
            < DifficultyMode::RootMode.counterfire_rate_mult()
    );
}

#[test]
fn player_can_shoot_enemies_hugging_lane_borders() {
    let mut app = test_app();
    let lane_half = app.world().resource::<SimConfig>().lane_half_width;
    {
        app.world_mut()
            .resource_mut::<DefenseGarrison>()
            .active_count = 12;
    }
    let launcher_ent = app
        .world_mut()
        .spawn(PlayerLauncher {
            x: 0.0,
            fire_cooldown: 0.0,
            ..Default::default()
        })
        .id();

    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
            SimPosition::new(Vec2::new(lane_half - 0.1, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let start_hp = app.world().get::<SwarmUnit>(enemy).unwrap().hp;

    // Steer hard right toward the border with a big 12-Tux squad.
    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .pointer_target_x = Some(lane_half);
    for _ in 0..45 {
        step_fixed(&mut app);
    }

    let enemy_x = app
        .world()
        .get::<SimPosition>(enemy)
        .map(|p| p.current.x)
        .unwrap_or(0.0);
    let launcher_x = app.world().get::<PlayerLauncher>(launcher_ent).unwrap().x;
    assert!(
        launcher_x >= enemy_x - 0.1,
        "Player launcher ({launcher_x}) must reach enemies clamped at the lane border ({enemy_x})"
    );
    let after_hp = app
        .world()
        .get::<SwarmUnit>(enemy)
        .map(|u| u.hp)
        .unwrap_or(0.0);
    assert!(
        after_hp < start_hp,
        "Bolts fired at the right border must hit enemies hugging that border"
    );
}

#[test]
fn active_shield_blocks_damage_and_respects_cooldown() {
    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    {
        let mut garrison = app.world_mut().resource_mut::<DefenseGarrison>();
        garrison.active_count = 5;
        garrison.shield_active_timer = 0.0;
        garrison.shield_cooldown = 0.0;
    }

    // Trigger shield via PlayerInputState.
    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .trigger_shield = true;
    step_fixed(&mut app);

    {
        let garrison = app.world().resource::<DefenseGarrison>();
        assert!(
            garrison.is_shield_active(),
            "Shield must activate on trigger"
        );
        assert!(
            !garrison.can_activate_shield(),
            "Shield must enter cooldown immediately"
        );
        assert!(garrison.shield_cooldown > 17.0);
    }

    // Breaching heavy enemy must deal zero squad loss while shield is active.
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.8)),
        SimVelocity(Vec2::new(0.0, 4.0)),
    ));
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        5,
        "Active shield must block breaching enemy damage completely"
    );

    // Negative gate must deal zero squad loss while shield is active.
    app.world_mut().spawn((
        Gate {
            id: 77,
            kind: GateKind::Subtract(3),
            half_width: 2.5,
            depth: 0.8,
            origin_x: 0.0,
            sway_amplitude: 0.0,
            sway_speed: 0.0,
            phase: 0.0,
            scroll_speed: 2.5,
            hit_accumulator: 0.0,
            row_group: 77,
            repainted_timer: 0.0,
            pulse_timer: 0.0,
            trigger_count: 0,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
    ));
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        5,
        "Active shield must block negative Subtract gate damage"
    );

    // Retriggering while on cooldown must not reset duration.
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .shield_active_timer = 0.0;
    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .trigger_shield = true;
    step_fixed(&mut app);
    assert!(
        !app.world().resource::<DefenseGarrison>().is_shield_active(),
        "Shield must not re-activate while on cooldown"
    );
}

#[test]
fn squad_fires_from_distributed_member_positions_and_records_kill_weapon() {
    use crate::components::{DefenderSentinel, Projectile, SimFeedback, WeaponKind};
    use std::collections::HashSet;

    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher {
        x: 0.0,
        previous_x: 0.0,
        fire_cooldown: 0.0,
        base_fire_rate: 10.0,
        ..Default::default()
    });
    {
        let mut g = app.world_mut().resource_mut::<DefenseGarrison>();
        g.active_count = 6;
        g.weapon = WeaponKind::GccRailgun;
    }
    let squad_z = config.player_z - 0.85;
    for slot in 0..6 {
        let off = DefenseGarrison::formation_offset(slot, 6);
        app.world_mut().spawn((
            DefenderSentinel::new(slot, true),
            SimPosition::new(Vec2::new(off.x, squad_z + off.y)),
        ));
    }

    // Step enough volleys to rotate shooters across the formation.
    let mut spawn_xs: Vec<i32> = Vec::new();
    let mut seen_recoil = false;
    for _ in 0..16 {
        step_fixed(&mut app);
        let world = app.world_mut();
        let mut proj_q = world.query::<(&Projectile, &SimPosition)>();
        for (_, pos) in proj_q.iter(world) {
            spawn_xs.push((pos.current.x * 10.0).round() as i32);
        }
        let mut def_q = world.query::<&DefenderSentinel>();
        if def_q.iter(world).any(|d| d.fire_recoil > 0.0) {
            seen_recoil = true;
        }
    }
    let unique_xs: HashSet<i32> = spawn_xs.into_iter().collect();
    assert!(
        unique_xs.len() >= 3,
        "Projectiles must originate from multiple distributed squad members, got unique quantized X: {unique_xs:?}"
    );
    assert!(
        seen_recoil,
        "Firing squad members must receive per-hero fire_recoil"
    );

    // Verify killing an enemy with GccRailgun emits SimFeedback::UnitDefeated with weapon metadata.
    let enemy_pos = Vec2::new(0.0, squad_z - 3.0);
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::TelemetryDrone, false, 0.0),
        SimPosition::new(enemy_pos),
        SimVelocity(Vec2::ZERO),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::GccRailgun,
            damage: 500.0,
            radius: 0.6,
            speed: 30.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(enemy_pos),
        SimVelocity(Vec2::new(0.0, -30.0)),
    ));
    let mut matched_kill = false;
    let mut reader_cursor = bevy::ecs::message::MessageCursor::<SimFeedback>::default();
    for _ in 0..3 {
        step_fixed(&mut app);
        let events = app.world().resource::<Messages<SimFeedback>>();
        for ev in reader_cursor.read(events) {
            if let SimFeedback::UnitDefeated {
                team: Team::Enemy,
                kind: UnitKind::TelemetryDrone,
                weapon: Some(WeaponKind::GccRailgun),
                ..
            } = ev
            {
                matched_kill = true;
            }
        }
    }
    assert!(
        matched_kill,
        "Killing an enemy with GccRailgun must report kind and weapon in SimFeedback::UnitDefeated"
    );
}

#[test]
fn new_enemy_traits_shield_breaker_fork_split_and_cryo_rack() {
    use crate::components::{EnemyAttackKind, EnemyProjectile, LaneObstacle, ObstacleKind};

    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());

    // (a) Shield Breaker enemy projectile drains active shield/hardened timer.
    {
        let mut g = app.world_mut().resource_mut::<DefenseGarrison>();
        g.active_count = 4;
        g.shield_active_timer = 4.0;
        g.hardened_timer = 4.0;
    }
    app.world_mut().spawn((
        EnemyProjectile {
            is_boss_shot: false,
            attack_kind: EnemyAttackKind::ShieldBreaker,
            radius: 0.45,
            lifetime: 2.0,
            shield_breaker: true,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
        SimVelocity(Vec2::new(0.0, 12.0)),
    ));
    step_fixed(&mut app);
    {
        let g = app.world().resource::<DefenseGarrison>();
        assert!(
            g.shield_active_timer < 3.0,
            "ShieldBreaker projectile must drain shield_active_timer (got {})",
            g.shield_active_timer
        );
        assert!(
            g.hardened_timer < 3.0,
            "ShieldBreaker projectile must drain hardened_timer (got {})",
            g.hardened_timer
        );
    }

    // (b) Weapon damage multipliers apply weaknesses/strengths on projectile hit.
    let weak_target = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::RansomwareWarden, false, 0.0),
            SimPosition::new(Vec2::new(-3.0, 1.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let resist_target = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::RansomwareWarden, false, 0.0),
            SimPosition::new(Vec2::new(3.0, 1.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let start_hp = app.world().get::<SwarmUnit>(weak_target).unwrap().hp;
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::GccRailgun,
            damage: 100.0,
            radius: 0.35,
            speed: 35.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(-3.0, 1.4)),
        SimVelocity(Vec2::new(0.0, -35.0)),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::GrepTriSpread,
            damage: 100.0,
            radius: 0.35,
            speed: 35.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(3.0, 1.4)),
        SimVelocity(Vec2::new(0.0, -35.0)),
    ));
    step_fixed(&mut app);
    let weak_dmg = start_hp - app.world().get::<SwarmUnit>(weak_target).unwrap().hp;
    let resist_dmg = start_hp - app.world().get::<SwarmUnit>(resist_target).unwrap().hp;
    assert!(
        weak_dmg > resist_dmg * 1.5,
        "RansomwareWarden must take far more damage from GccRailgun ({weak_dmg}) than GrepTriSpread ({resist_dmg})"
    );

    // (c1) ForkBombImp killed by normal weapon splits into 2 UafEchoes.
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::ForkBombImp, false, 0.0),
        SimPosition::new(Vec2::new(-5.0, -2.0)),
        SimVelocity(Vec2::ZERO),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::GccRailgun,
            damage: 500.0,
            radius: 0.5,
            speed: 30.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(-5.0, -1.7)),
        SimVelocity(Vec2::new(0.0, -30.0)),
    ));
    step_fixed(&mut app);
    let echoes_after_normal = {
        let mut q = app.world_mut().query::<&SwarmUnit>();
        q.iter(app.world())
            .filter(|u| u.team == Team::Enemy && u.kind == UnitKind::UafEcho)
            .count()
    };
    assert_eq!(
        echoes_after_normal, 2,
        "ForkBombImp killed by non-Plasma/non-Cryo must split into 2 UafEchoes"
    );

    // (c2) ForkBombImp killed by RmRfPlasma must NOT split.
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::ForkBombImp, false, 0.0),
        SimPosition::new(Vec2::new(5.0, -2.0)),
        SimVelocity(Vec2::ZERO),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::RmRfPlasma,
            damage: 500.0,
            radius: 0.5,
            speed: 30.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(5.0, -1.7)),
        SimVelocity(Vec2::new(0.0, -30.0)),
    ));
    step_fixed(&mut app);
    let echoes_after_plasma = {
        let mut q = app.world_mut().query::<&SwarmUnit>();
        q.iter(app.world())
            .filter(|u| u.team == Team::Enemy && u.kind == UnitKind::UafEcho)
            .count()
    };
    assert_eq!(
        echoes_after_plasma, 2,
        "ForkBombImp killed by RmRfPlasma must not spawn additional UafEchoes"
    );

    // (d) Breaching CryoCoolerRack chills nearby enemies.
    let chill_foe = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(0.5, -5.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    app.world_mut().spawn((
        LaneObstacle {
            kind: ObstacleKind::CryoCoolerRack,
            half_extents: Vec2::new(1.3, 0.5),
            origin_x: 0.0,
            sway_amplitude: 0.0,
            sway_speed: 0.0,
            phase: 0.0,
            hp: 20.0,
            max_hp: 100.0,
            hit_timer: 0.0,
        },
        SimPosition::new(Vec2::new(0.0, -4.0)),
    ));
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 50.0,
            radius: 0.35,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, -3.4)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    step_fixed(&mut app);
    assert!(
        app.world().get::<SwarmUnit>(chill_foe).unwrap().chill_timer > 3.0,
        "Breaching CryoCoolerRack must chill nearby enemies"
    );
}

#[test]
fn speed_pad_overclocks_player_projectiles() {
    let mut app = test_app();
    app.world_mut().spawn((
        SpeedPad {
            half_extents: Vec2::new(1.5, 1.5),
            boost_mult: 1.55,
        },
        SimPosition::new(Vec2::new(0.0, 2.0)),
    ));
    let bolt = app
        .world_mut()
        .spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 20.0,
                radius: 0.28,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.5,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
                overclocked: false,
            },
            SimPosition::new(Vec2::new(0.0, 2.2)),
            SimVelocity(Vec2::new(0.0, -32.0)),
        ))
        .id();

    step_fixed(&mut app);

    let p = app.world().get::<Projectile>(bolt).unwrap();
    let v = app.world().get::<SimVelocity>(bolt).unwrap();
    assert!(p.overclocked, "Bolt crossing SpeedPad must be overclocked");
    assert!(p.damage >= 29.5, "Overclocked bolt must gain +50% damage");
    assert_eq!(p.pierce_left, 1, "Overclocked bolt must gain +1 pierce");
    assert!(v.0.y < -45.0, "Overclocked bolt must accelerate");
    assert!(p.overdrive_rainbow, "Overclocked bolt must glow rainbow");

    let e_on = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let e_off = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(6.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    step_fixed(&mut app);
    let y_on = app.world().get::<SimPosition>(e_on).unwrap().current.y;
    let y_off = app.world().get::<SimPosition>(e_off).unwrap().current.y;
    assert!(
        y_on < y_off,
        "Enemy advancing across SpeedPad must be slowed (on={y_on}, off={y_off})"
    );
}

#[test]
fn tactical_fork_bomb_detonates_and_splits() {
    use crate::components::{RunPerkKind, RunPerks, ThrownForkBomb};

    let mut app = test_app();
    app.world_mut().spawn(PlayerLauncher {
        x: 0.0,
        fire_cooldown: 99.0,
        ..Default::default()
    });
    app.world_mut()
        .resource_mut::<RunPerks>()
        .picked
        .push(RunPerkKind::ForkBombCluster);
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 4;
    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(0.0, -2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let initial_hp = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .throw_bomb_target = Some(Vec2::new(0.0, -2.0));

    // Step through launch -> primary detonation (~0.46s = ~28 fixed ticks at 60Hz).
    for _ in 0..32 {
        step_fixed(&mut app);
    }
    assert!(
        app.world().resource::<DefenseGarrison>().fork_bomb_cooldown > 0.0,
        "Throwing a Fork-Bomb must put it on cooldown"
    );
    let secondary_count = app
        .world_mut()
        .query::<&ThrownForkBomb>()
        .iter(app.world())
        .filter(|b| b.is_secondary)
        .count();
    assert_eq!(
        secondary_count, 4,
        "ForkBombCluster perk must split primary bomb into 4 sub-bombs"
    );
    let hp_after = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
    assert!(
        hp_after < initial_hp,
        "Primary Fork-Bomb blast must damage enemies in radius"
    );
}

#[test]
fn perk_draft_option_count_scales_with_stage() {
    use crate::components::WavePerkDraft;
    assert_eq!(WavePerkDraft::option_count_for_stage(1, false), 3);
    assert_eq!(WavePerkDraft::option_count_for_stage(2, false), 3);
    assert_eq!(WavePerkDraft::option_count_for_stage(3, false), 4);
    assert_eq!(WavePerkDraft::option_count_for_stage(6, false), 4);
    assert_eq!(WavePerkDraft::option_count_for_stage(7, false), 5);
    assert_eq!(WavePerkDraft::option_count_for_stage(1, true), 5);
}

#[test]
fn stage_weapons_tracks_dedups_and_resets_and_simultaneous_fork_bombs_do_not_panic() {
    use crate::components::{
        EnemyAttackKind, EnemyProjectile, ShowcaseKind, ShowcasePause, ThrownForkBomb, WeaponCrate,
    };
    use crate::level::{LevelDef, spawn_level};

    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 4;

    // 1. Picking up two crates of the same weapon records it once; picking up another appends it.
    app.world_mut().spawn((
        WeaponCrate {
            kind: WeaponKind::GrepTriSpread,
            hp: 1.0,
            max_hp: 1.0,
            radius: 1.2,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z)),
    ));
    app.world_mut().spawn((
        WeaponCrate {
            kind: WeaponKind::GrepTriSpread,
            hp: 1.0,
            max_hp: 1.0,
            radius: 1.2,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z)),
    ));
    app.world_mut().spawn((
        WeaponCrate {
            kind: WeaponKind::GccRailgun,
            hp: 1.0,
            max_hp: 1.0,
            radius: 1.2,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z)),
    ));
    step_fixed(&mut app);

    let gathered = app.world().resource::<MatchStats>().stage_weapons.clone();
    assert_eq!(
        gathered,
        vec![WeaponKind::GrepTriSpread, WeaponKind::GccRailgun],
        "stage_weapons must track distinct gathered weapons in order without duplicates"
    );

    // 2. Toggle ShowcasePause open & closed while two fork bombs detonate simultaneously over the
    //    same EnemyProjectile (verifies spent_enemy_bolts dedup and safe despawns).
    app.world_mut()
        .resource_mut::<ShowcasePause>()
        .trigger(ShowcaseKind::Weapon(WeaponKind::GccRailgun), 5.0);
    app.world_mut().spawn((
        EnemyProjectile {
            radius: 0.4,
            lifetime: 5.0,
            is_boss_shot: false,
            attack_kind: EnemyAttackKind::DroneLaser,
            shield_breaker: false,
        },
        SimPosition::new(Vec2::new(0.0, 0.0)),
        SimVelocity(Vec2::ZERO),
    ));
    for _ in 0..2 {
        app.world_mut().spawn((
            ThrownForkBomb {
                start: Vec2::new(0.0, 4.0),
                target: Vec2::new(0.0, 0.0),
                elapsed: 0.49,
                flight_time: 0.50,
                radius: 4.0,
                damage: 40.0,
                is_secondary: true,
                split_count: 0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ));
    }
    step_fixed(&mut app);
    app.world_mut().resource_mut::<ShowcasePause>().dismiss();
    for _ in 0..4 {
        step_fixed(&mut app);
    }

    // 3. Loading a new stage resets stage_weapons cleanly.
    let level = LevelDef::stage_one();
    let mut stats = app.world().resource::<MatchStats>().clone();
    assert!(!stats.stage_weapons.is_empty());
    let mut director = app.world().resource::<WaveDirector>().clone();
    let mut garrison = app.world().resource::<DefenseGarrison>().clone();
    let mut powerups = app
        .world()
        .resource::<crate::powerups::ActivePowerUps>()
        .clone();
    let upgrades = app.world().resource::<RepositoryUpgrades>().clone();
    let mut commands = app.world_mut().commands();
    spawn_level(
        &mut commands,
        1,
        &level,
        &config,
        &upgrades,
        &mut garrison,
        &mut director,
        &mut stats,
        &mut powerups,
    );
    app.world_mut().flush();
    assert!(
        stats.stage_weapons.is_empty(),
        "stage_weapons must start empty on a fresh stage"
    );
}

#[test]
fn civilian_car_blocks_both_teams_shots_and_rescue_sidelines_it() {
    use crate::components::{CivilianCar, EnemyAttackKind, EnemyProjectile};

    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 4;

    let car = app
        .world_mut()
        .spawn((
            CivilianCar {
                half_extents: Vec2::new(1.15, 2.05),
                speed_z: 0.0,
                rescuing: false,
                sideline_side: 1.0,
                steer_progress: 0.0,
                passengers: 2,
                blocked_shots: 0,
                hit_flash: 0.0,
            },
            SimPosition::new(Vec2::new(0.0, 2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
            SimPosition::new(Vec2::new(0.0, -2.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let enemy_start_hp = app.world().get::<SwarmUnit>(enemy).unwrap().hp;

    // 1. Player shot traveling toward enemy is BLOCKED by the civilian car.
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 30.0,
            radius: 0.28,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, 4.2)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    step_fixed(&mut app);

    assert!(
        app.world().get::<CivilianCar>(car).unwrap().blocked_shots >= 1,
        "Civilian car must absorb and count blocked player shots"
    );
    assert_eq!(
        app.world().get::<SwarmUnit>(enemy).unwrap().hp,
        enemy_start_hp,
        "Civilian car must protect enemies behind it from player shots"
    );

    // 2. Enemy shot traveling toward the player's squad is also BLOCKED by the civilian car.
    let ebolt = app
        .world_mut()
        .spawn((
            EnemyProjectile {
                radius: 0.3,
                lifetime: 2.0,
                is_boss_shot: false,
                attack_kind: EnemyAttackKind::DroneLaser,
                shield_breaker: false,
            },
            SimPosition::new(Vec2::new(0.0, -0.1)),
            SimVelocity(Vec2::new(0.0, 18.0)),
        ))
        .id();
    step_fixed(&mut app);

    assert!(
        app.world().get_entity(ebolt).is_err(),
        "Enemy bolt hitting the civilian car must despawn"
    );
    assert_eq!(
        app.world().resource::<DefenseGarrison>().active_count,
        4,
        "Civilian car must protect the player's squad from blocked enemy shots"
    );

    // 3. Dedicated rescue trigger sidelines the car and awards Coins, Ultimate charge & rescued count.
    let before_commits = app.world().resource::<MatchStats>().commits_earned;
    app.world_mut()
        .resource_mut::<crate::components::PlayerInputState>()
        .rescue_car = true;
    step_fixed(&mut app);

    let car_after = app.world().get::<CivilianCar>(car).unwrap();
    assert!(car_after.rescuing, "Rescue input must sideline the car");
    assert_eq!(app.world().resource::<MatchStats>().civilians_rescued, 2);
    assert!(
        app.world().resource::<MatchStats>().commits_earned >= before_commits + 25,
        "Rescuing civilians must grant bonus Coins"
    );
    assert_eq!(app.world().resource::<DefenseGarrison>().active_count, 5);

    // 4. While rescuing, player shots pass cleanly through to hit the enemy.
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 30.0,
            radius: 0.28,
            speed: 32.0,
            hardened: false,
            memory_safe: false,
            giant: false,
            ferris_bolt: false,
            pierce_left: 0,
            splash_radius: 0.0,
            hit_entities: Vec::new(),
            lifetime: 1.0,
            from_teamup: false,
            bounces_left: 0,
            cryo: false,
            chain_lightning: false,
            overdrive_rainbow: false,
            overclocked: false,
        },
        SimPosition::new(Vec2::new(0.0, -1.5)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));
    let _ = config;
    step_fixed(&mut app);

    assert!(
        app.world().get::<SwarmUnit>(enemy).unwrap().hp < enemy_start_hp,
        "Once sidelined/rescuing, the car must no longer block player shots"
    );
}

#[test]
fn captured_relay_fires_turret_and_grants_supply_when_squad_full() {
    let mut app = test_app();
    let max_slots = app.world().resource::<DefenseGarrison>().max_slots;
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = max_slots;
    let launcher = app.world_mut().spawn(PlayerLauncher::default()).id();
    let relay = app
        .world_mut()
        .spawn((
            CaptureRelay {
                owner: Team::Friendly,
                hp: 100.0,
                max_hp: 100.0,
                radius: 1.05,
                spawn_timer: 0.01,
                fire_timer: 0.01,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(3.0, 0.0)),
        ))
        .id();
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Enemy, UnitKind::KernelOgre, false, 0.0),
        SimPosition::new(Vec2::new(3.0, -6.0)),
        SimVelocity(Vec2::ZERO),
    ));

    let before_commits = app.world().resource::<MatchStats>().commits_earned;
    step_fixed(&mut app);

    let fired_count = app
        .world_mut()
        .query::<&Projectile>()
        .iter(app.world())
        .filter(|p| p.overclocked && p.weapon == WeaponKind::GccRailgun)
        .count();
    assert!(
        fired_count >= 1,
        "Captured friendly relay must fire overclocked piercing turret bolts at enemies"
    );
    assert!(
        app.world().resource::<MatchStats>().commits_earned >= before_commits + 15,
        "Full-squad relay supply tick must award +15 bonus Coins"
    );
    assert!(
        app.world()
            .get::<PlayerLauncher>(launcher)
            .unwrap()
            .ultimate_charge
            >= 8.0,
        "Full-squad relay supply tick must charge Ultimate"
    );
    assert!(
        app.world().get::<CaptureRelay>(relay).unwrap().hit_timer > 0.0,
        "Firing relay must pulse hit_timer for visual feedback"
    );
}

#[test]
fn projectile_coalescing_preserves_dps_under_high_load() {
    let mut app = test_app();
    app.world_mut().spawn(PlayerLauncher {
        x: 0.0,
        fire_cooldown: 0.0,
        ..Default::default()
    });
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 30;
    app.world_mut().resource_mut::<DefenseGarrison>().weapon = WeaponKind::GrepTriSpread;

    // Step 1: measure baseline total volley damage with 0 pre-existing bolts.
    step_fixed(&mut app);
    let baseline: Vec<f32> = app
        .world_mut()
        .query::<&Projectile>()
        .iter(app.world())
        .map(|p| p.damage)
        .collect();
    let baseline_count = baseline.len();
    let baseline_dmg: f32 = baseline.iter().sum();
    assert!(
        baseline_count >= 6,
        "Baseline GrepTriSpread volley should fire multiple spread bolts (got {baseline_count})"
    );

    // Clear and spawn 48 dummy active bolts to trigger full coalescing (>= 44).
    let old: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<Projectile>>()
        .iter(app.world())
        .collect();
    for e in old {
        app.world_mut().despawn(e);
    }
    for _ in 0..48 {
        app.world_mut().spawn((
            Projectile {
                weapon: WeaponKind::ShPeaShooter,
                damage: 0.0,
                radius: 0.25,
                speed: 32.0,
                hardened: false,
                memory_safe: false,
                giant: false,
                ferris_bolt: false,
                pierce_left: 0,
                splash_radius: 0.0,
                hit_entities: Vec::new(),
                lifetime: 1.0,
                from_teamup: false,
                bounces_left: 0,
                cryo: false,
                chain_lightning: false,
                overdrive_rainbow: false,
                overclocked: false,
            },
            SimPosition::new(Vec2::new(0.0, -5.0)),
            SimVelocity(Vec2::ZERO),
        ));
    }
    app.world_mut()
        .query::<&mut PlayerLauncher>()
        .single_mut(app.world_mut())
        .unwrap()
        .fire_cooldown = 0.0;

    step_fixed(&mut app);
    let coalesced: Vec<f32> = app
        .world_mut()
        .query::<&Projectile>()
        .iter(app.world())
        .filter(|p| p.damage > 0.0)
        .map(|p| p.damage)
        .collect();
    let coalesced_dmg: f32 = coalesced.iter().sum();
    assert_eq!(
        coalesced.len(),
        1,
        "Above 44 active bolts, a volley must coalesce to 1 high-damage bolt"
    );
    assert!(
        (coalesced_dmg - baseline_dmg).abs() < 0.5,
        "Coalesced volley DPS must match baseline (baseline={baseline_dmg}, coalesced={coalesced_dmg})"
    );
}

#[test]
fn enemy_level_scales_with_stage_and_armor_resists_blast_until_cracked() {
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(1), 1);
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(2), 1);
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(3), 2);
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(6), 3);
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(10), 4);
    assert_eq!(SwarmUnit::base_enemy_level_for_stage(15), 5);
    assert!(SwarmUnit::base_enemy_level_for_stage(25) >= 10);

    let mut unit = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::DrmLock, false, 0.0);
    let base_hp = unit.max_hp;
    let base_speed = unit.speed;
    let base_dps = unit.dps;
    unit.apply_enemy_level(4, 1.5);
    assert_eq!(unit.level, 4);
    assert!(unit.max_hp > base_hp * 2.0);
    assert!(unit.speed > base_speed);
    assert!(unit.dps > base_dps);
    assert!(unit.armor_shield > 0.0);

    // Blast damage is mitigated while armor shield holds, whereas overclocked Railgun shreds it.
    let mut blast_copy = unit.clone();
    let (blast_dealt, _) =
        blast_copy.apply_incoming_damage(100.0, WeaponKind::RmRfPlasma, false, true);
    let mut rail_copy = unit.clone();
    let (rail_dealt, _) =
        rail_copy.apply_incoming_damage(100.0, WeaponKind::GccRailgun, true, false);
    assert!(
        blast_dealt < 60.0,
        "Expected blast resistance, got {blast_dealt}"
    );
    assert!(
        rail_dealt > blast_dealt * 2.0,
        "Expected Railgun -O3 shred > blast"
    );

    // Once armor shield shatters, subsequent blast damage hits at full 1.0x!
    let (_, shattered) = unit.apply_incoming_damage(500.0, WeaponKind::GccRailgun, true, false);
    assert!(shattered);
    assert!(unit.armor_shield <= 0.0);
    assert_eq!(unit.blast_damage_multiplier(), 1.0);
}

#[test]
fn campaign_acts_cover_all_fifteen_stages_and_endless() {
    for stage in 1..=15 {
        let act = crate::level::campaign_act_for_stage(stage);
        let expected_act = ((stage - 1) / 3 + 1) as u8;
        assert_eq!(act.act_number, expected_act);
        assert_eq!(act.final_stage, (expected_act as usize) * 3);
        assert!(!act.sector_name.is_empty());
        assert!(!act.mission_goal.is_empty());
    }
    let endless = crate::level::campaign_act_for_stage(16);
    assert_eq!(endless.act_number, 6);
    assert_eq!(endless.roman, "∞");
}
