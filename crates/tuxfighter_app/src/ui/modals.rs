use bevy::picking::events::{PointerClick, PointerDrag, PointerDragEnd, PointerDragStart};
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    DefenseGarrison, EditorPath, MatchState, MatchStats, RepositoryUpgrades, ShowcaseKind,
    ShowcasePause, SimFeedback, UnitKind, WaveDirector,
};
use tuxfighter_sim::endless::EndlessRunState;

use super::{
    AchievementToastBox, AchievementToastText, DistroWheelGraphic, DistroWheelModal,
    DistroWheelOverlay, DistroWheelResultText, DraftModuleBtnText, DraftModuleIcon, DraftModuleRow,
    EditorPathBonusText, EditorPathBtn, IntroBodyText, IntroModalOpen, IntroOverlay,
    LocalizedLabel, MatchOverlay, MatchOverlayTitle, NextStageButton, NextStageButtonText,
    PerkCardDescText, PerkCardIcon, PerkCardSlot, PerkCardTitleText, PerkDraftHeaderText,
    PerkDraftOverlay, RepositoryMenuOpen, ShowcaseBadgeText, ShowcaseCard, ShowcaseContinueText,
    ShowcaseCountdownText, ShowcaseDescText, ShowcaseDragHint, ShowcaseIntelLabel,
    ShowcaseIntelText, ShowcaseOverlay, ShowcaseRolePill, ShowcaseRoleText, ShowcaseSpecialBadge,
    ShowcaseSpecialText, ShowcaseStatFill, ShowcaseStatVal, ShowcaseTitleText,
    ShowcaseWaveIntelText, ShowroomModal, ShowroomMode, StageActionQueue, StageMiniEnemyCard,
    StageMiniEnemyName, StageMiniEnemyPortrait, StageMiniShowroomBox, StageMiniShowroomStrip,
    StageMiniShowroomTitle, TitleNextGoalText, UiAssets, VictoryDebriefBox, VictoryDebriefText,
};
use crate::achievements::AchievementToastQueue;
use crate::i18n::{ActiveLanguage, UiKey, tr, tr_kernel_module_desc, tr_stage_debrief};
use crate::save::{SaveProfile, enemy_showroom_info, save_profile, weapon_showroom_info};
use crate::textures::update_countdown_ring_image;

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
                            Node {
                                width: Val::Px(176.0),
                                min_height: Val::Px(186.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::FlexStart,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(12.0)),
                                border: UiRect::all(Val::Px(2.5)),
                                border_radius: BorderRadius::all(Val::Px(18.0)),
                                display: if slot < 3 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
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
                                Node {
                                    width: Val::Px(74.0),
                                    height: Val::Px(74.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border_radius: BorderRadius::all(Val::Px(18.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.04, 0.08, 0.16, 0.72)),
                                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.35)),
                            ))
                            .with_children(|frame| {
                                frame.spawn((
                                    PerkCardIcon(slot),
                                    ImageNode::new(ui_assets.perk_ricochet.clone()),
                                    Node {
                                        width: Val::Px(64.0),
                                        height: Val::Px(64.0),
                                        ..default()
                                    },
                                ));
                            });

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
                                TextColor(Color::srgb(0.95, 0.98, 1.0)),
                            ));
                        });
                }
            });
        });
}

pub(crate) fn spawn_showcase_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Unified 3D Showroom-style Weapon & Boss Unlock Overlay:
    // top chrome bar + 5s countdown ring, transparent center drag-to-rotate 3D pedestal viewport,
    // and bottom tactical dossier card with stat bars, 2x2 grid & lore!
    commands
        .spawn((
            ShowcaseOverlay,
            GlobalZIndex(48),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(6.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|root| {
            // Top Header Bar: Category Badge + 5s circular countdown ring + Continue button
            root.spawn((
                super::sliced_chrome(ui_assets.chrome_panel_accent.clone(), 20.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(820.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|top| {
                top.spawn((
                    ShowcaseBadgeText,
                    Text::new("NEW WEAPON"),
                    TextFont {
                        font_size: FontSize::Px(15.5),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.86, 0.32)),
                ));

                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            ImageNode::new(ui_assets.countdown_ring.clone()),
                            Node {
                                width: Val::Px(46.0),
                                height: Val::Px(46.0),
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
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });

                    right
                        .spawn((
                            super::sliced_chrome(ui_assets.chrome_btn_primary.clone(), 14.0),
                            Node {
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut showcase: ResMut<ShowcasePause>| {
                                if showcase.active && showcase.age >= 0.25 {
                                    showcase.dismiss();
                                }
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                ShowcaseContinueText,
                                Text::new("CONTINUE"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
            });

            // Transparent interactive drag-to-rotate viewport exposing the live 3D pedestal!
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                min_height: Val::Px(120.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                padding: UiRect::bottom(Val::Px(6.0)),
                ..default()
            })
            .observe(
                |_start: On<PointerDragStart>, mut showroom: ResMut<ShowroomModal>| {
                    showroom.dragging = true;
                    showroom.auto_spin = false;
                    showroom.yaw_velocity = 0.0;
                },
            )
            .observe(
                |drag: On<PointerDrag>, mut showroom: ResMut<ShowroomModal>| {
                    let dyaw = drag.delta.x * 0.011;
                    showroom.yaw += dyaw;
                    showroom.yaw_velocity = (dyaw * 42.0).clamp(-8.5, 8.5);
                    showroom.pitch = (showroom.pitch + drag.delta.y * 0.0065).clamp(-0.21, 0.38);
                },
            )
            .observe(
                |_end: On<PointerDragEnd>, mut showroom: ResMut<ShowroomModal>| {
                    showroom.dragging = false;
                },
            )
            .with_children(|zone| {
                zone.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.08, 0.13, 0.72)),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        ShowcaseDragHint,
                        Text::new("Drag to rotate · Tap CONTINUE when ready"),
                        TextFont {
                            font_size: FontSize::Px(11.0),
                            ..default()
                        },
                        TextColor(Color::srgba(0.84, 0.92, 1.0, 0.90)),
                    ));
                });
            });

            // Bottom Tactical Dossier Card (identical design to Enemy Bestiary Showroom!)
            root.spawn((
                ShowcaseCard,
                ScrollPosition::default(),
                bevy::picking::hover::Hovered::default(),
                UiTransform::default(),
                super::sliced_chrome(ui_assets.chrome_panel_dark.clone(), 22.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(820.0),
                    max_height: Val::Percent(50.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(18.0)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.32, 0.88, 1.0)),
            ))
            .observe(
                |mut drag: On<PointerDrag>,
                 mut card_q: Query<(&mut ScrollPosition, &ComputedNode), With<ShowcaseCard>>| {
                    drag.propagate(false);
                    if let Ok((mut sp, computed)) = card_q.single_mut() {
                        let max_y = ((computed.content_size.y - computed.size.y)
                            * computed.inverse_scale_factor)
                            .max(0.0);
                        sp.y = (sp.y - drag.delta.y).clamp(0.0, max_y);
                    }
                },
            )
            .with_children(|card| {
                // Header: Title + Role/Tier Pill + Special Trait Badge
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|tg| {
                        tg.spawn((
                            ShowcaseTitleText,
                            Text::new("grep 3-Way"),
                            TextFont {
                                font_size: FontSize::Px(18.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.42, 0.96, 1.0)),
                        ));
                        tg.spawn((
                            ShowcaseRolePill,
                            super::sliced_chrome(ui_assets.chrome_pill_badge.clone(), 12.0),
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(999.0)),
                                ..default()
                            },
                            BorderColor::all(Color::srgba(0.98, 0.72, 0.24, 0.65)),
                        ))
                        .with_children(|pill| {
                            pill.spawn((
                                ShowcaseRoleText,
                                Text::new("TIER 2"),
                                TextFont {
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.86, 0.36)),
                            ));
                        });
                    });

                    hdr.spawn((
                        ShowcaseSpecialBadge,
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            border: UiRect::all(Val::Px(1.2)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.24, 0.14, 0.36, 0.90)),
                        BorderColor::all(Color::srgb(0.96, 0.72, 0.26)),
                    ))
                    .with_children(|sb| {
                        sb.spawn((
                            ShowcaseSpecialText,
                            Text::new("SPECIAL"),
                            TextFont {
                                font_size: FontSize::Px(10.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.90, 0.44)),
                        ));
                    });
                });

                // 3 Stat Bars with painted PNG icons & numeric readouts
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|stats_row| {
                    for (slot, icon, col, def_val) in [
                        (0_u8, ui_assets.icon_atk.clone(), Color::srgb(1.0, 0.46, 0.30), "DMG 50"),
                        (1_u8, ui_assets.icon_spd.clone(), Color::srgb(0.32, 0.88, 1.0), "ROF 50"),
                        (2_u8, ui_assets.icon_hp.clone(), Color::srgb(0.28, 0.92, 0.56), "SPEC 50"),
                    ] {
                        stats_row
                            .spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(168.0),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|item| {
                                item.spawn((
                                    ImageNode::new(icon),
                                    Node {
                                        width: Val::Px(16.0),
                                        height: Val::Px(16.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                item.spawn((
                                    ShowcaseStatVal(slot),
                                    Text::new(def_val),
                                    TextFont {
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.92, 0.96, 1.0)),
                                    Node {
                                        min_width: Val::Px(58.0),
                                        ..default()
                                    },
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
                                        ShowcaseStatFill(slot),
                                        Node {
                                            width: Val::Percent(50.0),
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

                // 2x2 Tactical Intel Grid
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(7.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|grid| {
                    for (slot, heading, accent) in [
                        (0_u8, "PATTERN", Color::srgb(1.0, 0.62, 0.26)),
                        (1_u8, "BEST AGAINST", Color::srgb(0.36, 0.96, 0.64)),
                        (2_u8, "TRAITS", Color::srgb(1.0, 0.36, 0.44)),
                        (3_u8, "TACTICAL TIP", Color::srgb(0.42, 0.88, 1.0)),
                    ] {
                        grid.spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(210.0),
                                min_width: Val::Px(150.0),
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(2.0),
                                border_radius: BorderRadius::all(Val::Px(9.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.06, 0.10, 0.18, 0.86)),
                            BorderColor::all(accent.with_alpha(0.45)),
                        ))
                        .with_children(|bx| {
                            bx.spawn((
                                ShowcaseIntelLabel(slot),
                                Text::new(heading),
                                TextFont {
                                    font_size: FontSize::Px(9.8),
                                    ..default()
                                },
                                TextColor(accent),
                            ));
                            bx.spawn((
                                ShowcaseIntelText(slot),
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(11.4),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.92, 0.96, 1.0)),
                            ));
                        });
                    }
                });

                // Lore / Description + Current Wave Info box
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        border_radius: BorderRadius::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.86)),
                    BorderColor::all(Color::srgba(0.42, 0.56, 0.78, 0.38)),
                ))
                .with_children(|lore| {
                    lore.spawn((
                        ShowcaseDescText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(11.8),
                            ..default()
                        },
                        TextColor(Color::srgb(0.90, 0.94, 1.0)),
                    ));
                    lore.spawn((
                        ShowcaseWaveIntelText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(11.2),
                            ..default()
                        },
                        TextColor(Color::srgb(0.58, 0.88, 1.0)),
                    ));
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

            // Post-stage Security Debrief / Linux Field Notes card (shown on Victory!).
            overlay
                .spawn((
                    VictoryDebriefBox,
                    Node {
                        width: Val::Percent(94.0),
                        max_width: Val::Px(640.0),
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
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.94, 1.0)),
                    ));
                });

            // Post-Stage Mini Enemy Showroom (click any enemy to open full 3D Showroom for it!)
            overlay
                .spawn((
                    StageMiniShowroomBox,
                    super::sliced_chrome(ui_assets.chrome_panel_dark.clone(), 18.0),
                    Node {
                        width: Val::Percent(94.0),
                        max_width: Val::Px(640.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|mini| {
                    mini.spawn((
                        StageMiniShowroomTitle,
                        Text::new("STAGE ENEMIES · TAP TO INSPECT IN 3D"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.92, 1.0)),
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
                                    Node {
                                        width: Val::Px(88.0),
                                        padding: UiRect::all(Val::Px(7.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(1.8)),
                                        border_radius: BorderRadius::all(Val::Px(12.0)),
                                        flex_shrink: 0.0,
                                        display: Display::None,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.08, 0.13, 0.24, 0.94)),
                                    BorderColor::all(Color::srgba(0.40, 0.65, 0.92, 0.65)),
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
                                width: Val::Px(210.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                border: UiRect::all(Val::Px(1.8)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.30, 0.62)),
                            BorderColor::all(Color::srgba(0.62, 0.88, 1.0, 0.72)),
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
                                    width: Val::Px(40.0),
                                    height: Val::Px(40.0),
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
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.0),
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
}

pub(crate) fn spawn_intro_modal(commands: &mut Commands) {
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
                        max_height: Val::Vh(86.0),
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
                            TextColor(Color::srgb(0.90, 0.94, 1.0)),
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
                            Node {
                                padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(11.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.14, 0.66, 0.39)),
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
                            Node {
                                padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(11.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(Color::srgb(0.36, 0.52, 0.72)),
                            BackgroundColor(Color::srgb(0.14, 0.20, 0.30)),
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

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct MiniShowroomQueries<'w, 's> {
    pub box_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<StageMiniShowroomBox>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
            Without<StageMiniEnemyCard>,
        ),
    >,
    pub title_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<StageMiniShowroomTitle>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniEnemyName>,
        ),
    >,
    pub card_q: Query<
        'w,
        's,
        (
            &'static StageMiniEnemyCard,
            &'static mut Node,
            &'static mut BorderColor,
        ),
        (
            Without<StageMiniShowroomBox>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
        ),
    >,
    pub portrait_q: Query<
        'w,
        's,
        (&'static StageMiniEnemyPortrait, &'static mut ImageNode),
        Without<DraftModuleIcon>,
    >,
    pub name_q: Query<
        'w,
        's,
        (&'static StageMiniEnemyName, &'static mut Text),
        (
            Without<StageMiniShowroomTitle>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
        ),
    >,
    pub draft_icon_q: Query<
        'w,
        's,
        (&'static DraftModuleIcon, &'static mut ImageNode),
        Without<StageMiniEnemyPortrait>,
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
            Without<StageMiniEnemyCard>,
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
            Without<StageMiniEnemyName>,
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
            Without<StageMiniEnemyCard>,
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
            Without<StageMiniEnemyCard>,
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
            Without<StageMiniEnemyCard>,
        ),
    >,
    mut overlay_title_q: Query<
        &mut Text,
        (
            With<MatchOverlayTitle>,
            Without<AchievementToastText>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyName>,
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
            Without<StageMiniEnemyName>,
        ),
    >,
    mut draft_btn_texts_q: Query<
        (&DraftModuleBtnText, &mut Text),
        (
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<StageMiniShowroomTitle>,
            Without<StageMiniEnemyName>,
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
        let show_mini = matches!(cur_state, MatchState::Victory | MatchState::KernelPanic)
            && !res.stats.stage_enemies.is_empty();
        let show_draft = is_victory && res.endless.active && res.endless.pending_draft.is_some();

        if let Ok(mut mini_node) = mini.box_q.single_mut() {
            mini_node.display = if show_mini {
                Display::Flex
            } else {
                Display::None
            };
        }
        if show_mini {
            if let Ok(mut mini_title) = mini.title_q.single_mut() {
                **mini_title = if is_de {
                    format!(
                        "STAGE-GEGNER ({}) · TIPPEN FÜR 3D-SHOWROOM",
                        res.stats.stage_enemies.len()
                    )
                } else {
                    format!(
                        "STAGE ENEMIES ({}) · TAP TO INSPECT IN 3D",
                        res.stats.stage_enemies.len()
                    )
                };
            }
            for (card, mut node, mut border) in &mut mini.card_q {
                if let Some(&kind) = res.stats.stage_enemies.get(card.0) {
                    node.display = Display::Flex;
                    *border = BorderColor::all(enemy_showroom_info(kind).accent.with_alpha(0.82));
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

        if show_overlay && let Ok(mut title) = overlay_title_q.single_mut() {
            match cur_state {
                MatchState::Victory => {
                    if show_draft {
                        **title = if is_de {
                            format!(
                                "STAGE {} GESCHAFFT! (+{}c) — KERNEL MODULE:",
                                res.stats.level_index, res.stats.commits_earned
                            )
                        } else {
                            format!(
                                "STAGE {} CLEARED! (+{}c) — PICK A KERNEL MODULE:",
                                res.stats.level_index, res.stats.commits_earned
                            )
                        };
                    } else {
                        **title = if is_de {
                            format!(
                                "WELLEN GESCHAFFT — BOSS BESIEGT! (+{} Commits)",
                                res.stats.commits_earned
                            )
                        } else {
                            format!(
                                "WAVES CLEARED — BOSS DEFEATED! (+{} Commits)",
                                res.stats.commits_earned
                            )
                        };
                    }
                }
                MatchState::KernelPanic => {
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
    showroom: ResMut<'w, ShowroomModal>,
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowcaseCardQueries<'w, 's> {
    pub overlay_q: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ShowcaseOverlay>,
            Without<ShowcaseSpecialBadge>,
            Without<ShowcaseStatFill>,
            Without<ShowcaseRolePill>,
        ),
    >,
    pub card_q:
        Query<'w, 's, (&'static mut UiTransform, &'static mut BorderColor), With<ShowcaseCard>>,
    pub role_pill_q: Query<
        'w,
        's,
        &'static mut BorderColor,
        (
            With<ShowcaseRolePill>,
            Without<ShowcaseCard>,
            Without<ShowcaseSpecialBadge>,
        ),
    >,
    pub special_badge_q: Query<
        'w,
        's,
        (&'static mut Node, &'static mut BorderColor),
        (
            With<ShowcaseSpecialBadge>,
            Without<ShowcaseOverlay>,
            Without<ShowcaseStatFill>,
            Without<ShowcaseCard>,
            Without<ShowcaseRolePill>,
        ),
    >,
    pub stat_fill_q: Query<
        'w,
        's,
        (&'static ShowcaseStatFill, &'static mut Node),
        (
            Without<ShowcaseOverlay>,
            Without<ShowcaseSpecialBadge>,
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
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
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
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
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
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub special_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseSpecialText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub stat_val_q: Query<
        'w,
        's,
        (&'static ShowcaseStatVal, &'static mut Text),
        (
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub intel_label_q: Query<
        'w,
        's,
        (&'static ShowcaseIntelLabel, &'static mut Text),
        (
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub intel_text_q: Query<
        'w,
        's,
        (&'static ShowcaseIntelText, &'static mut Text),
        (
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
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
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub wave_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseWaveIntelText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub count_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseCountdownText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseContinueText>,
            Without<ShowcaseDragHint>,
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
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseDragHint>,
        ),
    >,
    pub drag_hint_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowcaseDragHint>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseRoleText>,
            Without<ShowcaseSpecialText>,
            Without<ShowcaseStatVal>,
            Without<ShowcaseIntelLabel>,
            Without<ShowcaseIntelText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
            Without<ShowcaseContinueText>,
        ),
    >,
}

/// Triggers and animates the unified 3D Showroom-style Weapon & Boss Unlock Overlay for 5 seconds
/// with live circular countdown ring, interactive 3D pedestal rotation, stat bars & 2x2 intel!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showcase_popup(
    mut res: ShowcaseRes,
    mut feedback: MessageReader<SimFeedback>,
    mut cards: ShowcaseCardQueries,
    mut texts: ShowcaseTextQueries,
) {
    // 1. Trigger a 5-second wave pause whenever a new Weapon is equipped or a Stage Boss arrives!
    for ev in feedback.read() {
        match ev {
            SimFeedback::WeaponEquipped { kind, .. } => {
                res.showcase.trigger(ShowcaseKind::Weapon(*kind), 5.0);
                res.showroom.yaw = 0.35;
                res.showroom.pitch = 0.08;
                res.showroom.zoom = 1.0;
                res.showroom.yaw_velocity = 0.0;
                res.showroom.dragging = false;
                res.showroom.auto_spin = true;
            }
            SimFeedback::BossSpawned { kind } => {
                res.showcase.trigger(ShowcaseKind::Boss(*kind), 5.0);
                res.showroom.yaw = 0.35;
                res.showroom.pitch = 0.08;
                res.showroom.zoom = 1.0;
                res.showroom.yaw_velocity = 0.0;
                res.showroom.dragging = false;
                res.showroom.auto_spin = true;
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

    // 2. Crisp uniform zoom pop-in on the bottom dossier card so text stays razor sharp!
    let t = (res.showcase.age / 0.28).clamp(0.0, 1.0);
    let zoom = 0.88 + 0.12 * (1.0 - (1.0 - t).powi(3));

    let (accent_rgba, accent_color) = match res.showcase.kind {
        Some(ShowcaseKind::Weapon(w)) => {
            let c = weapon_showroom_info(w).accent.to_srgba();
            (
                [
                    (c.red * 255.0).round() as u8,
                    (c.green * 255.0).round() as u8,
                    (c.blue * 255.0).round() as u8,
                    255,
                ],
                weapon_showroom_info(w).accent,
            )
        }
        Some(ShowcaseKind::Boss(b)) => {
            let c = enemy_showroom_info(UnitKind::Boss(b)).accent.to_srgba();
            (
                [
                    (c.red * 255.0).round() as u8,
                    (c.green * 255.0).round() as u8,
                    (c.blue * 255.0).round() as u8,
                    255,
                ],
                enemy_showroom_info(UnitKind::Boss(b)).accent,
            )
        }
        None => ([72, 234, 255, 255], Color::srgb(0.28, 0.92, 1.0)),
    };

    if let Ok((mut tf, mut border)) = cards.card_q.single_mut() {
        tf.scale = Vec2::splat(zoom);
        *border = BorderColor::all(accent_color);
    }
    if let Ok(mut role_border) = cards.role_pill_q.single_mut() {
        *role_border = BorderColor::all(accent_color.with_alpha(0.72));
    }

    // 3. Update live 64x64 circular countdown ring image in-place!
    if let Some(mut img) = res.images.get_mut(&res.ui_assets.countdown_ring) {
        update_countdown_ring_image(&mut img, frac, accent_rgba);
    }
    if let Ok(mut text) = texts.count_q.single_mut() {
        **text = format!("{secs_ceil}");
    }
    if let Ok(mut cont) = texts.continue_q.single_mut() {
        **cont = if is_de { "WEITER" } else { "CONTINUE" }.to_string();
    }
    if let Ok(mut hint) = texts.drag_hint_q.single_mut() {
        **hint = if is_de {
            "Ziehen zum Drehen · WEITER tippen zum Starten"
        } else {
            "Drag to rotate · Tap CONTINUE when ready"
        }
        .to_string();
    }

    // 4. Populate unified 3D Weapon / Boss Showroom dossier fields!
    let wave = res.director.current_wave;
    let total = res.director.total_waves;
    let boss_name = res.director.boss_kind.display_name();
    let wave_line = if res.director.boss_spawned {
        if is_de {
            format!("AKTIV: {boss_name} + Drohnen-Eskorte")
        } else {
            format!("ACTIVE: {boss_name} + Drone Escorts")
        }
    } else if is_de {
        format!("Welle {wave}/{total} · Kommender Boss: {boss_name}")
    } else {
        format!("Wave {wave}/{total} · Upcoming Boss: {boss_name}")
    };

    match res.showcase.kind {
        Some(ShowcaseKind::Weapon(weapon)) => {
            let winfo = weapon_showroom_info(weapon);
            if let Ok(mut b) = texts.badge_q.single_mut() {
                **b = if is_de {
                    format!("NEUE WAFFE  ·  TIER {}/5", weapon.tier())
                } else {
                    format!("NEW WEAPON  ·  TIER {}/5", weapon.tier())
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
            if let Ok((mut sb_node, mut sb_border)) = cards.special_badge_q.single_mut() {
                sb_node.display = Display::Flex;
                *sb_border = BorderColor::all(winfo.accent);
            }
            if let Ok(mut st) = texts.special_q.single_mut() {
                **st = winfo.special_badge(is_de).to_string();
            }
            let stats = [
                ("DMG", winfo.dmg_pct),
                ("ROF", winfo.rof_pct),
                ("SPEC", winfo.spec_pct),
            ];
            for (fill, mut node) in &mut cards.stat_fill_q {
                if let Some(&(_, pct)) = stats.get(fill.0 as usize) {
                    node.width = Val::Percent(pct.clamp(6.0, 100.0));
                }
            }
            for (val, mut txt) in &mut texts.stat_val_q {
                if let Some(&(lbl, pct)) = stats.get(val.0 as usize) {
                    **txt = format!("{lbl} {:.0}", pct);
                }
            }
            let headings = if is_de {
                ["FEUERMUSTER", "STARK GEGEN", "EIGENSCHAFTEN", "TAKTIK-TIPP"]
            } else {
                ["PATTERN", "BEST AGAINST", "TRAITS", "TACTICAL TIP"]
            };
            let values = [
                winfo.pattern(is_de),
                winfo.best_against(is_de),
                winfo.traits(is_de),
                winfo.tip(is_de),
            ];
            for (lbl, mut txt) in &mut texts.intel_label_q {
                if let Some(&h) = headings.get(lbl.0 as usize) {
                    **txt = h.to_string();
                }
            }
            for (val, mut txt) in &mut texts.intel_text_q {
                if let Some(&v) = values.get(val.0 as usize) {
                    **txt = v.to_string();
                }
            }
            if let Ok(mut d) = texts.desc_q.single_mut() {
                **d = winfo.lore(is_de).to_string();
            }
            if let Ok(mut w) = texts.wave_q.single_mut() {
                **w = wave_line;
            }
        }
        Some(ShowcaseKind::Boss(boss_kind)) => {
            let unit_kind = UnitKind::Boss(boss_kind);
            let info = enemy_showroom_info(unit_kind);
            let boss_stats = tuxfighter_sim::components::SwarmUnit::spawn_stats(
                tuxfighter_sim::components::Team::Enemy,
                unit_kind,
                false,
                0.0,
            );
            if let Ok(mut b) = texts.badge_q.single_mut() {
                **b = if is_de {
                    "WARNUNG: FINALER STAGE BOSS!".to_string()
                } else {
                    "WARNING: FINAL STAGE BOSS!".to_string()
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
            if let Ok((mut sb_node, mut sb_border)) = cards.special_badge_q.single_mut() {
                sb_node.display = if info.shield_breaker {
                    Display::Flex
                } else {
                    Display::None
                };
                *sb_border = BorderColor::all(Color::srgb(0.98, 0.72, 0.24));
            }
            if let Ok(mut st) = texts.special_q.single_mut() {
                **st = if is_de {
                    "SCHILDBRECHER"
                } else {
                    "SHIELD BREAKER"
                }
                .to_string();
            }
            let hp_pct = ((boss_stats.max_hp.ln() / 2200.0_f32.ln()) * 100.0).clamp(14.0, 100.0);
            let atk_pct = ((boss_stats.dps / 72.0) * 100.0).clamp(16.0, 100.0);
            let spd_pct = ((boss_stats.speed / 6.2) * 100.0).clamp(16.0, 100.0);
            let stats = [
                ("HP", boss_stats.max_hp, hp_pct),
                ("ATK", boss_stats.dps, atk_pct),
                ("SPD", boss_stats.speed, spd_pct),
            ];
            for (fill, mut node) in &mut cards.stat_fill_q {
                if let Some(&(_, _, pct)) = stats.get(fill.0 as usize) {
                    node.width = Val::Percent(pct);
                }
            }
            for (val, mut txt) in &mut texts.stat_val_q {
                if let Some(&(lbl, raw, _)) = stats.get(val.0 as usize) {
                    **txt = if lbl == "SPD" {
                        format!("{lbl} {raw:.1}")
                    } else {
                        format!("{lbl} {raw:.0}")
                    };
                }
            }
            let headings = if is_de {
                ["SPEZIALANGRIFF", "SCHWÄCHE", "STÄRKE", "KONTER-TIPP"]
            } else {
                ["UNIQUE ATTACK", "WEAKNESS", "STRENGTH", "COUNTER TIP"]
            };
            let values = [
                info.attack(is_de),
                info.weakness(is_de),
                info.strength(is_de),
                info.tip(is_de),
            ];
            for (lbl, mut txt) in &mut texts.intel_label_q {
                if let Some(&h) = headings.get(lbl.0 as usize) {
                    **txt = h.to_string();
                }
            }
            for (val, mut txt) in &mut texts.intel_text_q {
                if let Some(&v) = values.get(val.0 as usize) {
                    **txt = v.to_string();
                }
            }
            if let Ok(mut d) = texts.desc_q.single_mut() {
                **d = info.lore(is_de).to_string();
            }
            if let Ok(mut w) = texts.wave_q.single_mut() {
                **w = if is_de {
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
        let teamup_dmg = stats.teamup_damage_dealt.round() as u32;
        let teamup_line = format!(
            "TEAM-UP STATS: {teamup_dmg} DMG · {} KILLS ({}x)\n\n",
            stats.teamup_kills, stats.teamup_activations
        );
        let star_line = if active_lang.is_de() {
            format!("BEWERTUNG: {stars} / 3 STERNE\n")
        } else {
            format!("STAGE RATING: {stars} / 3 STARS\n")
        };
        **text = format!(
            "{star_line}{teamup_line}{}",
            tr_stage_debrief(active_lang.lang, stats.level_index.max(1))
        );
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
    mut path_btns_q: Query<(&EditorPathBtn, &mut BackgroundColor)>,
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
            "ZIEL:\n\
             Führe dein Tux-Team durch jede Stage und besiege die Gegnerwellen sowie den Boss!\n\n\
             STEUERUNG:\n\
             • Ziehen (Touch/Maus) oder A / D / Pfeiltasten zum Steuern — dein Team feuert automatisch.\n\
             • Blaue Tore (+N, x2) vergrößern dein Team; rote Tore & Fallen meiden!\n\
             • Schieße auf blaue Waffenkisten für stärkere Blaster und auf Wände für Bonus-Treffer.\n\
             • Kurzes Tippen/Klicken auf Gegner (oder BOMB-Button / R) wirft eine splitternde Fork-Bomb!\n\
             • Schüsse durch leuchtende cyanfarbene -O3 Straßenpfeile werden übertaktet (+38% DMG & +1 Pierce).\n\
             • Drücke Q (oder den Schild-Button) für 4 Sekunden Vollschutz!\n\
             • Mit zwei Fingern (Pinch) oder Mausrad kannst du leicht hinein- und herauszoomen."
        } else {
            "GOAL:\n\
             Lead your Tux squad through every stage and defeat the waves and boss!\n\n\
             CONTROLS:\n\
             • Drag (Touch/Mouse) or press A / D / Arrows to steer — your squad auto-fires.\n\
             • Pass through blue Gates (+N, x2) to grow your squad; avoid red Gates and traps!\n\
             • Shoot glowing blue Weapon Crates for stronger blasters and break walls for bonus blasts.\n\
             • Quick-tap/click enemies (or hit BOMB / R) to lob a splitting Fork-Bomb!\n\
             • Fire through glowing cyan -O3 street arrows to overclock shots (+38% DMG & +1 Pierce).\n\
             • Tap Shield (or press Q) for 4 seconds of full protection!\n\
             • Pinch with two fingers (or use the scroll wheel) to zoom slightly in or out."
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
    mut card_slot_q: Query<
        (&PerkCardSlot, &mut Node, &mut BackgroundColor),
        Without<PerkDraftOverlay>,
    >,
    mut card_icon_q: Query<(&PerkCardIcon, &mut ImageNode)>,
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

    for (slot, mut node, mut bg) in &mut card_slot_q {
        if let Some(&kind) = res.draft.choices.get(slot.0) {
            node.display = Display::Flex;
            let (r, g, b) = kind.card_rgb();
            bg.0 = Color::srgb(r, g, b);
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
