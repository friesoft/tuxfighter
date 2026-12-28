use super::*;

#[test]
fn all_ten_campaign_levels_and_ron_registries_parse_cleanly() {
    let catalog = CampaignCatalog::load_embedded().expect("embedded RON assets should parse");
    assert_eq!(catalog.levels.len(), 15);
    assert_eq!(catalog.heroes.len(), 6);
    assert_eq!(catalog.teamups.len(), 5);
    assert!(catalog.cves.len() >= 7);
    assert_eq!(catalog.stage(7).boss_modifier, BossModifier::HeartbleedLeak);
    assert_eq!(
        catalog.stage(8).boss_modifier,
        BossModifier::Log4ShellShockwave
    );
    assert_eq!(
        catalog.stage(9).boss_modifier,
        BossModifier::MultiCveCitadel
    );
}

#[test]
fn gate_multiplication_is_idempotent_and_merges_past_cap() {
    let mut app = test_app();
    app.world_mut()
        .resource_mut::<SimConfig>()
        .max_units_per_team = 2;

    app.world_mut().spawn((
        Gate {
            id: 0,
            kind: GateKind::Multiply(3),
            half_width: 3.0,
            depth: 1.0,
            origin_x: 0.0,
            sway_amplitude: 0.0,
            sway_speed: 0.0,
            phase: 0.0,
            scroll_speed: 0.0,
            hit_accumulator: 0.0,
            row_group: 0,
            repainted_timer: 0.0,
            pulse_timer: 0.0,
            trigger_count: 0,
        },
        SimPosition::new(Vec2::new(0.0, 0.0)),
    ));
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
        SimPosition::new(Vec2::new(0.0, 0.0)),
        SimVelocity(Vec2::new(0.0, -5.0)),
    ));

    step_fixed(&mut app);
    step_fixed(&mut app);

    let mut q = app.world_mut().query::<&SwarmUnit>();
    let units: Vec<&SwarmUnit> = q
        .iter(app.world())
        .filter(|u| u.team == Team::Friendly)
        .collect();

    assert_eq!(units.len(), 2);
    let total_strength: u16 = units.iter().map(|u| u.strength).sum();
    assert_eq!(total_strength, 3);
}

#[test]
fn root2shell_hijacks_unhardened_but_respects_livepatch_shield() {
    let mut app = test_app();

    let mut elite = SwarmUnit::spawn_stats(Team::Enemy, UnitKind::Root2ShellElite, false, 0.0);
    elite.special_cooldown = 0.0;
    app.world_mut().spawn((
        elite,
        SimPosition::new(Vec2::new(0.0, 0.0)),
        SimVelocity(Vec2::ZERO),
    ));

    let unhardened = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(1.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let hardened = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, true, 0.0),
            SimPosition::new(Vec2::new(-1.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    step_fixed(&mut app);

    assert_eq!(
        app.world().get::<SwarmUnit>(unhardened).unwrap().team,
        Team::Enemy
    );
    assert_eq!(
        app.world().get::<SwarmUnit>(hardened).unwrap().team,
        Team::Friendly
    );
}

#[test]
fn dirty_wrap_escalates_on_gate_crossing() {
    let mut app = test_app();
    app.world_mut().spawn((
        Gate {
            id: 1,
            kind: GateKind::Multiply(2),
            half_width: 3.0,
            depth: 1.0,
            origin_x: 0.0,
            sway_amplitude: 0.0,
            sway_speed: 0.0,
            phase: 0.0,
            scroll_speed: 0.0,
            hit_accumulator: 0.0,
            row_group: 0,
            repainted_timer: 0.0,
            pulse_timer: 0.0,
            trigger_count: 0,
        },
        SimPosition::new(Vec2::new(0.0, 0.0)),
    ));
    let dw = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Enemy, UnitKind::DirtyWrapUnpriv, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    step_fixed(&mut app);

    assert_eq!(
        app.world().get::<SwarmUnit>(dw).unwrap().kind,
        UnitKind::DirtyWrapRoot
    );
}

#[test]
fn teamup_open_canvas_repaints_red_gates_and_rust_in_kernel_hardens() {
    assert_eq!(
        TeamUpKind::for_pair(HeroId::CuteTux, Some(HeroId::Ferris)),
        Some(TeamUpKind::RustInTheKernel)
    );
    assert_eq!(
        TeamUpKind::for_pair(HeroId::CuteTux, Some(HeroId::Wilber)),
        Some(TeamUpKind::OpenCanvas)
    );

    let mut app = test_app();
    app.world_mut().insert_resource(HeroLoadout {
        primary: HeroId::CuteTux,
        partner: Some(HeroId::Wilber),
        unlocked_heroes: vec![HeroId::CuteTux, HeroId::Wilber],
    });
    let mut launcher = PlayerLauncher::default();
    launcher.ultimate_charge = launcher.ultimate_max;
    app.world_mut().spawn(launcher);
    let red_gate = app
        .world_mut()
        .spawn((
            Gate {
                id: 2,
                kind: GateKind::Subtract(5),
                half_width: 2.0,
                depth: 0.6,
                origin_x: 0.0,
                sway_amplitude: 0.0,
                sway_speed: 0.0,
                phase: 0.0,
                scroll_speed: 0.0,
                hit_accumulator: 0.0,
                row_group: 0,
                repainted_timer: 0.0,
                pulse_timer: 0.0,
                trigger_count: 0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ))
        .id();

    app.world_mut()
        .resource_mut::<PlayerInputState>()
        .trigger_ultimate = true;
    step_fixed(&mut app);

    assert!(app.world().get::<Gate>(red_gate).unwrap().repainted_timer > 4.0);
}

#[test]
fn powerup_crate_activates_twin_stream_and_level_roundtrips_ron() {
    let level = LevelDef::stage_one();
    let ron_str = ron::to_string(&level).expect("serialize level");
    let parsed = LevelDef::parse_ron(&ron_str).expect("parse level");
    assert_eq!(parsed.name, level.name);
    assert_eq!(parsed.gates.len(), level.gates.len());

    let mut app = test_app();
    let crate_ent = app
        .world_mut()
        .spawn((
            PowerUpCrate {
                kind: PowerUpKind::TeeTwinStream,
                hp: 55.0,
                max_hp: 55.0,
                radius: 1.0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ))
        .id();
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
        SimPosition::new(Vec2::new(0.0, 0.0)),
        SimVelocity(Vec2::ZERO),
    ));

    step_fixed(&mut app);
    assert!(app.world().resource::<ActivePowerUps>().is_twin_stream());
    assert!(
        app.world().get_entity(crate_ent).is_err(),
        "Power-up crate must vanish immediately when collected"
    );
}

#[test]
fn capture_relay_flips_friendly_and_spawns_reinforcements() {
    let mut app = test_app();
    let relay = app
        .world_mut()
        .spawn((
            CaptureRelay {
                owner: Team::Enemy,
                hp: 1.0,
                max_hp: 100.0,
                radius: 1.2,
                spawn_timer: 1.0,
                fire_timer: 0.55,
                hit_timer: 0.0,
            },
            SimPosition::new(Vec2::new(0.0, 0.0)),
        ))
        .id();
    app.world_mut().spawn((
        SwarmUnit::spawn_stats(
            Team::Friendly,
            UnitKind::Champion(HeroId::CuteTux),
            true,
            0.0,
        ),
        SimPosition::new(Vec2::new(0.0, 0.0)),
        SimVelocity(Vec2::ZERO),
    ));

    step_fixed(&mut app);
    assert_eq!(
        app.world().get::<CaptureRelay>(relay).unwrap().owner,
        Team::Friendly
    );
    assert_eq!(app.world().resource::<MatchStats>().relays_captured, 1);
}

#[test]
fn speed_pad_boosts_unit_and_cron_gear_deflects() {
    let mut app = test_app();
    app.world_mut().spawn((
        SpeedPad {
            half_extents: Vec2::new(2.0, 2.0),
            boost_mult: 1.5,
        },
        SimPosition::new(Vec2::new(0.0, 0.0)),
    ));
    app.world_mut().spawn((
        CronGear {
            radius: 1.5,
            spin_speed: 3.0,
            angle: 0.0,
        },
        SimPosition::new(Vec2::new(4.0, 0.0)),
    ));
    let u_pad = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(0.0, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();
    let u_gear = app
        .world_mut()
        .spawn((
            SwarmUnit::spawn_stats(Team::Friendly, UnitKind::MiniTux, false, 0.0),
            SimPosition::new(Vec2::new(4.2, 0.0)),
            SimVelocity(Vec2::ZERO),
        ))
        .id();

    step_fixed(&mut app);
    assert!(
        app.world()
            .get::<SwarmUnit>(u_pad)
            .unwrap()
            .speed_boost_timer
            > 1.0
    );
    let gear_pos = app.world().get::<SimPosition>(u_gear).unwrap().current;
    assert!(gear_pos.distance(Vec2::new(4.0, 0.0)) >= 1.8);
}

#[test]
fn nix_launcher_fires_three_unit_volley_and_boss_modifiers_trigger() {
    let mut app = test_app();
    app.world_mut()
        .resource_mut::<RepositoryUpgrades>()
        .selected_launcher = LauncherKind::NixLauncher;
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut().resource_mut::<PlayerInputState>().firing = true;
    app.world_mut().spawn((
        EnemyBase {
            name: "Test Citadel".to_string(),
            hp: 5000.0,
            max_hp: 5000.0,
            radius: 2.2,
            spawn_timer: 99.0,
            spawn_interval: 99.0,
            wave_size: 1,
            cve_timer: 99.0,
            cve_interval: 99.0,
            regresshion_timer: 99.0,
            regresshion_interval: 99.0,
            boss_modifier: BossModifier::HeartbleedLeak,
            boss_timer: 0.0,
        },
        SimPosition::new(Vec2::new(0.0, -16.0)),
    ));

    step_fixed(&mut app);
    assert_eq!(app.world().resource::<MatchStats>().friendly_spawned, 3);

    let mut q = app.world_mut().query::<&SwarmUnit>();
    let leaked_enemies = q
        .iter(app.world())
        .filter(|u| u.team == Team::Enemy)
        .count();
    assert_eq!(leaked_enemies, 4);
}

#[test]
fn default_state_is_title_screen_and_does_not_auto_play() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        TuxFighterSimPlugin,
    ));
    app.update();
    assert_eq!(
        *app.world().resource::<State<MatchState>>().get(),
        MatchState::Title,
        "Game must open on Title screen instead of starting immediately"
    );
}

#[test]
fn midrun_weapon_crate_and_cursed_powerdown_crate_behave_correctly() {
    let mut app = test_app();
    let config = app.world().resource::<SimConfig>().clone();
    app.world_mut().spawn(PlayerLauncher::default());
    app.world_mut()
        .resource_mut::<DefenseGarrison>()
        .active_count = 6;

    // Touching a WeaponCrate equips the weapon and vanishes the crate.
    let wc = app
        .world_mut()
        .spawn((
            WeaponCrate {
                kind: WeaponKind::GccRailgun,
                hp: 26.0,
                max_hp: 26.0,
                radius: 0.85,
            },
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
        ))
        .id();
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().weapon,
        WeaponKind::GccRailgun
    );
    assert!(app.world().get_entity(wc).is_err());

    // Touching a CursedCrate (DowngradeWeapon) downgrades GccRailgun -> GrepTriSpread!
    let cc = app
        .world_mut()
        .spawn((
            CursedCrate {
                kind: PowerDownKind::DowngradeWeapon,
                hp: 48.0,
                max_hp: 48.0,
                radius: 0.85,
            },
            SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
        ))
        .id();
    step_fixed(&mut app);
    assert_eq!(
        app.world().resource::<DefenseGarrison>().weapon,
        WeaponKind::GrepTriSpread
    );
    assert!(app.world().get_entity(cc).is_err());

    // Touching a MemoryLeak cursed crate slows fire rate via ActivePowerUps!
    app.world_mut().spawn((
        CursedCrate {
            kind: PowerDownKind::MemoryLeak,
            hp: 48.0,
            max_hp: 48.0,
            radius: 0.85,
        },
        SimPosition::new(Vec2::new(0.0, config.player_z - 0.85)),
    ));
    step_fixed(&mut app);
    assert!(app.world().resource::<ActivePowerUps>().memory_leak_secs > 5.0);
    assert!(
        app.world()
            .resource::<ActivePowerUps>()
            .fire_rate_multiplier()
            < 0.7
    );
}

#[test]
fn seasonal_calendar_and_gregorian_easter_computus_are_exact() {
    use crate::seasons::{SeasonId, easter_sunday, ymd_from_unix_secs};

    assert_eq!(easter_sunday(2024), (3, 31));
    assert_eq!(easter_sunday(2025), (4, 20));
    assert_eq!(easter_sunday(2026), (4, 5));
    assert_eq!(easter_sunday(2027), (3, 28));
    assert_eq!(easter_sunday(2028), (4, 16));

    assert_eq!(SeasonId::for_date(2026, 12, 24), SeasonId::Christmas);
    assert_eq!(SeasonId::for_date(2026, 12, 31), SeasonId::NewYear);
    assert_eq!(SeasonId::for_date(2027, 1, 2), SeasonId::NewYear);
    assert_eq!(SeasonId::for_date(2026, 4, 5), SeasonId::Easter);
    assert_eq!(SeasonId::for_date(2026, 3, 29), SeasonId::Easter);
    assert_eq!(SeasonId::for_date(2026, 8, 25), SeasonId::KernelDay);
    assert_eq!(SeasonId::for_date(2026, 10, 31), SeasonId::Halloween);
    assert_eq!(SeasonId::for_date(2026, 6, 15), SeasonId::None);

    // 2026-12-22T00:00:00Z = 1797897600
    assert_eq!(ymd_from_unix_secs(1_797_897_600), (2026, 12, 22));
}

#[test]
fn achievements_track_one_shot_incremental_and_distinct_teamups() {
    use crate::achievements::{AchievementId, AchievementProgress};

    let mut progress = AchievementProgress::default();
    let u1 = progress.unlock(AchievementId::FirstBoot).unwrap();
    assert!(u1.newly_unlocked);
    // Second unlock is idempotent.
    assert!(progress.unlock(AchievementId::FirstBoot).is_none());

    let inc1 = progress
        .increment(AchievementId::Root2ShellSurvivor, 4)
        .unwrap();
    assert!(!inc1.newly_unlocked);
    assert_eq!(progress.count(AchievementId::Root2ShellSurvivor), 4);

    let inc2 = progress
        .increment(AchievementId::Root2ShellSurvivor, 8)
        .unwrap();
    assert!(inc2.newly_unlocked);
    assert_eq!(inc2.delta_applied, 6);
    assert!(progress.is_unlocked(AchievementId::Root2ShellSurvivor));

    assert!(
        progress
            .record_teamup(TeamUpKind::RustInTheKernel)
            .is_some()
    );
    assert!(
        progress
            .record_teamup(TeamUpKind::RustInTheKernel)
            .is_none()
    );
    assert!(progress.record_teamup(TeamUpKind::OpenCanvas).is_some());
    let dream = progress
        .record_teamup(TeamUpKind::GoroutineForkBomb)
        .unwrap();
    assert!(dream.newly_unlocked);
    assert!(progress.is_unlocked(AchievementId::DreamTeam));
}
