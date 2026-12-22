use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    EnemyBase, HeroId, LauncherKind, MatchState, MatchStats, PlayerInputState, PlayerLauncher,
    RepositoryUpgrades,
};
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};
use tuxfighter_sim::level::CampaignCatalog;
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::save::{SaveProfile, save_profile};
use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture, GraphicsQuality};

#[derive(Resource, Default)]
pub struct StageActionQueue {
    pub load_stage: Option<usize>,
    pub restart_current: bool,
    pub toggle_repository: bool,
}

#[derive(Resource, Default)]
pub struct RepositoryMenuOpen(pub bool);

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct BaseHpText;

#[derive(Component)]
pub struct PerfText;

#[derive(Component)]
pub struct LoadoutText;

#[derive(Component)]
pub struct AdvisoryText;

#[derive(Component)]
pub struct UltimateButton;

#[derive(Component)]
pub struct UltimateButtonText;

#[derive(Component)]
pub struct MatchOverlay;

#[derive(Component)]
pub struct MatchOverlayTitle;

#[derive(Component)]
pub struct NextStageButton;

#[derive(Component)]
pub struct RepositoryDrawer;

#[derive(Component)]
pub struct RepositorySummaryText;

pub fn spawn_hud(mut commands: Commands) {
    // Top adaptive HUD bar (respects foldable cutouts/safe-area insets).
    commands
        .spawn((
            HudTopBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(10.0),
                ..default()
            },
        ))
        .with_children(|top| {
            // Left button: open THE REPOSITORY (Stage Select, Hero/Team-Up Loadout, Shop & Settings).
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.45, 0.85, 0.92)),
            ))
            .observe(
                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                    queue.toggle_repository = true;
                },
            )
            .with_children(|btn| {
                btn.spawn((
                    Text::new("REPOSITORY [TAB]"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });

            // Monolith HP & Stage status pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    BaseHpText,
                    Text::new("Stage 01 | MONOLITH HP: 900 / 900"),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.98, 1.0)),
                ));
            });

            // Hero & Team-Up Loadout pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.10, 0.16, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    LoadoutText,
                    Text::new("Cute Tux + Ferris | Rust in the Kernel"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.45, 0.92, 1.0)),
                ));
            });

            // Live FPS & PresentMode pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    PerfText,
                    Text::new("FPS: -- | VSync"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.45, 1.0, 0.65)),
                ));
            });
        });

    // Center-top CVSS Advisory / Power-Up / Team-Up Banner.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(64.0),
            left: Val::Px(16.0),
            right: Val::Px(16.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|wrap| {
            wrap.spawn((
                AdvisoryText,
                Text::new(
                    "Drag or A/D + Space | [TAB] Repository Shop | [H]/[T] Heroes | [E] Team-Up | [F] FPS",
                ),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.35)),
            ));
        });

    // Bottom-right Team-Up / sudo Champion tap button (hinge-safe corner placement).
    commands
        .spawn((
            UltimateButton,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                right: Val::Px(22.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.20, 0.32, 0.90)),
        ))
        .observe(
            |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                input.trigger_ultimate = true;
            },
        )
        .with_children(|btn| {
            btn.spawn((
                UltimateButtonText,
                Text::new("SUDO TEAM-UP: 0%"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Victory / Kernel Panic / Pause overlay.
    commands
        .spawn((
            MatchOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(16.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.78)),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                MatchOverlayTitle,
                Text::new("MONOLITH OVERTHROWN!"),
                TextFont {
                    font_size: FontSize::Px(34.0),
                    ..default()
                },
                TextColor(Color::srgb(0.4, 1.0, 0.6)),
            ));
            overlay
                .spawn(Node {
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        NextStageButton,
                        Node {
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.16, 0.78, 0.44)),
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         profile: Res<SaveProfile>,
                         catalog: Res<CampaignCatalog>,
                         mut queue: ResMut<StageActionQueue>| {
                            let next = (profile.current_stage + 1)
                                .min(catalog.levels.len().saturating_sub(1));
                            queue.load_stage = Some(next);
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("NEXT STAGE ->"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.62, 0.96)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.restart_current = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("PLAY AGAIN [R]"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.38, 0.28, 0.72)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.toggle_repository = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("THE REPOSITORY"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    // "THE REPOSITORY" — Interactive Hero Loadout, Upgrade Shop, Stage Select & Settings Drawer.
    spawn_repository_drawer(&mut commands);
}

fn spawn_repository_drawer(commands: &mut Commands) {
    commands
        .spawn((
            RepositoryDrawer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.88)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(88.0),
                        max_width: Val::Px(780.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        border_radius: BorderRadius::all(Val::Px(16.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.07, 0.11, 0.19)),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        RepositorySummaryText,
                        Text::new("THE REPOSITORY — Commits: 0"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.45, 0.94, 1.0)),
                    ));

                    // Row 1: Upgrades (Fire Rate, Swarm HP, Power-Up Duration, Next Launcher).
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(10.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_repo_btn(
                                row,
                                "UPGRADE FIRE RATE (+12%)",
                                Color::srgb(0.14, 0.56, 0.88),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut upgrades: ResMut<RepositoryUpgrades>| {
                                    let cost =
                                        RepositoryUpgrades::upgrade_cost(upgrades.fire_rate_level);
                                    if profile.total_commits >= cost && upgrades.fire_rate_level < 10
                                    {
                                        profile.total_commits -= cost;
                                        upgrades.fire_rate_level += 1;
                                        profile.upgrades = upgrades.clone();
                                        save_profile(&profile);
                                    }
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "UPGRADE SWARM HP (+14%)",
                                Color::srgb(0.18, 0.64, 0.45),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut upgrades: ResMut<RepositoryUpgrades>| {
                                    let cost =
                                        RepositoryUpgrades::upgrade_cost(upgrades.unit_hp_level);
                                    if profile.total_commits >= cost && upgrades.unit_hp_level < 10 {
                                        profile.total_commits -= cost;
                                        upgrades.unit_hp_level += 1;
                                        profile.upgrades = upgrades.clone();
                                        save_profile(&profile);
                                    }
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "UPGRADE POWER-UPS (+18%)",
                                Color::srgb(0.75, 0.50, 0.14),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut upgrades: ResMut<RepositoryUpgrades>| {
                                    let cost = RepositoryUpgrades::upgrade_cost(
                                        upgrades.powerup_duration_level,
                                    );
                                    if profile.total_commits >= cost
                                        && upgrades.powerup_duration_level < 10
                                    {
                                        profile.total_commits -= cost;
                                        upgrades.powerup_duration_level += 1;
                                        profile.upgrades = upgrades.clone();
                                        save_profile(&profile);
                                    }
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "CYCLE / UNLOCK LAUNCHER",
                                Color::srgb(0.45, 0.32, 0.80),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut upgrades: ResMut<RepositoryUpgrades>| {
                                    let idx = LauncherKind::ALL
                                        .iter()
                                        .position(|&l| l == upgrades.selected_launcher)
                                        .unwrap_or(0);
                                    let next = LauncherKind::ALL[(idx + 1) % LauncherKind::ALL.len()];
                                    if upgrades.unlocked_launchers.contains(&next) {
                                        upgrades.selected_launcher = next;
                                    } else if profile.total_commits >= next.unlock_cost() {
                                        profile.total_commits -= next.unlock_cost();
                                        upgrades.unlocked_launchers.push(next);
                                        upgrades.selected_launcher = next;
                                    }
                                    profile.upgrades = upgrades.clone();
                                    save_profile(&profile);
                                },
                            );
                        });

                    // Row 2: Cute Hero & Partner Team-Up Loadout.
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(10.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_repo_btn(
                                row,
                                "CYCLE / UNLOCK PRIMARY HERO",
                                Color::srgb(0.12, 0.62, 0.72),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut loadout: ResMut<HeroLoadout>| {
                                    let idx = HeroId::ALL
                                        .iter()
                                        .position(|&h| h == loadout.primary)
                                        .unwrap_or(0);
                                    let next = HeroId::ALL[(idx + 1) % HeroId::ALL.len()];
                                    if loadout.unlocked_heroes.contains(&next) {
                                        loadout.primary = next;
                                    } else if profile.total_commits >= next.unlock_cost() {
                                        profile.total_commits -= next.unlock_cost();
                                        loadout.unlocked_heroes.push(next);
                                        loadout.primary = next;
                                    }
                                    if loadout.partner == Some(loadout.primary) {
                                        loadout.partner = loadout
                                            .unlocked_heroes
                                            .iter()
                                            .copied()
                                            .find(|&h| h != loadout.primary);
                                    }
                                    profile.primary_hero = loadout.primary;
                                    profile.partner_hero = loadout.partner;
                                    profile.unlocked_heroes = loadout.unlocked_heroes.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "CYCLE PARTNER (TEAM-UP)",
                                Color::srgb(0.86, 0.42, 0.16),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut loadout: ResMut<HeroLoadout>| {
                                    let unlocked = &loadout.unlocked_heroes;
                                    if unlocked.len() <= 1 {
                                        return;
                                    }
                                    let cur = loadout.partner.unwrap_or(loadout.primary);
                                    let idx = unlocked.iter().position(|&h| h == cur).unwrap_or(0);
                                    for step in 1..=unlocked.len() {
                                        let cand = unlocked[(idx + step) % unlocked.len()];
                                        if cand != loadout.primary {
                                            loadout.partner = Some(cand);
                                            break;
                                        }
                                    }
                                    profile.partner_hero = loadout.partner;
                                    save_profile(&profile);
                                },
                            );
                        });

                    // Row 3: Stage Picker (Stages 01-10) + Settings (FPS Mode, Quality, Audio).
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for stage_idx in 0..10 {
                                spawn_repo_btn(
                                    row,
                                    &format!("S{:02}", stage_idx + 1),
                                    Color::srgb(0.18, 0.26, 0.40),
                                    move |_click: On<PointerClick>,
                                          mut queue: ResMut<StageActionQueue>| {
                                        queue.load_stage = Some(stage_idx);
                                    },
                                );
                            }
                        });

                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(10.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_repo_btn(
                                row,
                                "CYCLE FPS / VSYNC [F]",
                                Color::srgb(0.22, 0.48, 0.34),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.frame_rate_mode = settings.frame_rate_mode.next();
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "CYCLE 3D QUALITY",
                                Color::srgb(0.28, 0.38, 0.60),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.quality = match settings.quality {
                                        GraphicsQuality::Low => GraphicsQuality::Medium,
                                        GraphicsQuality::Medium => GraphicsQuality::High,
                                        GraphicsQuality::High => GraphicsQuality::Ultra,
                                        GraphicsQuality::Ultra => GraphicsQuality::Low,
                                    };
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "TOGGLE AUDIO MUTE",
                                Color::srgb(0.50, 0.30, 0.42),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.master_volume = if settings.master_volume > 0.01 {
                                        0.0
                                    } else {
                                        0.8
                                    };
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_repo_btn(
                                row,
                                "RESUME BATTLE [TAB]",
                                Color::srgb(0.16, 0.78, 0.44),
                                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                    queue.toggle_repository = true;
                                },
                            );
                        });
                });
        });
}

fn spawn_repo_btn<M>(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    bg: Color,
    observer: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .observe(observer)
        .with_children(|btn| {
            btn.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_status(
    diagnostics: Res<DiagnosticsStore>,
    settings: Res<AppSettings>,
    layout: Res<DisplayLayoutInfo>,
    loadout: Res<HeroLoadout>,
    stats: Res<MatchStats>,
    powerups: Res<ActivePowerUps>,
    base_q: Query<&EnemyBase>,
    mut top_bar_q: Query<&mut Node, With<HudTopBar>>,
    mut base_hp_q: Query<
        &mut Text,
        (
            With<BaseHpText>,
            Without<PerfText>,
            Without<LoadoutText>,
            Without<AdvisoryText>,
        ),
    >,
    mut perf_q: Query<
        &mut Text,
        (
            With<PerfText>,
            Without<BaseHpText>,
            Without<LoadoutText>,
            Without<AdvisoryText>,
        ),
    >,
    mut loadout_q: Query<
        &mut Text,
        (
            With<LoadoutText>,
            Without<BaseHpText>,
            Without<PerfText>,
            Without<AdvisoryText>,
        ),
    >,
    mut adv_q: Query<
        &mut Text,
        (
            With<AdvisoryText>,
            Without<BaseHpText>,
            Without<PerfText>,
            Without<LoadoutText>,
        ),
    >,
) {
    if let Ok(mut top_node) = top_bar_q.single_mut() {
        top_node.top = Val::Px(12.0 + layout.safe_insets.top);
        top_node.left = Val::Px(14.0 + layout.safe_insets.left);
        top_node.right = Val::Px(14.0 + layout.safe_insets.right);
    }

    if let Ok(base) = base_q.single()
        && let Ok(mut text) = base_hp_q.single_mut()
    {
        **text = format!(
            "{} | HP: {:.0}/{:.0} | +{} Commits",
            stats.stage_name, base.hp, base.max_hp, stats.commits_earned
        );
    }

    if let Ok(mut text) = loadout_q.single_mut() {
        let partner = loadout.partner.map(HeroId::display_name).unwrap_or("Solo");
        let combo = TeamUpKind::for_pair(loadout.primary, loadout.partner)
            .map(TeamUpKind::display_name)
            .unwrap_or("Solo");
        **text = format!(
            "{} + {} ({})",
            loadout.primary.display_name(),
            partner,
            combo
        );
    }

    if let Ok(mut text) = perf_q.single_mut() {
        let fps = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        let posture_tag = match layout.posture {
            FoldPosture::Flat => "",
            FoldPosture::Tabletop => " | Tabletop",
            FoldPosture::Book => " | Book",
        };
        **text = format!(
            "{fps:.0} FPS | {:?} | {}{posture_tag}",
            settings.quality,
            settings.frame_rate_mode.label()
        );
    }

    if let Ok(mut text) = adv_q.single_mut() {
        if stats.advisory_timer > 0.0
            && let Some(ref msg) = stats.last_advisory
        {
            **text = msg.clone();
        } else if powerups.overclock_secs > 0.0
            || powerups.twin_stream_secs > 0.0
            || powerups.enemy_freeze_secs > 0.0
        {
            **text = format!(
                "ACTIVE BUFFS: Overclock {:.1}s | Twin {:.1}s | Freeze {:.1}s",
                powerups.overclock_secs, powerups.twin_stream_secs, powerups.enemy_freeze_secs
            );
        } else {
            **text =
                "Drag or A/D + Space | [TAB] Repository Shop | [H]/[T] Heroes | [E] Team-Up | [F] FPS"
                    .to_string();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_controls(
    stats: Res<MatchStats>,
    state: Res<State<MatchState>>,
    profile: Res<SaveProfile>,
    upgrades: Res<RepositoryUpgrades>,
    loadout: Res<HeroLoadout>,
    settings: Res<AppSettings>,
    repo_open: Res<RepositoryMenuOpen>,
    launcher_q: Query<&PlayerLauncher>,
    mut ult_btn_q: Query<&mut BackgroundColor, With<UltimateButton>>,
    mut ult_text_q: Query<
        &mut Text,
        (
            With<UltimateButtonText>,
            Without<MatchOverlayTitle>,
            Without<RepositorySummaryText>,
        ),
    >,
    mut overlay_q: Query<
        &mut Node,
        (
            With<MatchOverlay>,
            Without<RepositoryDrawer>,
            Without<NextStageButton>,
        ),
    >,
    mut next_stage_q: Query<
        &mut Node,
        (
            With<NextStageButton>,
            Without<MatchOverlay>,
            Without<RepositoryDrawer>,
        ),
    >,
    mut overlay_title_q: Query<
        &mut Text,
        (
            With<MatchOverlayTitle>,
            Without<UltimateButtonText>,
            Without<RepositorySummaryText>,
        ),
    >,
    mut drawer_q: Query<
        &mut Node,
        (
            With<RepositoryDrawer>,
            Without<MatchOverlay>,
            Without<NextStageButton>,
        ),
    >,
    mut repo_text_q: Query<
        &mut Text,
        (
            With<RepositorySummaryText>,
            Without<UltimateButtonText>,
            Without<MatchOverlayTitle>,
        ),
    >,
) {
    if let Ok(launcher) = launcher_q.single() {
        let pct = ((launcher.ultimate_charge / launcher.ultimate_max) * 100.0).clamp(0.0, 100.0);
        let ready = launcher.ultimate_charge >= launcher.ultimate_max;
        if let Ok(mut text) = ult_text_q.single_mut() {
            **text = if ready {
                "LAUNCH TEAM-UP! [E]".to_string()
            } else {
                format!("TEAM-UP: {pct:.0}%")
            };
        }
        if let Ok(mut bg) = ult_btn_q.single_mut() {
            bg.0 = if ready {
                Color::srgb(0.98, 0.62, 0.10)
            } else {
                Color::srgba(0.12, 0.20, 0.32, 0.88)
            };
        }
    }

    if let Ok(mut drawer_node) = drawer_q.single_mut() {
        drawer_node.display = if repo_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }

    if repo_open.0
        && let Ok(mut text) = repo_text_q.single_mut()
    {
        let partner = loadout.partner.map(HeroId::display_name).unwrap_or("None");
        let audio = if settings.master_volume > 0.01 {
            "ON"
        } else {
            "MUTED"
        };
        **text = format!(
            "THE REPOSITORY | Commits: {} | Stage {:02}/10 | Launcher: {} | Fire Lv.{} HP Lv.{} Buff Lv.{} | {} + {} | Audio: {}",
            profile.total_commits,
            profile.current_stage + 1,
            upgrades.selected_launcher.display_name(),
            upgrades.fire_rate_level,
            upgrades.unit_hp_level,
            upgrades.powerup_duration_level,
            loadout.primary.display_name(),
            partner,
            audio,
        );
    }

    if let Ok(mut overlay_node) = overlay_q.single_mut() {
        let show_overlay = !repo_open.0 && *state.get() != MatchState::Playing;
        overlay_node.display = if show_overlay {
            Display::Flex
        } else {
            Display::None
        };
        if let Ok(mut next_node) = next_stage_q.single_mut() {
            next_node.display = if *state.get() == MatchState::Victory {
                Display::Flex
            } else {
                Display::None
            };
        }
        if show_overlay && let Ok(mut title) = overlay_title_q.single_mut() {
            match *state.get() {
                MatchState::Victory => {
                    **title = format!(
                        "MONOLITH OVERTHROWN! (+{} Commits, {} CVEs Patched)",
                        stats.commits_earned, stats.cves_neutralized
                    );
                }
                MatchState::KernelPanic => {
                    **title = "KERNEL PANIC! — Defense Breached".to_string();
                }
                MatchState::Paused => {
                    **title = "PAUSED [ESC / P]".to_string();
                }
                MatchState::Playing => {}
            }
        }
    }
}
