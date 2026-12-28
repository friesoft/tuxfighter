use bevy::prelude::*;
use bevy::sprite::{BorderRect, TextureSlicer};
use bevy::text::{FontSize, FontSource};
use bevy::ui::VisualBox;
use bevy::ui::widget::NodeImageMode;
use tuxfighter_sim::components::{
    BossKind, DistroKind, EditorPath, HeroId, RunPerkKind, UnitKind, WeaponKind,
};
use tuxfighter_sim::endless::KernelModule;

use crate::i18n::{ActiveLanguage, ResolvedLang, UiKey, tr};
use crate::save::{TuxHatStyle, TuxScarfStyle};

pub mod hud;
pub mod modals;
pub mod repository;
pub mod showroom;
pub mod tab_heroes;
pub mod tab_scores;
pub mod tab_settings;
pub mod tab_stages;
pub mod tab_trophies;
pub mod tab_upgrades;
pub mod title;

pub use hud::{
    apply_predictive_back_visuals, apply_safe_area_insets, spawn_hud, update_defender_badge,
    update_fork_bomb_button, update_hud_status, update_rescue_button, update_shield_button,
    update_tutorial_banner, update_ultimate_button, update_weapon_and_title_ui,
};
pub use modals::{
    BuildWheelRes, ShowcaseRes, update_intro_and_distro_wheel, update_overlay_and_toasts,
    update_perk_draft_and_fun_ui, update_showcase_popup, update_victory_debrief,
};
pub use repository::{handle_menu_scrolling, update_repository_drawer};
pub use showroom::update_showroom_ui;
pub use tab_heroes::sync_visual_heroes_and_cosmetics;
pub use tab_scores::{handle_player_name_input, sync_visual_scores_tab};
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
    pub distro_wheel: Handle<Image>,
    // Painted 9-slice UI chrome
    pub chrome_title_logo: Handle<Image>,
    pub chrome_panel_dark: Handle<Image>,
    pub chrome_panel_accent: Handle<Image>,
    pub chrome_btn_primary: Handle<Image>,
    pub chrome_btn_secondary: Handle<Image>,
    pub chrome_btn_gold: Handle<Image>,
    pub chrome_btn_danger: Handle<Image>,
    pub chrome_stage_badge: Handle<Image>,
    pub chrome_card_frame: Handle<Image>,
    pub chrome_pill_badge: Handle<Image>,
    // Anti-aliased menu & stat icons
    pub icon_chevron_left: Handle<Image>,
    pub icon_chevron_right: Handle<Image>,
    pub icon_arrow_forward: Handle<Image>,
    pub icon_star_filled: Handle<Image>,
    pub icon_star_empty: Handle<Image>,
    pub icon_shield_break: Handle<Image>,
    pub icon_hp: Handle<Image>,
    pub icon_atk: Handle<Image>,
    pub icon_spd: Handle<Image>,
    pub icon_bomb: Handle<Image>,
    // Painted Perk & Draft Badges (12)
    pub perk_ricochet: Handle<Image>,
    pub perk_cryo: Handle<Image>,
    pub perk_orbit_drones: Handle<Image>,
    pub perk_explosive_crits: Handle<Image>,
    pub perk_giant_tux: Handle<Image>,
    pub perk_chain_lightning: Handle<Image>,
    pub perk_rapid_overclock: Handle<Image>,
    pub perk_vampire_shield: Handle<Image>,
    pub perk_fork_bomb: Handle<Image>,
    pub perk_piercing_optics: Handle<Image>,
    pub perk_aegis_shield: Handle<Image>,
    pub perk_overdrive_magnet: Handle<Image>,
    // Metallic trophy medallions
    pub medal_locked: Handle<Image>,
    pub medal_bronze: Handle<Image>,
    pub medal_silver: Handle<Image>,
    pub medal_gold: Handle<Image>,
    pub medal_platinum: Handle<Image>,
    // Hero portraits
    pub portrait_tux: Handle<Image>,
    pub portrait_ferris: Handle<Image>,
    pub portrait_konqi: Handle<Image>,
    pub portrait_gopher: Handle<Image>,
    pub portrait_wilber: Handle<Image>,
    pub portrait_beastie: Handle<Image>,
    // Enemy & Boss portraits (21)
    pub portrait_drone: Handle<Image>,
    pub portrait_drm_lock: Handle<Image>,
    pub portrait_bloatware: Handle<Image>,
    pub portrait_kernel_ogre: Handle<Image>,
    pub portrait_dirty_unpriv: Handle<Image>,
    pub portrait_dirty_root: Handle<Image>,
    pub portrait_root2shell: Handle<Image>,
    pub portrait_uaf_echo: Handle<Image>,
    pub portrait_fork_bomb: Handle<Image>,
    pub portrait_crypto_miner: Handle<Image>,
    pub portrait_ransomware: Handle<Image>,
    pub portrait_packet_siphon: Handle<Image>,
    pub portrait_zero_day: Handle<Image>,
    pub portrait_botnet_hive: Handle<Image>,
    pub portrait_buffer_ram: Handle<Image>,
    pub portrait_dns_spore: Handle<Image>,
    pub portrait_boss_spider: Handle<Image>,
    pub portrait_boss_drm: Handle<Image>,
    pub portrait_boss_root2shell: Handle<Image>,
    pub portrait_boss_kernel_vortex: Handle<Image>,
    pub portrait_boss_cloud_hydra: Handle<Image>,
    // Weapon portraits (6)
    pub weapon_ping_pistol: Handle<Image>,
    pub weapon_sh_blaster: Handle<Image>,
    pub weapon_grep_spread: Handle<Image>,
    pub weapon_gcc_railgun: Handle<Image>,
    pub weapon_systemd_minigun: Handle<Image>,
    pub weapon_rmrf_plasma: Handle<Image>,
}

impl UiAssets {
    pub fn weapon_portrait(&self, kind: WeaponKind) -> Handle<Image> {
        match kind {
            WeaponKind::PingPistol => self.weapon_ping_pistol.clone(),
            WeaponKind::ShPeaShooter => self.weapon_sh_blaster.clone(),
            WeaponKind::GrepTriSpread => self.weapon_grep_spread.clone(),
            WeaponKind::GccRailgun => self.weapon_gcc_railgun.clone(),
            WeaponKind::SystemdMinigun => self.weapon_systemd_minigun.clone(),
            WeaponKind::RmRfPlasma => self.weapon_rmrf_plasma.clone(),
        }
    }

    pub fn hero_portrait(&self, hero: HeroId) -> Handle<Image> {
        match hero {
            HeroId::CuteTux => self.portrait_tux.clone(),
            HeroId::Ferris => self.portrait_ferris.clone(),
            HeroId::Konqi => self.portrait_konqi.clone(),
            HeroId::Gopher => self.portrait_gopher.clone(),
            HeroId::Wilber => self.portrait_wilber.clone(),
            HeroId::Beastie => self.portrait_beastie.clone(),
        }
    }

    pub fn enemy_portrait(&self, kind: UnitKind) -> Handle<Image> {
        match kind {
            UnitKind::TelemetryDrone => self.portrait_drone.clone(),
            UnitKind::DrmLock => self.portrait_drm_lock.clone(),
            UnitKind::BloatwareCube => self.portrait_bloatware.clone(),
            UnitKind::KernelOgre => self.portrait_kernel_ogre.clone(),
            UnitKind::DirtyWrapUnpriv => self.portrait_dirty_unpriv.clone(),
            UnitKind::DirtyWrapRoot => self.portrait_dirty_root.clone(),
            UnitKind::Root2ShellElite => self.portrait_root2shell.clone(),
            UnitKind::UafEcho => self.portrait_uaf_echo.clone(),
            UnitKind::ForkBombImp => self.portrait_fork_bomb.clone(),
            UnitKind::CryptoMinerRig => self.portrait_crypto_miner.clone(),
            UnitKind::RansomwareWarden => self.portrait_ransomware.clone(),
            UnitKind::PacketSiphonLeech => self.portrait_packet_siphon.clone(),
            UnitKind::ZeroDaySpecter => self.portrait_zero_day.clone(),
            UnitKind::BotnetHiveNode => self.portrait_botnet_hive.clone(),
            UnitKind::BufferOverflowRam => self.portrait_buffer_ram.clone(),
            UnitKind::DnsPoisonSpore => self.portrait_dns_spore.clone(),
            UnitKind::Boss(BossKind::SpiderMech) => self.portrait_boss_spider.clone(),
            UnitKind::Boss(BossKind::DrmTitan) => self.portrait_boss_drm.clone(),
            UnitKind::Boss(BossKind::Root2ShellOverlord) => self.portrait_boss_root2shell.clone(),
            UnitKind::Boss(BossKind::KernelVortex) => self.portrait_boss_kernel_vortex.clone(),
            UnitKind::Boss(BossKind::CloudHydra) => self.portrait_boss_cloud_hydra.clone(),
            _ => self.portrait_drone.clone(),
        }
    }

    pub fn medal_for_reward(&self, unlocked: bool, reward_commits: u32) -> Handle<Image> {
        if !unlocked {
            return self.medal_locked.clone();
        }
        if reward_commits >= 140 {
            self.medal_platinum.clone()
        } else if reward_commits >= 90 {
            self.medal_gold.clone()
        } else if reward_commits >= 55 {
            self.medal_silver.clone()
        } else {
            self.medal_bronze.clone()
        }
    }

    pub fn perk_icon(&self, kind: RunPerkKind) -> Handle<Image> {
        match kind {
            RunPerkKind::RicochetShots => self.perk_ricochet.clone(),
            RunPerkKind::CryoRounds => self.perk_cryo.clone(),
            RunPerkKind::OrbitDrones => self.perk_orbit_drones.clone(),
            RunPerkKind::ExplosiveCrits => self.perk_explosive_crits.clone(),
            RunPerkKind::GiantTuxSquad => self.perk_giant_tux.clone(),
            RunPerkKind::ChainLightning => self.perk_chain_lightning.clone(),
            RunPerkKind::RapidOverclock => self.perk_rapid_overclock.clone(),
            RunPerkKind::VampireShield => self.perk_vampire_shield.clone(),
            RunPerkKind::ForkBombCluster => self.perk_fork_bomb.clone(),
            RunPerkKind::PiercingOptics => self.perk_piercing_optics.clone(),
            RunPerkKind::AegisCapacitor => self.perk_aegis_shield.clone(),
            RunPerkKind::OverdriveMagnet => self.perk_overdrive_magnet.clone(),
        }
    }

    pub fn kernel_module_icon(&self, module: KernelModule) -> Handle<Image> {
        match module {
            KernelModule::ForkPipe => self.perk_fork_bomb.clone(),
            KernelModule::EbpfShield => self.perk_aegis_shield.clone(),
            KernelModule::BorrowChecker => self.perk_piercing_optics.clone(),
            KernelModule::DoubleSudo => self.perk_explosive_crits.clone(),
            KernelModule::ZeroCopyCache => self.perk_ricochet.clone(),
            KernelModule::LivepatchKernel => self.perk_vampire_shield.clone(),
            KernelModule::OvercommitAlloc => self.perk_giant_tux.clone(),
            KernelModule::CronTurbo => self.perk_rapid_overclock.clone(),
        }
    }
}

/// Builds a crisp 9-slice painted `ImageNode` spanning the full `BorderBox` so padding around
/// text and icons is always preserved (Bevy 0.20 defaults `ImageNode` to `ContentBox`).
pub(crate) fn sliced_chrome(handle: Handle<Image>, border_px: f32) -> ImageNode {
    ImageNode::new(handle)
        .with_mode(NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(border_px),
            ..default()
        }))
        .with_visual_box(VisualBox::BorderBox)
}

/// Non-square 9-slice helper for wide sculpted pill buttons and ornate banners.
pub(crate) fn sliced_chrome_axes(handle: Handle<Image>, bx: f32, by: f32) -> ImageNode {
    ImageNode::new(handle)
        .with_mode(NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::axes(bx, by),
            ..default()
        }))
        .with_visual_box(VisualBox::BorderBox)
}

#[derive(Component)]
pub struct ScrollableMenuViewport;

#[derive(Resource, Default)]
pub struct MenuScrollMomentum {
    pub velocity_y: f32,
    pub dragging: bool,
}

#[derive(Component)]
pub struct AchievementMedalImage(pub usize);

#[derive(Component)]
pub struct ShowroomDragZone;

#[derive(Component)]
pub struct ShowroomDragHintText;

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
    pub start_new_game: bool,
}

#[derive(Component)]
pub struct TutorialBannerBox;

#[derive(Component)]
pub struct TutorialBannerText;

#[derive(Resource, Default)]
pub struct RepositoryMenuOpen(pub bool);

#[derive(Resource, Default)]
pub struct IntroModalOpen(pub bool);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowroomMode {
    #[default]
    Bestiary,
    SingleEnemy(UnitKind),
    WeaponShowcase(WeaponKind),
}

#[derive(Resource)]
pub struct ShowroomModal {
    pub open: bool,
    pub mode: ShowroomMode,
    pub selected_index: usize,
    pub yaw: f32,
    pub pitch: f32,
    pub yaw_velocity: f32,
    pub dragging: bool,
    pub auto_spin: bool,
    pub zoom: f32,
    pub swipe_accum_x: f32,
}

impl Default for ShowroomModal {
    fn default() -> Self {
        Self {
            open: false,
            mode: ShowroomMode::Bestiary,
            selected_index: 0,
            yaw: 0.35,
            pitch: 0.08,
            yaw_velocity: 0.0,
            dragging: false,
            auto_spin: true,
            zoom: 1.0,
            swipe_accum_x: 0.0,
        }
    }
}

#[derive(Component)]
pub struct ShowroomNavChevron;

#[derive(Component)]
pub struct ShowroomEnemyStrip;

#[derive(Component)]
pub struct ShowroomCountPill;

#[derive(Component)]
pub struct ShowroomHeaderTitle;

#[derive(Component)]
pub struct ShowroomCloseBtnText;

#[derive(Component)]
pub struct ShowroomInfoCard;

#[derive(Component)]
pub struct StageMiniShowroomBox;

#[derive(Component)]
pub struct StageMiniShowroomStrip;

#[derive(Component)]
pub struct StageMiniShowroomTitle;

#[derive(Component)]
pub struct StageMiniEnemyCard(pub usize);

#[derive(Component)]
pub struct StageMiniEnemyPortrait(pub usize);

#[derive(Component)]
pub struct StageMiniEnemyName(pub usize);

#[derive(Component)]
pub struct StageMiniWeaponsBox;

#[derive(Component)]
pub struct StageMiniWeaponsTitle;

#[derive(Component)]
pub struct StageMiniWeaponsStrip;

#[derive(Component)]
pub struct StageMiniWeaponCard(pub usize);

#[derive(Component)]
pub struct StageMiniWeaponPortrait(pub usize);

#[derive(Component)]
pub struct StageMiniWeaponName(pub usize);

#[derive(Component)]
pub struct PerkCardIcon(pub usize);

#[derive(Component)]
pub struct DraftModuleIcon(pub usize);

#[derive(Component)]
pub struct ForkBombButton;

#[derive(Component)]
pub struct ForkBombButtonText;

#[derive(Component)]
pub struct ShowcaseRolePill;

#[derive(Component)]
pub struct ShowcaseRoleText;

#[derive(Component)]
pub struct ShowcasePortraitImage;

#[derive(Component)]
pub struct ShowcaseInspectBtnText;

#[derive(Component)]
pub struct ShowcaseContinueText;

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
    Trophies,
    Scores,
    Settings,
    Dev,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreBoardView {
    #[default]
    TopScores,
    History,
}

#[derive(Resource, Default)]
pub struct NameInputState {
    pub editing: bool,
    pub prompt_requested: bool,
}

#[derive(Resource, Default)]
pub struct LastRecordedRun(pub Option<usize>);

#[derive(Resource, Default)]
pub struct NewGameConfirmState(pub bool);

#[derive(Component, Clone, Copy)]
pub struct ScoreViewBtn(pub ScoreBoardView);

#[derive(Component, Clone, Copy)]
pub struct ScoreRowCard(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ScoreRowRankText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ScoreRowMainText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ScoreRowMetaText(pub usize);

#[derive(Component)]
pub struct ScoreEmptyText;

#[derive(Component)]
pub struct PlayerNameFieldBox;

#[derive(Component)]
pub struct PlayerNameFieldText;

#[derive(Component)]
pub struct MatchRunScoreText;

#[derive(Resource, Default)]
pub struct RepositoryActiveTab(pub RepoTab);

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct HudMenuBtnLabel;

#[derive(Component)]
pub struct StageMedallionBox;

#[derive(Component)]
pub struct StageHpBarTrack;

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
pub struct WeaponBadgeIcon;

#[derive(Component)]
pub struct WeaponBadgeText;

#[derive(Component)]
pub struct HudBottomActions;

#[derive(Component)]
pub struct RescueCarButton;

#[derive(Component)]
pub struct RescueCarButtonText;

#[derive(Component)]
pub struct ShieldButton;

#[derive(Component)]
pub struct ShieldButtonText;

#[derive(Component)]
pub struct UltimateButton;

#[derive(Component)]
pub struct UltimateButtonText;

#[derive(Component)]
pub struct TitleOverlay;

#[derive(Component)]
pub struct TitleStageText;

#[derive(Component)]
pub struct TitleNextGoalText;

#[derive(Component)]
pub struct TitleNextGoalIcon;

#[derive(Component)]
pub struct MatchStatsSummaryBar;

#[derive(Component)]
pub struct VictoryStarsRow;

#[derive(Component, Clone, Copy)]
pub struct VictoryStarIcon(pub u8);

#[derive(Component)]
pub struct MatchKillsText;

#[derive(Component)]
pub struct MatchCoinsText;

#[derive(Component)]
pub struct MatchTeamUpPill;

#[derive(Component)]
pub struct MatchTeamUpDmgText;

#[derive(Component)]
pub struct MatchTeamUpKillsText;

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
pub struct HatCardNameText(pub TuxHatStyle);

#[derive(Component, Clone, Copy)]
pub struct HatCardReqIcon(pub TuxHatStyle);

#[derive(Component, Clone, Copy)]
pub struct HatCardStatusText(pub TuxHatStyle);

#[derive(Component, Clone, Copy)]
pub struct ScarfCard(pub TuxScarfStyle);

#[derive(Component, Clone, Copy)]
pub struct ScarfCardStarIcon(pub TuxScarfStyle);

#[derive(Component, Clone, Copy)]
pub struct ScarfCardStatusText(pub TuxScarfStyle);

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
pub struct ShowroomRolePill;

#[derive(Component)]
pub struct ShowroomShieldBreakerBadge;

#[derive(Component)]
pub struct ShowroomAttackText;

#[derive(Component)]
pub struct ShowroomWeaknessText;

#[derive(Component)]
pub struct ShowroomStrengthText;

#[derive(Component)]
pub struct ShowroomLoreText;

#[derive(Component, Clone, Copy)]
pub struct ShowroomFieldLabel(pub u8);

#[derive(Component, Clone, Copy)]
pub struct ShowroomStatValText(pub u8);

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
    _card_chrome: Handle<Image>,
    handler: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(195.0),
                min_width: Val::Px(165.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.12, 0.21, 0.94)),
            BorderColor::all(Color::srgba(0.32, 0.48, 0.72, 0.42)),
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
                TextColor(Color::srgb(0.95, 0.96, 0.99)),
            ));
            tile.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    ..default()
                },
                BackgroundColor(accent.with_alpha(0.90)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    SettingValueText(slot),
                    Text::new("..."),
                    TextFont {
                        font_size: FontSize::Px(11.2),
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
    chrome: Handle<Image>,
    observer: impl bevy::ecs::observer::IntoEntityObserver<M>,
) {
    parent
        .spawn((
            sliced_chrome_axes(chrome, 26.0, 16.0),
            Node {
                padding: UiRect::axes(Val::Px(22.0), Val::Px(12.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    const ALL_UI_PNGS: [&str; 70] = [
        "chrome/title_logo.png",
        "chrome/panel_dark.png",
        "chrome/panel_accent.png",
        "chrome/btn_primary.png",
        "chrome/btn_secondary.png",
        "chrome/btn_gold.png",
        "chrome/btn_danger.png",
        "chrome/stage_badge.png",
        "chrome/card_frame.png",
        "chrome/pill_badge.png",
        "icons/chevron_left.png",
        "icons/chevron_right.png",
        "icons/arrow_forward.png",
        "icons/star_filled.png",
        "icons/star_empty.png",
        "icons/shield_break.png",
        "icons/icon_hp.png",
        "icons/icon_atk.png",
        "icons/icon_spd.png",
        "icons/icon_bomb.png",
        "perks/perk_ricochet.png",
        "perks/perk_cryo.png",
        "perks/perk_orbit_drones.png",
        "perks/perk_explosive_crits.png",
        "perks/perk_giant_tux.png",
        "perks/perk_chain_lightning.png",
        "perks/perk_rapid_overclock.png",
        "perks/perk_vampire_shield.png",
        "perks/perk_fork_bomb.png",
        "perks/perk_piercing_optics.png",
        "perks/perk_aegis_shield.png",
        "perks/perk_overdrive_magnet.png",
        "medallions/medal_locked.png",
        "medallions/medal_bronze.png",
        "medallions/medal_silver.png",
        "medallions/medal_gold.png",
        "medallions/medal_platinum.png",
        "portraits/hero_tux.png",
        "portraits/hero_ferris.png",
        "portraits/hero_konqi.png",
        "portraits/hero_gopher.png",
        "portraits/hero_wilber.png",
        "portraits/hero_beastie.png",
        "portraits/enemy_drone.png",
        "portraits/enemy_drm_lock.png",
        "portraits/enemy_bloatware.png",
        "portraits/enemy_kernel_ogre.png",
        "portraits/enemy_dirty_unpriv.png",
        "portraits/enemy_dirty_root.png",
        "portraits/enemy_root2shell.png",
        "portraits/enemy_uaf_echo.png",
        "portraits/enemy_fork_bomb.png",
        "portraits/enemy_crypto_miner.png",
        "portraits/enemy_ransomware.png",
        "portraits/enemy_packet_siphon.png",
        "portraits/enemy_zero_day.png",
        "portraits/enemy_botnet_hive.png",
        "portraits/enemy_buffer_ram.png",
        "portraits/enemy_dns_spore.png",
        "portraits/boss_spider_mech.png",
        "portraits/boss_drm_titan.png",
        "portraits/boss_root2shell.png",
        "portraits/boss_kernel_vortex.png",
        "portraits/boss_cloud_hydra.png",
        "weapons/weapon_ping_pistol.png",
        "weapons/weapon_sh_blaster.png",
        "weapons/weapon_grep_spread.png",
        "weapons/weapon_gcc_railgun.png",
        "weapons/weapon_systemd_minigun.png",
        "weapons/weapon_rmrf_plasma.png",
    ];

    #[test]
    fn all_ui_art_pngs_exist_and_have_valid_header() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui");
        let mut total_bytes: u64 = 0;
        for rel in ALL_UI_PNGS {
            let full = base.join(rel);
            let data = std::fs::read(&full)
                .unwrap_or_else(|e| panic!("missing UI PNG {}: {e}", full.display()));
            assert!(
                data.len() >= 24 && &data[0..8] == b"\x89PNG\r\n\x1a\n",
                "invalid PNG header in {}",
                full.display()
            );
            total_bytes += data.len() as u64;
        }
        assert!(
            total_bytes < 12 * 1024 * 1024,
            "assets/ui exceeds 12 MB budget: {total_bytes} bytes"
        );
    }
}
