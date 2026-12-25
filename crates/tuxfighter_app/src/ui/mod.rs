use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use tuxfighter_sim::components::{DistroKind, EditorPath, HeroId};

use crate::i18n::{ActiveLanguage, ResolvedLang, UiKey, tr};
use crate::save::{TuxHatStyle, TuxScarfStyle};

pub mod hud;
pub mod modals;
pub mod repository;
pub mod showroom;
pub mod tab_codex;
pub mod tab_heroes;
pub mod tab_settings;
pub mod tab_stages;
pub mod tab_trophies;
pub mod tab_upgrades;
pub mod title;

pub use hud::{
    spawn_hud, update_defender_badge, update_hud_status, update_tutorial_banner,
    update_ultimate_button, update_weapon_and_title_ui,
};
pub use modals::{
    BuildWheelRes, ShowcaseRes, update_intro_and_distro_wheel, update_overlay_and_toasts,
    update_perk_draft_and_fun_ui, update_showcase_popup, update_victory_debrief,
};
pub use repository::update_repository_drawer;
pub use showroom::update_showroom_ui;
pub use tab_codex::sync_codex_panel;
pub use tab_heroes::sync_visual_heroes_and_cosmetics;
pub use tab_settings::sync_visual_upgrades_and_settings;
pub use tab_stages::{StageStarLabel, sync_world_map_stars};
pub use tab_trophies::sync_visual_achievements_hall;

/// Embedded SIL-OFL LiberationSans-Bold font with full Latin/German umlaut & punctuation coverage
/// (replaces Bevy's ASCII-only FiraMono subset so zero square missing-glyph blocks ever appear).
const UI_FONT_BYTES: &[u8] = include_bytes!("../../../../assets/fonts/LiberationSans-Bold.ttf");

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

pub(crate) fn spawn_setting_tile<M>(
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

pub(crate) fn spawn_localized_btn<M>(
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
