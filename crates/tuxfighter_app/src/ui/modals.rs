use bevy::picking::events::{PointerClick, PointerDrag, PointerDragEnd, PointerDragStart};
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    DefenseGarrison, EditorPath, MatchState, MatchStats, RepositoryUpgrades, ShowcaseKind,
    ShowcasePause, SimFeedback, UnitKind,
};
use tuxfighter_sim::endless::EndlessRunState;

use super::{
    AchievementToastBox, AchievementToastText, DistroWheelGraphic, DistroWheelModal,
    DistroWheelOverlay, DistroWheelResultText, DraftModuleBtnText, DraftModuleIcon, DraftModuleRow,
    EditorPathBonusText, EditorPathBtn, IntroBodyText, IntroModalOpen, IntroOverlay,
    LastRecordedRun, LocalizedLabel, MatchCoinsText, MatchKillsText, MatchOverlay,
    MatchOverlayTitle, MatchRunScoreText, MatchStatsSummaryBar, MatchTeamUpDmgText,
    MatchTeamUpKillsText, MatchTeamUpPill, NameInputState, NextStageButton, NextStageButtonText,
    PerkCardDescText, PerkCardIcon, PerkCardSlot, PerkCardTitleText, PerkDraftHeaderText,
    PerkDraftOverlay, PlayerNameFieldBox, PlayerNameFieldText, RepoTab, RepositoryActiveTab,
    RepositoryMenuOpen, ShowcaseBadgeText, ShowcaseCard, ShowcaseContinueText, ShowcaseDescText,
    ShowcaseInspectBtnText, ShowcaseOverlay, ShowcasePortraitImage, ShowcaseRolePill,
    ShowcaseRoleText, ShowcaseTitleText, ShowroomModal, ShowroomMode, StageActionQueue,
    StageMiniEnemyCard, StageMiniEnemyName, StageMiniEnemyPortrait, StageMiniShowroomBox,
    StageMiniShowroomStrip, StageMiniShowroomTitle, StageMiniWeaponCard, StageMiniWeaponName,
    StageMiniWeaponPortrait, StageMiniWeaponsBox, StageMiniWeaponsStrip, StageMiniWeaponsTitle,
    TitleNextGoalIcon, TitleNextGoalText, UiAssets, VictoryDebriefBox, VictoryDebriefText,
    VictoryStarIcon, VictoryStarsRow,
};
use crate::achievements::AchievementToastQueue;
use crate::i18n::{
    ActiveLanguage, UiKey, tr, tr_campaign_progress_debrief, tr_kernel_module_desc,
    tr_stage_debrief,
};
use crate::save::{
    SaveProfile, compute_run_score, enemy_showroom_info, save_profile, weapon_showroom_info,
};

pub(crate) fn spawn_perk_draft_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Between-wave visual Perk Draft modal (3 to 5 cards scaling with campaign stage!).
    commands
        .spawn((
            PerkDraftOverlay,
            GlobalZIndex(45),
            ScrollPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(18.0)),
                overflow: Overflow::scroll_y(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.82)),
        ))
        .with_children(|root| {
            root.spawn((
                PerkDraftHeaderText,
                Text::new("WAVE CLEARED! PICK A POWER-UP!"),
                TextFont {
                    font_size: FontSize::Px(21.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.88, 0.30)),
            ));

            root.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(12.0),
                row_gap: Val::Px(12.0),
                max_width: Val::Px(960.0),
                ..default()
            })
            .with_children(|cards| {
                for slot in 0..5_usize {
                    cards
                        .spawn((
                            PerkCardSlot(slot),
                            super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 22.0),
                            Node {
                                width: Val::Px(190.0),
                                min_height: Val::Px(204.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::FlexStart,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(20.0)),
                                display: if slot < 3 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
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
                                let Some(&kind) = draft.choices.get(slot) else {
                                    return;
                                };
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
                                PerkCardIcon(slot),
                                ImageNode::new(ui_assets.perk_ricochet.clone()),
                                Node {
                                    width: Val::Px(74.0),
                                    height: Val::Px(74.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));

                            card.spawn((
                                PerkCardTitleText(slot),
                                Text::new("SUPER PERK"),
                                TextFont {
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            card.spawn((
                                PerkCardDescText(slot),
                                Text::new("Stackable power-up!"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.95, 0.96, 0.99)),
                            ));
                        });
                }
            });
        });
}

pub(crate) fn spawn_showcase_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Compact mid-battle Weapon / Boss mini-showroom card (stays open until dismissed;
    // tapping the card or "SHOW DETAILS" opens the full interactive view).
    commands
        .spawn((
            ShowcaseOverlay,
            GlobalZIndex(48),
            UiTransform::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(14.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.54)),
        ))
        .with_children(|root| {
            root.spawn((
                ShowcaseCard,
                UiTransform::default(),
                super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                Node {
                    width: Val::Percent(88.0),
                    max_width: Val::Px(340.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
            ))
            .observe(
                |_click: On<PointerClick>,
                 showcase: Res<ShowcasePause>,
                 mut showroom: ResMut<ShowroomModal>| {
                    if !showcase.active || showcase.age < 0.25 {
                        return;
                    }
                    match showcase.kind {
                        Some(ShowcaseKind::Weapon(w)) => {
                            showroom.mode = ShowroomMode::WeaponShowcase(w);
                        }
                        Some(ShowcaseKind::Boss(b)) => {
                            showroom.mode = ShowroomMode::SingleEnemy(UnitKind::Boss(b));
                        }
                        None => return,
                    }
                    showroom.yaw = 0.35;
                    showroom.pitch = 0.08;
                    showroom.zoom = 1.0;
                    showroom.yaw_velocity = 0.0;
                    showroom.dragging = false;
                    showroom.auto_spin = true;
                    showroom.open = true;
                },
            )
            .with_children(|card| {
                // Header row: category badge + role/tier pill
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        ShowcaseBadgeText,
                        Text::new("NEW WEAPON"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.88, 0.38)),
                    ));
                    hdr.spawn((
                        ShowcaseRolePill,
                        super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                        Node {
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                            ..default()
                        },
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ShowcaseRoleText,
                            Text::new("TIER 2"),
                            TextFont {
                                font_size: FontSize::Px(10.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.40)),
                        ));
                    });
                });

                // Main horizontal preview: 74x74 painted portrait + name + concise description
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|body| {
                    body.spawn((
                        ShowcasePortraitImage,
                        ImageNode::new(ui_assets.weapon_sh_blaster.clone()),
                        Node {
                            width: Val::Px(74.0),
                            height: Val::Px(74.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    body.spawn(Node {
                        flex_grow: 1.0,
                        min_width: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn((
                            ShowcaseTitleText,
                            Text::new("grep 3-Way"),
                            TextFont {
                                font_size: FontSize::Px(17.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.42, 0.96, 1.0)),
                        ));
                        info.spawn((
                            ShowcaseDescText,
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.95, 1.0)),
                        ));
                    });
                });

                // Action buttons: SHOW DETAILS + CONTINUE
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|btns| {
                    btns.spawn((
                        super::sliced_chrome_axes(
                            ui_assets.chrome_btn_secondary.clone(),
                            24.0,
                            16.0,
                        ),
                        Node {
                            flex_grow: 1.0,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)),
                            ..default()
                        },
                    ))
                    .observe(
                        |mut click: On<PointerClick>,
                         showcase: Res<ShowcasePause>,
                         mut showroom: ResMut<ShowroomModal>| {
                            click.propagate(false);
                            if !showcase.active || showcase.age < 0.25 {
                                return;
                            }
                            match showcase.kind {
                                Some(ShowcaseKind::Weapon(w)) => {
                                    showroom.mode = ShowroomMode::WeaponShowcase(w);
                                }
                                Some(ShowcaseKind::Boss(b)) => {
                                    showroom.mode = ShowroomMode::SingleEnemy(UnitKind::Boss(b));
                                }
                                None => return,
                            }
                            showroom.yaw = 0.35;
                            showroom.pitch = 0.08;
                            showroom.zoom = 1.0;
                            showroom.yaw_velocity = 0.0;
                            showroom.dragging = false;
                            showroom.auto_spin = true;
                            showroom.open = true;
                        },
                    )
                    .with_children(|b| {
                        b.spawn((
                            ShowcaseInspectBtnText,
                            Text::new("SHOW DETAILS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    btns.spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 24.0, 16.0),
                        Node {
                            flex_grow: 1.0,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)),
                            ..default()
                        },
                    ))
                    .observe(
                        |mut click: On<PointerClick>, mut showcase: ResMut<ShowcasePause>| {
                            click.propagate(false);
                            if showcase.active && showcase.age >= 0.25 {
                                showcase.dismiss();
                            }
                        },
                    )
                    .with_children(|b| {
                        b.spawn((
                            ShowcaseContinueText,
                            Text::new("CONTINUE"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
            });
        });
}

pub(crate) fn spawn_match_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Scrollable Victory / Kernel Panic / Pause overlay with post-stage Mini Enemy Showroom
    // and painted icons on Endless Kernel Module draft cards!
    commands
        .spawn((
            MatchOverlay,
            GlobalZIndex(40),
            UiTransform::default(),
            ScrollPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(26.0)),
                overflow: Overflow::scroll_y(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.86)),
        ))
        .observe(
            |drag: On<PointerDrag>,
             mut ov_q: Query<(&mut ScrollPosition, &ComputedNode), With<MatchOverlay>>| {
                if let Ok((mut sp, computed)) = ov_q.single_mut() {
                    let max_y = ((computed.content_size.y - computed.size.y)
                        * computed.inverse_scale_factor)
                        .max(0.0);
                    sp.y = (sp.y - drag.delta.y).clamp(0.0, max_y);
                }
            },
        )
        .with_children(|overlay| {
            overlay.spawn((
                MatchOverlayTitle,
                Text::new("WAVES CLEARED!"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 1.0, 0.65)),
            ));

            // Visual Rating Stars + Kills / Coins / Team-Up summary pills!
            overlay
                .spawn((
                    MatchStatsSummaryBar,
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|bar| {
                    // 3 sculpted stars (center star raised and larger for Victory!)
                    bar.spawn((
                        VictoryStarsRow,
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::FlexEnd,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(12.0),
                            display: Display::None,
                            ..default()
                        },
                    ))
                    .with_children(|stars_row| {
                        for idx in 0..3_u8 {
                            let is_center = idx == 1;
                            let size = if is_center { 46.0 } else { 36.0 };
                            let bottom_margin = if is_center { 6.0 } else { 0.0 };
                            stars_row.spawn((
                                VictoryStarIcon(idx),
                                ImageNode::new(ui_assets.icon_star_empty.clone()),
                                Node {
                                    width: Val::Px(size),
                                    height: Val::Px(size),
                                    margin: UiRect::bottom(Val::Px(bottom_margin)),
                                    ..default()
                                },
                            ));
                        }
                    });

                    // Row of 3 compact painted pills: Kills | Coins | Team-Up
                    bar.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|pills| {
                        pills
                            .spawn((
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_pill_badge.clone(),
                                    22.0,
                                    12.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                            ))
                            .with_children(|p| {
                                p.spawn((
                                    ImageNode::new(ui_assets.icon_atk.clone()),
                                    Node {
                                        width: Val::Px(18.0),
                                        height: Val::Px(18.0),
                                        ..default()
                                    },
                                ));
                                p.spawn((
                                    MatchKillsText,
                                    Text::new("0"),
                                    TextFont {
                                        font_size: FontSize::Px(15.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(1.0, 0.72, 0.62)),
                                ));
                            });

                        pills
                            .spawn((
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_pill_badge.clone(),
                                    22.0,
                                    12.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                            ))
                            .with_children(|p| {
                                p.spawn((
                                    ImageNode::new(ui_assets.icon_commit.clone()),
                                    Node {
                                        width: Val::Px(18.0),
                                        height: Val::Px(18.0),
                                        ..default()
                                    },
                                ));
                                p.spawn((
                                    MatchCoinsText,
                                    Text::new("+0"),
                                    TextFont {
                                        font_size: FontSize::Px(15.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(1.0, 0.88, 0.36)),
                                ));
                            });

                        pills
                            .spawn((
                                MatchTeamUpPill,
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_pill_badge.clone(),
                                    22.0,
                                    12.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    display: Display::None,
                                    ..default()
                                },
                            ))
                            .with_children(|p| {
                                p.spawn((
                                    ImageNode::new(ui_assets.icon_bolt.clone()),
                                    Node {
                                        width: Val::Px(16.0),
                                        height: Val::Px(16.0),
                                        ..default()
                                    },
                                ));
                                p.spawn((
                                    MatchTeamUpDmgText,
                                    Text::new("0"),
                                    TextFont {
                                        font_size: FontSize::Px(14.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.46, 0.94, 1.0)),
                                ));
                                p.spawn((
                                    ImageNode::new(ui_assets.icon_atk.clone()),
                                    Node {
                                        width: Val::Px(15.0),
                                        height: Val::Px(15.0),
                                        margin: UiRect::left(Val::Px(4.0)),
                                        ..default()
                                    },
                                ));
                                p.spawn((
                                    MatchTeamUpKillsText,
                                    Text::new("0"),
                                    TextFont {
                                        font_size: FontSize::Px(14.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(1.0, 0.80, 0.44)),
                                ));
                            });
                    });

                    // Compact Score + Timestamp + optional Player Name + Ranking shortcut row
                    bar.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|meta_row| {
                        meta_row
                            .spawn((
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_pill_badge.clone(),
                                    22.0,
                                    12.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|p| {
                                p.spawn((
                                    MatchRunScoreText,
                                    Text::new("SCORE: 0"),
                                    TextFont {
                                        font_size: FontSize::Px(13.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.96, 0.90, 0.44)),
                                ));
                            });

                        meta_row
                            .spawn((
                                PlayerNameFieldBox,
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_card_frame.clone(),
                                    20.0,
                                    12.0,
                                ),
                                Node {
                                    min_width: Val::Px(190.0),
                                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ))
                            .observe(
                                |_click: On<PointerClick>,
                                 mut name_input: ResMut<NameInputState>| {
                                    if crate::settings::has_platform_text_input_prompt() {
                                        name_input.editing = true;
                                        name_input.prompt_requested = true;
                                    } else if name_input.editing {
                                        name_input.editing = false;
                                        name_input.prompt_requested = false;
                                    } else {
                                        name_input.editing = true;
                                        name_input.prompt_requested = true;
                                    }
                                },
                            )
                            .with_children(|field| {
                                field.spawn((
                                    PlayerNameFieldText,
                                    Text::new("Name (optional): tap to edit"),
                                    TextFont {
                                        font_size: FontSize::Px(12.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.90, 0.95, 1.0)),
                                ));
                            });

                        meta_row
                            .spawn((
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_btn_gold.clone(),
                                    22.0,
                                    14.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(5.0),
                                    ..default()
                                },
                            ))
                            .observe(
                                |_click: On<PointerClick>,
                                 mut active_tab: ResMut<RepositoryActiveTab>,
                                 mut repo_open: ResMut<RepositoryMenuOpen>| {
                                    active_tab.0 = RepoTab::Scores;
                                    repo_open.0 = true;
                                },
                            )
                            .with_children(|btn| {
                                btn.spawn((
                                    ImageNode::new(ui_assets.icon_star.clone()),
                                    Node {
                                        width: Val::Px(14.0),
                                        height: Val::Px(14.0),
                                        ..default()
                                    },
                                ));
                                btn.spawn((
                                    LocalizedLabel(UiKey::TabScores),
                                    Text::new("RANKING"),
                                    TextFont {
                                        font_size: FontSize::Px(12.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.16, 0.08, 0.02)),
                                ));
                            });
                    });
                });

            // Post-stage Security Debrief / Linux Field Notes card (shown on Victory!).
            overlay
                .spawn((
                    VictoryDebriefBox,
                    super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                    Node {
                        width: Val::Percent(94.0),
                        max_width: Val::Px(640.0),
                        padding: UiRect::axes(Val::Px(28.0), Val::Px(24.0)),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|box_node| {
                    box_node.spawn((
                        VictoryDebriefText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.95, 1.0)),
                    ));
                });

            // Post-Stage Mini Enemy & Weapon Strip (click any card to open full details!)
            overlay
                .spawn((
                    StageMiniShowroomBox,
                    super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                    Node {
                        width: Val::Percent(94.0),
                        max_width: Val::Px(640.0),
                        padding: UiRect::axes(Val::Px(28.0), Val::Px(24.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|mini| {
                    mini.spawn((
                        StageMiniShowroomTitle,
                        Text::new("ENEMIES · TAP FOR DETAILS"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.92, 1.0)),
                    ));

                    mini.spawn((
                        StageMiniShowroomStrip,
                        ScrollPosition::default(),
                        bevy::picking::hover::Hovered::default(),
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            overflow: Overflow::scroll_x(),
                            column_gap: Val::Px(8.0),
                            padding: UiRect::bottom(Val::Px(4.0)),
                            ..default()
                        },
                    ))
                    .observe(|mut start: On<PointerDragStart>| {
                        start.propagate(false);
                    })
                    .observe(
                        |mut drag: On<PointerDrag>,
                         mut strip_q: Query<
                            (&mut ScrollPosition, &ComputedNode),
                            With<StageMiniShowroomStrip>,
                        >| {
                            drag.propagate(false);
                            if let Ok((mut sp, computed)) = strip_q.single_mut() {
                                let max_x = ((computed.content_size.x - computed.size.x)
                                    * computed.inverse_scale_factor)
                                    .max(0.0);
                                sp.x = (sp.x - drag.delta.x).clamp(0.0, max_x);
                            }
                        },
                    )
                    .observe(|mut end: On<PointerDragEnd>| {
                        end.propagate(false);
                    })
                    .with_children(|strip| {
                        for slot in 0..12_usize {
                            strip
                                .spawn((
                                    StageMiniEnemyCard(slot),
                                    super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
                                    Node {
                                        width: Val::Px(108.0),
                                        padding: UiRect::all(Val::Px(14.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(4.0),
                                        flex_shrink: 0.0,
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .observe(
                                    move |_click: On<PointerClick>,
                                          stats: Res<MatchStats>,
                                          mut showroom: ResMut<ShowroomModal>| {
                                        if let Some(&kind) = stats.stage_enemies.get(slot) {
                                            showroom.mode = ShowroomMode::SingleEnemy(kind);
                                            showroom.yaw = 0.35;
                                            showroom.pitch = 0.08;
                                            showroom.zoom = 1.0;
                                            showroom.auto_spin = true;
                                            showroom.open = true;
                                        }
                                    },
                                )
                                .with_children(|card| {
                                    card.spawn((
                                        StageMiniEnemyPortrait(slot),
                                        ImageNode::new(ui_assets.portrait_drone.clone()),
                                        Node {
                                            width: Val::Px(54.0),
                                            height: Val::Px(54.0),
                                            ..default()
                                        },
                                    ));
                                    card.spawn((
                                        StageMiniEnemyName(slot),
                                        Text::new("Enemy"),
                                        TextFont {
                                            font_size: FontSize::Px(10.0),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                        }
                    });

                    // Newly gathered weapons strip (click any weapon to open details!)
                    mini.spawn((
                        StageMiniWeaponsBox,
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            display: Display::None,
                            ..default()
                        },
                    ))
                    .with_children(|wbox| {
                        wbox.spawn((
                            StageMiniWeaponsTitle,
                            Text::new("WEAPONS · TAP FOR DETAILS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.38)),
                        ));
                        wbox.spawn((
                            StageMiniWeaponsStrip,
                            ScrollPosition::default(),
                            bevy::picking::hover::Hovered::default(),
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                overflow: Overflow::scroll_x(),
                                column_gap: Val::Px(8.0),
                                padding: UiRect::bottom(Val::Px(4.0)),
                                ..default()
                            },
                        ))
                        .observe(|mut start: On<PointerDragStart>| {
                            start.propagate(false);
                        })
                        .observe(
                            |mut drag: On<PointerDrag>,
                             mut strip_q: Query<
                                (&mut ScrollPosition, &ComputedNode),
                                With<StageMiniWeaponsStrip>,
                            >| {
                                drag.propagate(false);
                                if let Ok((mut sp, computed)) = strip_q.single_mut() {
                                    let max_x = ((computed.content_size.x - computed.size.x)
                                        * computed.inverse_scale_factor)
                                        .max(0.0);
                                    sp.x = (sp.x - drag.delta.x).clamp(0.0, max_x);
                                }
                            },
                        )
                        .observe(|mut end: On<PointerDragEnd>| {
                            end.propagate(false);
                        })
                        .with_children(|strip| {
                            for slot in 0..6_usize {
                                strip
                                    .spawn((
                                        StageMiniWeaponCard(slot),
                                        super::sliced_chrome(
                                            ui_assets.chrome_card_frame.clone(),
                                            16.0,
                                        ),
                                        Node {
                                            width: Val::Px(108.0),
                                            padding: UiRect::all(Val::Px(14.0)),
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            row_gap: Val::Px(4.0),
                                            flex_shrink: 0.0,
                                            display: Display::None,
                                            ..default()
                                        },
                                    ))
                                    .observe(
                                        move |_click: On<PointerClick>,
                                              stats: Res<MatchStats>,
                                              mut showroom: ResMut<ShowroomModal>| {
                                            if let Some(&weapon) = stats.stage_weapons.get(slot) {
                                                showroom.mode =
                                                    ShowroomMode::WeaponShowcase(weapon);
                                                showroom.yaw = 0.35;
                                                showroom.pitch = 0.08;
                                                showroom.zoom = 1.0;
                                                showroom.yaw_velocity = 0.0;
                                                showroom.dragging = false;
                                                showroom.auto_spin = true;
                                                showroom.open = true;
                                            }
                                        },
                                    )
                                    .with_children(|card| {
                                        card.spawn((
                                            StageMiniWeaponPortrait(slot),
                                            ImageNode::new(ui_assets.weapon_sh_blaster.clone()),
                                            Node {
                                                width: Val::Px(54.0),
                                                height: Val::Px(54.0),
                                                ..default()
                                            },
                                        ));
                                        card.spawn((
                                            StageMiniWeaponName(slot),
                                            Text::new("Weapon"),
                                            TextFont {
                                                font_size: FontSize::Px(10.0),
                                                ..default()
                                            },
                                            TextColor(Color::WHITE),
                                        ));
                                    });
                            }
                        });
                    });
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
                            super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 20.0),
                            Node {
                                width: Val::Px(234.0),
                                padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            },
                        ))
                        .observe(
                            move |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                queue.pick_draft_module = Some(idx);
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                DraftModuleIcon(idx),
                                ImageNode::new(ui_assets.perk_ricochet.clone()),
                                Node {
                                    width: Val::Px(42.0),
                                    height: Val::Px(42.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                DraftModuleBtnText(idx),
                                Text::new("MODULE"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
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
                        super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 24.0, 16.0),
                        Node {
                            padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.0),
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>,
                         profile: Res<SaveProfile>,
                         endless: Res<EndlessRunState>,
                         mut queue: ResMut<StageActionQueue>| {
                            if endless.active {
                                queue.pick_draft_module = Some(0);
                            } else if profile.current_stage >= 14 {
                                queue.start_endless = true;
                            } else {
                                queue.load_stage = Some(profile.current_stage + 1);
                            }
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            NextStageButtonText,
                            Text::new("NEXT STAGE"),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        btn.spawn((
                            ImageNode::new(ui_assets.icon_arrow_forward.clone()),
                            Node {
                                width: Val::Px(16.0),
                                height: Val::Px(16.0),
                                ..default()
                            },
                        ));
                    });

                    row.spawn((
                        super::sliced_chrome_axes(
                            ui_assets.chrome_btn_secondary.clone(),
                            24.0,
                            16.0,
                        ),
                        Node {
                            padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)),
                            ..default()
                        },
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
                        super::sliced_chrome_axes(ui_assets.chrome_btn_gold.clone(), 24.0, 16.0),
                        Node {
                            padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)),
                            ..default()
                        },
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
                            TextColor(Color::srgb(0.16, 0.08, 0.02)),
                        ));
                    });

                    row.spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_danger.clone(), 24.0, 16.0),
                        Node {
                            padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)),
                            ..default()
                        },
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
}

pub(crate) fn spawn_intro_modal(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            IntroOverlay,
            UiTransform::default(),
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
                    super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                    Node {
                        width: Val::Percent(92.0),
                        max_width: Val::Px(540.0),
                        max_height: Val::Vh(86.0),
                        padding: UiRect::axes(Val::Px(30.0), Val::Px(26.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    card.spawn((
                        LocalizedLabel(UiKey::HowToPlayBtn),
                        Text::new("HOW TO PLAY"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.46, 0.94, 1.0)),
                    ));
                    card.spawn((
                        super::ScrollableMenuViewport,
                        ScrollPosition::default(),
                        Node {
                            width: Val::Percent(100.0),
                            flex_shrink: 1.0,
                            min_height: Val::Px(0.0),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .observe(
                        |drag: On<bevy::picking::events::PointerDrag>,
                         mut scroll_q: Query<
                            (&mut ScrollPosition, &ComputedNode),
                            With<super::ScrollableMenuViewport>,
                        >| {
                            if let Ok((mut sp, computed)) = scroll_q.get_mut(drag.event_target()) {
                                let max_scroll = ((computed.content_size.y - computed.size.y)
                                    .max(0.0))
                                    * computed.inverse_scale_factor;
                                sp.y = (sp.y - drag.delta.y).clamp(0.0, max_scroll);
                            }
                        },
                    )
                    .with_children(|scroll| {
                        scroll.spawn((
                            IntroBodyText,
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.95, 1.0)),
                        ));
                    });
                    card.spawn(Node {
                        margin: UiRect::top(Val::Px(6.0)),
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(10.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_primary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                padding: UiRect::axes(Val::Px(26.0), Val::Px(13.0)),
                                ..default()
                            },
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
                                Text::new("LET'S GO!"),
                                TextFont {
                                    font_size: FontSize::Px(16.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });

                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_secondary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                padding: UiRect::axes(Val::Px(26.0), Val::Px(13.0)),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             mut intro: ResMut<IntroModalOpen>,
                             mut queue: ResMut<StageActionQueue>| {
                                intro.0 = false;
                                queue.start_tutorial = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::PlayTutorialBtn),
                                Text::new("WARM-UP"),
                                TextFont {
                                    font_size: FontSize::Px(15.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });
                });
        });
}

pub(crate) fn spawn_distro_wheel_modal(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            DistroWheelOverlay,
            UiTransform::default(),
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
                    super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                    Node {
                        width: Val::Percent(92.0),
                        max_width: Val::Px(540.0),
                        padding: UiRect::axes(Val::Px(30.0), Val::Px(26.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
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
                                super::sliced_chrome_axes(
                                    ui_assets.chrome_pill_badge.clone(),
                                    22.0,
                                    12.0,
                                ),
                                Node {
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                                    ..default()
                                },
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
                        TextColor(Color::srgb(0.84, 0.92, 1.0)),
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
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_gold.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                padding: UiRect::axes(Val::Px(26.0), Val::Px(13.0)),
                                ..default()
                            },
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
                                TextColor(Color::srgb(0.16, 0.08, 0.02)),
                            ));
                        });

                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_primary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                padding: UiRect::axes(Val::Px(26.0), Val::Px(13.0)),
                                ..default()
                            },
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

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct MiniShowroomQueries<'w, 's> {
    pub box_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    pub title_q: Query<
        'w,
        's,
        (&'static mut Text, &'static mut Node),
        (
            With<StageMiniShowroomTitle>,
            (
                Without<StageMiniWeaponsTitle>,
                Without<AchievementToastText>,
                Without<MatchOverlayTitle>,
                Without<NextStageButtonText>,
                Without<DraftModuleBtnText>,
                Without<StageMiniEnemyName>,
                Without<StageMiniWeaponName>,
            ),
            (
                Without<StageMiniShowroomBox>,
                Without<StageMiniWeaponsBox>,
                Without<MatchOverlay>,
                Without<AchievementToastBox>,
                Without<NextStageButton>,
                Without<DraftModuleRow>,
                Without<StageMiniEnemyCard>,
                Without<StageMiniWeaponCard>,
            ),
        ),
    >,
    pub card_q: Query<
        'w,
        's,
        (
            &'static StageMiniEnemyCard,
            &'static mut Node,
            &'static mut ImageNode,
        ),
        (
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniWeaponCard>,
            Without<StageMiniEnemyPortrait>,
            Without<StageMiniWeaponPortrait>,
            Without<DraftModuleIcon>,
        ),
    >,
    pub portrait_q: Query<
        'w,
        's,
        (&'static StageMiniEnemyPortrait, &'static mut ImageNode),
        (
            Without<DraftModuleIcon>,
            Without<StageMiniWeaponPortrait>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    pub name_q: Query<
        'w,
        's,
        (&'static StageMiniEnemyName, &'static mut Text),
        (
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniWeaponName>,
        ),
    >,
    pub weapons_box_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<StageMiniWeaponsBox>,
            Without<StageMiniShowroomBox>,
            Without<StageMiniShowroomTitle>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    pub weapons_title_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<StageMiniWeaponsTitle>,
            Without<StageMiniShowroomTitle>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniEnemyName>,
            Without<StageMiniWeaponName>,
        ),
    >,
    pub weapon_card_q: Query<
        'w,
        's,
        (
            &'static StageMiniWeaponCard,
            &'static mut Node,
            &'static mut ImageNode,
        ),
        (
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniEnemyPortrait>,
            Without<StageMiniWeaponPortrait>,
            Without<DraftModuleIcon>,
        ),
    >,
    pub weapon_portrait_q: Query<
        'w,
        's,
        (&'static StageMiniWeaponPortrait, &'static mut ImageNode),
        (
            Without<DraftModuleIcon>,
            Without<StageMiniEnemyPortrait>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    pub weapon_name_q: Query<
        'w,
        's,
        (&'static StageMiniWeaponName, &'static mut Text),
        (
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniEnemyName>,
        ),
    >,
    pub draft_icon_q: Query<
        'w,
        's,
        (&'static DraftModuleIcon, &'static mut ImageNode),
        (
            Without<StageMiniEnemyPortrait>,
            Without<StageMiniWeaponPortrait>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct OverlayRes<'w> {
    stats: Res<'w, MatchStats>,
    state: Res<'w, State<MatchState>>,
    profile: Res<'w, SaveProfile>,
    endless: Res<'w, EndlessRunState>,
    active_lang: Res<'w, ActiveLanguage>,
    repo_open: Res<'w, RepositoryMenuOpen>,
    showroom: Res<'w, ShowroomModal>,
    ui_assets: Res<'w, UiAssets>,
    toasts: Res<'w, AchievementToastQueue>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_overlay_and_toasts(
    res: OverlayRes,
    mut mini: MiniShowroomQueries,
    mut toast_box_q: Query<
        &mut Node,
        (
            With<AchievementToastBox>,
            Without<MatchOverlay>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    mut toast_text_q: Query<
        &mut Text,
        (
            With<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<StageMiniEnemyName>,
            Without<StageMiniWeaponName>,
        ),
    >,
    mut overlay_q: Query<
        &mut Node,
        (
            With<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    mut next_stage_q: Query<
        &mut Node,
        (
            With<NextStageButton>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<DraftModuleRow>,
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    mut draft_row_q: Query<
        &mut Node,
        (
            With<DraftModuleRow>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<StageMiniShowroomBox>,
            Without<StageMiniWeaponsBox>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyCard>,
            Without<StageMiniWeaponCard>,
        ),
    >,
    mut overlay_title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<MatchOverlayTitle>,
            Without<AchievementToastText>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<StageMiniEnemyName>,
            Without<StageMiniWeaponName>,
        ),
    >,
    mut next_btn_text_q: Query<
        &mut Text,
        (
            With<NextStageButtonText>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<DraftModuleBtnText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<StageMiniEnemyName>,
            Without<StageMiniWeaponName>,
        ),
    >,
    mut draft_btn_texts_q: Query<
        (&DraftModuleBtnText, &mut Text),
        (
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniWeaponsTitle>,
            Without<StageMiniEnemyName>,
            Without<StageMiniWeaponName>,
        ),
    >,
) {
    let lang = res.active_lang.lang;
    let is_de = res.active_lang.is_de();

    if let Ok(mut box_node) = toast_box_q.single_mut() {
        if let Some((ref title, reward, _)) = res.toasts.active {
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
        let cur_state = *res.state.get();
        let show_overlay = !res.repo_open.0
            && !res.showroom.open
            && !matches!(cur_state, MatchState::Playing | MatchState::Title);
        overlay_node.display = if show_overlay {
            Display::Flex
        } else {
            Display::None
        };

        let is_victory = cur_state == MatchState::Victory;
        let has_enemies = !res.stats.stage_enemies.is_empty();
        let has_weapons = !res.stats.stage_weapons.is_empty();
        let show_mini = matches!(cur_state, MatchState::Victory | MatchState::KernelPanic)
            && (has_enemies || has_weapons);
        let show_draft = is_victory && res.endless.active && res.endless.pending_draft.is_some();

        if let Ok(mut mini_node) = mini.box_q.single_mut() {
            mini_node.display = if show_mini {
                Display::Flex
            } else {
                Display::None
            };
        }
        if show_mini {
            if let Ok((mut mini_title, mut title_node)) = mini.title_q.single_mut() {
                title_node.display = if has_enemies {
                    Display::Flex
                } else {
                    Display::None
                };
                **mini_title = if is_de {
                    format!(
                        "GEGNER ({}) · TIPPEN FÜR DETAILS",
                        res.stats.stage_enemies.len()
                    )
                } else {
                    format!(
                        "ENEMIES ({}) · TAP FOR DETAILS",
                        res.stats.stage_enemies.len()
                    )
                };
            }
            for (card, mut node, mut img) in &mut mini.card_q {
                if let Some(&kind) = res.stats.stage_enemies.get(card.0) {
                    node.display = Display::Flex;
                    img.color = enemy_showroom_info(kind).accent.mix(&Color::WHITE, 0.62);
                } else {
                    node.display = Display::None;
                }
            }
            for (p, mut img) in &mut mini.portrait_q {
                if let Some(&kind) = res.stats.stage_enemies.get(p.0) {
                    img.image = res.ui_assets.enemy_portrait(kind);
                }
            }
            for (n, mut text) in &mut mini.name_q {
                if let Some(&kind) = res.stats.stage_enemies.get(n.0) {
                    **text = enemy_showroom_info(kind).name(is_de).to_string();
                }
            }

            if let Ok(mut wbox_node) = mini.weapons_box_q.single_mut() {
                wbox_node.display = if has_weapons {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            if has_weapons {
                if let Ok(mut wtitle) = mini.weapons_title_q.single_mut() {
                    **wtitle = if is_de {
                        format!(
                            "WAFFEN ({}) · TIPPEN FÜR DETAILS",
                            res.stats.stage_weapons.len()
                        )
                    } else {
                        format!(
                            "WEAPONS ({}) · TAP FOR DETAILS",
                            res.stats.stage_weapons.len()
                        )
                    };
                }
                for (card, mut node, mut img) in &mut mini.weapon_card_q {
                    if let Some(&weapon) = res.stats.stage_weapons.get(card.0) {
                        node.display = Display::Flex;
                        img.color = weapon_showroom_info(weapon).accent.mix(&Color::WHITE, 0.65);
                    } else {
                        node.display = Display::None;
                    }
                }
                for (p, mut img) in &mut mini.weapon_portrait_q {
                    if let Some(&weapon) = res.stats.stage_weapons.get(p.0) {
                        img.image = res.ui_assets.weapon_portrait(weapon);
                    }
                }
                for (n, mut text) in &mut mini.weapon_name_q {
                    if let Some(&weapon) = res.stats.stage_weapons.get(n.0) {
                        **text = weapon_showroom_info(weapon).name(is_de).to_string();
                    }
                }
            }
        }

        if let Ok(mut draft_node) = draft_row_q.single_mut() {
            draft_node.display = if show_draft {
                Display::Flex
            } else {
                Display::None
            };
        }

        if let Some(picks) = res.endless.pending_draft {
            for (slot, mut text) in &mut draft_btn_texts_q {
                if let Some(&module) = picks.get(slot.0) {
                    **text = format!(
                        "{}\n{}",
                        module.display_name(),
                        tr_kernel_module_desc(lang, module)
                    );
                }
            }
            for (slot, mut icon) in &mut mini.draft_icon_q {
                if let Some(&module) = picks.get(slot.0) {
                    icon.image = res.ui_assets.kernel_module_icon(module);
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
            **next_text = if !res.endless.active && res.profile.current_stage >= 14 {
                tr(lang, UiKey::EnterEndless).to_string()
            } else {
                tr(lang, UiKey::NextStage).to_string()
            };
        }

        if show_overlay && let Ok((mut title, mut title_color)) = overlay_title_q.single_mut() {
            match cur_state {
                MatchState::Victory => {
                    title_color.0 = Color::srgb(0.42, 0.98, 0.62);
                    if show_draft {
                        **title = if is_de {
                            format!("STAGE {} GESCHAFFT!", res.stats.level_index)
                        } else {
                            format!("STAGE {} CLEARED!", res.stats.level_index)
                        };
                    } else {
                        **title = if is_de {
                            "STAGE GESCHAFFT!".to_string()
                        } else {
                            "STAGE CLEARED!".to_string()
                        };
                    }
                }
                MatchState::KernelPanic => {
                    title_color.0 = Color::srgb(1.0, 0.36, 0.42);
                    if res.endless.active {
                        **title = if is_de {
                            format!("KERNEL PANIC! — Stage {} erreicht", res.stats.level_index)
                        } else {
                            format!("KERNEL PANIC! — Reached Stage {}", res.stats.level_index)
                        };
                    } else {
                        **title = tr(lang, UiKey::KernelPanicTitle).to_string();
                    }
                }
                MatchState::Paused => {
                    title_color.0 = Color::srgb(0.56, 0.88, 1.0);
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
    ui_assets: Res<'w, UiAssets>,
    showcase: ResMut<'w, ShowcasePause>,
    showroom: Res<'w, ShowroomModal>,
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowcaseCardQueries<'w, 's> {
    pub overlay_q: Query<'w, 's, &'static mut Node, With<ShowcaseOverlay>>,
    pub card_q: Query<
        'w,
        's,
        (&'static mut UiTransform, &'static mut ImageNode),
        (
            With<ShowcaseCard>,
            Without<ShowcaseRolePill>,
            Without<ShowcasePortraitImage>,
        ),
    >,
    pub role_pill_q: Query<
        'w,
        's,
        &'static mut ImageNode,
        (
            With<ShowcaseRolePill>,
            Without<ShowcaseCard>,
            Without<ShowcasePortraitImage>,
        ),
    >,
    pub portrait_q: Query<
        'w,
        's,
        &'static mut ImageNode,
        (
            With<ShowcasePortraitImage>,
            Without<ShowcaseCard>,
            Without<ShowcaseRolePill>,
        ),
    >,
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowcaseTextQueries<'w, 's> {
    pub badge_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseInspectBtnText>,
            Without<ShowcaseContinueText>,
        ),
    >,
    pub title_q: Query<
        'w,
        's,
        (&'static mut Text, &'static mut TextColor),
        (
            With<ShowcaseTitleText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseInspectBtnText>,
            Without<ShowcaseContinueText>,
        ),
    >,
    pub role_q: Query<
        'w,
        's,
        (&'static mut Text, &'static mut TextColor),
        (
            With<ShowcaseRoleText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseInspectBtnText>,
            Without<ShowcaseContinueText>,
        ),
    >,
    pub desc_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseDescText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseInspectBtnText>,
            Without<ShowcaseContinueText>,
        ),
    >,
    pub inspect_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseInspectBtnText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseContinueText>,
        ),
    >,
    pub continue_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseContinueText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseInspectBtnText>,
        ),
    >,
}

/// Triggers and animates the compact mid-battle Weapon & Boss mini-showroom card.
/// Stays open until explicitly dismissed via CONTINUE, Space/Enter, or Back; clicking the card
/// or "3D SHOWROOM" opens the full interactive 3D Showroom on top.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showcase_popup(
    mut res: ShowcaseRes,
    mut feedback: MessageReader<SimFeedback>,
    mut cards: ShowcaseCardQueries,
    mut texts: ShowcaseTextQueries,
) {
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
        if let Ok(mut node) = cards.overlay_q.single_mut() {
            node.display = Display::None;
        }
        return;
    }

    let Ok(mut overlay_node) = cards.overlay_q.single_mut() else {
        return;
    };

    if !res.showcase.active || res.showroom.open {
        overlay_node.display = Display::None;
        return;
    }

    let dt = res.time.delta_secs();
    res.showcase.age += dt;

    // Allow keyboard dismiss after a short 0.30s grace period (no auto-close timer!).
    if res.showcase.age >= 0.30
        && (res.keys.just_pressed(KeyCode::Space) || res.keys.just_pressed(KeyCode::Enter))
    {
        res.showcase.dismiss();
        overlay_node.display = Display::None;
        return;
    }

    overlay_node.display = Display::Flex;
    let is_de = res.active_lang.is_de();

    // Crisp uniform zoom pop-in on the compact card so text stays razor sharp!
    let t = (res.showcase.age / 0.24).clamp(0.0, 1.0);
    let zoom = 0.88 + 0.12 * (1.0 - (1.0 - t).powi(3));

    let accent_color = match res.showcase.kind {
        Some(ShowcaseKind::Weapon(w)) => weapon_showroom_info(w).accent,
        Some(ShowcaseKind::Boss(b)) => enemy_showroom_info(UnitKind::Boss(b)).accent,
        None => Color::srgb(0.28, 0.92, 1.0),
    };

    if let Ok((mut tf, mut img)) = cards.card_q.single_mut() {
        tf.scale = Vec2::splat(zoom);
        img.color = accent_color.mix(&Color::WHITE, 0.72);
    }
    if let Ok(mut role_img) = cards.role_pill_q.single_mut() {
        role_img.color = accent_color.mix(&Color::WHITE, 0.55);
    }
    if let Ok(mut insp) = texts.inspect_q.single_mut() {
        **insp = if is_de { "DETAILS" } else { "SHOW DETAILS" }.to_string();
    }
    if let Ok(mut cont) = texts.continue_q.single_mut() {
        **cont = if is_de { "WEITER" } else { "CONTINUE" }.to_string();
    }

    match res.showcase.kind {
        Some(ShowcaseKind::Weapon(weapon)) => {
            let winfo = weapon_showroom_info(weapon);
            if let Ok(mut b) = texts.badge_q.single_mut() {
                **b = if is_de {
                    format!("NEUE WAFFE · TIER {}/5", weapon.tier())
                } else {
                    format!("NEW WEAPON · TIER {}/5", weapon.tier())
                };
            }
            if let Ok((mut t, mut col)) = texts.title_q.single_mut() {
                **t = winfo.name(is_de).to_string();
                col.0 = winfo.accent;
            }
            if let Ok((mut r, mut col)) = texts.role_q.single_mut() {
                **r = winfo.role(is_de).to_string();
                col.0 = winfo.accent;
            }
            if let Ok(mut d) = texts.desc_q.single_mut() {
                **d = format!("{} · {}", winfo.pattern(is_de), winfo.best_against(is_de));
            }
            if let Ok(mut img) = cards.portrait_q.single_mut() {
                img.image = res.ui_assets.weapon_portrait(weapon);
            }
        }
        Some(ShowcaseKind::Boss(boss_kind)) => {
            let unit_kind = UnitKind::Boss(boss_kind);
            let info = enemy_showroom_info(unit_kind);
            if let Ok(mut b) = texts.badge_q.single_mut() {
                **b = if is_de {
                    "WARNUNG: STAGE BOSS!".to_string()
                } else {
                    "WARNING: STAGE BOSS!".to_string()
                };
            }
            if let Ok((mut t, mut col)) = texts.title_q.single_mut() {
                **t = info.name(is_de).to_string();
                col.0 = info.accent;
            }
            if let Ok((mut r, mut col)) = texts.role_q.single_mut() {
                **r = info.role(is_de).to_string();
                col.0 = info.accent;
            }
            if let Ok(mut d) = texts.desc_q.single_mut() {
                **d = format!("{} · {}", info.attack(is_de), info.tip(is_de));
            }
            if let Ok(mut img) = cards.portrait_q.single_mut() {
                img.image = res.ui_assets.enemy_portrait(unit_kind);
            }
        }
        None => {}
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct DebriefRes<'w> {
    state: Res<'w, State<MatchState>>,
    stats: Res<'w, MatchStats>,
    endless: Res<'w, EndlessRunState>,
    profile: Res<'w, SaveProfile>,
    last_run: Res<'w, LastRecordedRun>,
    active_lang: Res<'w, ActiveLanguage>,
    ui_assets: Res<'w, UiAssets>,
    repo_open: Res<'w, RepositoryMenuOpen>,
    showroom: Res<'w, ShowroomModal>,
}

/// Populates the post-stage visual stars/kills/coins/team-up summary bar and the Victory field notes box.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_victory_debrief(
    res: DebriefRes,
    mut summary_bar_q: Query<
        &mut Node,
        (
            With<MatchStatsSummaryBar>,
            Without<VictoryStarsRow>,
            Without<MatchTeamUpPill>,
            Without<VictoryDebriefBox>,
        ),
    >,
    mut stars_row_q: Query<
        &mut Node,
        (
            With<VictoryStarsRow>,
            Without<MatchStatsSummaryBar>,
            Without<MatchTeamUpPill>,
            Without<VictoryDebriefBox>,
        ),
    >,
    mut star_icon_q: Query<(&VictoryStarIcon, &mut ImageNode)>,
    mut kills_q: Query<
        &mut Text,
        (
            With<MatchKillsText>,
            Without<MatchCoinsText>,
            Without<MatchTeamUpDmgText>,
            Without<MatchTeamUpKillsText>,
            Without<VictoryDebriefText>,
            Without<MatchRunScoreText>,
        ),
    >,
    mut coins_q: Query<
        &mut Text,
        (
            With<MatchCoinsText>,
            Without<MatchKillsText>,
            Without<MatchTeamUpDmgText>,
            Without<MatchTeamUpKillsText>,
            Without<VictoryDebriefText>,
            Without<MatchRunScoreText>,
        ),
    >,
    mut teamup_pill_q: Query<
        &mut Node,
        (
            With<MatchTeamUpPill>,
            Without<MatchStatsSummaryBar>,
            Without<VictoryStarsRow>,
            Without<VictoryDebriefBox>,
        ),
    >,
    mut teamup_dmg_q: Query<
        &mut Text,
        (
            With<MatchTeamUpDmgText>,
            Without<MatchKillsText>,
            Without<MatchCoinsText>,
            Without<MatchTeamUpKillsText>,
            Without<VictoryDebriefText>,
            Without<MatchRunScoreText>,
        ),
    >,
    mut teamup_kills_q: Query<
        &mut Text,
        (
            With<MatchTeamUpKillsText>,
            Without<MatchKillsText>,
            Without<MatchCoinsText>,
            Without<MatchTeamUpDmgText>,
            Without<VictoryDebriefText>,
            Without<MatchRunScoreText>,
        ),
    >,
    mut score_q: Query<
        &mut Text,
        (
            With<MatchRunScoreText>,
            Without<MatchKillsText>,
            Without<MatchCoinsText>,
            Without<MatchTeamUpDmgText>,
            Without<MatchTeamUpKillsText>,
            Without<VictoryDebriefText>,
        ),
    >,
    mut box_q: Query<
        &mut Node,
        (
            With<VictoryDebriefBox>,
            Without<MatchStatsSummaryBar>,
            Without<VictoryStarsRow>,
            Without<MatchTeamUpPill>,
        ),
    >,
    mut text_q: Query<
        &mut Text,
        (
            With<VictoryDebriefText>,
            Without<MatchKillsText>,
            Without<MatchCoinsText>,
            Without<MatchTeamUpDmgText>,
            Without<MatchTeamUpKillsText>,
            Without<MatchRunScoreText>,
        ),
    >,
) {
    let cur = *res.state.get();
    let visible = !res.repo_open.0 && !res.showroom.open;
    let show_summary = visible && matches!(cur, MatchState::Victory | MatchState::KernelPanic);
    let show_victory = visible && cur == MatchState::Victory;

    if let Ok(mut node) = summary_bar_q.single_mut() {
        node.display = if show_summary {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut node) = stars_row_q.single_mut() {
        node.display = if show_victory {
            Display::Flex
        } else {
            Display::None
        };
    }
    if show_victory {
        let stars = res.stats.stars_earned.clamp(1, 3);
        for (icon, mut img) in &mut star_icon_q {
            img.image = if icon.0 < stars {
                res.ui_assets.icon_star_filled.clone()
            } else {
                res.ui_assets.icon_star_empty.clone()
            };
        }
    }
    if show_summary {
        if let Ok(mut t) = kills_q.single_mut() {
            **t = format!("{}", res.stats.enemies_defeated);
        }
        if let Ok(mut t) = coins_q.single_mut() {
            **t = format!("+{}", res.stats.commits_earned);
        }
        if let Ok(mut t) = score_q.single_mut() {
            let label = if res.active_lang.is_de() {
                "PUNKTE"
            } else {
                "SCORE"
            };
            if let Some(entry) = res.last_run.0.and_then(|i| res.profile.run_history.get(i)) {
                **t = format!("{label}: {}  ·  {}", entry.score, entry.timestamp);
            } else {
                let fallback =
                    compute_run_score(&res.stats, cur == MatchState::Victory, res.endless.active);
                **t = format!("{label}: {fallback}");
            }
        }
        let teamup_dmg = res.stats.teamup_damage_dealt.round() as u32;
        let has_teamup =
            teamup_dmg > 0 || res.stats.teamup_kills > 0 || res.stats.teamup_activations > 0;
        if let Ok(mut pill) = teamup_pill_q.single_mut() {
            pill.display = if has_teamup {
                Display::Flex
            } else {
                Display::None
            };
        }
        if has_teamup {
            if let Ok(mut t) = teamup_dmg_q.single_mut() {
                **t = format!("{teamup_dmg}");
            }
            if let Ok(mut t) = teamup_kills_q.single_mut() {
                **t = format!("{}", res.stats.teamup_kills);
            }
        }
    }

    if let Ok(mut node) = box_q.single_mut() {
        node.display = if show_victory {
            Display::Flex
        } else {
            Display::None
        };
    }
    if show_victory && let Ok(mut text) = text_q.single_mut() {
        let mission = tr_campaign_progress_debrief(
            res.active_lang.lang,
            res.stats.level_index.max(1),
            res.profile.nodes_liberated(),
            res.endless.active,
        );
        let note = tr_stage_debrief(res.active_lang.lang, res.stats.level_index.max(1));
        **text = format!("{mission}\n\n{note}");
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
            Without<EditorPathBonusText>,
            Without<DistroWheelResultText>,
        ),
    >,
    mut wheel_overlay_q: Query<&mut Node, (With<DistroWheelOverlay>, Without<IntroOverlay>)>,
    mut wheel_graphic_q: Query<&mut UiTransform, With<DistroWheelGraphic>>,
    mut path_btns_q: Query<(&EditorPathBtn, &mut ImageNode)>,
    mut path_bonus_q: Query<
        &mut Text,
        (
            With<EditorPathBonusText>,
            Without<IntroBodyText>,
            Without<DistroWheelResultText>,
        ),
    >,
    mut wheel_result_q: Query<
        &mut Text,
        (
            With<DistroWheelResultText>,
            Without<IntroBodyText>,
            Without<EditorPathBonusText>,
        ),
    >,
) {
    let is_de = res.active_lang.is_de();

    // 1. First-Run / How-To-Play guide modal.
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
            "MISSION — WARUM DU KÄMPFST:\n\
             Malware und Lock-Bots haben 15 Core Nodes über 5 Sektoren gekapert!\n\
             Befreie alle 5 Akte (Boot Highway, Cryo Data Center, Neon Mainframe, Container Dockyard & Quantum Citadel), besiege die 5 Bosse bis zur Cloud Hydra und befreie das System!\n\n\
             WARUM WEITERSPIELEN:\n\
             • Schalte 6 Heroes, permanente Upgrades, coole 3D Tux-Hüte, Schals & 45 Sterne frei.\n\
             • Nach Stage 15 wartet Endless Overdrive mit Mutatoren, Kernel Modules & Highscore-Rangliste.\n\
             • Ab Stage 03 leveln Gegner auf LV.2–LV.5+ hoch und tragen leuchtende Armor Shields (weniger Splash-/Chain-Schaden!). Knacke sie schnell mit Railgun, -O3 Boost-Pfeilen oder Fork-Bombs.\n\n\
             STEUERUNG:\n\
             • Ziehen (Touch/Maus) oder A / D / Pfeiltasten zum Steuern — dein Team feuert automatisch.\n\
             • Blaue Tore (+N, x2) vergrößern dein Team; rote Tore & Fallen meiden!\n\
             • Schieße auf blaue Waffenkisten für stärkere Blaster und auf Wände für Bonus-Treffer.\n\
             • Kurzes Tippen/Klicken auf Gegner (oder BOMB / R) wirft eine splitternde Fork-Bomb!\n\
             • Schüsse durch leuchtende cyanfarbene -O3 Pfeile werden übertaktet (+50% DMG & knacken Armor).\n\
             • Drücke Q (oder Schild-Button) für 4s Vollschutz; rette blockierende Autos per RESCUE!"
        } else {
            "MISSION — WHY YOU FIGHT:\n\
             Malware and Lock-Bots hijacked 15 Core Nodes across 5 Sectors!\n\
             Fight through all 5 Acts (Boot Highway, Cryo Data Center, Neon Mainframe, Container Dockyard & Quantum Citadel), defeat all 5 Bosses up to the Cloud Hydra, and free the system!\n\n\
             WHY KEEP PLAYING:\n\
             • Unlock 6 Heroes, permanent Upgrades, 3D Tux Hats, Scarves & 45 Gold Stars.\n\
             • After Stage 15, conquer Endless Overdrive with Mutators, Kernel Modules & High Score Ranking.\n\
             • From Stage 03 onward, enemies level up (LV.2–LV.5+) with glowing Armor Shields that resist splash/chain damage! Crack them fast with Railgun, -O3 Boost pads, or Fork-Bombs.\n\n\
             CONTROLS:\n\
             • Drag (Touch/Mouse) or press A / D / Arrows to steer — your squad auto-fires.\n\
             • Pass through blue Gates (+N, x2) to grow your squad; avoid red Gates and traps!\n\
             • Shoot glowing blue Weapon Crates for stronger blasters and break walls for bonus blasts.\n\
             • Quick-tap/click enemies (or hit BOMB / R) to lob a splitting Fork-Bomb!\n\
             • Fire through glowing cyan -O3 arrows to overclock shots (+50% DMG & shred armor).\n\
             • Tap Shield (or press Q) for 4s full protection; sideline blocking cars with RESCUE!"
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
    for (btn, mut img) in &mut path_btns_q {
        img.color = if btn.0 == active_path {
            Color::srgb(1.0, 0.96, 0.72)
        } else {
            Color::srgb(0.68, 0.74, 0.84)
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct PerkDraftRes<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    active_lang: Res<'w, ActiveLanguage>,
    stats: Res<'w, MatchStats>,
    ui_assets: Res<'w, UiAssets>,
    profile: ResMut<'w, SaveProfile>,
    draft: ResMut<'w, tuxfighter_sim::components::WavePerkDraft>,
    perks: ResMut<'w, tuxfighter_sim::components::RunPerks>,
    garrison: ResMut<'w, DefenseGarrison>,
    toasts: ResMut<'w, AchievementToastQueue>,
    feedback: MessageWriter<'w, SimFeedback>,
}

/// Syncs the between-wave 3..5-card visual Perk Draft modal (clickable + keys 1..=5), updates the
/// Title screen's live Next-Unlock Reward Goal pill, and auto-unlocks/equips 3D Tux Hats!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_perk_draft_and_fun_ui(
    mut res: PerkDraftRes,
    mut last_match_kills: Local<u32>,
    mut overlay_q: Query<&mut Node, (With<PerkDraftOverlay>, Without<PerkCardSlot>)>,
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
    mut goal_icon_q: Query<
        &mut ImageNode,
        (
            With<TitleNextGoalIcon>,
            Without<PerkCardSlot>,
            Without<PerkCardIcon>,
        ),
    >,
    mut card_slot_q: Query<
        (&PerkCardSlot, &mut Node, &mut ImageNode),
        (
            Without<PerkDraftOverlay>,
            Without<PerkCardIcon>,
            Without<TitleNextGoalIcon>,
        ),
    >,
    mut card_icon_q: Query<
        (&PerkCardIcon, &mut ImageNode),
        (Without<PerkCardSlot>, Without<TitleNextGoalIcon>),
    >,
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
    let is_de = res.active_lang.is_de();

    // 1. Track live enemy defeats into persistent lifetime_enemies_defeated & auto-unlock Tux Hats!
    if res.stats.enemies_defeated < *last_match_kills {
        *last_match_kills = res.stats.enemies_defeated;
    } else if res.stats.enemies_defeated > *last_match_kills {
        let delta = res.stats.enemies_defeated - *last_match_kills;
        *last_match_kills = res.stats.enemies_defeated;
        res.profile.lifetime_enemies_defeated =
            res.profile.lifetime_enemies_defeated.saturating_add(delta);
        let newly = res.profile.sync_hat_unlocks();
        if !newly.is_empty() {
            save_profile(&res.profile);
            for hat in newly {
                let title = if is_de {
                    format!("NEUER TUX-HUT: {}!", hat.display_name(true))
                } else {
                    format!("NEW TUX HAT: {}!", hat.display_name(false))
                };
                res.toasts.pending.push_back((title, 0));
                res.toasts.chime_requested = true;
            }
        }
    }

    // 2. Sync the motivating Next-Unlock Goal pill on the Title screen!
    if let Ok(mut goal_text) = goal_q.single_mut() {
        **goal_text = res.profile.next_unlock_goal(is_de);
    }
    if let Ok(mut goal_icon) = goal_icon_q.single_mut() {
        let kills = res.profile.lifetime_enemies_defeated;
        let stars = res.profile.total_stars();
        goal_icon.image = if kills < 15 || (stars >= 1 && kills < 50) {
            res.ui_assets.icon_atk.clone()
        } else {
            res.ui_assets.icon_star_filled.clone()
        };
    }

    // 3. Sync & handle the between-wave 3..5-card visual Perk Draft modal!
    if let Ok(mut node) = overlay_q.single_mut() {
        node.display = if res.draft.active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !res.draft.active {
        return;
    }

    // Keyboard shortcuts 1..=5 for instant desktop/Steam Deck selection!
    let key_pick = if res.keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if res.keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if res.keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if res.keys.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else if res.keys.just_pressed(KeyCode::Digit5) {
        Some(4)
    } else {
        None
    };
    if let Some(slot) = key_pick
        && let Some(&kind) = res.draft.choices.get(slot)
    {
        res.perks.picked.push(kind);
        if kind == tuxfighter_sim::components::RunPerkKind::GiantTuxSquad {
            res.garrison.active_count = (res.garrison.active_count + 2).min(res.garrison.max_slots);
        }
        res.feedback.write(SimFeedback::PerkPicked { kind });
        res.draft.close();
        return;
    }

    let count = res.draft.choices.len().max(1);
    if let Ok(mut hdr) = header_q.single_mut() {
        let key_hint: String = (1..=count)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(" / ");
        **hdr = if is_de {
            format!(
                "WELLE {} GESCHAFFT! WÄHLE EIN SUPER-PERK! ({key_hint})",
                res.draft.wave_completed
            )
        } else {
            format!(
                "WAVE {} CLEARED! PICK A SUPER PERK! ({key_hint})",
                res.draft.wave_completed
            )
        };
    }

    for (slot, mut node, mut img) in &mut card_slot_q {
        if let Some(&kind) = res.draft.choices.get(slot.0) {
            node.display = Display::Flex;
            let (r, g, b) = kind.card_rgb();
            img.color = Color::srgb(r, g, b).mix(&Color::WHITE, 0.58);
        } else {
            node.display = Display::None;
        }
    }
    for (slot, mut img) in &mut card_icon_q {
        if let Some(&kind) = res.draft.choices.get(slot.0) {
            img.image = res.ui_assets.perk_icon(kind);
        }
    }
    for (slot, mut title) in &mut card_title_q {
        if let Some(&kind) = res.draft.choices.get(slot.0) {
            let stacks = res.perks.count(kind);
            **title = if stacks > 0 {
                format!("{}. {} (Lv.{})", slot.0 + 1, kind.title(is_de), stacks + 1)
            } else {
                format!("{}. {}", slot.0 + 1, kind.title(is_de))
            };
        }
    }
    for (slot, mut desc) in &mut card_desc_q {
        if let Some(&kind) = res.draft.choices.get(slot.0) {
            **desc = kind.desc(is_de).to_string();
        }
    }
}
