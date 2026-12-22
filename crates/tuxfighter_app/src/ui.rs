use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::achievements::{ACHIEVEMENT_CATALOG, AchievementProgress};
use tuxfighter_sim::components::{
    EnemyBase, HeroId, LauncherKind, MatchState, MatchStats, PlayerInputState, PlayerLauncher,
    RepositoryUpgrades,
};
use tuxfighter_sim::endless::EndlessRunState;
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};
use tuxfighter_sim::powerups::ActivePowerUps;
use tuxfighter_sim::seasons::{ActiveSeason, SeasonId};

use crate::achievements::{
    AchievementToastQueue, open_platform_achievements_ui, platform_achievements_available,
};
use crate::i18n::{
    ActiveLanguage, UiKey, tr, tr_achievement_desc, tr_fps_mode, tr_kernel_module_desc,
    tr_mutator_desc, tr_season_banner, tr_season_pref, tr_season_short,
};
use crate::save::{SaveProfile, save_profile};
use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture, GraphicsQuality};

#[derive(Component, Clone, Copy)]
pub struct LocalizedLabel(pub UiKey);

#[derive(Resource, Default)]
pub struct StageActionQueue {
    pub load_stage: Option<usize>,
    pub start_endless: bool,
    pub start_daily: bool,
    pub pick_draft_module: Option<usize>,
    pub restart_current: bool,
    pub toggle_repository: bool,
}

#[derive(Resource, Default)]
pub struct RepositoryMenuOpen(pub bool);

#[derive(Resource, Default)]
pub struct RepositoryAchievementsTab(pub bool);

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
pub struct AchievementToastBox;

#[derive(Component)]
pub struct AchievementToastText;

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
pub struct NextStageButtonText;

#[derive(Component)]
pub struct DraftModuleRow;

#[derive(Component)]
pub struct DraftModuleBtnText(pub usize);

#[derive(Component)]
pub struct RepositoryDrawer;

#[derive(Component)]
pub struct RepositorySummaryText;

#[derive(Component)]
pub struct RepositoryMainControls;

#[derive(Component)]
pub struct RepositoryAchievementsPanel;

#[derive(Component)]
pub struct RepositoryAchievementsText;

#[derive(Component)]
pub struct PlayGamesUiButton;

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

    // Center-top CVSS Advisory / Power-Up / Team-Up / Seasonal Banner.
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

    // Achievement Unlocked Toast Banner.
    commands
        .spawn((
            AchievementToastBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(94.0),
                left: Val::Px(16.0),
                right: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.92, 0.68, 0.12, 0.95)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    AchievementToastText,
                    Text::new("ACHIEVEMENT UNLOCKED!"),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.05, 0.06, 0.10)),
                ));
            });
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

    // Victory / Kernel Panic / Pause overlay (includes Roguelike Kernel Module draft in Endless).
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
                padding: UiRect::all(Val::Px(20.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.82)),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                MatchOverlayTitle,
                Text::new("MONOLITH OVERTHROWN!"),
                TextFont {
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(Color::srgb(0.4, 1.0, 0.6)),
            ));

            // Endless Roguelike Kernel Module Draft row (3 choices shown on Endless Victory).
            overlay
                .spawn((
                    DraftModuleRow,
                    Node {
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(12.0),
                        row_gap: Val::Px(10.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|row| {
                    for idx in 0..3 {
                        row.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.16, 0.34, 0.68)),
                        ))
                        .observe(
                            move |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                queue.pick_draft_module = Some(idx);
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                DraftModuleBtnText(idx),
                                Text::new("LOAD MODULE"),
                                TextFont {
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    }
                });

            overlay
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(14.0),
                    row_gap: Val::Px(10.0),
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
                         endless: Res<EndlessRunState>,
                         mut queue: ResMut<StageActionQueue>| {
                            if endless.active {
                                queue.pick_draft_module = Some(0);
                            } else if profile.current_stage >= 9 {
                                queue.start_endless = true;
                            } else {
                                queue.load_stage = Some(profile.current_stage + 1);
                            }
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            NextStageButtonText,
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
                            LocalizedLabel(UiKey::PlayAgain),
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
                            LocalizedLabel(UiKey::Repository),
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

    // "THE REPOSITORY" — Upgrades, Heroes, Campaign/Endless/Daily, Seasons, Settings & Trophies.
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
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.90)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(92.0),
                        max_width: Val::Px(820.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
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
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.45, 0.94, 1.0)),
                    ));

                    // Main shop/stage/settings view (hidden while Trophies view is active).
                    panel
                        .spawn((
                            RepositoryMainControls,
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.0),
                                ..default()
                            },
                        ))
                        .with_children(|main| {
                            // Row 1: Upgrades & Launchers.
                            main.spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|row| {
                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::UpgradeFireRate,
                                    Color::srgb(0.14, 0.56, 0.88),
                                    |_click: On<PointerClick>,
                                     mut profile: ResMut<SaveProfile>,
                                     mut upgrades: ResMut<RepositoryUpgrades>| {
                                        let cost = RepositoryUpgrades::upgrade_cost(
                                            upgrades.fire_rate_level,
                                        );
                                        if profile.total_commits >= cost
                                            && upgrades.fire_rate_level < 10
                                        {
                                            profile.total_commits -= cost;
                                            upgrades.fire_rate_level += 1;
                                            profile.upgrades = upgrades.clone();
                                            save_profile(&profile);
                                        }
                                    },
                                );

                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::UpgradeSwarmHp,
                                    Color::srgb(0.18, 0.64, 0.45),
                                    |_click: On<PointerClick>,
                                     mut profile: ResMut<SaveProfile>,
                                     mut upgrades: ResMut<RepositoryUpgrades>| {
                                        let cost = RepositoryUpgrades::upgrade_cost(
                                            upgrades.unit_hp_level,
                                        );
                                        if profile.total_commits >= cost
                                            && upgrades.unit_hp_level < 10
                                        {
                                            profile.total_commits -= cost;
                                            upgrades.unit_hp_level += 1;
                                            profile.upgrades = upgrades.clone();
                                            save_profile(&profile);
                                        }
                                    },
                                );

                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::UpgradePowerUps,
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

                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::CycleLauncher,
                                    Color::srgb(0.45, 0.32, 0.80),
                                    |_click: On<PointerClick>,
                                     mut profile: ResMut<SaveProfile>,
                                     mut upgrades: ResMut<RepositoryUpgrades>| {
                                        let idx = LauncherKind::ALL
                                            .iter()
                                            .position(|&l| l == upgrades.selected_launcher)
                                            .unwrap_or(0);
                                        let next =
                                            LauncherKind::ALL[(idx + 1) % LauncherKind::ALL.len()];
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
                            main.spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|row| {
                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::CyclePrimaryHero,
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

                                spawn_localized_repo_btn(
                                    row,
                                    UiKey::CyclePartner,
                                    Color::srgb(0.86, 0.42, 0.16),
                                    |_click: On<PointerClick>,
                                     mut profile: ResMut<SaveProfile>,
                                     mut loadout: ResMut<HeroLoadout>| {
                                        let unlocked = &loadout.unlocked_heroes;
                                        if unlocked.len() <= 1 {
                                            return;
                                        }
                                        let cur = loadout.partner.unwrap_or(loadout.primary);
                                        let idx =
                                            unlocked.iter().position(|&h| h == cur).unwrap_or(0);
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

                            // Row 3: Campaign Stages 01-10 + Endless Rolling Release + Daily Build.
                            main.spawn(Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(6.0),
                                row_gap: Val::Px(6.0),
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
                                spawn_repo_btn(
                                    row,
                                    "ENDLESS 11+ (ROLLING)",
                                    Color::srgb(0.68, 0.22, 0.56),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.start_endless = true;
                                    },
                                );
                                spawn_repo_btn(
                                    row,
                                    "DAILY BUILD",
                                    Color::srgb(0.82, 0.54, 0.12),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.start_daily = true;
                                    },
                                );
                            });
                        });

                    // Achievements / Trophies panel (toggled inside Repository).
                    panel
                        .spawn((
                            RepositoryAchievementsPanel,
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.04, 0.07, 0.13)),
                        ))
                        .with_children(|ach| {
                            ach.spawn((
                                RepositoryAchievementsText,
                                Text::new("ACHIEVEMENTS"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.92, 0.96, 1.0)),
                            ));
                            ach.spawn((
                                PlayGamesUiButton,
                                Node {
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    display: Display::None,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.12, 0.62, 0.34)),
                            ))
                            .observe(|_click: On<PointerClick>| {
                                open_platform_achievements_ui();
                            })
                            .with_children(|btn| {
                                btn.spawn((
                                    LocalizedLabel(UiKey::OpenPlayGames),
                                    Text::new("OPEN GOOGLE PLAY ACHIEVEMENTS"),
                                    TextFont {
                                        font_size: FontSize::Px(13.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        });

                    // Footer row: Settings, Seasonal Theme Cycle, Language EN/DE, Trophies & Resume.
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_localized_repo_btn(
                                row,
                                UiKey::CycleFps,
                                Color::srgb(0.22, 0.48, 0.34),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.frame_rate_mode = settings.frame_rate_mode.next();
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_localized_repo_btn(
                                row,
                                UiKey::CycleQuality,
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

                            spawn_localized_repo_btn(
                                row,
                                UiKey::CycleSeason,
                                Color::srgb(0.76, 0.32, 0.38),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut season: ResMut<ActiveSeason>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.season_preference = settings.season_preference.next();
                                    season.apply_preference(settings.season_preference);
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_localized_repo_btn(
                                row,
                                UiKey::CycleLanguage,
                                Color::srgb(0.24, 0.44, 0.68),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut active_lang: ResMut<ActiveLanguage>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.language = settings.language.next();
                                    active_lang.apply_preference(settings.language);
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );

                            spawn_localized_repo_btn(
                                row,
                                UiKey::ToggleAudio,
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

                            spawn_localized_repo_btn(
                                row,
                                UiKey::TrophiesBtn,
                                Color::srgb(0.82, 0.58, 0.14),
                                |_click: On<PointerClick>,
                                 mut tab: ResMut<RepositoryAchievementsTab>| {
                                    tab.0 = !tab.0;
                                },
                            );

                            spawn_localized_repo_btn(
                                row,
                                UiKey::ResumeBattle,
                                Color::srgb(0.16, 0.78, 0.44),
                                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                    queue.toggle_repository = true;
                                },
                            );
                        });
                });
        });
}

fn spawn_localized_repo_btn<M>(
    parent: &mut ChildSpawnerCommands,
    key: UiKey,
    bg: Color,
    observer: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(11.0), Val::Px(7.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .observe(observer)
        .with_children(|btn| {
            btn.spawn((
                LocalizedLabel(key),
                Text::new(tr(crate::i18n::ResolvedLang::En, key)),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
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
                padding: UiRect::axes(Val::Px(11.0), Val::Px(7.0)),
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
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/// Refreshes all static `LocalizedLabel` buttons whenever `ActiveLanguage` changes (and on startup).
pub fn sync_localized_labels(
    active_lang: Res<ActiveLanguage>,
    mut labels_q: Query<(&LocalizedLabel, &mut Text)>,
) {
    if !active_lang.is_changed() && !active_lang.is_added() {
        return;
    }
    for (label, mut text) in &mut labels_q {
        **text = tr(active_lang.lang, label.0).to_string();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_status(
    diagnostics: Res<DiagnosticsStore>,
    settings: Res<AppSettings>,
    active_lang: Res<ActiveLanguage>,
    layout: Res<DisplayLayoutInfo>,
    loadout: Res<HeroLoadout>,
    stats: Res<MatchStats>,
    powerups: Res<ActivePowerUps>,
    season: Res<ActiveSeason>,
    endless: Res<EndlessRunState>,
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
    let lang = active_lang.lang;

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
        let mods_tag = if endless.active && !endless.loaded_modules.is_empty() {
            format!(" | {} mods", endless.loaded_modules.len())
        } else {
            String::new()
        };
        **text = format!(
            "{} + {} ({}){mods_tag}",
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
        let season_tag = if season.season != SeasonId::None {
            format!(" | {}", tr_season_short(lang, season.season))
        } else {
            String::new()
        };
        **text = format!(
            "{fps:.0} FPS | {:?} | {}{posture_tag}{season_tag}",
            settings.quality,
            tr_fps_mode(lang, settings.frame_rate_mode)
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
            let prefix = if active_lang.is_de() {
                "AKTIVE BUFFS"
            } else {
                "ACTIVE BUFFS"
            };
            **text = format!(
                "{prefix}: Overclock {:.1}s | Twin {:.1}s | Freeze {:.1}s",
                powerups.overclock_secs, powerups.twin_stream_secs, powerups.enemy_freeze_secs
            );
        } else if season.season != SeasonId::None {
            **text = tr_season_banner(lang, season.season).to_string();
        } else if endless.active && !endless.mutators.is_empty() {
            let flags = endless
                .mutators
                .iter()
                .map(|m| format!("{} ({})", m.flag_name(), tr_mutator_desc(lang, *m)))
                .collect::<Vec<_>>()
                .join("  |  ");
            **text = format!("ROLLING FLAGS: {flags}");
        } else {
            **text = tr(lang, UiKey::ControlsHint).to_string();
        }
    }
}

pub fn update_ultimate_button(
    active_lang: Res<ActiveLanguage>,
    launcher_q: Query<&PlayerLauncher>,
    mut ult_btn_q: Query<&mut BackgroundColor, With<UltimateButton>>,
    mut ult_text_q: Query<&mut Text, With<UltimateButtonText>>,
) {
    let lang = active_lang.lang;
    if let Ok(launcher) = launcher_q.single() {
        let pct = ((launcher.ultimate_charge / launcher.ultimate_max) * 100.0).clamp(0.0, 100.0);
        let ready = launcher.ultimate_charge >= launcher.ultimate_max;
        if let Ok(mut text) = ult_text_q.single_mut() {
            **text = if ready {
                tr(lang, UiKey::TeamUpReady).to_string()
            } else {
                format!("{}: {pct:.0}%", tr(lang, UiKey::TeamUpCharging))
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
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_repository_drawer(
    profile: Res<SaveProfile>,
    upgrades: Res<RepositoryUpgrades>,
    loadout: Res<HeroLoadout>,
    settings: Res<AppSettings>,
    season: Res<ActiveSeason>,
    active_lang: Res<ActiveLanguage>,
    repo_open: Res<RepositoryMenuOpen>,
    ach_tab: Res<RepositoryAchievementsTab>,
    mut drawer_q: Query<
        &mut Node,
        (
            With<RepositoryDrawer>,
            Without<RepositoryMainControls>,
            Without<RepositoryAchievementsPanel>,
            Without<PlayGamesUiButton>,
        ),
    >,
    mut main_ctrl_q: Query<
        &mut Node,
        (
            With<RepositoryMainControls>,
            Without<RepositoryDrawer>,
            Without<RepositoryAchievementsPanel>,
            Without<PlayGamesUiButton>,
        ),
    >,
    mut ach_panel_q: Query<
        &mut Node,
        (
            With<RepositoryAchievementsPanel>,
            Without<RepositoryDrawer>,
            Without<RepositoryMainControls>,
            Without<PlayGamesUiButton>,
        ),
    >,
    mut play_btn_q: Query<
        &mut Node,
        (
            With<PlayGamesUiButton>,
            Without<RepositoryDrawer>,
            Without<RepositoryMainControls>,
            Without<RepositoryAchievementsPanel>,
        ),
    >,
    mut repo_text_q: Query<
        &mut Text,
        (
            With<RepositorySummaryText>,
            Without<RepositoryAchievementsText>,
        ),
    >,
    mut ach_text_q: Query<
        &mut Text,
        (
            With<RepositoryAchievementsText>,
            Without<RepositorySummaryText>,
        ),
    >,
) {
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();

    if let Ok(mut drawer_node) = drawer_q.single_mut() {
        drawer_node.display = if repo_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }

    if repo_open.0 {
        if let Ok(mut main_node) = main_ctrl_q.single_mut() {
            main_node.display = if ach_tab.0 {
                Display::None
            } else {
                Display::Flex
            };
        }
        if let Ok(mut ach_node) = ach_panel_q.single_mut() {
            ach_node.display = if ach_tab.0 {
                Display::Flex
            } else {
                Display::None
            };
        }
        if let Ok(mut pg_node) = play_btn_q.single_mut() {
            pg_node.display = if ach_tab.0 && platform_achievements_available() {
                Display::Flex
            } else {
                Display::None
            };
        }

        if let Ok(mut text) = repo_text_q.single_mut() {
            let partner = loadout.partner.map(HeroId::display_name).unwrap_or("None");
            let audio = if settings.master_volume > 0.01 {
                if is_de { "AN" } else { "ON" }
            } else if is_de {
                "STUMM"
            } else {
                "MUTED"
            };
            let best_label = if is_de {
                "Rekord Endless"
            } else {
                "Best Endless"
            };
            let lang_label = if is_de { "Sprache" } else { "Lang" };
            **text = format!(
                "THE REPOSITORY | Commits: {} | {best_label}: S{:02} | Achievements: {}/{} | Season: {} ({}) | {lang_label}: {}\nLauncher: {} | Fire Lv.{} HP Lv.{} Buff Lv.{} | {} + {} | Audio: {}",
                profile.total_commits,
                profile.highest_endless_stage.max(10),
                profile.achievements.unlocked_count(),
                AchievementProgress::total_count(),
                tr_season_pref(lang, settings.season_preference),
                tr_season_short(lang, season.season),
                lang.code(),
                upgrades.selected_launcher.display_name(),
                upgrades.fire_rate_level,
                upgrades.unit_hp_level,
                upgrades.powerup_duration_level,
                loadout.primary.display_name(),
                partner,
                audio,
            );
        }

        if ach_tab.0
            && let Ok(mut text) = ach_text_q.single_mut()
        {
            let mut lines = Vec::with_capacity(ACHIEVEMENT_CATALOG.len() + 2);
            let daily_lbl = if is_de {
                "Daily Build Rekord"
            } else {
                "Daily Best"
            };
            lines.push(format!(
                "ACHIEVEMENTS ({}/{})  |  {daily_lbl} ({}): Stage +{}",
                profile.achievements.unlocked_count(),
                AchievementProgress::total_count(),
                if profile.daily_best_date.is_empty() {
                    "--"
                } else {
                    profile.daily_best_date.as_str()
                },
                profile.daily_best_depth,
            ));
            for def in ACHIEVEMENT_CATALOG {
                let done = profile.achievements.is_unlocked(def.id);
                let count = profile.achievements.count(def.id);
                let badge = if done {
                    if is_de {
                        "[FERTIG]".to_string()
                    } else {
                        "[DONE]".to_string()
                    }
                } else if def.target > 1 {
                    format!("[{count}/{}]", def.target)
                } else if is_de {
                    "[GESPERRT]".to_string()
                } else {
                    "[LOCKED]".to_string()
                };
                lines.push(format!(
                    "{badge} {} — {} (+{}c)",
                    def.title,
                    tr_achievement_desc(lang, def.id),
                    def.reward_commits
                ));
            }
            **text = lines.join("\n");
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_overlay_and_toasts(
    stats: Res<MatchStats>,
    state: Res<State<MatchState>>,
    profile: Res<SaveProfile>,
    endless: Res<EndlessRunState>,
    active_lang: Res<ActiveLanguage>,
    repo_open: Res<RepositoryMenuOpen>,
    toasts: Res<AchievementToastQueue>,
    mut toast_box_q: Query<
        &mut Node,
        (
            With<AchievementToastBox>,
            Without<MatchOverlay>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
        ),
    >,
    mut toast_text_q: Query<
        &mut Text,
        (
            With<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut overlay_q: Query<
        &mut Node,
        (
            With<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
        ),
    >,
    mut next_stage_q: Query<
        &mut Node,
        (
            With<NextStageButton>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<DraftModuleRow>,
        ),
    >,
    mut draft_row_q: Query<
        &mut Node,
        (
            With<DraftModuleRow>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
        ),
    >,
    mut overlay_title_q: Query<
        &mut Text,
        (
            With<MatchOverlayTitle>,
            Without<AchievementToastText>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut next_btn_text_q: Query<
        &mut Text,
        (
            With<NextStageButtonText>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut draft_btn_texts_q: Query<
        (&DraftModuleBtnText, &mut Text),
        (
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
        ),
    >,
) {
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();

    if let Ok(mut box_node) = toast_box_q.single_mut() {
        if let Some((ref title, reward, _)) = toasts.active {
            box_node.display = Display::Flex;
            if let Ok(mut text) = toast_text_q.single_mut() {
                let prefix = if is_de {
                    "ACHIEVEMENT FREIGESCHALTET"
                } else {
                    "ACHIEVEMENT UNLOCKED"
                };
                **text = format!("{prefix}: {title} (+{reward} Commits)");
            }
        } else {
            box_node.display = Display::None;
        }
    }

    if let Ok(mut overlay_node) = overlay_q.single_mut() {
        let show_overlay = !repo_open.0 && *state.get() != MatchState::Playing;
        overlay_node.display = if show_overlay {
            Display::Flex
        } else {
            Display::None
        };

        let is_victory = *state.get() == MatchState::Victory;
        let show_draft = is_victory && endless.active && endless.pending_draft.is_some();

        if let Ok(mut draft_node) = draft_row_q.single_mut() {
            draft_node.display = if show_draft {
                Display::Flex
            } else {
                Display::None
            };
        }

        if let Some(picks) = endless.pending_draft {
            for (slot, mut text) in &mut draft_btn_texts_q {
                if let Some(&module) = picks.get(slot.0) {
                    **text = format!(
                        "{}\n{}",
                        module.display_name(),
                        tr_kernel_module_desc(lang, module)
                    );
                }
            }
        }

        if let Ok(mut next_node) = next_stage_q.single_mut() {
            next_node.display = if is_victory && !show_draft {
                Display::Flex
            } else {
                Display::None
            };
        }
        if let Ok(mut next_text) = next_btn_text_q.single_mut() {
            **next_text = if !endless.active && profile.current_stage >= 9 {
                tr(lang, UiKey::EnterEndless).to_string()
            } else {
                tr(lang, UiKey::NextStage).to_string()
            };
        }

        if show_overlay && let Ok(mut title) = overlay_title_q.single_mut() {
            match *state.get() {
                MatchState::Victory => {
                    if show_draft {
                        **title = if is_de {
                            format!(
                                "ROLLING STAGE {} GESCHAFFT! (+{}c) — KERNEL MODULE WÄHLEN:",
                                stats.level_index, stats.commits_earned
                            )
                        } else {
                            format!(
                                "ROLLING STAGE {} CLEARED! (+{}c) — LOAD A KERNEL MODULE:",
                                stats.level_index, stats.commits_earned
                            )
                        };
                    } else {
                        **title = if is_de {
                            format!(
                                "MONOLITH BESIEGT! (+{} Commits, {} CVEs gepatcht)",
                                stats.commits_earned, stats.cves_neutralized
                            )
                        } else {
                            format!(
                                "MONOLITH OVERTHROWN! (+{} Commits, {} CVEs Patched)",
                                stats.commits_earned, stats.cves_neutralized
                            )
                        };
                    }
                }
                MatchState::KernelPanic => {
                    if endless.active {
                        **title = if is_de {
                            format!(
                                "KERNEL PANIC! — Endless Run beendet bei Stage {}",
                                stats.level_index
                            )
                        } else {
                            format!(
                                "KERNEL PANIC! — Endless Run Ended at Stage {}",
                                stats.level_index
                            )
                        };
                    } else {
                        **title = tr(lang, UiKey::KernelPanicTitle).to_string();
                    }
                }
                MatchState::Paused => {
                    **title = tr(lang, UiKey::PauseTitle).to_string();
                }
                MatchState::Playing => {}
            }
        }
    }
}
