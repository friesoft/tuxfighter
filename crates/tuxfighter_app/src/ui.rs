use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use tuxfighter_sim::achievements::{ACHIEVEMENT_CATALOG, AchievementProgress};
use tuxfighter_sim::components::{
    DefenseGarrison, HeroId, LauncherKind, MatchState, MatchStats, PlayerInputState,
    PlayerLauncher, RepositoryUpgrades, WaveDirector, WeaponKind,
};
use tuxfighter_sim::endless::EndlessRunState;
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};
use tuxfighter_sim::powerups::ActivePowerUps;
use tuxfighter_sim::seasons::ActiveSeason;

use crate::achievements::{
    AchievementToastQueue, open_platform_achievements_ui, platform_achievements_available,
};
use crate::i18n::{
    ActiveLanguage, ResolvedLang, UiKey, tr, tr_achievement_desc, tr_fps_mode,
    tr_kernel_module_desc, tr_season_pref, tr_season_short,
};
use crate::save::{SaveProfile, save_profile};
use crate::settings::{AppSettings, DisplayLayoutInfo, GraphicsQuality};
use crate::textures::{
    make_ui_icon_bolt, make_ui_icon_commit, make_ui_icon_fortress, make_ui_icon_menu,
    make_ui_icon_shield,
};

/// Embedded SIL-OFL LiberationSans-Bold font with full Latin/German umlaut & punctuation coverage
/// (replaces Bevy's ASCII-only FiraMono subset so zero square missing-glyph blocks ever appear).
const UI_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/LiberationSans-Bold.ttf");

#[derive(Resource)]
pub struct UiAssets {
    pub font: Handle<Font>,
    pub icon_menu: Handle<Image>,
    pub icon_shield: Handle<Image>,
    pub icon_fortress: Handle<Image>,
    pub icon_commit: Handle<Image>,
    pub icon_bolt: Handle<Image>,
}

#[derive(Component, Clone, Copy)]
pub struct LocalizedLabel(pub UiKey);

#[derive(Resource, Default)]
pub struct StageActionQueue {
    pub start_match: bool,
    pub load_stage: Option<usize>,
    pub start_endless: bool,
    pub start_daily: bool,
    pub pick_draft_module: Option<usize>,
    pub restart_current: bool,
    pub toggle_repository: bool,
}

#[derive(Resource, Default)]
pub struct RepositoryMenuOpen(pub bool);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepoTab {
    #[default]
    Upgrades,
    Heroes,
    Stages,
    Trophies,
    Settings,
}

#[derive(Resource, Default)]
pub struct RepositoryActiveTab(pub RepoTab);

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct StageBadgeText;

#[derive(Component)]
pub struct HudHpFill;

#[derive(Component)]
pub struct DefenderBadgePill;

#[derive(Component)]
pub struct DefenderBadgeText;

#[derive(Component)]
pub struct CommitsPillText;

#[derive(Component)]
pub struct OptionalFpsPill;

#[derive(Component)]
pub struct OptionalFpsText;

#[derive(Component)]
pub struct TransientAdvisoryBox;

#[derive(Component)]
pub struct AdvisoryText;

#[derive(Component)]
pub struct AchievementToastBox;

#[derive(Component)]
pub struct AchievementToastText;

#[derive(Component)]
pub struct WeaponBadgePill;

#[derive(Component)]
pub struct WeaponBadgeText;

#[derive(Component)]
pub struct UltimateButton;

#[derive(Component)]
pub struct UltimateButtonText;

#[derive(Component)]
pub struct TitleOverlay;

#[derive(Component)]
pub struct TitleStageText;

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
pub struct RepositoryHeaderText;

#[derive(Component)]
pub struct RepositoryTabInfoText;

#[derive(Component)]
pub struct RepoTabPanel(pub RepoTab);

#[derive(Component)]
pub struct RepoTabButton(pub RepoTab);

#[derive(Component)]
pub struct RepositoryAchievementsText;

#[derive(Component)]
pub struct PlayGamesUiButton;

/// Applies the bundled full-glyph UI font to every newly spawned UI text node so Bevy never falls
/// back to its ASCII-only default font (preventing square tofu boxes on German umlauts/symbols).
pub fn apply_ui_font_to_all_text(
    ui_assets: Res<UiAssets>,
    mut q: Query<&mut TextFont, Added<TextFont>>,
) {
    for mut tf in &mut q {
        tf.font = FontSource::Handle(ui_assets.font.clone());
    }
}

pub fn spawn_hud(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    let ui_assets = UiAssets {
        font: fonts.add(Font::from_bytes(UI_FONT_BYTES.to_vec())),
        icon_menu: images.add(make_ui_icon_menu()),
        icon_shield: images.add(make_ui_icon_shield()),
        icon_fortress: images.add(make_ui_icon_fortress()),
        icon_commit: images.add(make_ui_icon_commit()),
        icon_bolt: images.add(make_ui_icon_bolt()),
    };

    // Minimal, uncluttered top HUD bar with crisp procedural icons:
    // [Menu]  [Shield Squad]  [Fortress S01 ████]  [Coin +0] (+ opt-in FPS pill).
    commands
        .spawn((
            HudTopBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(10.0),
                right: Val::Px(10.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            },
        ))
        .with_children(|top| {
            // Left group: Menu button + live Unified Tux Squad Shield counter.
            top.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.22, 0.40, 0.88)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                        queue.toggle_repository = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(ui_assets.icon_menu.clone()),
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        LocalizedLabel(UiKey::MenuBtn),
                        Text::new("MENU"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                // Live Unified Tux Squad size counter!
                left.spawn((
                    DefenderBadgePill,
                    Node {
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.14, 0.22, 0.84)),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        ImageNode::new(ui_assets.icon_shield.clone()),
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                    ));
                    pill.spawn((
                        DefenderBadgeText,
                        Text::new("4"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.92, 1.0)),
                    ));
                });
            });

            // Sleek centered Fortress icon + Stage + Graphical Monolith HP Bar.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.80)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    ImageNode::new(ui_assets.icon_fortress.clone()),
                    Node {
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        ..default()
                    },
                ));
                pill.spawn((
                    StageBadgeText,
                    Text::new("S01"),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.65, 0.92, 1.0)),
                ));
                pill.spawn((
                    Node {
                        width: Val::Px(74.0),
                        height: Val::Px(10.0),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.18, 0.22, 0.30, 0.92)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        HudHpFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.98, 0.26, 0.36)),
                    ));
                });
            });

            // Right group: compact Commits coin counter (+ opt-in FPS pill hidden by default).
            top.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|right| {
                right
                    .spawn((
                        OptionalFpsPill,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.80)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            OptionalFpsText,
                            Text::new("60 FPS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.45, 1.0, 0.65)),
                        ));
                    });

                right
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.80)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ImageNode::new(ui_assets.icon_commit.clone()),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                        ));
                        pill.spawn((
                            CommitsPillText,
                            Text::new("0"),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.85, 0.35)),
                        ));
                    });
            });
        });

    // Transient event alert pill (hidden during normal play; only flashes briefly on CVE/Power-Up!).
    commands
        .spawn((
            TransientAdvisoryBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(56.0),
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
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.10, 0.18, 0.86)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    AdvisoryText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.88, 0.42)),
                ));
            });
        });

    // Achievement Unlocked Toast Banner (hidden unless unlocked).
    commands
        .spawn((
            AchievementToastBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(92.0),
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
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.95, 0.72, 0.14, 0.96)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    AchievementToastText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.05, 0.06, 0.10)),
                ));
            });
        });

    // Bottom-left active mid-run Weapon Badge pill (flashes red during Power-Down debuffs!).
    commands
        .spawn((
            WeaponBadgePill,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                left: Val::Px(18.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.16, 0.28, 0.86)),
        ))
        .with_children(|pill| {
            pill.spawn((
                WeaponBadgeText,
                Text::new("sh Blaster"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.94, 1.0)),
            ));
        });

    // Bottom-right Team-Up Ultimate button (hinge-safe corner placement).
    commands
        .spawn((
            UltimateButton,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                right: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.10, 0.18, 0.30, 0.86)),
        ))
        .observe(
            |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                input.trigger_ultimate = true;
            },
        )
        .with_children(|btn| {
            btn.spawn((
                ImageNode::new(ui_assets.icon_bolt.clone()),
                Node {
                    width: Val::Px(18.0),
                    height: Val::Px(18.0),
                    ..default()
                },
            ));
            btn.spawn((
                UltimateButtonText,
                Text::new("TEAM-UP 0%"),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Live-background Title Screen overlay so the game never launches straight into combat!
    commands
        .spawn((
            TitleOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.56)),
        ))
        .with_children(|title| {
            title.spawn((
                Text::new("TUXFIGHTER"),
                TextFont {
                    font_size: FontSize::Px(46.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 0.94, 1.0)),
            ));
            title.spawn((
                LocalizedLabel(UiKey::TitleSubtitle),
                Text::new("OPEN-SOURCE 3D SQUAD SHOOTER"),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.90, 0.98)),
            ));
            title.spawn((
                TitleStageText,
                Text::new("Stage 01"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.36)),
            ));

            title
                .spawn(Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    column_gap: Val::Px(14.0),
                    row_gap: Val::Px(12.0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(34.0), Val::Px(15.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.80, 0.46)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.start_match = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::PlayTitleBtn),
                            Text::new("PLAY"),
                            TextFont {
                                font_size: FontSize::Px(20.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(15.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.28, 0.24, 0.56)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.toggle_repository = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::MenuBtn),
                            Text::new("MENU"),
                            TextFont {
                                font_size: FontSize::Px(20.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    // Victory / Kernel Panic / Pause overlay (with Endless Kernel Module draft cards).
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
                row_gap: Val::Px(18.0),
                padding: UiRect::all(Val::Px(24.0)),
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
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 1.0, 0.65)),
            ));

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
                                Text::new("MODULE"),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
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
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        NextStageButton,
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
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
                                font_size: FontSize::Px(16.0),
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
                        BackgroundColor(Color::srgb(0.14, 0.58, 0.94)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.restart_current = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::PlayAgain),
                            Text::new("PLAY AGAIN"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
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
                        BackgroundColor(Color::srgb(0.32, 0.26, 0.62)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.toggle_repository = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::Repository),
                            Text::new("MENU"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    spawn_repository_drawer(&mut commands);
    commands.insert_resource(ui_assets);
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
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.86)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(90.0),
                        max_width: Val::Px(640.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        border_radius: BorderRadius::all(Val::Px(18.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.07, 0.11, 0.19)),
                ))
                .with_children(|panel| {
                    // Clean single-line header + Resume button.
                    panel
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn((
                                RepositoryHeaderText,
                                Text::new("THE REPOSITORY  ·  0 Commits"),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.48, 0.94, 1.0)),
                            ));
                            spawn_localized_btn(
                                hdr,
                                UiKey::ResumeBattle,
                                Color::srgb(0.16, 0.74, 0.42),
                                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                    queue.toggle_repository = true;
                                },
                            );
                        });

                    // Clean 5-tab navigation bar.
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for (tab, key) in [
                                (RepoTab::Upgrades, UiKey::TabUpgrades),
                                (RepoTab::Heroes, UiKey::TabHeroes),
                                (RepoTab::Stages, UiKey::TabStages),
                                (RepoTab::Trophies, UiKey::TrophiesBtn),
                                (RepoTab::Settings, UiKey::TabSettings),
                            ] {
                                tabs.spawn((
                                    RepoTabButton(tab),
                                    Node {
                                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                        border_radius: BorderRadius::all(Val::Px(9.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.14, 0.20, 0.32)),
                                ))
                                .observe(
                                    move |_click: On<PointerClick>,
                                          mut active: ResMut<RepositoryActiveTab>| {
                                        active.0 = tab;
                                    },
                                )
                                .with_children(|btn| {
                                    btn.spawn((
                                        LocalizedLabel(key),
                                        Text::new(tr(ResolvedLang::En, key)),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            }
                        });

                    // Focused status line for the active tab only.
                    panel.spawn((
                        RepositoryTabInfoText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.90, 0.98)),
                    ));

                    // TAB 1: UPGRADES
                    panel
                        .spawn((
                            RepoTabPanel(RepoTab::Upgrades),
                            Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(10.0),
                                row_gap: Val::Px(10.0),
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            spawn_localized_btn(
                                row,
                                UiKey::UpgradeFireRate,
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
                            spawn_localized_btn(
                                row,
                                UiKey::UpgradeSwarmHp,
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
                            spawn_localized_btn(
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
                            spawn_localized_btn(
                                row,
                                UiKey::UpgradeGarrison,
                                Color::srgb(0.14, 0.56, 0.72),
                                |_click: On<PointerClick>,
                                 mut profile: ResMut<SaveProfile>,
                                 mut upgrades: ResMut<RepositoryUpgrades>| {
                                    let cost = RepositoryUpgrades::upgrade_cost(
                                        upgrades.garrison_level,
                                    );
                                    if profile.total_commits >= cost && upgrades.garrison_level < 5
                                    {
                                        profile.total_commits -= cost;
                                        upgrades.garrison_level += 1;
                                        profile.upgrades = upgrades.clone();
                                        save_profile(&profile);
                                    }
                                },
                            );
                            spawn_localized_btn(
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

                    // TAB 2: HEROES & TEAM-UPS
                    panel
                        .spawn((
                            RepoTabPanel(RepoTab::Heroes),
                            Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(10.0),
                                row_gap: Val::Px(10.0),
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            spawn_localized_btn(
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
                            spawn_localized_btn(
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

                    // TAB 3: STAGES, ENDLESS & DAILY BUILD
                    panel
                        .spawn((
                            RepoTabPanel(RepoTab::Stages),
                            Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(8.0),
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            for stage_idx in 0..10 {
                                spawn_plain_btn(
                                    row,
                                    &format!("S{:02}", stage_idx + 1),
                                    Color::srgb(0.18, 0.28, 0.44),
                                    move |_click: On<PointerClick>,
                                          mut queue: ResMut<StageActionQueue>| {
                                        queue.load_stage = Some(stage_idx);
                                    },
                                );
                            }
                            spawn_plain_btn(
                                row,
                                "ENDLESS 11+",
                                Color::srgb(0.68, 0.22, 0.56),
                                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                    queue.start_endless = true;
                                },
                            );
                            spawn_plain_btn(
                                row,
                                "DAILY BUILD",
                                Color::srgb(0.82, 0.54, 0.12),
                                |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                    queue.start_daily = true;
                                },
                            );
                        });

                    // TAB 4: ACHIEVEMENTS / TROPHIES
                    panel
                        .spawn((
                            RepoTabPanel(RepoTab::Trophies),
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_children(|ach| {
                            ach.spawn((
                                RepositoryAchievementsText,
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.90, 0.95, 1.0)),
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
                                    Text::new("GOOGLE PLAY ACHIEVEMENTS"),
                                    TextFont {
                                        font_size: FontSize::Px(13.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        });

                    // TAB 5: SETTINGS (Language, Season, Quality, FPS Mode, Opt-in FPS Counter, Audio)
                    panel
                        .spawn((
                            RepoTabPanel(RepoTab::Settings),
                            Node {
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(10.0),
                                row_gap: Val::Px(10.0),
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_children(|row| {
                            spawn_localized_btn(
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
                            spawn_localized_btn(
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
                            spawn_localized_btn(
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
                            spawn_localized_btn(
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
                            spawn_localized_btn(
                                row,
                                UiKey::ToggleShowFps,
                                Color::srgb(0.24, 0.34, 0.46),
                                |_click: On<PointerClick>,
                                 mut settings: ResMut<AppSettings>,
                                 mut profile: ResMut<SaveProfile>| {
                                    settings.show_fps = !settings.show_fps;
                                    profile.settings = settings.clone();
                                    save_profile(&profile);
                                },
                            );
                            spawn_localized_btn(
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
                        });
                });
        });
}

fn spawn_localized_btn<M>(
    parent: &mut ChildSpawnerCommands,
    key: UiKey,
    bg: Color,
    observer: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(13.0), Val::Px(9.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .observe(observer)
        .with_children(|btn| {
            btn.spawn((
                LocalizedLabel(key),
                Text::new(tr(ResolvedLang::En, key)),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn spawn_plain_btn<M>(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    bg: Color,
    observer: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(13.0), Val::Px(9.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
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
    layout: Res<DisplayLayoutInfo>,
    stats: Res<MatchStats>,
    director: Res<WaveDirector>,
    mut top_bar_q: Query<
        &mut Node,
        (
            With<HudTopBar>,
            Without<HudHpFill>,
            Without<OptionalFpsPill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut hp_fill_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<HudHpFill>,
            Without<HudTopBar>,
            Without<OptionalFpsPill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut fps_pill_q: Query<
        &mut Node,
        (
            With<OptionalFpsPill>,
            Without<HudTopBar>,
            Without<HudHpFill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut adv_box_q: Query<
        &mut Node,
        (
            With<TransientAdvisoryBox>,
            Without<HudTopBar>,
            Without<HudHpFill>,
            Without<OptionalFpsPill>,
        ),
    >,
    mut stage_badge_q: Query<
        &mut Text,
        (
            With<StageBadgeText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut commits_q: Query<
        &mut Text,
        (
            With<CommitsPillText>,
            Without<StageBadgeText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut fps_text_q: Query<
        &mut Text,
        (
            With<OptionalFpsText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<AdvisoryText>,
        ),
    >,
    mut adv_text_q: Query<
        &mut Text,
        (
            With<AdvisoryText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
        ),
    >,
) {
    if let Ok(mut top_node) = top_bar_q.single_mut() {
        top_node.top = Val::Px(10.0 + layout.safe_insets.top);
        top_node.left = Val::Px(10.0 + layout.safe_insets.left);
        top_node.right = Val::Px(10.0 + layout.safe_insets.right);
    }

    if let Ok(mut text) = stage_badge_q.single_mut() {
        if director.boss_spawned {
            **text = "BOSS".to_string();
        } else {
            **text = format!("W{}/{}", director.current_wave, director.total_waves);
        }
    }

    if let Ok((mut fill, mut bg)) = hp_fill_q.single_mut() {
        if director.boss_spawned {
            let pct =
                ((director.boss_hp / director.boss_max_hp.max(1.0)) * 100.0).clamp(0.0, 100.0);
            fill.width = Val::Percent(pct);
            bg.0 = Color::srgb(0.98, 0.24, 0.34);
        } else {
            fill.width = Val::Percent((director.wave_progress() * 100.0).clamp(4.0, 100.0));
            bg.0 = Color::srgb(0.22, 0.86, 1.0);
        }
    }

    if let Ok(mut text) = commits_q.single_mut() {
        **text = format!("+{}", stats.commits_earned);
    }

    if let Ok(mut pill) = fps_pill_q.single_mut() {
        pill.display = if settings.show_fps {
            Display::Flex
        } else {
            Display::None
        };
    }
    if settings.show_fps
        && let Ok(mut text) = fps_text_q.single_mut()
    {
        let fps = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        **text = format!("{fps:.0} FPS");
    }

    // Transient event alert: cleanly positioned BELOW top HUD bar with safe_insets.top!
    if let Ok(mut box_node) = adv_box_q.single_mut() {
        box_node.top = Val::Px(52.0 + layout.safe_insets.top);
        if stats.advisory_timer > 0.0
            && let Some(ref msg) = stats.last_advisory
        {
            box_node.display = Display::Flex;
            if let Ok(mut text) = adv_text_q.single_mut() {
                **text = msg.clone();
            }
        } else {
            box_node.display = Display::None;
        }
    }
}

pub fn update_defender_badge(
    garrison: Res<DefenseGarrison>,
    mut def_pill_q: Query<&mut BackgroundColor, With<DefenderBadgePill>>,
    mut def_text_q: Query<&mut Text, With<DefenderBadgeText>>,
) {
    if let Ok(mut text) = def_text_q.single_mut() {
        **text = format!("{}", garrison.active_count);
    }
    if let Ok(mut bg) = def_pill_q.single_mut() {
        bg.0 = if garrison.active_count <= 1 {
            Color::srgba(0.62, 0.12, 0.16, 0.92)
        } else if garrison.hardened_timer > 0.0 {
            Color::srgba(0.54, 0.42, 0.06, 0.92)
        } else {
            Color::srgba(0.05, 0.14, 0.22, 0.84)
        };
    }
}

/// Manages Title Screen overlay visibility, hides battle HUD while on Title, and syncs the
/// bottom-left active Weapon Badge pill (flashing red when a Power-Down debuff is active!).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_weapon_and_title_ui(
    state: Res<State<MatchState>>,
    repo_open: Res<RepositoryMenuOpen>,
    stats: Res<MatchStats>,
    garrison: Res<DefenseGarrison>,
    powerups: Res<ActivePowerUps>,
    mut title_overlay_q: Query<
        &mut Node,
        (
            With<TitleOverlay>,
            Without<HudTopBar>,
            Without<UltimateButton>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut title_stage_q: Query<&mut Text, (With<TitleStageText>, Without<WeaponBadgeText>)>,
    mut top_bar_q: Query<
        &mut Node,
        (
            With<HudTopBar>,
            Without<TitleOverlay>,
            Without<UltimateButton>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut ult_node_q: Query<
        &mut Node,
        (
            With<UltimateButton>,
            Without<TitleOverlay>,
            Without<HudTopBar>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut weapon_pill_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<WeaponBadgePill>,
            Without<TitleOverlay>,
            Without<HudTopBar>,
            Without<UltimateButton>,
        ),
    >,
    mut weapon_text_q: Query<&mut Text, (With<WeaponBadgeText>, Without<TitleStageText>)>,
) {
    let is_title = *state.get() == MatchState::Title;
    let battle_display = if is_title {
        Display::None
    } else {
        Display::Flex
    };

    if let Ok(mut title_node) = title_overlay_q.single_mut() {
        title_node.display = if is_title && !repo_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if is_title && let Ok(mut t) = title_stage_q.single_mut() {
        **t = format!(
            "Stage {:02} — {}",
            stats.level_index.max(1),
            stats.stage_name
        );
    }

    if let Ok(mut top) = top_bar_q.single_mut() {
        top.display = battle_display;
    }
    if let Ok(mut ult) = ult_node_q.single_mut() {
        ult.display = battle_display;
    }

    if let Ok((mut pill_node, mut pill_bg)) = weapon_pill_q.single_mut() {
        pill_node.display = battle_display;
        pill_bg.0 = if powerups.has_debuff() {
            Color::srgba(0.68, 0.12, 0.22, 0.92)
        } else {
            match garrison.weapon {
                WeaponKind::PingPistol => Color::srgba(0.16, 0.20, 0.30, 0.86),
                WeaponKind::ShPeaShooter => Color::srgba(0.06, 0.16, 0.28, 0.86),
                WeaponKind::GrepTriSpread => Color::srgba(0.08, 0.32, 0.20, 0.88),
                WeaponKind::GccRailgun => Color::srgba(0.42, 0.30, 0.06, 0.90),
                WeaponKind::SystemdMinigun => Color::srgba(0.32, 0.12, 0.46, 0.90),
                WeaponKind::RmRfPlasma => Color::srgba(0.52, 0.10, 0.28, 0.92),
            }
        };
    }

    if let Ok(mut text) = weapon_text_q.single_mut() {
        if powerups.memory_leak_secs > 0.0 {
            **text = format!("{} [LEAK!]", garrison.weapon.hud_label());
        } else if powerups.kernel_lag_secs > 0.0 {
            **text = format!("{} [LAG!]", garrison.weapon.hud_label());
        } else {
            **text = garrison.weapon.hud_label().to_string();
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
                format!("{} {pct:.0}%", tr(lang, UiKey::TeamUpCharging))
            };
        }
        if let Ok(mut bg) = ult_btn_q.single_mut() {
            bg.0 = if ready {
                Color::srgb(0.98, 0.62, 0.10)
            } else {
                Color::srgba(0.10, 0.18, 0.30, 0.86)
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
    active_tab: Res<RepositoryActiveTab>,
    mut drawer_q: Query<
        &mut Node,
        (
            With<RepositoryDrawer>,
            Without<RepoTabPanel>,
            Without<PlayGamesUiButton>,
        ),
    >,
    mut tab_panels_q: Query<
        (&RepoTabPanel, &mut Node),
        (Without<RepositoryDrawer>, Without<PlayGamesUiButton>),
    >,
    mut tab_btns_q: Query<(&RepoTabButton, &mut BackgroundColor)>,
    mut play_btn_q: Query<
        &mut Node,
        (
            With<PlayGamesUiButton>,
            Without<RepositoryDrawer>,
            Without<RepoTabPanel>,
        ),
    >,
    mut hdr_text_q: Query<
        &mut Text,
        (
            With<RepositoryHeaderText>,
            Without<RepositoryTabInfoText>,
            Without<RepositoryAchievementsText>,
        ),
    >,
    mut info_text_q: Query<
        &mut Text,
        (
            With<RepositoryTabInfoText>,
            Without<RepositoryHeaderText>,
            Without<RepositoryAchievementsText>,
        ),
    >,
    mut ach_text_q: Query<
        &mut Text,
        (
            With<RepositoryAchievementsText>,
            Without<RepositoryHeaderText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
) {
    if let Ok(mut drawer_node) = drawer_q.single_mut() {
        drawer_node.display = if repo_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !repo_open.0 {
        return;
    }

    let lang = active_lang.lang;
    let is_de = active_lang.is_de();
    let current = active_tab.0;

    for (panel, mut node) in &mut tab_panels_q {
        node.display = if panel.0 == current {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (btn, mut bg) in &mut tab_btns_q {
        bg.0 = if btn.0 == current {
            Color::srgb(0.18, 0.56, 0.92)
        } else {
            Color::srgb(0.13, 0.19, 0.30)
        };
    }
    if let Ok(mut pg_node) = play_btn_q.single_mut() {
        pg_node.display = if current == RepoTab::Trophies && platform_achievements_available() {
            Display::Flex
        } else {
            Display::None
        };
    }

    if let Ok(mut text) = hdr_text_q.single_mut() {
        **text = format!("THE REPOSITORY  ·  {} Commits", profile.total_commits);
    }

    if let Ok(mut text) = info_text_q.single_mut() {
        **text = match current {
            RepoTab::Upgrades => format!(
                "Launcher: {}  ·  Fire Lv.{} ({}c)  ·  HP Lv.{} ({}c)  ·  Power-Ups Lv.{} ({}c)  ·  Defenders {} ({}c)",
                upgrades.selected_launcher.display_name(),
                upgrades.fire_rate_level,
                RepositoryUpgrades::upgrade_cost(upgrades.fire_rate_level),
                upgrades.unit_hp_level,
                RepositoryUpgrades::upgrade_cost(upgrades.unit_hp_level),
                upgrades.powerup_duration_level,
                RepositoryUpgrades::upgrade_cost(upgrades.powerup_duration_level),
                upgrades.starting_defenders(),
                RepositoryUpgrades::upgrade_cost(upgrades.garrison_level),
            ),
            RepoTab::Heroes => {
                let partner = loadout.partner.map(HeroId::display_name).unwrap_or("None");
                let combo = TeamUpKind::for_pair(loadout.primary, loadout.partner)
                    .map(TeamUpKind::display_name)
                    .unwrap_or("Solo");
                format!(
                    "{} + {}  ·  Team-Up: {}",
                    loadout.primary.display_name(),
                    partner,
                    combo
                )
            }
            RepoTab::Stages => {
                if is_de {
                    format!(
                        "Aktuell: Stage {:02}  ·  Endless Rekord: S{:02}  ·  Daily Rekord: +{}",
                        profile.current_stage + 1,
                        profile.highest_endless_stage.max(10),
                        profile.daily_best_depth,
                    )
                } else {
                    format!(
                        "Current: Stage {:02}  ·  Best Endless: S{:02}  ·  Daily Best: +{}",
                        profile.current_stage + 1,
                        profile.highest_endless_stage.max(10),
                        profile.daily_best_depth,
                    )
                }
            }
            RepoTab::Trophies => format!(
                "Achievements: {}/{}",
                profile.achievements.unlocked_count(),
                AchievementProgress::total_count(),
            ),
            RepoTab::Settings => {
                let audio = if settings.master_volume > 0.01 {
                    if is_de { "AN" } else { "ON" }
                } else if is_de {
                    "AUS"
                } else {
                    "OFF"
                };
                let fps_vis = if settings.show_fps {
                    if is_de { "AN" } else { "ON" }
                } else if is_de {
                    "AUS"
                } else {
                    "OFF"
                };
                format!(
                    "{}  ·  Season: {} ({})  ·  {:?}  ·  {}  ·  FPS: {fps_vis}  ·  Audio: {audio}",
                    lang.code(),
                    tr_season_pref(lang, settings.season_preference),
                    tr_season_short(lang, season.season),
                    settings.quality,
                    tr_fps_mode(lang, settings.frame_rate_mode),
                )
            }
        };
    }

    if current == RepoTab::Trophies
        && let Ok(mut text) = ach_text_q.single_mut()
    {
        let mut lines = Vec::with_capacity(ACHIEVEMENT_CATALOG.len());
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
            } else {
                "[ - ]".to_string()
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
                **text = format!("{prefix}: {title} (+{reward} c)");
            }
        } else {
            box_node.display = Display::None;
        }
    }

    if let Ok(mut overlay_node) = overlay_q.single_mut() {
        let show_overlay =
            !repo_open.0 && !matches!(*state.get(), MatchState::Playing | MatchState::Title);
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
                                "STAGE {} GESCHAFFT! (+{}c) — KERNEL MODULE:",
                                stats.level_index, stats.commits_earned
                            )
                        } else {
                            format!(
                                "STAGE {} CLEARED! (+{}c) — PICK A KERNEL MODULE:",
                                stats.level_index, stats.commits_earned
                            )
                        };
                    } else {
                        **title = if is_de {
                            format!(
                                "WELLEN GESCHAFFT — BOSS BESIEGT! (+{} Commits)",
                                stats.commits_earned
                            )
                        } else {
                            format!(
                                "WAVES CLEARED — BOSS DEFEATED! (+{} Commits)",
                                stats.commits_earned
                            )
                        };
                    }
                }
                MatchState::KernelPanic => {
                    if endless.active {
                        **title = if is_de {
                            format!("KERNEL PANIC! — Stage {} erreicht", stats.level_index)
                        } else {
                            format!("KERNEL PANIC! — Reached Stage {}", stats.level_index)
                        };
                    } else {
                        **title = tr(lang, UiKey::KernelPanicTitle).to_string();
                    }
                }
                MatchState::Paused => {
                    **title = tr(lang, UiKey::PauseTitle).to_string();
                }
                MatchState::Title | MatchState::Playing => {}
            }
        }
    }
}
