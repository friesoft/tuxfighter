use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{RepoTab, RepoTabPanel, StageActionQueue, UiAssets};
use crate::save::{SaveProfile, save_profile};
use crate::settings::AppSettings;

pub(crate) fn spawn_tab_stages(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 3: CURRENT STAGE PLAY, PROGRESS MAP, ENDLESS & DAILY CHALLENGE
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
            // Campaign Mission Card: communicates the overarching 15-Node goal & active Act + Enemy LV!
            col.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_panel_accent.clone(), 28.0, 18.0),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|mission| {
                mission.spawn((
                    CampaignMissionTitleText,
                    Text::new("MISSION: Liberate 15 Core Nodes (0/15)"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.90, 0.42)),
                ));
                mission.spawn((
                    CampaignMissionSubText,
                    Text::new("ACT I · Boot Highway — Break the Perimeter Lock · Enemies LV.1"),
                    TextFont {
                        font_size: FontSize::Px(11.5),
                        ..default()
                    },
                    TextColor(Color::srgb(0.86, 0.95, 1.0)),
                ));
                mission
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(8.0),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.06, 0.12, 0.22, 0.85)),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            CampaignProgressBarFill,
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.24, 0.90, 1.0)),
                        ));
                    });
            });

            // Primary row: jump into the active campaign stage or start a fresh New Game
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|top_row| {
                top_row
                    .spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 24.0, 16.0),
                        Node {
                            flex_grow: 2.0,
                            flex_basis: Val::Px(220.0),
                            height: Val::Px(52.0),
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         profile: Res<SaveProfile>,
                         mut repo_open: ResMut<super::RepositoryMenuOpen>,
                         mut queue: ResMut<StageActionQueue>| {
                            repo_open.0 = false;
                            queue.load_stage = Some(profile.current_stage);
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
                            CurrentStagePlayBtnText,
                            Text::new("PLAY STAGE 01"),
                            TextFont {
                                font_size: FontSize::Px(15.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                top_row
                    .spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_danger.clone(), 24.0, 16.0),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(150.0),
                            height: Val::Px(52.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         mut confirm: ResMut<super::NewGameConfirmState>,
                         mut queue: ResMut<StageActionQueue>| {
                            if confirm.0 {
                                confirm.0 = false;
                                queue.start_new_game = true;
                            } else {
                                confirm.0 = true;
                            }
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            NewGameStageBtnText,
                            Text::new("NEW GAME"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
            });

            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                let biomes: [(&str, Color); 6] = [
                    ("BOOT BUS", Color::srgb(0.86, 0.96, 1.0)),
                    ("CRYO CACHE", Color::srgb(0.76, 0.96, 1.0)),
                    ("OPTIC SPINE", Color::srgb(1.0, 0.84, 1.0)),
                    ("DOCKER BAY", Color::srgb(1.0, 0.90, 0.74)),
                    ("CITADEL", Color::srgb(1.0, 0.80, 0.82)),
                    ("QUANTUM", Color::srgb(0.78, 1.0, 0.92)),
                ];
                let sector_idx_for = |s: usize| match s {
                    0..=1 => 0,
                    2..=3 => 1,
                    4..=5 => 2,
                    6..=7 => 3,
                    8..=9 => 4,
                    _ => 5,
                };
                for stage_idx in 0..15 {
                    let (biome_tag, tint_col) = biomes[sector_idx_for(stage_idx)];
                    let mut card_img =
                        super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0);
                    card_img.color = tint_col;
                    grid.spawn((
                        card_img,
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(124.0),
                            min_width: Val::Px(112.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(14.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .observe(
                        move |_click: On<PointerClick>,
                              settings: Res<AppSettings>,
                              mut queue: ResMut<StageActionQueue>| {
                            if settings.dev_mode {
                                queue.load_stage = Some(stage_idx);
                            }
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            StageStarLabel(stage_idx),
                            Text::new(format!("S{:02} · {biome_tag}", stage_idx + 1)),
                            TextFont {
                                font_size: FontSize::Px(11.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        btn.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(3.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|stars_row| {
                            for s_pos in 0..3_u8 {
                                stars_row.spawn((
                                    StageStarIcon(stage_idx, s_pos),
                                    ImageNode::new(ui_assets.icon_star_empty.clone()),
                                    Node {
                                        width: Val::Px(14.0),
                                        height: Val::Px(14.0),
                                        ..default()
                                    },
                                ));
                            }
                        });
                    });
                }
            });

            // Friendly Special Mode Cards (Endless Mode & Daily Challenge)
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
                        super::sliced_chrome_axes(ui_assets.chrome_btn_danger.clone(), 24.0, 16.0),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(220.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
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
                            Text::new("ENDLESS MODE"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                modes
                    .spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_gold.clone(), 24.0, 16.0),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(220.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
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
                            Text::new("DAILY CHALLENGE"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.16, 0.08, 0.02)),
                        ));
                    });
            });
        });
}

/// Opt-in Developer Tools tab (visible only when `settings.dev_mode` is toggled ON in Settings).
pub(crate) fn spawn_tab_dev(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Dev),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|col| {
            col.spawn((
                Text::new("STAGE JUMP (DEV)"),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.90, 0.96)),
            ));
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                for stage_idx in 0..15 {
                    grid.spawn((
                        super::sliced_chrome_axes(
                            ui_assets.chrome_btn_secondary.clone(),
                            22.0,
                            14.0,
                        ),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(64.0),
                            min_width: Val::Px(60.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .observe(
                        move |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.load_stage = Some(stage_idx);
                        },
                    )
                    .with_children(|b| {
                        b.spawn((
                            Text::new(format!("S{:02}", stage_idx + 1)),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                }
            });

            col.spawn((
                Text::new("QUICK DEBUG ACTIONS"),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.90, 0.96)),
            ));
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_gold.clone(), 24.0, 16.0),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(170.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut profile: ResMut<SaveProfile>| {
                        profile.total_commits = profile.total_commits.saturating_add(500);
                        save_profile(&profile);
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        Text::new("+500 Coins"),
                        TextFont {
                            font_size: FontSize::Px(13.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.16, 0.08, 0.02)),
                    ));
                });

                row.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_secondary.clone(), 24.0, 16.0),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(190.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut profile: ResMut<SaveProfile>| {
                        for kind in crate::save::SHOWROOM_ENEMIES {
                            profile.record_enemy_encounter(kind);
                        }
                        save_profile(&profile);
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        Text::new("Unlock All Enemies"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                row.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_danger.clone(), 24.0, 16.0),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(170.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut profile: ResMut<SaveProfile>| {
                        profile.intro_seen = false;
                        save_profile(&profile);
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        Text::new("Reset Tutorial"),
                        TextFont {
                            font_size: FontSize::Px(13.5),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });
        });
}

#[derive(Component)]
pub struct CampaignMissionTitleText;

#[derive(Component)]
pub struct CampaignMissionSubText;

#[derive(Component)]
pub struct CampaignProgressBarFill;

#[derive(Component)]
pub struct CurrentStagePlayBtnText;

#[derive(Component)]
pub struct NewGameStageBtnText;

#[derive(Component, Clone, Copy)]
pub struct StageStarLabel(pub usize);

#[derive(Component, Clone, Copy)]
pub struct StageStarIcon(pub usize, pub u8);

/// Keeps every 6-Sector World Map stage button and Campaign Mission Card updated!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_world_map_stars(
    profile: Res<SaveProfile>,
    active_lang: Res<crate::i18n::ActiveLanguage>,
    confirm: Res<super::NewGameConfirmState>,
    ui_assets: Res<UiAssets>,
    mut q: Query<
        (&StageStarLabel, &mut Text),
        (
            Without<CurrentStagePlayBtnText>,
            Without<NewGameStageBtnText>,
            Without<CampaignMissionTitleText>,
            Without<CampaignMissionSubText>,
        ),
    >,
    mut play_q: Query<
        &mut Text,
        (
            With<CurrentStagePlayBtnText>,
            Without<StageStarLabel>,
            Without<NewGameStageBtnText>,
            Without<CampaignMissionTitleText>,
            Without<CampaignMissionSubText>,
        ),
    >,
    mut new_game_q: Query<
        &mut Text,
        (
            With<NewGameStageBtnText>,
            Without<StageStarLabel>,
            Without<CurrentStagePlayBtnText>,
            Without<CampaignMissionTitleText>,
            Without<CampaignMissionSubText>,
        ),
    >,
    mut mission_title_q: Query<
        &mut Text,
        (
            With<CampaignMissionTitleText>,
            Without<StageStarLabel>,
            Without<CurrentStagePlayBtnText>,
            Without<NewGameStageBtnText>,
            Without<CampaignMissionSubText>,
        ),
    >,
    mut mission_sub_q: Query<
        &mut Text,
        (
            With<CampaignMissionSubText>,
            Without<StageStarLabel>,
            Without<CurrentStagePlayBtnText>,
            Without<NewGameStageBtnText>,
            Without<CampaignMissionTitleText>,
        ),
    >,
    mut progress_fill_q: Query<&mut Node, With<CampaignProgressBarFill>>,
    mut star_icon_q: Query<(&StageStarIcon, &mut ImageNode)>,
) {
    let is_de = active_lang.is_de();
    if let Ok(mut t) = new_game_q.single_mut() {
        **t = if confirm.0 {
            if is_de {
                "NOCHMAL TIPPEN!".to_string()
            } else {
                "TAP AGAIN!".to_string()
            }
        } else if is_de {
            "NEUES SPIEL".to_string()
        } else {
            "NEW GAME".to_string()
        };
    }
    if !profile.is_changed() && !active_lang.is_changed() {
        return;
    }
    let liberated = profile.nodes_liberated();
    let stage_1 = (profile.current_stage + 1).min(15);
    let act = tuxfighter_sim::level::campaign_act_for_stage(stage_1);
    let act_name = crate::i18n::tr_campaign_act_name(active_lang.lang, act.act_number);
    let act_goal = crate::i18n::tr_campaign_act_goal(active_lang.lang, act.act_number);
    let enemy_lv = tuxfighter_sim::components::SwarmUnit::base_enemy_level_for_stage(stage_1);
    if let Ok(mut t) = mission_title_q.single_mut() {
        **t = if liberated >= 15 {
            if is_de {
                "SYSTEM BEFREIT! (15/15 Core Nodes) — Endless Overdrive bereit!".to_string()
            } else {
                "SYSTEM LIBERATED! (15/15 Core Nodes) — Endless Overdrive ready!".to_string()
            }
        } else if is_de {
            format!("MISSION: Befreie 15 Core Nodes ({liberated}/15)")
        } else {
            format!("MISSION: Liberate 15 Core Nodes ({liberated}/15)")
        };
    }
    if let Ok(mut t) = mission_sub_q.single_mut() {
        let lv_word = if is_de { "Gegner" } else { "Enemies" };
        **t = format!("{act_name} — {act_goal} · {lv_word} LV.{enemy_lv}");
    }
    if let Ok(mut node) = progress_fill_q.single_mut() {
        node.width = Val::Percent(((liberated as f32 / 15.0) * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut t) = play_q.single_mut() {
        **t = format!("PLAY STAGE {:02}", profile.current_stage + 1);
    }
    let tags = [
        "BOOT BUS",
        "CRYO CACHE",
        "OPTIC SPINE",
        "DOCKER BAY",
        "CITADEL",
        "QUANTUM",
    ];
    for (slot, mut text) in &mut q {
        let sector = match slot.0 {
            0..=1 => 0,
            2..=3 => 1,
            4..=5 => 2,
            6..=7 => 3,
            8..=9 => 4,
            _ => 5,
        };
        let tag = tags[sector];
        **text = format!("S{:02} · {tag}", slot.0 + 1);
    }
    for (icon, mut img) in &mut star_icon_q {
        let stars = profile.stars_for_stage(icon.0).min(3);
        img.image = if icon.1 < stars {
            ui_assets.icon_star_filled.clone()
        } else {
            ui_assets.icon_star_empty.clone()
        };
    }
}
