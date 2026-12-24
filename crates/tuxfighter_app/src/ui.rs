use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use tuxfighter_sim::achievements::{ACHIEVEMENT_CATALOG, AchievementProgress};
use tuxfighter_sim::components::{
    DefenseGarrison, DistroKind, EditorPath, HeroId, MatchState, MatchStats, PlayerInputState,
    PlayerLauncher, RepositoryUpgrades, ShowcaseKind, ShowcasePause, SimFeedback, TutorialState,
    WaveDirector, WeaponKind,
};
use tuxfighter_sim::endless::EndlessRunState;
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};
use tuxfighter_sim::powerups::ActivePowerUps;
use tuxfighter_sim::seasons::ActiveSeason;

use crate::achievements::{
    AchievementToastQueue, open_platform_achievements_ui, platform_achievements_available,
};
use crate::i18n::{
    ActiveLanguage, ResolvedLang, UiKey, tr, tr_achievement_desc, tr_kernel_module_desc,
    tr_season_pref, tr_season_short, tr_stage_debrief,
};
use crate::save::{SaveProfile, TuxHatStyle, TuxScarfStyle, save_profile};
use crate::settings::{AppSettings, DisplayLayoutInfo, GraphicsQuality, TerminologyMode};
use crate::textures::{
    make_countdown_ring_texture, make_distro_wheel_texture, make_ui_icon_bolt, make_ui_icon_commit,
    make_ui_icon_fortress, make_ui_icon_gear, make_ui_icon_menu, make_ui_icon_shield,
    make_ui_icon_star, make_ui_icon_trophy, update_countdown_ring_image,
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
    pub icon_trophy: Handle<Image>,
    pub icon_star: Handle<Image>,
    pub icon_gear: Handle<Image>,
    pub countdown_ring: Handle<Image>,
    pub distro_wheel: Handle<Image>,
}

#[derive(Component, Clone, Copy)]
pub struct LocalizedLabel(pub UiKey);

#[derive(Resource, Default)]
pub struct StageActionQueue {
    pub start_match: bool,
    pub start_tutorial: bool,
    pub skip_tutorial: bool,
    pub return_to_title: bool,
    pub load_stage: Option<usize>,
    pub start_endless: bool,
    pub start_daily: bool,
    pub pick_draft_module: Option<usize>,
    pub restart_current: bool,
    pub toggle_repository: bool,
}

#[derive(Component)]
pub struct TutorialBannerBox;

#[derive(Component)]
pub struct TutorialBannerText;

#[derive(Resource, Default)]
pub struct RepositoryMenuOpen(pub bool);

#[derive(Resource, Default)]
pub struct IntroModalOpen(pub bool);

#[derive(Resource)]
pub struct ShowroomModal {
    pub open: bool,
    pub selected_index: usize,
    pub yaw: f32,
    pub auto_spin: bool,
}

impl Default for ShowroomModal {
    fn default() -> Self {
        Self {
            open: false,
            selected_index: 0,
            yaw: 0.35,
            auto_spin: true,
        }
    }
}

#[derive(Resource)]
pub struct DistroWheelModal {
    pub open: bool,
    pub spinning: bool,
    pub angle: f32,
    pub start_angle: f32,
    pub target_angle: f32,
    pub spin_elapsed: f32,
    pub spin_duration: f32,
    pub pending_distro: Option<DistroKind>,
    pub spin_counter: u64,
}

impl Default for DistroWheelModal {
    fn default() -> Self {
        Self {
            open: false,
            spinning: false,
            angle: 0.0,
            start_angle: 0.0,
            target_angle: 0.0,
            spin_elapsed: 0.0,
            spin_duration: 2.2,
            pending_distro: None,
            spin_counter: 0,
        }
    }
}

impl DistroWheelModal {
    /// Launches a smooth multi-turn spin landing on a pseudo-random Distro slice (different from
    /// the current distro so every spin feels exciting).
    pub fn start_spin(&mut self, current: DistroKind, time_seed: f64) {
        if self.spinning {
            return;
        }
        self.spin_counter = self.spin_counter.wrapping_add(1);
        let hash = ((time_seed * 1000.0) as u64)
            .wrapping_mul(0x9E37_79B9)
            .wrapping_add(self.spin_counter.wrapping_mul(131))
            .wrapping_add(37);
        let mut idx = (hash as usize) % DistroKind::ALL.len();
        if DistroKind::ALL[idx] == current {
            idx = (idx + 1 + ((hash >> 4) as usize % 5)) % DistroKind::ALL.len();
        }
        let target_distro = DistroKind::ALL[idx];
        let slice_arc = std::f32::consts::TAU / 6.0;
        // Slice `idx` center sits at `(idx + 0.5) * 60°` clockwise from 12 o'clock.
        // Rotating clockwise by `-slice_center` brings it directly under the top pointer!
        let desired_mod = (-(idx as f32 + 0.5) * slice_arc).rem_euclid(std::f32::consts::TAU);
        let cur_mod = self.angle.rem_euclid(std::f32::consts::TAU);
        let delta = (desired_mod - cur_mod).rem_euclid(std::f32::consts::TAU);
        self.start_angle = self.angle;
        self.target_angle = self.angle + std::f32::consts::TAU * 4.0 + delta;
        self.spin_elapsed = 0.0;
        self.spin_duration = 2.2;
        self.spinning = true;
        self.pending_distro = Some(target_distro);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepoTab {
    #[default]
    Upgrades,
    Heroes,
    Stages,
    Codex,
    Trophies,
    Settings,
}

#[derive(Component)]
pub struct RepositoryCodexText;

#[derive(Resource, Default)]
pub struct RepositoryActiveTab(pub RepoTab);

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct StageBadgeText;

#[derive(Component)]
pub struct StageNumberText;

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
pub struct TitleBuildText;

#[derive(Component)]
pub struct TitleNextGoalText;

#[derive(Component)]
pub struct PerkDraftOverlay;

#[derive(Component)]
pub struct PerkDraftHeaderText;

#[derive(Component, Clone, Copy)]
pub struct PerkCardSlot(pub usize);

#[derive(Component, Clone, Copy)]
pub struct PerkCardTitleText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct PerkCardDescText(pub usize);

#[derive(Component)]
pub struct IntroOverlay;

#[derive(Component)]
pub struct IntroBodyText;

#[derive(Component)]
pub struct DistroWheelOverlay;

#[derive(Component)]
pub struct DistroWheelGraphic;

#[derive(Component)]
pub struct DistroWheelResultText;

#[derive(Component, Clone, Copy)]
pub struct EditorPathBtn(pub EditorPath);

#[derive(Component)]
pub struct EditorPathBonusText;

#[derive(Component)]
pub struct ShowcaseOverlay;

#[derive(Component)]
pub struct ShowcaseCard;

#[derive(Component)]
pub struct ShowcaseBadgeText;

#[derive(Component)]
pub struct ShowcaseTitleText;

#[derive(Component)]
pub struct ShowcaseDescText;

#[derive(Component)]
pub struct ShowcaseWaveIntelText;

#[derive(Component)]
pub struct ShowcaseCountdownText;

#[derive(Component)]
pub struct MatchOverlay;

#[derive(Component)]
pub struct MatchOverlayTitle;

#[derive(Component)]
pub struct VictoryDebriefBox;

#[derive(Component)]
pub struct VictoryDebriefText;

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
pub struct RepoCommitsText;

#[derive(Component)]
pub struct RepoStarsText;

#[derive(Component)]
pub struct RepositoryTabInfoText;

#[derive(Component)]
pub struct RepoTabPanel(pub RepoTab);

#[derive(Component)]
pub struct RepoTabButton(pub RepoTab);

#[derive(Component)]
pub struct PlayGamesUiButton;

#[derive(Component, Clone, Copy)]
pub struct UpgradeCard(pub u8);

#[derive(Component, Clone, Copy)]
pub struct UpgradeBarFill(pub u8);

#[derive(Component, Clone, Copy)]
pub struct UpgradeCardMetaText(pub u8);

#[derive(Component, Clone, Copy)]
pub struct UpgradeCostText(pub u8);

#[derive(Component)]
pub struct HeroSynergyBannerText;

#[derive(Component, Clone, Copy)]
pub struct HeroRosterCard(pub HeroId);

#[derive(Component, Clone, Copy)]
pub struct HeroRosterBadgeText(pub HeroId);

#[derive(Component, Clone, Copy)]
pub struct HatCard(pub TuxHatStyle);

#[derive(Component, Clone, Copy)]
pub struct HatCardStatusText(pub TuxHatStyle);

#[derive(Component, Clone, Copy)]
pub struct ScarfCard(pub TuxScarfStyle);

#[derive(Component, Clone, Copy)]
pub struct ScarfCardStatusText(pub TuxScarfStyle);

#[derive(Component, Clone, Copy)]
pub struct CodexCard(pub usize);

#[derive(Component, Clone, Copy)]
pub struct CodexCardBodyText(pub usize);

#[derive(Component)]
pub struct TrophySummaryText;

#[derive(Component)]
pub struct TrophyOverallBarFill;

#[derive(Component, Clone, Copy)]
pub struct AchievementCard(pub usize);

#[derive(Component, Clone, Copy)]
pub struct AchievementCardBadge(pub usize);

#[derive(Component, Clone, Copy)]
pub struct AchievementCardBarFill(pub usize);

#[derive(Component, Clone, Copy)]
pub struct AchievementCardDescText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct AchievementCardProgText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct SettingValueText(pub u8);

#[derive(Component)]
pub struct ShowroomOverlay;

#[derive(Component)]
pub struct ShowroomCountText;

#[derive(Component)]
pub struct ShowroomNameText;

#[derive(Component)]
pub struct ShowroomRoleText;

#[derive(Component)]
pub struct ShowroomDescText;

#[derive(Component)]
pub struct ShowroomTipText;

#[derive(Component, Clone, Copy)]
pub struct ShowroomStatFill(pub u8);

#[derive(Component, Clone, Copy)]
pub struct ShowroomChip(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ShowroomChipText(pub usize);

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
        icon_trophy: images.add(make_ui_icon_trophy()),
        icon_star: images.add(make_ui_icon_star()),
        icon_gear: images.add(make_ui_icon_gear()),
        countdown_ring: images.add(make_countdown_ring_texture()),
        distro_wheel: images.add(make_distro_wheel_texture()),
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

            // Prominent top-middle sticking-out Stage Crest with big Stage number + Wave/Boss bar.
            top.spawn((
                Node {
                    margin: UiRect::top(Val::Px(-6.0)),
                    padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(5.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius {
                        top_left: Val::Px(8.0).into(),
                        top_right: Val::Px(8.0).into(),
                        bottom_left: Val::Px(20.0).into(),
                        bottom_right: Val::Px(20.0).into(),
                    },
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.32, 0.88, 1.0, 0.85)),
                BackgroundColor(Color::srgba(0.05, 0.11, 0.22, 0.94)),
            ))
            .with_children(|crest| {
                // Sticking-out inner Stage Number medallion.
                crest
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::axes(Val::Px(9.0), Val::Px(2.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(11.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgba(1.0, 0.82, 0.28, 0.90)),
                        BackgroundColor(Color::srgba(0.14, 0.22, 0.38, 0.96)),
                    ))
                    .with_children(|medallion| {
                        medallion.spawn((
                            Text::new("STAGE"),
                            TextFont {
                                font_size: FontSize::Px(8.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.72, 0.90, 1.0)),
                        ));
                        medallion.spawn((
                            StageNumberText,
                            Text::new("01"),
                            TextFont {
                                font_size: FontSize::Px(22.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.34)),
                        ));
                    });

                // Wave / Boss indicator + sleek graphical progress/HP bar.
                crest
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexStart,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                ImageNode::new(ui_assets.icon_fortress.clone()),
                                Node {
                                    width: Val::Px(13.0),
                                    height: Val::Px(13.0),
                                    ..default()
                                },
                            ));
                            row.spawn((
                                StageBadgeText,
                                Text::new("W1/3"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.68, 0.94, 1.0)),
                            ));
                        });
                        info.spawn((
                            Node {
                                width: Val::Px(82.0),
                                height: Val::Px(9.0),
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
            title.spawn((
                TitleBuildText,
                Text::new("Nano (^X)  ·  Ubuntu"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.68, 0.94, 0.84)),
            ));
            title
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(1.0, 0.82, 0.28, 0.72)),
                    BackgroundColor(Color::srgba(0.14, 0.16, 0.26, 0.86)),
                ))
                .with_children(|goal| {
                    goal.spawn((
                        TitleNextGoalText,
                        Text::new("NEXT UNLOCK: Cool Shades Tux (0/15 enemies)"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.90, 0.42)),
                    ));
                });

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
                            padding: UiRect::axes(Val::Px(32.0), Val::Px(14.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(9.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.48, 1.0, 0.72)),
                        BackgroundColor(Color::srgb(0.12, 0.76, 0.44)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.start_match = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            ImageNode::new(ui_assets.icon_bolt.clone()),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                ..default()
                            },
                        ));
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
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(14.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.62, 0.56, 1.0)),
                        BackgroundColor(Color::srgb(0.26, 0.22, 0.54)),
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
                                width: Val::Px(19.0),
                                height: Val::Px(19.0),
                                ..default()
                            },
                        ));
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

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(1.0, 0.84, 0.28)),
                        BackgroundColor(Color::srgb(0.42, 0.28, 0.08)),
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         mut active_tab: ResMut<RepositoryActiveTab>,
                         mut repo_open: ResMut<RepositoryMenuOpen>| {
                            active_tab.0 = RepoTab::Trophies;
                            repo_open.0 = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            ImageNode::new(ui_assets.icon_trophy.clone()),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                ..default()
                            },
                        ));
                        btn.spawn((
                            LocalizedLabel(UiKey::TrophiesBtn),
                            Text::new("TROPHIES"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.94, 0.62)),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.98, 0.42, 0.56)),
                        BackgroundColor(Color::srgb(0.42, 0.12, 0.24)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                            showroom.open = true;
                            showroom.auto_spin = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            ImageNode::new(ui_assets.icon_fortress.clone()),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                ..default()
                            },
                        ));
                        btn.spawn((
                            Text::new("SHOWROOM"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.92)),
                        ));
                    });
                });

            // Secondary row: Editor Path & Distro Wheel + How To Play briefing.
            title
                .spawn(Node {
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(10.0),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.48, 0.68)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut wheel: ResMut<DistroWheelModal>| {
                            wheel.open = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::BuildWheelBtn),
                            Text::new("PATH & DISTRO"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.20, 0.28, 0.42)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut intro: ResMut<IntroModalOpen>| {
                            intro.0 = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::HowToPlayBtn),
                            Text::new("HOW TO PLAY"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.16, 0.56, 0.44)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.start_tutorial = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::PlayTutorialBtn),
                            Text::new("WARM-UP"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    // Interactive Playable Stage 0 Warm-Up Banner (clean single-line prompt + SKIP button).
    commands
        .spawn((
            TutorialBannerBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(56.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.14, 0.24, 0.94)),
                BorderColor::all(Color::srgb(0.32, 0.94, 1.0)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    TutorialBannerText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.98, 1.0)),
                ));
                pill.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.28, 0.34, 0.48)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                        queue.skip_tutorial = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("SKIP"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });
        });

    // Between-wave "Pick 1 of 3 Crazy Super-Perks!" modal (Vampire-Survivors style excitement!).
    commands
        .spawn((
            PerkDraftOverlay,
            GlobalZIndex(45),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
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
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.78)),
        ))
        .with_children(|root| {
            root.spawn((
                PerkDraftHeaderText,
                Text::new("WAVE CLEARED! PICK A SUPER PERK! (1 / 2 / 3)"),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.88, 0.30)),
            ));

            root.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(14.0),
                row_gap: Val::Px(14.0),
                max_width: Val::Px(780.0),
                ..default()
            })
            .with_children(|cards| {
                for slot in 0..3 {
                    cards
                        .spawn((
                            PerkCardSlot(slot),
                            Node {
                                width: Val::Px(225.0),
                                min_height: Val::Px(138.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(16.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(18.0)),
                                ..default()
                            },
                            BorderColor::all(Color::srgba(1.0, 0.92, 0.55, 0.92)),
                            BackgroundColor(Color::srgb(0.14, 0.56, 0.88)),
                        ))
                        .observe(
                            move |_click: On<PointerClick>,
                                  mut draft: ResMut<tuxfighter_sim::components::WavePerkDraft>,
                                  mut perks: ResMut<tuxfighter_sim::components::RunPerks>,
                                  mut garrison: ResMut<DefenseGarrison>,
                                  mut feedback: MessageWriter<SimFeedback>| {
                                if !draft.active {
                                    return;
                                }
                                let kind = draft.choices[slot];
                                perks.picked.push(kind);
                                if kind == tuxfighter_sim::components::RunPerkKind::GiantTuxSquad {
                                    garrison.active_count =
                                        (garrison.active_count + 2).min(garrison.max_slots);
                                }
                                feedback.write(SimFeedback::PerkPicked { kind });
                                draft.close();
                            },
                        )
                        .with_children(|card| {
                            card.spawn((
                                PerkCardTitleText(slot),
                                Text::new("SUPER PERK"),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            card.spawn((
                                PerkCardDescText(slot),
                                Text::new("Stackable power-up!"),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.95, 0.98, 1.0)),
                            ));
                        });
                }
            });
        });

    // Centered Coin-Flip Zoom-In Showcase Popup (pauses wave for 5s on new Weapon or Boss arrival!).
    commands
        .spawn((
            ShowcaseOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(22.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.68)),
        ))
        .observe(
            |_click: On<PointerClick>, mut showcase: ResMut<ShowcasePause>| {
                if showcase.active && showcase.age >= 0.35 {
                    showcase.dismiss();
                }
            },
        )
        .with_children(|overlay| {
            overlay
                .spawn((
                    ShowcaseCard,
                    UiTransform::default(),
                    Node {
                        width: Val::Percent(88.0),
                        max_width: Val::Px(430.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        border_radius: BorderRadius::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.11, 0.20, 0.96)),
                    BorderColor::all(Color::srgb(0.32, 0.88, 1.0)),
                ))
                .with_children(|card| {
                    // Top row: category badge + 5s circular countdown ring!
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn((
                            ShowcaseBadgeText,
                            Text::new("NEW WEAPON!"),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.86, 0.32)),
                        ));

                        // 56x56 circular countdown ring with centered numeric seconds!
                        top.spawn((
                            ImageNode::new(ui_assets.countdown_ring.clone()),
                            Node {
                                width: Val::Px(52.0),
                                height: Val::Px(52.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|ring| {
                            ring.spawn((
                                ShowcaseCountdownText,
                                Text::new("5"),
                                TextFont {
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                    card.spawn((
                        ShowcaseTitleText,
                        Text::new("grep 3-Way"),
                        TextFont {
                            font_size: FontSize::Px(26.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.96, 1.0)),
                    ));

                    card.spawn((
                        ShowcaseDescText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.95, 1.0)),
                    ));

                    // Divider pill showing current/upcoming wave enemies & stage Boss!
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.11, 0.16, 0.28, 0.90)),
                    ))
                    .with_children(|intel| {
                        intel.spawn((
                            ShowcaseWaveIntelText,
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.84, 0.90, 0.98)),
                        ));
                    });

                    card.spawn((
                        LocalizedLabel(UiKey::TapToContinue),
                        Text::new("Tap card to skip countdown"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgba(0.65, 0.78, 0.92, 0.85)),
                    ));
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
                Text::new("WAVES CLEARED!"),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 1.0, 0.65)),
            ));

            // Post-stage Security Debrief / Linux Field Notes card (shown on Victory!).
            overlay
                .spawn((
                    VictoryDebriefBox,
                    Node {
                        width: Val::Percent(90.0),
                        max_width: Val::Px(540.0),
                        padding: UiRect::all(Val::Px(14.0)),
                        border_radius: BorderRadius::all(Val::Px(14.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.12, 0.22, 0.94)),
                    BorderColor::all(Color::srgba(0.32, 0.86, 1.0, 0.65)),
                ))
                .with_children(|box_node| {
                    box_node.spawn((
                        VictoryDebriefText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.94, 1.0)),
                    ));
                });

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

                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.48, 0.22, 0.28)),
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.return_to_title = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::StartMenuBtn),
                            Text::new("START MENU"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });

    spawn_repository_drawer(&mut commands, &ui_assets);
    spawn_intro_modal(&mut commands);
    spawn_distro_wheel_modal(&mut commands, &ui_assets);
    spawn_enemy_showroom_overlay(&mut commands, &ui_assets);
    commands.insert_resource(ui_assets);
}

fn spawn_intro_modal(commands: &mut Commands) {
    commands
        .spawn((
            IntroOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.88)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(92.0),
                        max_width: Val::Px(540.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        border_radius: BorderRadius::all(Val::Px(18.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.11, 0.20, 0.98)),
                    BorderColor::all(Color::srgb(0.32, 0.88, 1.0)),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new("MISSION BRIEFING // TUXFIGHTER"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.96, 1.0)),
                    ));
                    card.spawn((
                        IntroBodyText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.90, 0.94, 1.0)),
                    ));
                    card.spawn((
                        Node {
                            margin: UiRect::top(Val::Px(6.0)),
                            padding: UiRect::axes(Val::Px(28.0), Val::Px(13.0)),
                            border_radius: BorderRadius::all(Val::Px(13.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.14, 0.80, 0.46)),
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         mut intro: ResMut<IntroModalOpen>,
                         mut profile: ResMut<SaveProfile>| {
                            intro.0 = false;
                            if !profile.intro_seen {
                                profile.intro_seen = true;
                                save_profile(&profile);
                            }
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::BootKernelBtn),
                            Text::new("BOOT KERNEL ->"),
                            TextFont {
                                font_size: FontSize::Px(17.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
        });
}

fn spawn_distro_wheel_modal(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            DistroWheelOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(18.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.88)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(92.0),
                        max_width: Val::Px(540.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        border_radius: BorderRadius::all(Val::Px(18.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.11, 0.20, 0.98)),
                    BorderColor::all(Color::srgb(0.32, 0.86, 1.0)),
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new("EDITOR PATH & DISTRO WHEEL"),
                        TextFont {
                            font_size: FontSize::Px(19.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.96, 1.0)),
                    ));

                    // Editor Path selector row: Nano (^X) | Vim (:wq) | Emacs (M-x)
                    card.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for path in EditorPath::ALL {
                            row.spawn((
                                EditorPathBtn(path),
                                Node {
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.14, 0.20, 0.34)),
                            ))
                            .observe(
                                move |_click: On<PointerClick>,
                                      mut upgrades: ResMut<RepositoryUpgrades>,
                                      mut profile: ResMut<SaveProfile>| {
                                    upgrades.editor_path = path;
                                    profile.upgrades.editor_path = path;
                                    save_profile(&profile);
                                },
                            )
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(path.display_name()),
                                    TextFont {
                                        font_size: FontSize::Px(14.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        }
                    });

                    card.spawn((
                        EditorPathBonusText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.92, 1.0)),
                    ));

                    // Pointer arrow above the spinning 6-slice Distro Wheel!
                    card.spawn((
                        Text::new("v"),
                        TextFont {
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.88, 0.30)),
                    ));

                    card.spawn((
                        DistroWheelGraphic,
                        UiTransform::default(),
                        ImageNode::new(ui_assets.distro_wheel.clone()),
                        Node {
                            width: Val::Px(116.0),
                            height: Val::Px(116.0),
                            ..default()
                        },
                    ));

                    card.spawn((
                        DistroWheelResultText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.88, 0.42)),
                    ));

                    // Action buttons: SPIN DISTRO WHEEL! + DONE
                    card.spawn(Node {
                        margin: UiRect::top(Val::Px(4.0)),
                        column_gap: Val::Px(12.0),
                        row_gap: Val::Px(8.0),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.86, 0.50, 0.14)),
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             time: Res<Time>,
                             upgrades: Res<RepositoryUpgrades>,
                             mut wheel: ResMut<DistroWheelModal>| {
                                wheel.start_spin(upgrades.active_distro, time.elapsed_secs_f64());
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::SpinWheelBtn),
                                Text::new("SPIN DISTRO WHEEL!"),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });

                        row.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(22.0), Val::Px(11.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.76, 0.44)),
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut wheel: ResMut<DistroWheelModal>| {
                                wheel.open = false;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::CloseBtn),
                                Text::new("DONE"),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });
                });
        });
}

fn hero_accent_color(hero: HeroId) -> Color {
    match hero {
        HeroId::CuteTux => Color::srgb(0.22, 0.78, 1.0),
        HeroId::Ferris => Color::srgb(0.96, 0.44, 0.16),
        HeroId::Konqi => Color::srgb(0.24, 0.84, 0.46),
        HeroId::Gopher => Color::srgb(0.32, 0.86, 0.96),
        HeroId::Beastie => Color::srgb(0.94, 0.24, 0.30),
        HeroId::Wilber => Color::srgb(0.96, 0.76, 0.20),
    }
}

fn hat_accent_color(hat: TuxHatStyle) -> Color {
    match hat {
        TuxHatStyle::None => Color::srgb(0.42, 0.50, 0.64),
        TuxHatStyle::Sunglasses => Color::srgb(0.20, 0.82, 1.0),
        TuxHatStyle::WizardHat => Color::srgb(0.64, 0.36, 0.98),
        TuxHatStyle::VikingHelmet => Color::srgb(0.92, 0.66, 0.22),
        TuxHatStyle::Jetpack => Color::srgb(0.98, 0.36, 0.22),
        TuxHatStyle::Crown => Color::srgb(1.0, 0.84, 0.18),
    }
}

fn spawn_repository_drawer(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            RepositoryDrawer,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.88)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(96.0),
                        max_width: Val::Px(760.0),
                        max_height: Val::Vh(92.0),
                        padding: UiRect::all(Val::Px(18.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(20.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(0.32, 0.82, 1.0, 0.52)),
                    BackgroundColor(Color::srgb(0.06, 0.10, 0.18)),
                ))
                .with_children(|panel| {
                    // Header with Title + Commits/Stars Currency Pills + Start Menu & Resume buttons.
                    panel
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                align_items: AlignItems::Center,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    RepositoryHeaderText,
                                    Text::new("THE REPOSITORY"),
                                    TextFont {
                                        font_size: FontSize::Px(19.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.48, 0.94, 1.0)),
                                ));
                                // Gold Commits Pill
                                left.spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(10.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(5.0),
                                        ..default()
                                    },
                                    BorderColor::all(Color::srgba(1.0, 0.82, 0.24, 0.75)),
                                    BackgroundColor(Color::srgba(0.24, 0.18, 0.06, 0.92)),
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        ImageNode::new(ui_assets.icon_commit.clone()),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    pill.spawn((
                                        RepoCommitsText,
                                        Text::new("0c"),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(1.0, 0.90, 0.42)),
                                    ));
                                });
                                // Star Count Pill
                                left.spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(10.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(5.0),
                                        ..default()
                                    },
                                    BorderColor::all(Color::srgba(0.45, 0.88, 1.0, 0.65)),
                                    BackgroundColor(Color::srgba(0.10, 0.18, 0.30, 0.92)),
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        ImageNode::new(ui_assets.icon_star.clone()),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    pill.spawn((
                                        RepoStarsText,
                                        Text::new("0/30"),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.95, 0.98, 1.0)),
                                    ));
                                });
                            });

                            hdr.spawn(Node {
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                spawn_localized_btn(
                                    btns,
                                    UiKey::StartMenuBtn,
                                    Color::srgb(0.48, 0.22, 0.28),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.return_to_title = true;
                                    },
                                );
                                spawn_localized_btn(
                                    btns,
                                    UiKey::ResumeBattle,
                                    Color::srgb(0.16, 0.74, 0.42),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.toggle_repository = true;
                                    },
                                );
                            });
                        });

                    // Visual 6-tab navigation bar with procedural icons & active borders.
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for (tab, key, icon) in [
                                (
                                    RepoTab::Upgrades,
                                    UiKey::TabUpgrades,
                                    ui_assets.icon_bolt.clone(),
                                ),
                                (
                                    RepoTab::Heroes,
                                    UiKey::TabHeroes,
                                    ui_assets.icon_shield.clone(),
                                ),
                                (
                                    RepoTab::Stages,
                                    UiKey::TabStages,
                                    ui_assets.icon_fortress.clone(),
                                ),
                                (RepoTab::Codex, UiKey::TabCodex, ui_assets.icon_menu.clone()),
                                (
                                    RepoTab::Trophies,
                                    UiKey::TrophiesBtn,
                                    ui_assets.icon_trophy.clone(),
                                ),
                                (
                                    RepoTab::Settings,
                                    UiKey::TabSettings,
                                    ui_assets.icon_gear.clone(),
                                ),
                            ] {
                                tabs.spawn((
                                    RepoTabButton(tab),
                                    Node {
                                        padding: UiRect::axes(Val::Px(11.0), Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(10.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    },
                                    BorderColor::all(Color::srgba(0.35, 0.52, 0.78, 0.40)),
                                    BackgroundColor(Color::srgb(0.12, 0.18, 0.30)),
                                ))
                                .observe(
                                    move |_click: On<PointerClick>,
                                          mut active: ResMut<RepositoryActiveTab>| {
                                        active.0 = tab;
                                    },
                                )
                                .with_children(|btn| {
                                    btn.spawn((
                                        ImageNode::new(icon),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    btn.spawn((
                                        LocalizedLabel(key),
                                        Text::new(tr(ResolvedLang::En, key)),
                                        TextFont {
                                            font_size: FontSize::Px(12.5),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            }
                        });

                    // Compact status subtitle for the active tab.
                    panel.spawn((
                        RepositoryTabInfoText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.86, 0.98)),
                    ));

                    // Scrollable tab content viewport so cards never overflow on phones or foldables.
                    panel
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            min_height: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            overflow: Overflow::scroll_y(),
                            padding: UiRect::right(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|scroll| {
                            // TAB 1: UPGRADES (4 Visual Cards with Progress Bars & Cost Badges)
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Upgrades),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(10.0),
                                        row_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|grid| {
                                    let specs: [(u8, UiKey, Handle<Image>, Color); 4] = [
                                        (
                                            0,
                                            UiKey::UpgradeFireRate,
                                            ui_assets.icon_bolt.clone(),
                                            Color::srgb(0.20, 0.72, 1.0),
                                        ),
                                        (
                                            1,
                                            UiKey::UpgradeSwarmHp,
                                            ui_assets.icon_shield.clone(),
                                            Color::srgb(0.22, 0.84, 0.56),
                                        ),
                                        (
                                            2,
                                            UiKey::UpgradePowerUps,
                                            ui_assets.icon_star.clone(),
                                            Color::srgb(1.0, 0.74, 0.22),
                                        ),
                                        (
                                            3,
                                            UiKey::UpgradeGarrison,
                                            ui_assets.icon_fortress.clone(),
                                            Color::srgb(0.56, 0.66, 1.0),
                                        ),
                                    ];
                                    for (slot, key, icon, accent) in specs {
                                        grid.spawn((
                                            UpgradeCard(slot),
                                            Node {
                                                flex_grow: 1.0,
                                                flex_basis: Val::Px(280.0),
                                                min_width: Val::Px(230.0),
                                                padding: UiRect::all(Val::Px(12.0)),
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(8.0),
                                                border: UiRect::all(Val::Px(2.0)),
                                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                                ..default()
                                            },
                                            BorderColor::all(accent),
                                            BackgroundColor(Color::srgb(0.09, 0.15, 0.26)),
                                        ))
                                        .observe(
                                            move |_click: On<PointerClick>,
                                                  mut profile: ResMut<SaveProfile>,
                                                  mut upgrades: ResMut<RepositoryUpgrades>| {
                                                match slot {
                                                    0 => {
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
                                                    }
                                                    1 => {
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
                                                    }
                                                    2 => {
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
                                                    }
                                                    _ => {
                                                        let cost = RepositoryUpgrades::upgrade_cost(
                                                            upgrades.garrison_level,
                                                        );
                                                        if profile.total_commits >= cost
                                                            && upgrades.garrison_level < 5
                                                        {
                                                            profile.total_commits -= cost;
                                                            upgrades.garrison_level += 1;
                                                            profile.upgrades = upgrades.clone();
                                                            save_profile(&profile);
                                                        }
                                                    }
                                                }
                                            },
                                        )
                                        .with_children(|card| {
                                            // Top row: Icon + Title + Cost Pill
                                            card.spawn(Node {
                                                width: Val::Percent(100.0),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn(Node {
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                })
                                                .with_children(|left| {
                                                    left.spawn((
                                                        ImageNode::new(icon),
                                                        Node {
                                                            width: Val::Px(22.0),
                                                            height: Val::Px(22.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    left.spawn((
                                                        LocalizedLabel(key),
                                                        Text::new(tr(ResolvedLang::En, key)),
                                                        TextFont {
                                                            font_size: FontSize::Px(14.5),
                                                            ..default()
                                                        },
                                                        TextColor(Color::WHITE),
                                                    ));
                                                });
                                                top.spawn((
                                                    Node {
                                                        padding: UiRect::axes(
                                                            Val::Px(9.0),
                                                            Val::Px(4.0),
                                                        ),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            8.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgb(0.84, 0.58, 0.12)),
                                                ))
                                                .with_children(|pill| {
                                                    pill.spawn((
                                                        UpgradeCostText(slot),
                                                        Text::new("50c"),
                                                        TextFont {
                                                            font_size: FontSize::Px(12.5),
                                                            ..default()
                                                        },
                                                        TextColor(Color::WHITE),
                                                    ));
                                                });
                                            });
                                            // Level / Stat line
                                            card.spawn((
                                                UpgradeCardMetaText(slot),
                                                Text::new("Lv. 0 / 10"),
                                                TextFont {
                                                    font_size: FontSize::Px(12.0),
                                                    ..default()
                                                },
                                                TextColor(Color::srgb(0.80, 0.90, 1.0)),
                                            ));
                                            // Graphical level progress bar
                                            card.spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(10.0),
                                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                                    overflow: Overflow::clip(),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb(0.05, 0.08, 0.15)),
                                            ))
                                            .with_children(|track| {
                                                track.spawn((
                                                    UpgradeBarFill(slot),
                                                    Node {
                                                        width: Val::Percent(10.0),
                                                        height: Val::Percent(100.0),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            5.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BackgroundColor(accent),
                                                ));
                                            });
                                        });
                                    }
                                });

                            // TAB 2: HEROES, TEAM-UPS & 3D TUX COSMETICS (HATS + SCARVES)
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Heroes),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(10.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|col| {
                                    // Active Team-Up Synergy Banner + Quick Partner Cycle button.
                                    col.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            flex_wrap: FlexWrap::Wrap,
                                            column_gap: Val::Px(8.0),
                                            row_gap: Val::Px(6.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(12.0)),
                                            ..default()
                                        },
                                        BorderColor::all(Color::srgba(1.0, 0.72, 0.24, 0.78)),
                                        BackgroundColor(Color::srgba(0.18, 0.14, 0.08, 0.85)),
                                    ))
                                    .with_children(|banner| {
                                        banner.spawn((
                                            HeroSynergyBannerText,
                                            Text::new("TEAM-UP: TUX + FERRIS -> RUST IN KERNEL"),
                                            TextFont {
                                                font_size: FontSize::Px(13.5),
                                                ..default()
                                            },
                                            TextColor(Color::srgb(1.0, 0.90, 0.46)),
                                        ));
                                        spawn_localized_btn(
                                            banner,
                                            UiKey::CyclePartner,
                                            Color::srgb(0.84, 0.42, 0.14),
                                            |_click: On<PointerClick>,
                                             mut profile: ResMut<SaveProfile>,
                                             mut loadout: ResMut<HeroLoadout>| {
                                                let unlocked = &loadout.unlocked_heroes;
                                                if unlocked.len() <= 1 {
                                                    return;
                                                }
                                                let cur =
                                                    loadout.partner.unwrap_or(loadout.primary);
                                                let idx = unlocked
                                                    .iter()
                                                    .position(|&h| h == cur)
                                                    .unwrap_or(0);
                                                for step in 1..=unlocked.len() {
                                                    let cand =
                                                        unlocked[(idx + step) % unlocked.len()];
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

                                    // 6 Visual Hero Roster Cards (Click to Unlock or Equip Primary!)
                                    col.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|roster| {
                                        for hero in HeroId::ALL {
                                            let accent = hero_accent_color(hero);
                                            roster
                                                .spawn((
                                                    HeroRosterCard(hero),
                                                    Node {
                                                        flex_grow: 1.0,
                                                        flex_basis: Val::Px(185.0),
                                                        min_width: Val::Px(150.0),
                                                        padding: UiRect::all(Val::Px(10.0)),
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: Val::Px(5.0),
                                                        border: UiRect::all(Val::Px(2.0)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            12.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BorderColor::all(accent),
                                                    BackgroundColor(Color::srgb(0.09, 0.14, 0.24)),
                                                ))
                                                .observe(
                                                    move |_click: On<PointerClick>,
                                                          mut profile: ResMut<SaveProfile>,
                                                          mut loadout: ResMut<HeroLoadout>| {
                                                        if loadout.unlocked_heroes.contains(&hero) {
                                                            loadout.primary = hero;
                                                        } else if profile.total_commits
                                                            >= hero.unlock_cost()
                                                        {
                                                            profile.total_commits -=
                                                                hero.unlock_cost();
                                                            loadout.unlocked_heroes.push(hero);
                                                            loadout.primary = hero;
                                                        } else {
                                                            return;
                                                        }
                                                        if loadout.partner == Some(loadout.primary)
                                                        {
                                                            loadout.partner = loadout
                                                                .unlocked_heroes
                                                                .iter()
                                                                .copied()
                                                                .find(|&h| h != loadout.primary);
                                                        }
                                                        profile.primary_hero = loadout.primary;
                                                        profile.partner_hero = loadout.partner;
                                                        profile.unlocked_heroes =
                                                            loadout.unlocked_heroes.clone();
                                                        save_profile(&profile);
                                                    },
                                                )
                                                .with_children(|card| {
                                                    card.spawn(Node {
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(7.0),
                                                        ..default()
                                                    })
                                                    .with_children(|top| {
                                                        top.spawn((
                                                            Node {
                                                                width: Val::Px(12.0),
                                                                height: Val::Px(12.0),
                                                                border_radius: BorderRadius::all(
                                                                    Val::Px(6.0),
                                                                ),
                                                                ..default()
                                                            },
                                                            BackgroundColor(accent),
                                                        ));
                                                        top.spawn((
                                                            Text::new(hero.display_name()),
                                                            TextFont {
                                                                font_size: FontSize::Px(14.0),
                                                                ..default()
                                                            },
                                                            TextColor(Color::WHITE),
                                                        ));
                                                    });
                                                    card.spawn((
                                                        HeroRosterBadgeText(hero),
                                                        Text::new("UNLOCKED"),
                                                        TextFont {
                                                            font_size: FontSize::Px(11.5),
                                                            ..default()
                                                        },
                                                        TextColor(Color::srgb(0.84, 0.92, 1.0)),
                                                    ));
                                                });
                                        }
                                    });

                                    // 3D Tux Hats Visual Selector Grid!
                                    col.spawn((
                                        Text::new("3D TUX HATS & GEAR"),
                                        TextFont {
                                            font_size: FontSize::Px(12.5),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(1.0, 0.88, 0.42)),
                                    ));
                                    col.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(7.0),
                                        row_gap: Val::Px(7.0),
                                        ..default()
                                    })
                                    .with_children(|hats| {
                                        for hat in TuxHatStyle::ALL {
                                            let accent = hat_accent_color(hat);
                                            hats.spawn((
                                                HatCard(hat),
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(155.0),
                                                    min_width: Val::Px(135.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(10.0),
                                                        Val::Px(8.0),
                                                    ),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(3.0),
                                                    border: UiRect::all(Val::Px(1.8)),
                                                    border_radius: BorderRadius::all(Val::Px(11.0)),
                                                    ..default()
                                                },
                                                BorderColor::all(accent),
                                                BackgroundColor(Color::srgb(0.09, 0.13, 0.22)),
                                            ))
                                            .observe(
                                                move |_click: On<PointerClick>,
                                                      mut profile: ResMut<SaveProfile>| {
                                                    if hat.is_unlocked(&profile) {
                                                        profile.active_hat = hat;
                                                        save_profile(&profile);
                                                    }
                                                },
                                            )
                                            .with_children(|card| {
                                                card.spawn((
                                                    HatCardStatusText(hat),
                                                    Text::new(hat.display_name(false)),
                                                    TextFont {
                                                        font_size: FontSize::Px(12.0),
                                                        ..default()
                                                    },
                                                    TextColor(Color::WHITE),
                                                ));
                                            });
                                        }
                                    });

                                    // Tux Scarf Swatch Visual Selector!
                                    col.spawn((
                                        Text::new("TUX SCARF COLORS"),
                                        TextFont {
                                            font_size: FontSize::Px(12.5),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.62, 0.92, 1.0)),
                                    ));
                                    col.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(7.0),
                                        row_gap: Val::Px(7.0),
                                        ..default()
                                    })
                                    .with_children(
                                        |scarves| {
                                            for scarf in TuxScarfStyle::ALL {
                                                let (swatch_col, _) = scarf.colors();
                                                scarves
                                                .spawn((
                                                    ScarfCard(scarf),
                                                    Node {
                                                        padding: UiRect::axes(
                                                            Val::Px(10.0),
                                                            Val::Px(7.0),
                                                        ),
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(7.0),
                                                        border: UiRect::all(Val::Px(1.8)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            10.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BorderColor::all(swatch_col),
                                                    BackgroundColor(Color::srgb(0.09, 0.14, 0.23)),
                                                ))
                                                .observe(
                                                    move |_click: On<PointerClick>,
                                                          mut profile: ResMut<SaveProfile>| {
                                                        if profile.total_stars()
                                                            >= scarf.required_stars()
                                                        {
                                                            profile.active_scarf = scarf;
                                                            save_profile(&profile);
                                                        }
                                                    },
                                                )
                                                .with_children(|pill| {
                                                    pill.spawn((
                                                        Node {
                                                            width: Val::Px(14.0),
                                                            height: Val::Px(14.0),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(4.0),
                                                            ),
                                                            ..default()
                                                        },
                                                        BackgroundColor(swatch_col),
                                                    ));
                                                    pill.spawn((
                                                        ScarfCardStatusText(scarf),
                                                        Text::new(scarf.display_name()),
                                                        TextFont {
                                                            font_size: FontSize::Px(11.5),
                                                            ..default()
                                                        },
                                                        TextColor(Color::WHITE),
                                                    ));
                                                });
                                            }
                                        },
                                    );
                                });

                            // TAB 3: 5-BIOME 3-STAR WORLD MAP, ENDLESS & DAILY BUILD
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Stages),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(10.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|col| {
                                    col.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|grid| {
                                        let biomes: [(&str, Color, Color); 5] = [
                                            (
                                                "VALLEY",
                                                Color::srgb(0.11, 0.30, 0.48),
                                                Color::srgb(0.32, 0.78, 1.0),
                                            ),
                                            (
                                                "CLOUD",
                                                Color::srgb(0.42, 0.28, 0.11),
                                                Color::srgb(1.0, 0.76, 0.30),
                                            ),
                                            (
                                                "FOUNDRY",
                                                Color::srgb(0.44, 0.16, 0.12),
                                                Color::srgb(1.0, 0.46, 0.32),
                                            ),
                                            (
                                                "ABYSS",
                                                Color::srgb(0.10, 0.34, 0.30),
                                                Color::srgb(0.28, 0.94, 0.76),
                                            ),
                                            (
                                                "CITADEL",
                                                Color::srgb(0.28, 0.20, 0.46),
                                                Color::srgb(0.76, 0.56, 1.0),
                                            ),
                                        ];
                                        for stage_idx in 0..10 {
                                            let (biome_tag, bg_col, border_col) =
                                                biomes[stage_idx / 2];
                                            grid.spawn((
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(120.0),
                                                    min_width: Val::Px(108.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(11.0),
                                                        Val::Px(10.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(2.0)),
                                                    border_radius: BorderRadius::all(Val::Px(12.0)),
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    ..default()
                                                },
                                                BorderColor::all(border_col),
                                                BackgroundColor(bg_col),
                                            ))
                                            .observe(
                                                move |_click: On<PointerClick>,
                                                      mut queue: ResMut<StageActionQueue>| {
                                                    queue.load_stage = Some(stage_idx);
                                                },
                                            )
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    StageStarLabel(stage_idx),
                                                    Text::new(format!(
                                                        "S{:02} {biome_tag}\n[---]",
                                                        stage_idx + 1
                                                    )),
                                                    TextFont {
                                                        font_size: FontSize::Px(12.5),
                                                        ..default()
                                                    },
                                                    TextColor(Color::WHITE),
                                                ));
                                            });
                                        }
                                    });

                                    // Prominent Special Mode Cards (Endless 11+ & Daily Build)
                                    col.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(10.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|modes| {
                                        modes
                                            .spawn((
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(220.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(14.0),
                                                        Val::Px(12.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(2.0)),
                                                    border_radius: BorderRadius::all(Val::Px(14.0)),
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                },
                                                BorderColor::all(Color::srgb(0.96, 0.44, 0.88)),
                                                BackgroundColor(Color::srgb(0.42, 0.14, 0.38)),
                                            ))
                                            .observe(
                                                |_click: On<PointerClick>,
                                                 mut queue: ResMut<StageActionQueue>| {
                                                    queue.start_endless = true;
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
                                                    Text::new("ENDLESS 11+ MODE"),
                                                    TextFont {
                                                        font_size: FontSize::Px(14.0),
                                                        ..default()
                                                    },
                                                    TextColor(Color::WHITE),
                                                ));
                                            });

                                        modes
                                            .spawn((
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(220.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(14.0),
                                                        Val::Px(12.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(2.0)),
                                                    border_radius: BorderRadius::all(Val::Px(14.0)),
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                },
                                                BorderColor::all(Color::srgb(1.0, 0.84, 0.30)),
                                                BackgroundColor(Color::srgb(0.48, 0.30, 0.08)),
                                            ))
                                            .observe(
                                                |_click: On<PointerClick>,
                                                 mut queue: ResMut<StageActionQueue>| {
                                                    queue.start_daily = true;
                                                },
                                            )
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    ImageNode::new(ui_assets.icon_star.clone()),
                                                    Node {
                                                        width: Val::Px(18.0),
                                                        height: Val::Px(18.0),
                                                        ..default()
                                                    },
                                                ));
                                                btn.spawn((
                                                    Text::new("DAILY BUILD CHALLENGE"),
                                                    TextFont {
                                                        font_size: FontSize::Px(14.0),
                                                        ..default()
                                                    },
                                                    TextColor(Color::WHITE),
                                                ));
                                            });
                                    });
                                });

                            // TAB 4: COLLECTIBLE SECURITY FIELD GUIDE (10 Visual Codex Cards)
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Codex),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|codex| {
                                    // Prominent 3D Enemy Showroom launch card!
                                    codex
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(10.0),
                                                border: UiRect::all(Val::Px(2.0)),
                                                border_radius: BorderRadius::all(Val::Px(13.0)),
                                                ..default()
                                            },
                                            BorderColor::all(Color::srgb(0.98, 0.42, 0.56)),
                                            BackgroundColor(Color::srgb(0.36, 0.11, 0.22)),
                                        ))
                                        .observe(
                                            |_click: On<PointerClick>,
                                             mut repo_open: ResMut<RepositoryMenuOpen>,
                                             mut showroom: ResMut<ShowroomModal>| {
                                                repo_open.0 = false;
                                                showroom.open = true;
                                                showroom.auto_spin = true;
                                            },
                                        )
                                        .with_children(|btn| {
                                            btn.spawn((
                                                ImageNode::new(ui_assets.icon_fortress.clone()),
                                                Node {
                                                    width: Val::Px(19.0),
                                                    height: Val::Px(19.0),
                                                    ..default()
                                                },
                                            ));
                                            btn.spawn((
                                                Text::new("OPEN 3D ENEMY SHOWROOM"),
                                                TextFont {
                                                    font_size: FontSize::Px(14.5),
                                                    ..default()
                                                },
                                                TextColor(Color::srgb(1.0, 0.90, 0.94)),
                                            ));
                                        });
                                    for stage_idx in 0..10 {
                                        codex
                                            .spawn((
                                                CodexCard(stage_idx),
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(300.0),
                                                    min_width: Val::Px(240.0),
                                                    padding: UiRect::all(Val::Px(11.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(5.0),
                                                    border: UiRect::all(Val::Px(1.8)),
                                                    border_radius: BorderRadius::all(Val::Px(12.0)),
                                                    ..default()
                                                },
                                                BorderColor::all(Color::srgba(
                                                    0.30, 0.65, 0.95, 0.60,
                                                )),
                                                BackgroundColor(Color::srgb(0.09, 0.14, 0.24)),
                                            ))
                                            .with_children(|card| {
                                                card.spawn((
                                                    CodexCardBodyText(stage_idx),
                                                    Text::new(format!("S{:02}", stage_idx + 1)),
                                                    TextFont {
                                                        font_size: FontSize::Px(12.0),
                                                        ..default()
                                                    },
                                                    TextColor(Color::srgb(0.88, 0.94, 1.0)),
                                                ));
                                            });
                                    }
                                });

                            // TAB 5: VISUAL ACHIEVEMENTS / TROPHY HALL
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Trophies),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(10.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|ach| {
                                    // Top Golden Trophy Progress Banner
                                    ach.spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::all(Val::Px(12.0)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(8.0),
                                            border: UiRect::all(Val::Px(2.0)),
                                            border_radius: BorderRadius::all(Val::Px(14.0)),
                                            ..default()
                                        },
                                        BorderColor::all(Color::srgba(1.0, 0.82, 0.28, 0.82)),
                                        BackgroundColor(Color::srgba(0.20, 0.15, 0.06, 0.90)),
                                    ))
                                    .with_children(|banner| {
                                        banner
                                            .spawn(Node {
                                                width: Val::Percent(100.0),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn(Node {
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                })
                                                .with_children(|left| {
                                                    left.spawn((
                                                        ImageNode::new(
                                                            ui_assets.icon_trophy.clone(),
                                                        ),
                                                        Node {
                                                            width: Val::Px(24.0),
                                                            height: Val::Px(24.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    left.spawn((
                                                        TrophySummaryText,
                                                        Text::new("TROPHY HALL: 0 / 21 UNLOCKED"),
                                                        TextFont {
                                                            font_size: FontSize::Px(15.0),
                                                            ..default()
                                                        },
                                                        TextColor(Color::srgb(1.0, 0.92, 0.50)),
                                                    ));
                                                });
                                                top.spawn((
                                                    PlayGamesUiButton,
                                                    Node {
                                                        padding: UiRect::axes(
                                                            Val::Px(12.0),
                                                            Val::Px(7.0),
                                                        ),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            8.0,
                                                        )),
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
                                                        Text::new("GOOGLE PLAY"),
                                                        TextFont {
                                                            font_size: FontSize::Px(12.0),
                                                            ..default()
                                                        },
                                                        TextColor(Color::WHITE),
                                                    ));
                                                });
                                            });
                                        // Overall golden progress bar
                                        banner
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Px(11.0),
                                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                                    overflow: Overflow::clip(),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb(0.08, 0.08, 0.12)),
                                            ))
                                            .with_children(|track| {
                                                track.spawn((
                                                    TrophyOverallBarFill,
                                                    Node {
                                                        width: Val::Percent(4.0),
                                                        height: Val::Percent(100.0),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            6.0,
                                                        )),
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgb(1.0, 0.82, 0.22)),
                                                ));
                                            });
                                    });

                                    // 21 Visual Achievement Cards Grid
                                    ach.spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|grid| {
                                        for (idx, def) in ACHIEVEMENT_CATALOG.iter().enumerate() {
                                            grid.spawn((
                                                AchievementCard(idx),
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(295.0),
                                                    min_width: Val::Px(235.0),
                                                    padding: UiRect::all(Val::Px(11.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(6.0),
                                                    border: UiRect::all(Val::Px(1.8)),
                                                    border_radius: BorderRadius::all(Val::Px(13.0)),
                                                    ..default()
                                                },
                                                BorderColor::all(Color::srgba(
                                                    0.30, 0.42, 0.62, 0.60,
                                                )),
                                                BackgroundColor(Color::srgb(0.09, 0.13, 0.22)),
                                            ))
                                            .with_children(|card| {
                                                // Top row: Trophy Icon + Title + Reward/Done Badge
                                                card.spawn(Node {
                                                    width: Val::Percent(100.0),
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(6.0),
                                                    ..default()
                                                })
                                                .with_children(|top| {
                                                    top.spawn(Node {
                                                        align_items: AlignItems::Center,
                                                        column_gap: Val::Px(7.0),
                                                        ..default()
                                                    })
                                                    .with_children(|left| {
                                                        left.spawn((
                                                            ImageNode::new(
                                                                ui_assets.icon_trophy.clone(),
                                                            ),
                                                            Node {
                                                                width: Val::Px(18.0),
                                                                height: Val::Px(18.0),
                                                                ..default()
                                                            },
                                                        ));
                                                        left.spawn((
                                                            Text::new(def.title),
                                                            TextFont {
                                                                font_size: FontSize::Px(13.5),
                                                                ..default()
                                                            },
                                                            TextColor(Color::WHITE),
                                                        ));
                                                    });
                                                    top.spawn((
                                                        AchievementCardBadge(idx),
                                                        Text::new(format!(
                                                            "+{}c",
                                                            def.reward_commits
                                                        )),
                                                        TextFont {
                                                            font_size: FontSize::Px(12.0),
                                                            ..default()
                                                        },
                                                        TextColor(Color::srgb(1.0, 0.86, 0.32)),
                                                    ));
                                                });

                                                // Description
                                                card.spawn((
                                                    AchievementCardDescText(idx),
                                                    Text::new(tr_achievement_desc(
                                                        ResolvedLang::En,
                                                        def.id,
                                                    )),
                                                    TextFont {
                                                        font_size: FontSize::Px(11.5),
                                                        ..default()
                                                    },
                                                    TextColor(Color::srgb(0.78, 0.86, 0.96)),
                                                ));

                                                // Graphical Progress Bar + Counter
                                                card.spawn(Node {
                                                    width: Val::Percent(100.0),
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                })
                                                .with_children(|prog| {
                                                    prog.spawn((
                                                        Node {
                                                            flex_grow: 1.0,
                                                            height: Val::Px(8.0),
                                                            border_radius: BorderRadius::all(
                                                                Val::Px(4.0),
                                                            ),
                                                            overflow: Overflow::clip(),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgb(
                                                            0.05, 0.08, 0.14,
                                                        )),
                                                    ))
                                                    .with_children(|track| {
                                                        track.spawn((
                                                            AchievementCardBarFill(idx),
                                                            Node {
                                                                width: Val::Percent(0.0),
                                                                height: Val::Percent(100.0),
                                                                border_radius: BorderRadius::all(
                                                                    Val::Px(4.0),
                                                                ),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgb(
                                                                0.26, 0.82, 1.0,
                                                            )),
                                                        ));
                                                    });
                                                    prog.spawn((
                                                        AchievementCardProgText(idx),
                                                        Text::new(format!("0/{}", def.target)),
                                                        TextFont {
                                                            font_size: FontSize::Px(11.0),
                                                            ..default()
                                                        },
                                                        TextColor(Color::srgb(0.74, 0.86, 0.98)),
                                                    ));
                                                });
                                            });
                                        }
                                    });
                                });

                            // TAB 6: VISUAL SETTINGS TILES (Each tile displays its own live value pill!)
                            scroll
                                .spawn((
                                    RepoTabPanel(RepoTab::Settings),
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    spawn_setting_tile(
                                        row,
                                        0,
                                        UiKey::CycleLanguage,
                                        Color::srgb(0.24, 0.56, 0.88),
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
                                    spawn_setting_tile(
                                        row,
                                        1,
                                        UiKey::CycleDifficulty,
                                        Color::srgb(0.92, 0.56, 0.16),
                                        |_click: On<PointerClick>,
                                         mut upgrades: ResMut<RepositoryUpgrades>,
                                         mut profile: ResMut<SaveProfile>| {
                                            upgrades.difficulty = upgrades.difficulty.next();
                                            profile.upgrades.difficulty = upgrades.difficulty;
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        2,
                                        UiKey::CycleSeason,
                                        Color::srgb(0.88, 0.36, 0.48),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut season: ResMut<ActiveSeason>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.season_preference =
                                                settings.season_preference.next();
                                            season.apply_preference(settings.season_preference);
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        3,
                                        UiKey::CycleQuality,
                                        Color::srgb(0.36, 0.54, 0.90),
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
                                    spawn_setting_tile(
                                        row,
                                        4,
                                        UiKey::CycleFps,
                                        Color::srgb(0.24, 0.74, 0.48),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.frame_rate_mode =
                                                settings.frame_rate_mode.next();
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        5,
                                        UiKey::ToggleShowFps,
                                        Color::srgb(0.32, 0.54, 0.74),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.show_fps = !settings.show_fps;
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        6,
                                        UiKey::ToggleTerminology,
                                        Color::srgb(0.18, 0.74, 0.84),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.terminology = settings.terminology.toggle();
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        7,
                                        UiKey::CycleScreenShake,
                                        Color::srgb(0.56, 0.48, 0.86),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.screen_shake = if settings.screen_shake > 0.75
                                            {
                                                0.5
                                            } else if settings.screen_shake > 0.25 {
                                                0.0
                                            } else {
                                                1.0
                                            };
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        8,
                                        UiKey::ToggleAudio,
                                        Color::srgb(0.82, 0.42, 0.62),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.master_volume =
                                                if settings.master_volume > 0.01 {
                                                    0.0
                                                } else {
                                                    0.8
                                                };
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        9,
                                        UiKey::ToggleMusic,
                                        Color::srgb(0.42, 0.64, 0.94),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.music_enabled = !settings.music_enabled;
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                    spawn_setting_tile(
                                        row,
                                        10,
                                        UiKey::ToggleHaptics,
                                        Color::srgb(0.64, 0.52, 0.88),
                                        |_click: On<PointerClick>,
                                         mut settings: ResMut<AppSettings>,
                                         mut profile: ResMut<SaveProfile>| {
                                            settings.haptics_enabled = !settings.haptics_enabled;
                                            profile.settings = settings.clone();
                                            save_profile(&profile);
                                        },
                                    );
                                });
                        });
                });
        });
}

fn spawn_setting_tile<M>(
    parent: &mut ChildSpawnerCommands,
    slot: u8,
    key: UiKey,
    accent: Color,
    handler: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(195.0),
                min_width: Val::Px(165.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.8)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BorderColor::all(accent),
            BackgroundColor(Color::srgb(0.09, 0.14, 0.24)),
        ))
        .observe(handler)
        .with_children(|tile| {
            tile.spawn((
                LocalizedLabel(key),
                Text::new(tr(ResolvedLang::En, key)),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            tile.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(7.0)),
                    ..default()
                },
                BackgroundColor(accent),
            ))
            .with_children(|pill| {
                pill.spawn((
                    SettingValueText(slot),
                    Text::new("..."),
                    TextFont {
                        font_size: FontSize::Px(11.5),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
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
    mut stage_num_q: Query<
        &mut Text,
        (
            With<StageNumberText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut stage_badge_q: Query<
        &mut Text,
        (
            With<StageBadgeText>,
            Without<StageNumberText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut commits_q: Query<
        &mut Text,
        (
            With<CommitsPillText>,
            Without<StageNumberText>,
            Without<StageBadgeText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut fps_text_q: Query<
        &mut Text,
        (
            With<OptionalFpsText>,
            Without<StageNumberText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<AdvisoryText>,
        ),
    >,
    mut adv_text_q: Query<
        &mut Text,
        (
            With<AdvisoryText>,
            Without<StageNumberText>,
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

    if let Ok(mut text) = stage_num_q.single_mut() {
        **text = format!("{:02}", stats.level_index);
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
        let mult = stats.flow_mult();
        if mult >= 2 {
            **text = format!("+{} x{mult}", stats.commits_earned);
        } else {
            **text = format!("+{}", stats.commits_earned);
        }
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

    // Transient event alert: cleanly positioned BELOW the prominent top-middle Stage Crest!
    if let Ok(mut box_node) = adv_box_q.single_mut() {
        box_node.top = Val::Px(66.0 + layout.safe_insets.top);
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
    intro_open: Res<IntroModalOpen>,
    wheel: Res<DistroWheelModal>,
    showroom: Res<ShowroomModal>,
    settings: Res<AppSettings>,
    active_lang: Res<ActiveLanguage>,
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
    let battle_display = if is_title || showroom.open {
        Display::None
    } else {
        Display::Flex
    };

    if let Ok(mut title_node) = title_overlay_q.single_mut() {
        title_node.display =
            if is_title && !repo_open.0 && !intro_open.0 && !wheel.open && !showroom.open {
                Display::Flex
            } else {
                Display::None
            };
    }
    if is_title && let Ok(mut t) = title_stage_q.single_mut() {
        let trimmed = stats.stage_name.trim();
        if trimmed.starts_with("Stage ") || trimmed.starts_with("Endless") {
            **t = trimmed.to_string();
        } else {
            **t = format!("Stage {:02}: {}", stats.level_index.max(1), trimmed);
        }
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
        let base_label = match settings.terminology {
            TerminologyMode::Friendly => garrison.weapon.friendly_hud_label(active_lang.is_de()),
            TerminologyMode::Hacker => garrison.weapon.hud_label(),
        };
        if powerups.memory_leak_secs > 0.0 {
            **text = format!("{base_label} [SLOW FIRE!]");
        } else if powerups.kernel_lag_secs > 0.0 {
            **text = format!("{base_label} [SLOW!]");
        } else {
            **text = base_label.to_string();
        }
    }
}

pub fn update_ultimate_button(
    active_lang: Res<ActiveLanguage>,
    stats: Res<MatchStats>,
    launcher_q: Query<&PlayerLauncher>,
    mut ult_btn_q: Query<&mut BackgroundColor, With<UltimateButton>>,
    mut ult_text_q: Query<&mut Text, With<UltimateButtonText>>,
) {
    let lang = active_lang.lang;
    let dmg = stats.teamup_damage_dealt.round() as u32;
    if let Ok(launcher) = launcher_q.single() {
        let pct = ((launcher.ultimate_charge / launcher.ultimate_max) * 100.0).clamp(0.0, 100.0);
        let ready = launcher.ultimate_charge >= launcher.ultimate_max;
        if let Ok(mut text) = ult_text_q.single_mut() {
            **text = if ready {
                if dmg > 0 {
                    format!("{} · {dmg} DMG", tr(lang, UiKey::TeamUpReady))
                } else {
                    tr(lang, UiKey::TeamUpReady).to_string()
                }
            } else if dmg > 0 {
                format!("{} {pct:.0}% · {dmg} DMG", tr(lang, UiKey::TeamUpCharging))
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
    mut tab_btns_q: Query<(&RepoTabButton, &mut BackgroundColor, &mut BorderColor)>,
    mut play_btn_q: Query<
        &mut Node,
        (
            With<PlayGamesUiButton>,
            Without<RepositoryDrawer>,
            Without<RepoTabPanel>,
        ),
    >,
    mut commits_text_q: Query<
        &mut Text,
        (
            With<RepoCommitsText>,
            Without<RepoStarsText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
    mut stars_text_q: Query<
        &mut Text,
        (
            With<RepoStarsText>,
            Without<RepoCommitsText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
    mut info_text_q: Query<
        &mut Text,
        (
            With<RepositoryTabInfoText>,
            Without<RepoCommitsText>,
            Without<RepoStarsText>,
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

    let is_de = active_lang.is_de();
    let current = active_tab.0;

    for (panel, mut node) in &mut tab_panels_q {
        node.display = if panel.0 == current {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (btn, mut bg, mut border) in &mut tab_btns_q {
        if btn.0 == current {
            bg.0 = Color::srgb(0.16, 0.54, 0.92);
            *border = BorderColor::all(Color::srgb(0.58, 0.94, 1.0));
        } else {
            bg.0 = Color::srgb(0.11, 0.17, 0.28);
            *border = BorderColor::all(Color::srgba(0.32, 0.46, 0.70, 0.40));
        }
    }
    if let Ok(mut pg_node) = play_btn_q.single_mut() {
        pg_node.display = if current == RepoTab::Trophies && platform_achievements_available() {
            Display::Flex
        } else {
            Display::None
        };
    }

    if let Ok(mut text) = commits_text_q.single_mut() {
        **text = format!("{}c", profile.total_commits);
    }
    if let Ok(mut text) = stars_text_q.single_mut() {
        **text = format!("{}/30", profile.total_stars());
    }

    if let Ok(mut text) = info_text_q.single_mut() {
        **text = match (current, is_de) {
            (RepoTab::Upgrades, true) => {
                "Tippe auf eine Karte zum Upgraden! Blaue GET:-Crates im Spiel schalten neue Waffen frei."
                    .to_string()
            }
            (RepoTab::Upgrades, false) => {
                "Tap any card to upgrade! Shoot glowing blue GET: crates in battle for stronger weapons."
                    .to_string()
            }
            (RepoTab::Heroes, true) => {
                "Wähle deinen FOSS-Helden, deinen Team-Up-Partner sowie 3D-Tux-Hüte & Schals!"
                    .to_string()
            }
            (RepoTab::Heroes, false) => {
                "Pick your FOSS Hero, Team-Up Partner, 3D Tux Hats, and Scarf colors!"
                    .to_string()
            }
            (RepoTab::Stages, true) => format!(
                "Aktuell: Stage {:02}  ·  Sterne: {}/30  ·  Bestes Endless: S{:02}",
                profile.current_stage + 1,
                profile.total_stars(),
                profile.highest_endless_stage.max(10),
            ),
            (RepoTab::Stages, false) => format!(
                "Current: Stage {:02}  ·  Stars: {}/30  ·  Best Endless: S{:02}",
                profile.current_stage + 1,
                profile.total_stars(),
                profile.highest_endless_stage.max(10),
            ),
            (RepoTab::Codex, true) => format!(
                "Security Field Guide: {}/10 Einträge freigeschaltet",
                profile.highest_unlocked_stage.clamp(1, 10)
            ),
            (RepoTab::Codex, false) => format!(
                "Security Field Guide: {}/10 Entries Unlocked",
                profile.highest_unlocked_stage.clamp(1, 10)
            ),
            (RepoTab::Trophies, true) => {
                "Sammle Trophäen für extra Commits & schalte neue 3D-Hüte für Tux frei!"
                    .to_string()
            }
            (RepoTab::Trophies, false) => {
                "Unlock Trophies to earn bonus Commits and show off your Open-Source mastery!"
                    .to_string()
            }
            (RepoTab::Settings, true) => {
                "Tippe auf eine Kachel, um die Einstellung sofort zu ändern.".to_string()
            }
            (RepoTab::Settings, false) => {
                "Tap any tile below to change settings immediately.".to_string()
            }
        };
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct ShowcaseRes<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    state: Res<'w, State<MatchState>>,
    active_lang: Res<'w, ActiveLanguage>,
    director: Res<'w, WaveDirector>,
    garrison: Res<'w, DefenseGarrison>,
    ui_assets: Res<'w, UiAssets>,
    images: ResMut<'w, Assets<Image>>,
    showcase: ResMut<'w, ShowcasePause>,
}

/// Triggers and animates the centered Coin-Flip Zoom-In Showcase Card for 5 seconds when
/// equipping a new mid-run weapon or facing an incoming Stage Boss — complete with live circular
/// countdown ring and current/upcoming enemy & Boss intel!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showcase_popup(
    mut res: ShowcaseRes,
    mut feedback: MessageReader<SimFeedback>,
    mut overlay_q: Query<&mut Node, With<ShowcaseOverlay>>,
    mut card_q: Query<(&mut UiTransform, &mut BorderColor), With<ShowcaseCard>>,
    mut badge_q: Query<
        &mut Text,
        (
            With<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ShowcaseTitleText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut desc_q: Query<
        &mut Text,
        (
            With<ShowcaseDescText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut intel_q: Query<
        &mut Text,
        (
            With<ShowcaseWaveIntelText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut count_q: Query<
        &mut Text,
        (
            With<ShowcaseCountdownText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
        ),
    >,
) {
    // 1. Trigger a 5-second wave pause whenever a new Weapon is equipped or a Stage Boss arrives!
    for ev in feedback.read() {
        match ev {
            SimFeedback::WeaponEquipped { kind, .. } => {
                res.showcase.trigger(ShowcaseKind::Weapon(*kind), 5.0);
            }
            SimFeedback::BossSpawned { kind } => {
                res.showcase.trigger(ShowcaseKind::Boss(*kind), 5.0);
            }
            _ => {}
        }
    }

    if *res.state.get() != MatchState::Playing {
        if res.showcase.active {
            res.showcase.dismiss();
        }
        if let Ok(mut node) = overlay_q.single_mut() {
            node.display = Display::None;
        }
        return;
    }

    let Ok(mut overlay_node) = overlay_q.single_mut() else {
        return;
    };

    if !res.showcase.active {
        overlay_node.display = Display::None;
        return;
    }

    let dt = res.time.delta_secs();
    res.showcase.age += dt;
    res.showcase.remaining = (res.showcase.remaining - dt).max(0.0);

    // Allow quick keyboard dismiss after 0.35s grace period or auto-resume at 0s.
    if res.showcase.remaining <= 0.0
        || (res.showcase.age >= 0.35
            && (res.keys.just_pressed(KeyCode::Space) || res.keys.just_pressed(KeyCode::Enter)))
    {
        res.showcase.dismiss();
        overlay_node.display = Display::None;
        return;
    }

    overlay_node.display = Display::Flex;
    let is_de = res.active_lang.is_de();
    let frac = (res.showcase.remaining / res.showcase.duration.max(0.1)).clamp(0.0, 1.0);
    let secs_ceil = res.showcase.remaining.ceil().clamp(1.0, 5.0) as u32;

    // 2. Coin-flip + Zoom-in entrance animation (first 0.58s spins & zooms in like a coin!).
    let t = (res.showcase.age / 0.58).clamp(0.0, 1.0);
    let zoom = if t < 1.0 {
        0.18 + 0.82 * (1.0 - (1.0 - t).powi(3)) + (t * std::f32::consts::PI).sin() * 0.12
    } else {
        1.0
    };
    let coin_flip_x = if t < 1.0 {
        (t * std::f32::consts::TAU * 1.5).cos().abs().max(0.08)
    } else {
        1.0
    };

    let (accent_rgba, accent_color) = match res.showcase.kind {
        Some(ShowcaseKind::Weapon(WeaponKind::RmRfPlasma)) => {
            ([255, 86, 152, 255], Color::srgb(1.0, 0.34, 0.60))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::SystemdMinigun)) => {
            ([205, 120, 255, 255], Color::srgb(0.80, 0.47, 1.0))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::GccRailgun)) => {
            ([255, 218, 72, 255], Color::srgb(1.0, 0.85, 0.28))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::GrepTriSpread)) => {
            ([72, 255, 148, 255], Color::srgb(0.28, 1.0, 0.58))
        }
        Some(ShowcaseKind::Boss(_)) => ([255, 72, 92, 255], Color::srgb(1.0, 0.28, 0.36)),
        _ => ([72, 234, 255, 255], Color::srgb(0.28, 0.92, 1.0)),
    };

    if let Ok((mut tf, mut border)) = card_q.single_mut() {
        tf.scale = Vec2::new(zoom * coin_flip_x, zoom);
        *border = BorderColor::all(accent_color);
    }

    // 3. Update live 64x64 circular countdown ring image in-place!
    if let Some(mut img) = res.images.get_mut(&res.ui_assets.countdown_ring) {
        update_countdown_ring_image(&mut img, frac, accent_rgba);
    }
    if let Ok(mut text) = count_q.single_mut() {
        **text = format!("{secs_ceil}");
    }

    // 4. Populate Weapon/Boss showcase details + Current/Upcoming Enemies & Stage Boss intel!
    let wave = res.director.current_wave;
    let total = res.director.total_waves;
    let boss_name = res.director.boss_kind.display_name();
    let wave_enemies = if res.director.boss_spawned {
        if is_de {
            format!("AKTIV: {boss_name} + Drone & DRM-Lock Eskorte")
        } else {
            format!("ACTIVE: {boss_name} + Drone & DRM-Lock Escorts")
        }
    } else if wave >= 4 {
        if is_de {
            format!(
                "Welle {wave}/{total}: Kernel Ogre, Root2Shell, Mainframe-Tank\nStage Boss: {boss_name}"
            )
        } else {
            format!(
                "Wave {wave}/{total}: Kernel Ogre, Root2Shell, Mainframe Tank\nStage Boss: {boss_name}"
            )
        }
    } else if is_de {
        format!(
            "Welle {wave}/{total}: Cyber-Wasp, DRM-Lock, Kernel Ogre\nKommender Boss: {boss_name}"
        )
    } else {
        format!(
            "Wave {wave}/{total}: Cyber-Wasp, DRM-Lock, Kernel Ogre\nUpcoming Boss: {boss_name}"
        )
    };

    match res.showcase.kind {
        Some(ShowcaseKind::Weapon(weapon)) => {
            if let Ok(mut b) = badge_q.single_mut() {
                **b = if is_de {
                    format!("NEUE WAFFE  ·  TIER {}/5", weapon.tier())
                } else {
                    format!("NEW WEAPON  ·  TIER {}/5", weapon.tier())
                };
            }
            if let Ok((mut t, mut col)) = title_q.single_mut() {
                **t = weapon.hud_label().to_string();
                col.0 = accent_color;
            }
            if let Ok(mut d) = desc_q.single_mut() {
                **d = weapon.short_desc(is_de).to_string();
            }
            if let Ok(mut i) = intel_q.single_mut() {
                **i = wave_enemies;
            }
        }
        Some(ShowcaseKind::Boss(boss_kind)) => {
            if let Ok(mut b) = badge_q.single_mut() {
                **b = if is_de {
                    "WARNUNG: FINALER STAGE BOSS!".to_string()
                } else {
                    "WARNING: FINAL STAGE BOSS!".to_string()
                };
            }
            if let Ok((mut t, mut col)) = title_q.single_mut() {
                **t = boss_kind.display_name().to_string();
                col.0 = accent_color;
            }
            if let Ok(mut d) = desc_q.single_mut() {
                **d = if is_de {
                    format!(
                        "Aktive Waffe: {} · Besiege den Boss zum Stage-Sieg!",
                        res.garrison.weapon.hud_label()
                    )
                } else {
                    format!(
                        "Equipped Weapon: {} · Defeat the Boss to clear the stage!",
                        res.garrison.weapon.hud_label()
                    )
                };
            }
            if let Ok(mut i) = intel_q.single_mut() {
                **i = wave_enemies;
            }
        }
        None => {}
    }
}

/// Populates the Post-Stage Security Debrief / Linux Field Notes box on the Victory overlay,
/// including the earned 1-3 Star stage rating!
pub fn update_victory_debrief(
    state: Res<State<MatchState>>,
    stats: Res<MatchStats>,
    active_lang: Res<ActiveLanguage>,
    mut box_q: Query<&mut Node, With<VictoryDebriefBox>>,
    mut text_q: Query<&mut Text, With<VictoryDebriefText>>,
) {
    let show = *state.get() == MatchState::Victory;
    if let Ok(mut node) = box_q.single_mut() {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if show && let Ok(mut text) = text_q.single_mut() {
        let stars = stats.stars_earned.clamp(1, 3);
        let filled = "*".repeat(stars as usize);
        let empty = "-".repeat((3 - stars) as usize);
        let teamup_dmg = stats.teamup_damage_dealt.round() as u32;
        let teamup_line = format!(
            "TEAM-UP STATS: {teamup_dmg} DMG · {} KILLS ({}x)\n\n",
            stats.teamup_kills, stats.teamup_activations
        );
        let star_line = if active_lang.is_de() {
            format!("BEWERTUNG: [{filled}{empty}] ({stars}/3 STERNE)\n")
        } else {
            format!("STAGE RATING: [{filled}{empty}] ({stars}/3 STARS)\n")
        };
        **text = format!(
            "{star_line}{teamup_line}{}",
            tr_stage_debrief(active_lang.lang, stats.level_index.max(1))
        );
    }
}

/// Shows crisp, friendly single-line interactive instructions during the Stage 0 playable Warm-Up!
pub fn update_tutorial_banner(
    state: Res<State<MatchState>>,
    tutorial: Res<TutorialState>,
    active_lang: Res<ActiveLanguage>,
    mut box_q: Query<&mut Node, With<TutorialBannerBox>>,
    mut text_q: Query<&mut Text, With<TutorialBannerText>>,
) {
    let show = *state.get() == MatchState::Playing && tutorial.active;
    if let Ok(mut node) = box_q.single_mut() {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let is_de = active_lang.is_de();
    if let Ok(mut t) = text_q.single_mut() {
        **t = match (tutorial.step, is_de) {
            (0, true) => "SCHRITT 1/4: Ziehe links/rechts (oder A/D), um Tux zu steuern!",
            (0, false) => "STEP 1/4: Drag left/right (or press A/D) to steer Tux!",
            (1, true) => "SCHRITT 2/4: Laufe durch das blaue +3 Gate für mehr Tux-Helfer!",
            (1, false) => "STEP 2/4: Pass through the blue +3 Gate to grow your squad!",
            (2, true) => "SCHRITT 3/4: Schieße/berühre die blaue Waffen-Kiste (3-Fach Laser)!",
            (2, false) => "STEP 3/4: Shoot or grab the blue 3-Way Laser Weapon Crate!",
            (3, true) => "SCHRITT 4/4: Zerstöre die orangene Wand — sie sprengt die Bots dahinter!",
            (3, false) => "STEP 4/4: Blast the orange Shield Wall to clear the bots behind it!",
            (_, true) => "BEREIT! Starte Stage 01...",
            (_, false) => "MISSION READY! Launching Stage 01...",
        }
        .to_string();
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct BuildWheelRes<'w> {
    time: Res<'w, Time>,
    active_lang: Res<'w, ActiveLanguage>,
    intro_open: Res<'w, IntroModalOpen>,
    wheel: ResMut<'w, DistroWheelModal>,
    upgrades: ResMut<'w, RepositoryUpgrades>,
    profile: ResMut<'w, SaveProfile>,
}

/// Manages the First-Run Mission Briefing modal, the Editor Path selector (`Nano`/`Vim`/`Emacs`),
/// and the smoothly spinning 6-slice Distro Chooser Wheel!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_intro_and_distro_wheel(
    mut res: BuildWheelRes,
    mut intro_overlay_q: Query<&mut Node, (With<IntroOverlay>, Without<DistroWheelOverlay>)>,
    mut intro_body_q: Query<
        &mut Text,
        (
            With<IntroBodyText>,
            Without<TitleBuildText>,
            Without<EditorPathBonusText>,
            Without<DistroWheelResultText>,
        ),
    >,
    mut wheel_overlay_q: Query<&mut Node, (With<DistroWheelOverlay>, Without<IntroOverlay>)>,
    mut wheel_graphic_q: Query<&mut UiTransform, With<DistroWheelGraphic>>,
    mut path_btns_q: Query<(&EditorPathBtn, &mut BackgroundColor)>,
    mut title_build_q: Query<
        &mut Text,
        (
            With<TitleBuildText>,
            Without<IntroBodyText>,
            Without<EditorPathBonusText>,
            Without<DistroWheelResultText>,
        ),
    >,
    mut path_bonus_q: Query<
        &mut Text,
        (
            With<EditorPathBonusText>,
            Without<IntroBodyText>,
            Without<TitleBuildText>,
            Without<DistroWheelResultText>,
        ),
    >,
    mut wheel_result_q: Query<
        &mut Text,
        (
            With<DistroWheelResultText>,
            Without<IntroBodyText>,
            Without<TitleBuildText>,
            Without<EditorPathBonusText>,
        ),
    >,
) {
    let is_de = res.active_lang.is_de();

    // Sync compact active build summary on the Title screen.
    if let Ok(mut t) = title_build_q.single_mut() {
        **t = format!(
            "{}  ·  {}  ·  {}",
            res.upgrades.difficulty.display_name(is_de),
            res.upgrades.editor_path.display_name(),
            res.upgrades.active_distro.display_name(),
        );
    }

    // 1. First-Run / How-To-Play Mission Briefing modal.
    if let Ok(mut node) = intro_overlay_q.single_mut() {
        node.display = if res.intro_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if res.intro_open.0
        && let Ok(mut body) = intro_body_q.single_mut()
    {
        **body = if is_de {
            "WARUM WIR KÄMPFEN:\n\
             Proprietäre Bloatware, DRM-Locks und echte Sicherheitslücken (CVEs wie Fork Bomb, XZ Backdoor, Root2Shell & Heartbleed) greifen den Open-Source Kernel an! Führe dein Tux-Squad an und verteidige den Quellcode.\n\n\
             STEUERUNG & TAKTIK:\n\
             • Ziehen (Touch/Maus) oder A / D / Pfeiltasten zum Steuern — dein Squad feuert automatisch.\n\
             • Blaue Gates (+N, x2) vergrößern dein Tux-Squad; rote Gates & rote Cursed-Crates meiden!\n\
             • Blaue GET:-Waffenkisten abschießen/berühren für stärkere Waffen (grep, gcc -O3, systemd, rm -rf).\n\
             • Solide iptables-Wände mit HP-Balken sprengen: löst Firewall Breach AoE + +1 Tux aus!\n\
             • Nutze PATH & DISTRO für deinen Editor-Pfad (Nano/Vim/Emacs) und das Distro-Rad!"
        } else {
            "WHY WE FIGHT:\n\
             Proprietary Bloatware, DRM Locks, and real-world security vulnerabilities (CVEs like Fork Bomb, XZ Backdoor, Root2Shell & Heartbleed) are storming the Open-Source Kernel! Lead your Tux squad to patch and defend the codebase.\n\n\
             CONTROLS & TACTICS:\n\
             • Drag (Touch/Mouse) or press A / D / Arrows to steer — your Tux squad auto-fires.\n\
             • Pass through blue Gates (+N, x2) to grow your squad; avoid red Gates & red Cursed Crates!\n\
             • Shoot or touch glowing blue GET: Weapon Crates to upgrade (grep, gcc -O3, systemd, rm -rf).\n\
             • Destroy solid iptables walls (with HP bars) to trigger a Firewall Breach blast + +1 Tux!\n\
             • Open PATH & DISTRO to pick your Editor Path (Nano/Vim/Emacs) and spin the Distro Wheel!"
        }
        .to_string();
    }

    // 2. Editor Path & Spinning 6-Slice Distro Wheel modal.
    if let Ok(mut node) = wheel_overlay_q.single_mut() {
        node.display = if res.wheel.open {
            Display::Flex
        } else {
            Display::None
        };
    }

    // Smooth cubic ease-out wheel spin physics (always ticks if spinning).
    if res.wheel.spinning {
        res.wheel.spin_elapsed += res.time.delta_secs();
        let t = (res.wheel.spin_elapsed / res.wheel.spin_duration.max(0.1)).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        res.wheel.angle =
            res.wheel.start_angle + (res.wheel.target_angle - res.wheel.start_angle) * eased;
        if t >= 1.0 {
            res.wheel.spinning = false;
            res.wheel.angle = res.wheel.target_angle;
            if let Some(landed) = res.wheel.pending_distro.take() {
                res.upgrades.active_distro = landed;
                res.profile.upgrades.active_distro = landed;
                save_profile(&res.profile);
            }
        }
    }

    if !res.wheel.open {
        return;
    }

    if let Ok(mut tf) = wheel_graphic_q.single_mut() {
        tf.rotation = Rot2::radians(res.wheel.angle);
    }

    let active_path = res.upgrades.editor_path;
    for (btn, mut bg) in &mut path_btns_q {
        bg.0 = if btn.0 == active_path {
            Color::srgb(0.16, 0.62, 0.92)
        } else {
            Color::srgb(0.14, 0.20, 0.34)
        };
    }

    if let Ok(mut t) = path_bonus_q.single_mut() {
        **t = format!(
            "{}: {}",
            active_path.display_name(),
            active_path.bonus_desc(is_de)
        );
    }

    if let Ok(mut t) = wheel_result_q.single_mut() {
        if res.wheel.spinning {
            **t = if is_de {
                "Distro-Rad dreht...".to_string()
            } else {
                "Spinning Distro Wheel...".to_string()
            };
        } else {
            let d = res.upgrades.active_distro;
            **t = format!("{}: {}", d.display_name(), d.bonus_desc(is_de));
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct StageStarLabel(pub usize);

/// Keeps every 5-Biome World Map stage button updated with its persistent 3-Star medal rating!
pub fn sync_world_map_stars(profile: Res<SaveProfile>, mut q: Query<(&StageStarLabel, &mut Text)>) {
    if !profile.is_changed() {
        return;
    }
    let tags = ["VALLEY", "CLOUD", "FOUNDRY", "ABYSS", "CITADEL"];
    for (slot, mut text) in &mut q {
        let stars = profile.stars_for_stage(slot.0).min(3) as usize;
        let filled = "*".repeat(stars);
        let empty = "-".repeat(3 - stars);
        let tag = tags.get(slot.0 / 2).copied().unwrap_or("STAGE");
        **text = format!("S{:02} {tag}\n[{filled}{empty}]", slot.0 + 1);
    }
}

/// Populates the 10 collectible Security Field Guide (Codex) visual cards with plain-language
/// Linux/CVE stories unlocked as the player clears Stages 1-10!
#[allow(clippy::type_complexity)]
pub fn sync_codex_panel(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    mut card_q: Query<(&CodexCard, &mut BackgroundColor, &mut BorderColor)>,
    mut text_q: Query<(&CodexCardBodyText, &mut Text, &mut TextColor)>,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Codex {
        return;
    }
    let unlocked = profile.highest_unlocked_stage.min(10);
    let is_de = active_lang.is_de();
    for (card, mut bg, mut border) in &mut card_q {
        let stage = card.0 + 1;
        let is_open = stage <= unlocked || stage == 1;
        if is_open {
            bg.0 = Color::srgb(0.10, 0.17, 0.28);
            *border = BorderColor::all(Color::srgb(0.32, 0.80, 1.0));
        } else {
            bg.0 = Color::srgb(0.07, 0.10, 0.16);
            *border = BorderColor::all(Color::srgba(0.28, 0.34, 0.46, 0.55));
        }
    }
    for (body, mut text, mut color) in &mut text_q {
        let stage = body.0 + 1;
        let is_open = stage <= unlocked || stage == 1;
        if is_open {
            let note = tr_stage_debrief(active_lang.lang, stage);
            let first_line = note.lines().next().unwrap_or(note);
            let second_line = note.lines().nth(1).unwrap_or("");
            **text = format!("STAGE {stage:02}\n{first_line}\n{second_line}");
            color.0 = Color::srgb(0.92, 0.96, 1.0);
        } else {
            **text = if is_de {
                format!("STAGE {stage:02}\n[GESPERRT] Schließe Stage {stage:02} ab.")
            } else {
                format!("STAGE {stage:02}\n[LOCKED] Clear Stage {stage:02} to unlock.")
            };
            color.0 = Color::srgb(0.54, 0.62, 0.74);
        }
    }
}

/// Keeps the 4 visual Upgrade Cards (level progress bars, stat text, cost pills) and the 11 visual
/// Settings Tiles (live value pills) updated in real time!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_visual_upgrades_and_settings(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    upgrades: Res<RepositoryUpgrades>,
    settings: Res<AppSettings>,
    season: Res<ActiveSeason>,
    active_lang: Res<ActiveLanguage>,
    mut upg_card_q: Query<(&UpgradeCard, &mut BackgroundColor)>,
    mut upg_bar_q: Query<(&UpgradeBarFill, &mut Node)>,
    mut upg_meta_q: Query<
        (&UpgradeCardMetaText, &mut Text),
        (Without<UpgradeCostText>, Without<SettingValueText>),
    >,
    mut upg_cost_q: Query<
        (&UpgradeCostText, &mut Text),
        (Without<UpgradeCardMetaText>, Without<SettingValueText>),
    >,
    mut set_val_q: Query<
        (&SettingValueText, &mut Text),
        (Without<UpgradeCardMetaText>, Without<UpgradeCostText>),
    >,
) {
    if !repo_open.0 {
        return;
    }
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();

    if active_tab.0 == RepoTab::Upgrades {
        let stats_for = |slot: u8| -> (u8, u8, u32, String) {
            match slot {
                0 => {
                    let lv = upgrades.fire_rate_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let pct = u32::from(lv) * 10;
                    let desc = if is_de {
                        format!("Lv. {lv}/10  ·  +{pct}% Feuerrate")
                    } else {
                        format!("Lv. {lv}/10  ·  +{pct}% Fire Rate")
                    };
                    (lv, 10, cost, desc)
                }
                1 => {
                    let lv = upgrades.unit_hp_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let pct = u32::from(lv) * 15;
                    let desc = if is_de {
                        format!("Lv. {lv}/10  ·  +{pct}% Tux-HP")
                    } else {
                        format!("Lv. {lv}/10  ·  +{pct}% Squad HP")
                    };
                    (lv, 10, cost, desc)
                }
                2 => {
                    let lv = upgrades.powerup_duration_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let secs = u32::from(lv) * 2;
                    let desc = if is_de {
                        format!("Lv. {lv}/10  ·  +{secs}s Power-Up Dauer")
                    } else {
                        format!("Lv. {lv}/10  ·  +{secs}s Power-Up Duration")
                    };
                    (lv, 10, cost, desc)
                }
                _ => {
                    let lv = upgrades.garrison_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let start = upgrades.starting_defenders();
                    let desc = if is_de {
                        format!("Lv. {lv}/5  ·  Start mit {start} Tux")
                    } else {
                        format!("Lv. {lv}/5  ·  Start with {start} Tux")
                    };
                    (lv, 5, cost, desc)
                }
            }
        };

        for (card, mut bg) in &mut upg_card_q {
            let (lv, max_lv, cost, _) = stats_for(card.0);
            bg.0 = if lv >= max_lv {
                Color::srgb(0.08, 0.24, 0.16)
            } else if profile.total_commits >= cost {
                Color::srgb(0.11, 0.19, 0.32)
            } else {
                Color::srgb(0.07, 0.10, 0.17)
            };
        }
        for (bar, mut node) in &mut upg_bar_q {
            let (lv, max_lv, _, _) = stats_for(bar.0);
            let pct = ((lv as f32 / max_lv as f32) * 100.0).clamp(4.0, 100.0);
            node.width = Val::Percent(pct);
        }
        for (meta, mut text) in &mut upg_meta_q {
            let (_, _, _, desc) = stats_for(meta.0);
            **text = desc;
        }
        for (cost_lbl, mut text) in &mut upg_cost_q {
            let (lv, max_lv, cost, _) = stats_for(cost_lbl.0);
            **text = if lv >= max_lv {
                "MAX".to_string()
            } else {
                format!("{cost}c")
            };
        }
    }

    if active_tab.0 == RepoTab::Settings {
        let on_off = |v: bool| {
            if v {
                if is_de { "AN" } else { "ON" }
            } else if is_de {
                "AUS"
            } else {
                "OFF"
            }
        };
        for (slot, mut text) in &mut set_val_q {
            **text = match slot.0 {
                0 => lang.code().to_string(),
                1 => upgrades.difficulty.display_name(is_de).to_string(),
                2 => format!(
                    "{} ({})",
                    tr_season_pref(lang, settings.season_preference),
                    tr_season_short(lang, season.season)
                ),
                3 => format!("{:?}", settings.quality),
                4 => format!("{:?}", settings.frame_rate_mode),
                5 => on_off(settings.show_fps).to_string(),
                6 => settings.terminology.display_name(is_de).to_string(),
                7 => format!("{}%", (settings.screen_shake * 100.0).round() as u32),
                8 => on_off(settings.master_volume > 0.01).to_string(),
                9 => on_off(settings.music_enabled).to_string(),
                _ => on_off(settings.haptics_enabled).to_string(),
            };
        }
    }
}

/// Keeps the Heroes Roster cards, active Team-Up Synergy Banner, 3D Tux Hat selector cards, and
/// Tux Scarf swatches visually synchronized!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_visual_heroes_and_cosmetics(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    loadout: Res<HeroLoadout>,
    active_lang: Res<ActiveLanguage>,
    mut synergy_q: Query<
        &mut Text,
        (
            With<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hero_card_q: Query<
        (&HeroRosterCard, &mut BackgroundColor),
        (Without<HatCard>, Without<ScarfCard>),
    >,
    mut hero_badge_q: Query<
        (&HeroRosterBadgeText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hat_card_q: Query<
        (&HatCard, &mut BackgroundColor),
        (Without<HeroRosterCard>, Without<ScarfCard>),
    >,
    mut hat_text_q: Query<
        (&HatCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut scarf_card_q: Query<
        (&ScarfCard, &mut BackgroundColor),
        (Without<HeroRosterCard>, Without<HatCard>),
    >,
    mut scarf_text_q: Query<
        (&ScarfCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardStatusText>,
        ),
    >,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Heroes {
        return;
    }
    let is_de = active_lang.is_de();
    let stars = profile.total_stars();

    if let Ok(mut text) = synergy_q.single_mut() {
        let partner = loadout.partner.map(HeroId::display_name).unwrap_or("Solo");
        let combo = TeamUpKind::for_pair(loadout.primary, loadout.partner)
            .map(TeamUpKind::display_name)
            .unwrap_or("Solo");
        **text = format!(
            "TEAM-UP: {} + {}  ->  {}",
            loadout.primary.display_name(),
            partner,
            combo
        );
    }

    for (card, mut bg) in &mut hero_card_q {
        let hero = card.0;
        bg.0 = if loadout.primary == hero {
            Color::srgb(0.14, 0.34, 0.52)
        } else if loadout.partner == Some(hero) {
            Color::srgb(0.34, 0.20, 0.10)
        } else if loadout.unlocked_heroes.contains(&hero) {
            Color::srgb(0.10, 0.18, 0.28)
        } else {
            Color::srgb(0.07, 0.09, 0.15)
        };
    }
    for (badge, mut text, mut color) in &mut hero_badge_q {
        let hero = badge.0;
        if loadout.primary == hero {
            **text = if is_de {
                "[AKTIV - HELD]".to_string()
            } else {
                "[ACTIVE HERO]".to_string()
            };
            color.0 = Color::srgb(0.45, 0.96, 1.0);
        } else if loadout.partner == Some(hero) {
            **text = "[TEAM-UP PARTNER]".to_string();
            color.0 = Color::srgb(1.0, 0.78, 0.32);
        } else if loadout.unlocked_heroes.contains(&hero) {
            **text = if is_de {
                "Tippen zum Wählen".to_string()
            } else {
                "Tap to Equip".to_string()
            };
            color.0 = Color::srgb(0.56, 0.96, 0.68);
        } else {
            let cost = hero.unlock_cost();
            **text = if is_de {
                format!("Freischalten: {cost}c")
            } else {
                format!("Unlock: {cost}c")
            };
            color.0 = if profile.total_commits >= cost {
                Color::srgb(1.0, 0.88, 0.34)
            } else {
                Color::srgb(0.58, 0.64, 0.76)
            };
        }
    }

    for (card, mut bg) in &mut hat_card_q {
        let hat = card.0;
        let unlocked = hat.is_unlocked(&profile);
        bg.0 = if profile.active_hat == hat {
            Color::srgb(0.24, 0.34, 0.14)
        } else if unlocked {
            Color::srgb(0.10, 0.16, 0.26)
        } else {
            Color::srgb(0.06, 0.09, 0.14)
        };
    }
    for (lbl, mut text, mut color) in &mut hat_text_q {
        let hat = lbl.0;
        let name = hat.display_name(is_de);
        if profile.active_hat == hat {
            **text = format!("{name}\n[EQUIPPED]");
            color.0 = Color::srgb(0.60, 1.0, 0.52);
        } else if hat.is_unlocked(&profile) {
            **text = if is_de {
                format!("{name}\nTippen zum Tragen")
            } else {
                format!("{name}\nTap to Wear")
            };
            color.0 = Color::WHITE;
        } else {
            let req = match hat {
                TuxHatStyle::None => "".to_string(),
                TuxHatStyle::Sunglasses => {
                    format!("{}/15 Kills", profile.lifetime_enemies_defeated)
                }
                TuxHatStyle::WizardHat => format!("{stars}/1 Star"),
                TuxHatStyle::VikingHelmet => {
                    format!("{}/50 Kills", profile.lifetime_enemies_defeated)
                }
                TuxHatStyle::Jetpack => format!("{stars}/3 Stars"),
                TuxHatStyle::Crown => format!("{stars}/6 Stars"),
            };
            **text = format!("{name}\n[{req}]");
            color.0 = Color::srgb(0.58, 0.64, 0.76);
        }
    }

    for (card, mut bg) in &mut scarf_card_q {
        let scarf = card.0;
        bg.0 = if profile.active_scarf == scarf {
            Color::srgb(0.16, 0.30, 0.44)
        } else if stars >= scarf.required_stars() {
            Color::srgb(0.10, 0.15, 0.24)
        } else {
            Color::srgb(0.06, 0.08, 0.13)
        };
    }
    for (lbl, mut text, mut color) in &mut scarf_text_q {
        let scarf = lbl.0;
        let req = scarf.required_stars();
        if profile.active_scarf == scarf {
            **text = format!("{} [ON]", scarf.display_name());
            color.0 = Color::srgb(0.58, 1.0, 0.72);
        } else if stars >= req {
            **text = scarf.display_name().to_string();
            color.0 = Color::WHITE;
        } else {
            **text = format!("{} ({req}*)", scarf.display_name());
            color.0 = Color::srgb(0.58, 0.64, 0.76);
        }
    }
}

/// Keeps the Visual Achievements Trophy Hall banner, overall golden progress bar, and all 21
/// visual Trophy Cards (glowing gold/emerald when unlocked, graphical progress bars when active)
/// live-synced!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_visual_achievements_hall(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    mut summary_q: Query<
        &mut Text,
        (
            With<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardDescText>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut overall_bar_q: Query<
        &mut Node,
        (With<TrophyOverallBarFill>, Without<AchievementCardBarFill>),
    >,
    mut card_q: Query<(&AchievementCard, &mut BackgroundColor, &mut BorderColor)>,
    mut badge_q: Query<
        (&AchievementCardBadge, &mut Text, &mut TextColor),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardDescText>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut desc_q: Query<
        (&AchievementCardDescText, &mut Text),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut bar_q: Query<
        (&AchievementCardBarFill, &mut Node, &mut BackgroundColor),
        (Without<TrophyOverallBarFill>, Without<AchievementCard>),
    >,
    mut prog_q: Query<
        (&AchievementCardProgText, &mut Text),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardDescText>,
        ),
    >,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Trophies {
        return;
    }
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();
    let unlocked = profile.achievements.unlocked_count();
    let total = AchievementProgress::total_count().max(1);

    if let Ok(mut text) = summary_q.single_mut() {
        **text = if is_de {
            format!("TROPHÄEN-HALLE: {unlocked} / {total} FREIGESCHALTET")
        } else {
            format!("TROPHY HALL: {unlocked} / {total} UNLOCKED")
        };
    }
    if let Ok(mut bar) = overall_bar_q.single_mut() {
        let pct = ((unlocked as f32 / total as f32) * 100.0).clamp(3.0, 100.0);
        bar.width = Val::Percent(pct);
    }

    for (card, mut bg, mut border) in &mut card_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(card.0) {
            let done = profile.achievements.is_unlocked(def.id);
            if done {
                bg.0 = Color::srgb(0.14, 0.24, 0.14);
                *border = BorderColor::all(Color::srgb(1.0, 0.84, 0.28));
            } else {
                bg.0 = Color::srgb(0.09, 0.13, 0.22);
                *border = BorderColor::all(Color::srgba(0.30, 0.44, 0.66, 0.58));
            }
        }
    }

    for (badge, mut text, mut color) in &mut badge_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(badge.0) {
            let done = profile.achievements.is_unlocked(def.id);
            if done {
                **text = if is_de {
                    "FERTIG!".to_string()
                } else {
                    "UNLOCKED!".to_string()
                };
                color.0 = Color::srgb(0.45, 1.0, 0.58);
            } else {
                **text = format!("+{}c", def.reward_commits);
                color.0 = Color::srgb(1.0, 0.86, 0.30);
            }
        }
    }

    for (desc, mut text) in &mut desc_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(desc.0) {
            **text = tr_achievement_desc(lang, def.id).to_string();
        }
    }

    for (bar, mut node, mut bg) in &mut bar_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(bar.0) {
            let done = profile.achievements.is_unlocked(def.id);
            let count = profile.achievements.count(def.id).min(def.target);
            let pct = if done {
                100.0
            } else {
                ((count as f32 / def.target.max(1) as f32) * 100.0).clamp(0.0, 100.0)
            };
            node.width = Val::Percent(pct);
            bg.0 = if done {
                Color::srgb(0.32, 0.96, 0.54)
            } else {
                Color::srgb(0.28, 0.82, 1.0)
            };
        }
    }

    for (prog, mut text) in &mut prog_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(prog.0) {
            let done = profile.achievements.is_unlocked(def.id);
            let count = if done {
                def.target
            } else {
                profile.achievements.count(def.id).min(def.target)
            };
            **text = format!("{count}/{}", def.target);
        }
    }
}

/// Syncs the between-wave 3-card Perk Draft modal (clickable + keys 1/2/3), updates the Title
/// screen's live Next-Unlock Reward Goal pill, and auto-unlocks/equips 3D Tux Hats on milestones!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_perk_draft_and_fun_ui(
    keys: Res<ButtonInput<KeyCode>>,
    active_lang: Res<ActiveLanguage>,
    stats: Res<MatchStats>,
    mut profile: ResMut<SaveProfile>,
    mut draft: ResMut<tuxfighter_sim::components::WavePerkDraft>,
    mut perks: ResMut<tuxfighter_sim::components::RunPerks>,
    mut garrison: ResMut<DefenseGarrison>,
    mut toasts: ResMut<AchievementToastQueue>,
    mut feedback: MessageWriter<SimFeedback>,
    mut last_match_kills: Local<u32>,
    mut overlay_q: Query<&mut Node, With<PerkDraftOverlay>>,
    mut header_q: Query<
        &mut Text,
        (
            With<PerkDraftHeaderText>,
            Without<TitleNextGoalText>,
            Without<PerkCardTitleText>,
            Without<PerkCardDescText>,
        ),
    >,
    mut goal_q: Query<
        &mut Text,
        (
            With<TitleNextGoalText>,
            Without<PerkDraftHeaderText>,
            Without<PerkCardTitleText>,
            Without<PerkCardDescText>,
        ),
    >,
    mut card_bg_q: Query<(&PerkCardSlot, &mut BackgroundColor)>,
    mut card_title_q: Query<
        (&PerkCardTitleText, &mut Text),
        (
            Without<PerkDraftHeaderText>,
            Without<TitleNextGoalText>,
            Without<PerkCardDescText>,
        ),
    >,
    mut card_desc_q: Query<
        (&PerkCardDescText, &mut Text),
        (
            Without<PerkDraftHeaderText>,
            Without<TitleNextGoalText>,
            Without<PerkCardTitleText>,
        ),
    >,
) {
    let is_de = active_lang.is_de();

    // 1. Track live enemy defeats into persistent lifetime_enemies_defeated & auto-unlock Tux Hats!
    if stats.enemies_defeated < *last_match_kills {
        *last_match_kills = stats.enemies_defeated;
    } else if stats.enemies_defeated > *last_match_kills {
        let delta = stats.enemies_defeated - *last_match_kills;
        *last_match_kills = stats.enemies_defeated;
        profile.lifetime_enemies_defeated = profile.lifetime_enemies_defeated.saturating_add(delta);
        let newly = profile.sync_hat_unlocks();
        if !newly.is_empty() {
            save_profile(&profile);
            for hat in newly {
                let title = if is_de {
                    format!("NEUER TUX-HUT: {}!", hat.display_name(true))
                } else {
                    format!("NEW TUX HAT: {}!", hat.display_name(false))
                };
                toasts.pending.push_back((title, 0));
                toasts.chime_requested = true;
            }
        }
    }

    // 2. Sync the motivating Next-Unlock Goal pill on the Title screen!
    if let Ok(mut goal_text) = goal_q.single_mut() {
        **goal_text = profile.next_unlock_goal(is_de);
    }

    // 3. Sync & handle the between-wave 3-card Perk Draft modal!
    if let Ok(mut node) = overlay_q.single_mut() {
        node.display = if draft.active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !draft.active {
        return;
    }

    // Keyboard shortcuts 1 / 2 / 3 for instant desktop/Steam Deck selection!
    let key_pick = if keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else {
        None
    };
    if let Some(slot) = key_pick {
        let kind = draft.choices[slot];
        perks.picked.push(kind);
        if kind == tuxfighter_sim::components::RunPerkKind::GiantTuxSquad {
            garrison.active_count = (garrison.active_count + 2).min(garrison.max_slots);
        }
        feedback.write(SimFeedback::PerkPicked { kind });
        draft.close();
        return;
    }

    if let Ok(mut hdr) = header_q.single_mut() {
        **hdr = if is_de {
            format!(
                "WELLE {} GESCHAFFT! WÄHLE EIN SUPER-PERK! (1 / 2 / 3)",
                draft.wave_completed
            )
        } else {
            format!(
                "WAVE {} CLEARED! PICK A SUPER PERK! (1 / 2 / 3)",
                draft.wave_completed
            )
        };
    }

    for (slot, mut bg) in &mut card_bg_q {
        let (r, g, b) = draft.choices[slot.0].card_rgb();
        bg.0 = Color::srgb(r, g, b);
    }
    for (slot, mut title) in &mut card_title_q {
        let kind = draft.choices[slot.0];
        let stacks = perks.count(kind);
        **title = if stacks > 0 {
            format!("[{}] {} (Lv.{})", slot.0 + 1, kind.title(is_de), stacks + 1)
        } else {
            format!("[{}] {}", slot.0 + 1, kind.title(is_de))
        };
    }
    for (slot, mut desc) in &mut card_desc_q {
        **desc = draft.choices[slot.0].desc(is_de).to_string();
    }
}

fn spawn_enemy_showroom_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            ShowroomOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(14.0)),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            // Top floating Showroom Header Bar (transparent center below keeps 3D pedestal clear!)
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(760.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.8)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.98, 0.42, 0.56, 0.78)),
                BackgroundColor(Color::srgba(0.06, 0.09, 0.17, 0.90)),
            ))
            .with_children(|top| {
                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(9.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        ImageNode::new(ui_assets.icon_fortress.clone()),
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                    ));
                    left.spawn((
                        Text::new("3D ENEMY SHOWROOM"),
                        TextFont {
                            font_size: FontSize::Px(16.5),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.86, 0.92)),
                    ));
                    left.spawn((
                        ShowroomCountText,
                        Text::new("0 / 11"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.45, 0.94, 1.0)),
                    ));
                });

                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.16, 0.36, 0.58)),
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                                showroom.auto_spin = !showroom.auto_spin;
                            },
                        )
                        .with_children(|b| {
                            b.spawn((
                                Text::new("AUTO SPIN"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });

                    right
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.62, 0.18, 0.28)),
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                                showroom.open = false;
                            },
                        )
                        .with_children(|b| {
                            b.spawn((
                                LocalizedLabel(UiKey::CloseBtn),
                                Text::new("CLOSE"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
            });

            // Bottom Inspector Card (Enemy Selector Chips + Stats + Description & Tactical Tip)
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(760.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(9.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(16.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.38, 0.84, 1.0, 0.70)),
                BackgroundColor(Color::srgba(0.05, 0.09, 0.17, 0.92)),
            ))
            .with_children(|card| {
                // Row 1: Name + Threat Role Badge + Prev / Spin / Next buttons
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|title_grp| {
                        title_grp.spawn((
                            ShowroomNameText,
                            Text::new("Telemetry Spy-Drone"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        title_grp.spawn((
                            ShowroomRoleText,
                            Text::new("[FAST SCOUT]"),
                            TextFont {
                                font_size: FontSize::Px(12.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.82, 0.34)),
                        ));
                    });

                    hdr.spawn(Node {
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|nav| {
                        for (label, delta_yaw, delta_idx) in [
                            ("< PREV", 0.0_f32, -1_isize),
                            ("TURN <", -0.65_f32, 0_isize),
                            ("TURN >", 0.65_f32, 0_isize),
                            ("NEXT >", 0.0_f32, 1_isize),
                        ] {
                            nav.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                                    border_radius: BorderRadius::all(Val::Px(7.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.14, 0.24, 0.40)),
                            ))
                            .observe(
                                move |_click: On<PointerClick>,
                                      mut showroom: ResMut<ShowroomModal>| {
                                    if delta_idx != 0 {
                                        let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                                        let next =
                                            (showroom.selected_index as isize + delta_idx)
                                                .rem_euclid(len)
                                                as usize;
                                        showroom.selected_index = next;
                                    } else {
                                        showroom.auto_spin = false;
                                        showroom.yaw += delta_yaw;
                                    }
                                },
                            )
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(label),
                                    TextFont {
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        }
                    });
                });

                // Row 2: 3 Visual Stat Bars (HP, POWER, SPEED)
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|stats_row| {
                    for (slot, label, col) in [
                        (0_u8, "HP", Color::srgb(0.28, 0.92, 0.54)),
                        (1_u8, "POWER", Color::srgb(0.98, 0.42, 0.34)),
                        (2_u8, "SPEED", Color::srgb(0.30, 0.84, 1.0)),
                    ] {
                        stats_row
                            .spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(160.0),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|item| {
                                item.spawn((
                                    Text::new(label),
                                    TextFont {
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.76, 0.86, 0.98)),
                                ));
                                item.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(8.0),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.08, 0.12, 0.22)),
                                ))
                                .with_children(|track| {
                                    track.spawn((
                                        ShowroomStatFill(slot),
                                        Node {
                                            width: Val::Percent(30.0),
                                            height: Val::Percent(100.0),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(col),
                                    ));
                                });
                            });
                    }
                });

                // Row 3: Description + Tactical Tip
                card.spawn((
                    ShowroomDescText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.92, 0.96, 1.0)),
                ));
                card.spawn((
                    ShowroomTipText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.54, 0.96, 0.74)),
                ));

                // Row 4: 11 Enemy Selector Chips
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|chips| {
                    for idx in 0..crate::save::SHOWROOM_ENEMIES.len() {
                        chips
                            .spawn((
                                ShowroomChip(idx),
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BorderColor::all(Color::srgba(0.36, 0.50, 0.72, 0.50)),
                                BackgroundColor(Color::srgb(0.10, 0.15, 0.25)),
                            ))
                            .observe(
                                move |_click: On<PointerClick>,
                                      mut showroom: ResMut<ShowroomModal>| {
                                    showroom.selected_index = idx;
                                },
                            )
                            .with_children(|c| {
                                c.spawn((
                                    ShowroomChipText(idx),
                                    Text::new(format!("#{:02}", idx + 1)),
                                    TextFont {
                                        font_size: FontSize::Px(11.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                    }
                });
            });
        });
}

/// Synchronizes the 3D Enemy Showroom overlay, selector chips, visual stat bars, and EN/DE
/// descriptions (showing locked `???` intel for enemies not yet fought in battle).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showroom_ui(
    keys: Res<ButtonInput<KeyCode>>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    mut showroom: ResMut<ShowroomModal>,
    mut overlay_q: Query<&mut Node, (With<ShowroomOverlay>, Without<ShowroomStatFill>)>,
    mut count_q: Query<
        &mut Text,
        (
            With<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut name_q: Query<
        &mut Text,
        (
            With<ShowroomNameText>,
            Without<ShowroomCountText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut role_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ShowroomRoleText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut desc_q: Query<
        &mut Text,
        (
            With<ShowroomDescText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomTipText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut tip_q: Query<
        &mut Text,
        (
            With<ShowroomTipText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut stat_bar_q: Query<(&ShowroomStatFill, &mut Node), Without<ShowroomOverlay>>,
    mut chip_q: Query<(&ShowroomChip, &mut BackgroundColor, &mut BorderColor)>,
    mut chip_text_q: Query<
        (&ShowroomChipText, &mut Text, &mut TextColor),
        (
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
        ),
    >,
) {
    if showroom.open && keys.just_pressed(KeyCode::Escape) {
        showroom.open = false;
    }

    if let Ok(mut node) = overlay_q.single_mut() {
        node.display = if showroom.open {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !showroom.open {
        return;
    }

    let is_de = active_lang.is_de();
    let total = crate::save::SHOWROOM_ENEMIES.len();
    let discovered = profile.discovered_enemy_count();
    let idx = showroom.selected_index.min(total.saturating_sub(1));
    let kind = crate::save::SHOWROOM_ENEMIES[idx];
    let unlocked = profile.has_encountered_enemy(kind);
    let info = crate::save::enemy_showroom_info(kind);

    if let Ok(mut t) = count_q.single_mut() {
        **t = if is_de {
            format!("{discovered} / {total} ENTDECKT")
        } else {
            format!("{discovered} / {total} DISCOVERED")
        };
    }

    if let Ok(mut t) = name_q.single_mut() {
        **t = if unlocked {
            info.name(is_de).to_string()
        } else if is_de {
            format!("??? (Gegner #{:02})", idx + 1)
        } else {
            format!("??? (Enemy #{:02})", idx + 1)
        };
    }

    if let Ok((mut t, mut col)) = role_q.single_mut() {
        if unlocked {
            **t = format!("[{}]", info.role(is_de));
            col.0 = info.accent;
        } else {
            **t = if is_de {
                "[NOCH NICHT BEKÄMPFT]".to_string()
            } else {
                "[NOT YET ENCOUNTERED]".to_string()
            };
            col.0 = Color::srgb(0.62, 0.68, 0.80);
        }
    }

    if let Ok(mut t) = desc_q.single_mut() {
        **t = if unlocked {
            info.desc(is_de).to_string()
        } else if is_de {
            "Begegne diesem Gegner im Kampf, um sein 3D-Modell, seine Werte und Tipps im Showroom freizuschalten!"
                .to_string()
        } else {
            "Fight this enemy in battle to unlock its 3D model, stats, and tactical intel in the Showroom!"
                .to_string()
        };
    }

    if let Ok(mut t) = tip_q.single_mut() {
        **t = if unlocked {
            if is_de {
                format!("TIPP: {}", info.tip(true))
            } else {
                format!("HOW TO BEAT: {}", info.tip(false))
            }
        } else {
            String::new()
        };
    }

    // Visual stat bars normalized from SwarmUnit::spawn_stats
    let stats = tuxfighter_sim::components::SwarmUnit::spawn_stats(
        tuxfighter_sim::components::Team::Enemy,
        kind,
        false,
        0.0,
    );
    let hp_pct = if unlocked {
        ((stats.max_hp.ln() / 1650.0_f32.ln()) * 100.0).clamp(14.0, 100.0)
    } else {
        6.0
    };
    let pow_pct = if unlocked {
        ((stats.dps / 70.0) * 100.0).clamp(16.0, 100.0)
    } else {
        6.0
    };
    let spd_pct = if unlocked {
        ((stats.speed / 6.2) * 100.0).clamp(16.0, 100.0)
    } else {
        6.0
    };
    for (bar, mut node) in &mut stat_bar_q {
        node.width = Val::Percent(match bar.0 {
            0 => hp_pct,
            1 => pow_pct,
            _ => spd_pct,
        });
    }

    for (chip, mut bg, mut border) in &mut chip_q {
        let c_kind = crate::save::SHOWROOM_ENEMIES[chip.0];
        let c_open = profile.has_encountered_enemy(c_kind);
        let c_info = crate::save::enemy_showroom_info(c_kind);
        if chip.0 == idx {
            bg.0 = Color::srgb(0.18, 0.36, 0.56);
            *border = BorderColor::all(Color::srgb(1.0, 0.88, 0.36));
        } else if c_open {
            bg.0 = Color::srgb(0.10, 0.16, 0.28);
            *border = BorderColor::all(c_info.accent);
        } else {
            bg.0 = Color::srgb(0.06, 0.08, 0.14);
            *border = BorderColor::all(Color::srgba(0.28, 0.34, 0.44, 0.48));
        }
    }

    for (chip, mut text, mut color) in &mut chip_text_q {
        let c_kind = crate::save::SHOWROOM_ENEMIES[chip.0];
        let c_open = profile.has_encountered_enemy(c_kind);
        if c_open {
            let short = crate::save::enemy_showroom_info(c_kind)
                .name(is_de)
                .split_whitespace()
                .next()
                .unwrap_or("Enemy");
            **text = format!("{:02} {short}", chip.0 + 1);
            color.0 = Color::WHITE;
        } else {
            **text = format!("{:02} ???", chip.0 + 1);
            color.0 = Color::srgb(0.50, 0.56, 0.68);
        }
    }
}
