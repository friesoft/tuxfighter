use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::RepositoryUpgrades;
use tuxfighter_sim::seasons::ActiveSeason;

use super::{
    RepoTab, RepoTabPanel, RepositoryActiveTab, RepositoryMenuOpen, SettingValueText, UiAssets,
    UpgradeBarFill, UpgradeCard, UpgradeCardMetaText, UpgradeCostText, spawn_setting_tile,
};
use crate::i18n::{ActiveLanguage, UiKey, tr_season_pref, tr_season_short};
use crate::save::{SaveProfile, save_profile};
use crate::settings::{AppSettings, GraphicsQuality};

pub(crate) fn spawn_tab_settings(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 6: GROUPED SETTINGS (3 clear scannable sections with flat dark-slate rows!)
    let card_chrome = &ui_assets.chrome_card_frame;
    let spawn_section_hdr = |col: &mut ChildSpawnerCommands, title: &str| {
        col.spawn((
            Text::new(title),
            TextFont {
                font_size: FontSize::Px(11.0),
                ..default()
            },
            TextColor(Color::srgb(0.54, 0.80, 1.0)),
            Node {
                margin: UiRect::top(Val::Px(4.0)),
                padding: UiRect::left(Val::Px(4.0)),
                ..default()
            },
        ));
    };
    let spawn_section_grid =
        |col: &mut ChildSpawnerCommands, build: &dyn Fn(&mut ChildSpawnerCommands)| {
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| build(row));
        };

    scroll
        .spawn((
            RepoTabPanel(RepoTab::Settings),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|col| {
            spawn_section_hdr(col, "GAMEPLAY");
            spawn_section_grid(col, &|row| {
                spawn_setting_tile(
                    row,
                    0,
                    UiKey::CycleLanguage,
                    Color::srgb(0.24, 0.56, 0.88),
                    card_chrome.clone(),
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
                    card_chrome.clone(),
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
                    card_chrome.clone(),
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
                spawn_setting_tile(
                    row,
                    6,
                    UiKey::ToggleTerminology,
                    Color::srgb(0.18, 0.74, 0.84),
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut settings: ResMut<AppSettings>,
                     mut profile: ResMut<SaveProfile>| {
                        settings.terminology = settings.terminology.toggle();
                        profile.settings = settings.clone();
                        save_profile(&profile);
                    },
                );
            });

            spawn_section_hdr(col, "AUDIO & FEEL");
            spawn_section_grid(col, &|row| {
                spawn_setting_tile(
                    row,
                    8,
                    UiKey::ToggleAudio,
                    Color::srgb(0.82, 0.42, 0.62),
                    card_chrome.clone(),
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
                spawn_setting_tile(
                    row,
                    9,
                    UiKey::ToggleMusic,
                    Color::srgb(0.42, 0.64, 0.94),
                    card_chrome.clone(),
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
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut settings: ResMut<AppSettings>,
                     mut profile: ResMut<SaveProfile>| {
                        settings.haptics_enabled = !settings.haptics_enabled;
                        profile.settings = settings.clone();
                        save_profile(&profile);
                    },
                );
                spawn_setting_tile(
                    row,
                    7,
                    UiKey::CycleScreenShake,
                    Color::srgb(0.56, 0.48, 0.86),
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut settings: ResMut<AppSettings>,
                     mut profile: ResMut<SaveProfile>| {
                        settings.screen_shake = if settings.screen_shake > 0.75 {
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
            });

            spawn_section_hdr(col, "DISPLAY & ADVANCED");
            spawn_section_grid(col, &|row| {
                spawn_setting_tile(
                    row,
                    3,
                    UiKey::CycleQuality,
                    Color::srgb(0.36, 0.54, 0.90),
                    card_chrome.clone(),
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
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut settings: ResMut<AppSettings>,
                     mut profile: ResMut<SaveProfile>| {
                        settings.frame_rate_mode = settings.frame_rate_mode.next();
                        profile.settings = settings.clone();
                        save_profile(&profile);
                    },
                );
                spawn_setting_tile(
                    row,
                    5,
                    UiKey::ToggleShowFps,
                    Color::srgb(0.32, 0.54, 0.74),
                    card_chrome.clone(),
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
                    11,
                    UiKey::ToggleDevMode,
                    Color::srgb(0.32, 0.40, 0.54),
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut settings: ResMut<AppSettings>,
                     mut active_tab: ResMut<RepositoryActiveTab>,
                     mut profile: ResMut<SaveProfile>| {
                        settings.dev_mode = !settings.dev_mode;
                        if !settings.dev_mode && active_tab.0 == RepoTab::Dev {
                            active_tab.0 = RepoTab::Settings;
                        }
                        profile.settings = settings.clone();
                        save_profile(&profile);
                    },
                );
                spawn_setting_tile(
                    row,
                    12,
                    UiKey::NewGameBtn,
                    Color::srgb(0.92, 0.28, 0.32),
                    card_chrome.clone(),
                    |_click: On<PointerClick>,
                     mut confirm: ResMut<super::NewGameConfirmState>,
                     mut queue: ResMut<super::StageActionQueue>| {
                        if confirm.0 {
                            confirm.0 = false;
                            queue.start_new_game = true;
                        } else {
                            confirm.0 = true;
                        }
                    },
                );
            });
        });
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
    new_game_confirm: Res<super::NewGameConfirmState>,
    mut upg_card_q: Query<(&UpgradeCard, &mut ImageNode)>,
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
                    let cur = u32::from(lv.saturating_sub(1)) * 12;
                    let next = cur + 12;
                    let desc = if lv >= 10 {
                        format!("Lv. {lv}/10 · +{cur}% (MAX)")
                    } else {
                        format!("Lv. {lv}/10 · +{cur}% → +{next}%")
                    };
                    (lv, 10, cost, desc)
                }
                1 => {
                    let lv = upgrades.unit_hp_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let cur = u32::from(lv.saturating_sub(1)) * 14;
                    let next = cur + 14;
                    let desc = if lv >= 10 {
                        format!("Lv. {lv}/10 · +{cur}% (MAX)")
                    } else {
                        format!("Lv. {lv}/10 · +{cur}% → +{next}%")
                    };
                    (lv, 10, cost, desc)
                }
                2 => {
                    let lv = upgrades.powerup_duration_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let cur = u32::from(lv.saturating_sub(1)) * 18;
                    let next = cur + 18;
                    let desc = if lv >= 10 {
                        format!("Lv. {lv}/10 · +{cur}% (MAX)")
                    } else {
                        format!("Lv. {lv}/10 · +{cur}% → +{next}%")
                    };
                    (lv, 10, cost, desc)
                }
                _ => {
                    let lv = upgrades.garrison_level;
                    let cost = RepositoryUpgrades::upgrade_cost(lv);
                    let start = upgrades.starting_defenders();
                    let desc = if lv >= 5 {
                        format!("Lv. {lv}/5 · Start: {start} Tux (MAX)")
                    } else {
                        format!("Lv. {lv}/5 · Start: {start} → {} Tux", start + 1)
                    };
                    (lv, 5, cost, desc)
                }
            }
        };

        for (card, mut img) in &mut upg_card_q {
            let (lv, max_lv, cost, _) = stats_for(card.0);
            img.color = if lv >= max_lv {
                Color::srgb(0.84, 1.0, 0.88)
            } else if profile.total_commits >= cost {
                Color::WHITE
            } else {
                Color::srgb(0.72, 0.76, 0.82)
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
                10 => on_off(settings.haptics_enabled).to_string(),
                11 => on_off(settings.dev_mode).to_string(),
                _ => {
                    if new_game_confirm.0 {
                        if is_de {
                            "NOCHMAL!".to_string()
                        } else {
                            "TAP AGAIN!".to_string()
                        }
                    } else {
                        "STAGE 01".to_string()
                    }
                }
            };
        }
    }
}
