use super::*;

#[test]
fn stage_spawns_multi_wave_director_and_defeating_mobile_boss_triggers_victory() {
    let mut app = test_app();
    let level = LevelDef::stage_one();
    let config = app.world().resource::<SimConfig>().clone();
    let upgrades = RepositoryUpgrades::default();
    let mut garrison = DefenseGarrison::default();
    let mut director = WaveDirector::default();
    let mut stats = MatchStats::default();
    let mut powerups = ActivePowerUps::default();
    spawn_level(
        &mut app.world_mut().commands(),
        1,
        &level,
        &config,
        &upgrades,
        &mut garrison,
        &mut director,
        &mut stats,
        &mut powerups,
    );
    app.world_mut().insert_resource(garrison);
    app.world_mut().insert_resource(director);
    app.world_mut().insert_resource(stats);
    app.world_mut().insert_resource(powerups);
    app.world_mut().flush();

    // Confirm static EnemyBase pillar is gone and multi-wave director has >= 6 waves!
    let mut base_q = app.world_mut().query::<&EnemyBase>();
    assert_eq!(base_q.iter(app.world()).count(), 0);
    assert!(app.world().resource::<WaveDirector>().total_waves >= 6);

    // Fast-forward to the final wave boundary to spawn the mobile 3D Boss!
    {
        let mut dir = app.world_mut().resource_mut::<WaveDirector>();
        dir.current_wave = dir.total_waves;
        dir.wave_elapsed = dir.wave_duration;
    }
    step_fixed(&mut app);
    assert!(app.world().resource::<WaveDirector>().boss_spawned);

    // Defeat the Boss (and any escorts) -> triggers MatchState::Victory!
    let mut uq = app.world_mut().query::<&mut SwarmUnit>();
    let mut boss_found = false;
    for mut unit in uq.iter_mut(app.world_mut()) {
        if unit.team == Team::Enemy {
            if matches!(unit.kind, UnitKind::Boss(_)) {
                boss_found = true;
            }
            unit.hp = 0.0;
        }
    }
    assert!(boss_found, "Final wave must spawn a mobile 3D Boss unit");

    step_fixed(&mut app);
    app.update();

    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Victory
    );
}

#[test]
fn endless_generator_scales_deterministically_and_drafts_kernel_modules() {
    use crate::endless::{ArenaBiome, EndlessRunState, KernelModule, generate_endless_stage};
    use crate::seasons::SeasonId;

    let s16_a = generate_endless_stage(16, 20261222, true, SeasonId::None);
    let s16_b = generate_endless_stage(16, 20261222, true, SeasonId::None);
    assert_eq!(s16_a.level.name, s16_b.level.name);
    assert_eq!(s16_a.mutators, s16_b.mutators);
    assert!(!s16_a.is_milestone_boss);
    assert_eq!(s16_a.biome, ArenaBiome::for_stage(16));

    let s20 = generate_endless_stage(20, 20261222, false, SeasonId::Easter);
    assert!(s20.is_milestone_boss);
    assert_eq!(s20.level.boss_modifier, BossModifier::MultiCveCitadel);
    assert!(s20.level.base_hp > s16_a.level.base_hp);
    // Easter spawns an extra Golden Egg Power-Up crate!
    assert_eq!(s20.level.crates.len(), 3);

    let mut run = EndlessRunState::default();
    run.start_run(42, false);
    let picks = run.roll_module_draft();
    assert_ne!(picks[0], picks[1]);
    assert_ne!(picks[1], picks[2]);
    let picked = run.accept_draft_choice(1).expect("should accept draft");
    assert_eq!(picked, picks[1]);
    assert!(run.pending_draft.is_none());
    assert_eq!(run.loaded_modules.len(), 1);

    // Verify eBPF Auto-Patch absorbs a Root2Shell hijack in simulation.
    let mut app = test_app();
    {
        let mut er = app.world_mut().resource_mut::<EndlessRunState>();
        er.start_run(7, false);
        er.loaded_modules.push(KernelModule::EbpfShield);
        er.refresh_stage_shields();
        assert_eq!(er.ebpf_shields_remaining, 2);
    }
    let mut elite = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Root2ShellElite, false, 0.0);
    elite.special_cooldown = 0.0;
    app.world_mut()
        .spawn((elite, SimPosition::new(Vec2::ZERO), SimVelocity(Vec2::ZERO)));
    let tux = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(1.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    step_fixed(&mut app);
    assert_eq!(
        app.world().get::<SwarmUnit>(tux).unwrap().team,
        Team::Friendly
    );
    assert_eq!(
        app.world()
            .resource::<EndlessRunState>()
            .ebpf_shields_remaining,
        1
    );
    assert_eq!(app.world().resource::<MatchStats>().root2shell_hijacks, 0);
}

#[test]
fn stage1_onboarding_editor_distro_and_firewall_breach_work() {
    use crate::components::{DistroKind, EditorPath, LaneObstacle, Projectile, WeaponKind};

    // 1. Editor Path & Distro multipliers.
    let mut up = RepositoryUpgrades::default();
    assert_eq!(up.editor_path, EditorPath::Nano);
    assert_eq!(up.active_distro, DistroKind::Ubuntu);
    assert_eq!(up.starting_defenders(), 6); // 4 base + 2 Nano bonus

    up.editor_path = EditorPath::Vim;
    up.active_distro = DistroKind::Arch;
    assert!(up.unit_hp_mult() > 1.20);
    assert_eq!(up.extra_pierce(), 1);
    assert!(up.fire_rate_mult() >= 1.19);

    up.editor_path = EditorPath::Emacs;
    up.active_distro = DistroKind::NixOs;
    assert!(up.powerup_duration_mult() >= 1.34);
    assert!(up.charge_rate_mult() >= 1.24);
    assert_eq!(up.bonus_gate_tux(), 1);

    up.active_distro = DistroKind::Debian;
    assert!(up.debuff_duration_mult() <= 0.66);

    // 2. Stage 1 gentle onboarding + Firewall Breach AoE!
    let mut app = test_app();
    {
        let catalog = app.world().resource::<CampaignCatalog>().clone();
        let config = app.world().resource::<SimConfig>().clone();
        let upgrades = RepositoryUpgrades::default();
        let mut garrison = DefenseGarrison::default();
        let mut director = WaveDirector::default();
        let mut stats = MatchStats::default();
        let mut powerups = ActivePowerUps::default();
        let mut world_cmds = app.world_mut().commands();
        spawn_level(
            &mut world_cmds,
            1,
            catalog.stage(0),
            &config,
            &upgrades,
            &mut garrison,
            &mut director,
            &mut stats,
            &mut powerups,
        );
        assert!(
            director.enemy_hp_scale < 1.05,
            "Stage 1 enemy HP scale should remain approachable for onboarding (got {})",
            director.enemy_hp_scale
        );
        assert_eq!(director.wave_size, 3);
    }

    // 3. Firewall Breach AoE on clean test_app(): destroying a solid wall blasts nearby enemies,
    //    awards +35 Commits, and reinforces +1 Tux!
    let mut app = test_app();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 4;

    let before_tux = app.world().resource::<DefenseGarrison>().active_count;
    let before_commits = app.world().resource::<MatchStats>().commits_earned;
    let wall = app
        .world_mut()
        .spawn((
            LaneObstacle {
                kind: crate::components::ObstacleKind::FirewallBarricade,
                half_extents: Vec2::new(1.5, 0.5),
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                hp: 5.0,
                max_hp: 100.0,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(0.0, 2.0)),
        ))
        .id();
    let enemy = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::BloatwareCube, false, 0.0),
            SimPosition::new(Vec2::new(0.5, 0.5)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let enemy_hp_before = app.world().get::<SwarmUnit>(enemy).unwrap().hp;
    app.world_mut().spawn((
        Projectile {
            weapon: WeaponKind::ShPeaShooter,
            damage: 25.0,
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
        SimPosition::new(Vec2::new(0.0, 2.5)),
        SimVelocity(Vec2::new(0.0, -32.0)),
    ));

    step_fixed(&mut app);

    assert!(
        app.world().get_entity(wall).is_err(),
        "Destroyed solid wall should despawn"
    );
    // Enemy within Firewall Breach radius (3.6) should either be killed or heavily damaged!
    if let Ok(ent) = app.world().get_entity(enemy)
        && let Some(u) = ent.get::<SwarmUnit>()
    {
        assert!(
            u.hp < enemy_hp_before,
            "Firewall Breach AoE should damage enemies behind the destroyed wall"
        );
    }
    assert!(
        app.world().resource::<DefenseGarrison>().active_count > before_tux,
        "Firewall Breach should reinforce +1 Tux"
    );
    assert!(
        app.world().resource::<MatchStats>().commits_earned >= before_commits + 35,
        "Firewall Breach should award +35 Commits"
    );
}

#[test]
fn difficulty_modes_and_playable_tutorial_progress_cleanly() {
    use crate::components::DifficultyMode;
    use crate::tutorial::spawn_tutorial_stage;

    // 1. DifficultyMode multipliers scale monotonically Relaxed < Standard < RootMode.
    let mut up = RepositoryUpgrades {
        difficulty: DifficultyMode::Relaxed,
        ..Default::default()
    };
    let relaxed_hp = up.enemy_hp_mult();
    assert!(relaxed_hp < 0.95);
    assert!(up.enemy_speed_mult() < 0.95);
    assert!(up.debuff_duration_mult() < 0.65);

    up.difficulty = DifficultyMode::Standard;
    let std_hp = up.enemy_hp_mult();
    assert!(std_hp > relaxed_hp);

    up.difficulty = DifficultyMode::RootMode;
    assert!(up.enemy_hp_mult() > std_hp && up.enemy_hp_mult() > 2.0);
    assert!(up.enemy_speed_mult() > 1.2);
    assert!(up.difficulty.spawn_rate_mult() > 1.5);
    assert!(up.difficulty.counterfire_rate_mult() > 1.4);
    assert!(up.commits_bonus_mult() >= 1.5);

    // 2. Stage 0 playable tutorial spawns cleanly and advances through Beat 0 -> Beat 1 on steer.
    let mut app = test_app();
    {
        let config = app.world().resource::<SimConfig>().clone();
        let upgrades = RepositoryUpgrades::default();
        let mut garrison = DefenseGarrison::default();
        let mut director = WaveDirector::default();
        let mut stats = MatchStats::default();
        let mut powerups = ActivePowerUps::default();
        let mut tutorial = TutorialState::default();
        let mut world_cmds = app.world_mut().commands();
        spawn_tutorial_stage(
            &mut world_cmds,
            &config,
            &upgrades,
            &mut garrison,
            &mut director,
            &mut stats,
            &mut powerups,
            &mut tutorial,
        );
        assert!(tutorial.active);
        assert_eq!(tutorial.step, 0);
        *app.world_mut().resource_mut::<DefenseGarrison>() = garrison;
        *app.world_mut().resource_mut::<WaveDirector>() = director;
        *app.world_mut().resource_mut::<MatchStats>() = stats;
        *app.world_mut().resource_mut::<TutorialState>() = tutorial;
    }
    app.world_mut().flush();

    // Steer right for ~0.4s so steered_distance exceeds 3.0 -> advances to Step 1 & spawns +3 Gate!
    app.world_mut().resource_mut::<PlayerInputState>().move_axis = 1.0;
    for _ in 0..30 {
        step_fixed(&mut app);
    }
    assert!(
        app.world().resource::<TutorialState>().step >= 1,
        "Steering Tux in Beat 0 should advance playable tutorial to Beat 1"
    );
}
