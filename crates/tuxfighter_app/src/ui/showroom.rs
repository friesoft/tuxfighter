use bevy::ecs::system::SystemParam;
use bevy::picking::events::{PointerClick, PointerDrag, PointerDragEnd, PointerDragStart};
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{
    LocalizedLabel, ShowroomAttackText, ShowroomChip, ShowroomChipText, ShowroomCloseBtnText,
    ShowroomCountPill, ShowroomCountText, ShowroomDragHintText, ShowroomDragZone,
    ShowroomEnemyStrip, ShowroomFieldLabel, ShowroomHeaderTitle, ShowroomInfoCard,
    ShowroomLoreText, ShowroomModal, ShowroomMode, ShowroomNameText, ShowroomNavChevron,
    ShowroomOverlay, ShowroomRolePill, ShowroomRoleText, ShowroomShieldBreakerBadge,
    ShowroomStatFill, ShowroomStatValText, ShowroomStrengthText, ShowroomTipText,
    ShowroomWeaknessText, UiAssets,
};
use crate::i18n::{ActiveLanguage, UiKey};
use crate::save::SaveProfile;

pub(crate) fn spawn_enemy_showroom_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            ShowroomOverlay,
            GlobalZIndex(50),
            UiTransform::default(),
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
            // Top floating Showroom Header Bar (transparent center keeps 3D pedestal clear!)
            root.spawn((
                super::sliced_chrome(ui_assets.chrome_panel_accent.clone(), 20.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(820.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                },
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
                        ShowroomHeaderTitle,
                        Text::new("ENEMIES"),
                        TextFont {
                            font_size: FontSize::Px(16.5),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.90, 0.94)),
                    ));
                    left.spawn((
                        ShowroomCountPill,
                        super::sliced_chrome(ui_assets.chrome_pill_badge.clone(), 12.0),
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                            ..default()
                        },
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ShowroomCountText,
                            Text::new("0 / 21"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.45, 0.96, 1.0)),
                        ));
                    });
                });

                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn((
                            super::sliced_chrome(ui_assets.chrome_btn_secondary.clone(), 14.0),
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                ..default()
                            },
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
                            super::sliced_chrome(ui_assets.chrome_btn_danger.clone(), 14.0),
                            Node {
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                                showroom.open = false;
                                showroom.mode = ShowroomMode::Bestiary;
                                showroom.dragging = false;
                            },
                        )
                        .with_children(|b| {
                            b.spawn((
                                ShowroomCloseBtnText,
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

            // Transparent interactive drag viewport with crisp painted PNG edge chevrons
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                min_height: Val::Px(120.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|mid| {
                // Floating left edge icon chevron
                mid.spawn((
                    ShowroomNavChevron,
                    Node {
                        width: Val::Px(44.0),
                        height: Val::Px(44.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(22.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.10, 0.16, 0.78)),
                    BorderColor::all(Color::srgba(0.45, 0.65, 0.85, 0.55)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                        if showroom.mode != ShowroomMode::Bestiary {
                            return;
                        }
                        let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                        showroom.selected_index =
                            (showroom.selected_index as isize - 1).rem_euclid(len) as usize;
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        ImageNode::new(ui_assets.icon_chevron_left.clone()),
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                    ));
                });

                mid.spawn((
                    ShowroomDragZone,
                    Node {
                        flex_grow: 1.0,
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexEnd,
                        padding: UiRect::bottom(Val::Px(6.0)),
                        ..default()
                    },
                ))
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
                        showroom.pitch =
                            (showroom.pitch + drag.delta.y * 0.0065).clamp(-0.21, 0.38);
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
                            ShowroomDragHintText,
                            Text::new("Drag to rotate · Pinch to zoom · Swipe card"),
                            TextFont {
                                font_size: FontSize::Px(11.0),
                                ..default()
                            },
                            TextColor(Color::srgba(0.84, 0.92, 1.0, 0.90)),
                        ));
                    });
                });

                // Floating right edge icon chevron
                mid.spawn((
                    ShowroomNavChevron,
                    Node {
                        width: Val::Px(44.0),
                        height: Val::Px(44.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(22.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        margin: UiRect::right(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.10, 0.16, 0.78)),
                    BorderColor::all(Color::srgba(0.45, 0.65, 0.85, 0.55)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                        if showroom.mode != ShowroomMode::Bestiary {
                            return;
                        }
                        let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                        showroom.selected_index =
                            (showroom.selected_index as isize + 1).rem_euclid(len) as usize;
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        ImageNode::new(ui_assets.icon_chevron_right.clone()),
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                    ));
                });
            });

            // Bottom Tactical Bestiary Card (Swipe left/right in Bestiary mode, scroll vertically if needed)
            root.spawn((
                ShowroomInfoCard,
                ScrollPosition::default(),
                bevy::picking::hover::Hovered::default(),
                super::sliced_chrome(ui_assets.chrome_panel_dark.clone(), 22.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(820.0),
                    max_height: Val::Percent(52.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .observe(
                |_start: On<PointerDragStart>, mut showroom: ResMut<ShowroomModal>| {
                    showroom.swipe_accum_x = 0.0;
                },
            )
            .observe(
                |drag: On<PointerDrag>,
                 mut showroom: ResMut<ShowroomModal>,
                 mut card_q: Query<
                    (&mut ScrollPosition, &ComputedNode),
                    With<ShowroomInfoCard>,
                >| {
                    if drag.delta.y.abs() > drag.delta.x.abs() {
                        if let Ok((mut sp, computed)) = card_q.single_mut() {
                            let max_y = ((computed.content_size.y - computed.size.y)
                                * computed.inverse_scale_factor)
                                .max(0.0);
                            sp.y = (sp.y - drag.delta.y).clamp(0.0, max_y);
                        }
                    } else if showroom.mode == ShowroomMode::Bestiary {
                        showroom.swipe_accum_x += drag.delta.x;
                    }
                },
            )
            .observe(
                |_end: On<PointerDragEnd>, mut showroom: ResMut<ShowroomModal>| {
                    if showroom.mode == ShowroomMode::Bestiary {
                        let threshold = 48.0;
                        if showroom.swipe_accum_x <= -threshold {
                            let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                            showroom.selected_index =
                                (showroom.selected_index as isize + 1).rem_euclid(len) as usize;
                        } else if showroom.swipe_accum_x >= threshold {
                            let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                            showroom.selected_index =
                                (showroom.selected_index as isize - 1).rem_euclid(len) as usize;
                        }
                    }
                    showroom.swipe_accum_x = 0.0;
                },
            )
            .with_children(|card| {
                // Header: Enemy Name + Styled Role Pill + Conditional Shield Breaker Badge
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
                        title_grp
                            .spawn((
                                ShowroomRolePill,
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
                                    ShowroomRoleText,
                                    Text::new("FAST SCOUT"),
                                    TextFont {
                                        font_size: FontSize::Px(11.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(1.0, 0.86, 0.36)),
                                ));
                            });
                    });

                    hdr.spawn((
                        ShowroomShieldBreakerBadge,
                        Node {
                            padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                            column_gap: Val::Px(5.0),
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            border: UiRect::all(Val::Px(1.2)),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.46, 0.12, 0.10, 0.92)),
                        BorderColor::all(Color::srgb(1.0, 0.74, 0.24)),
                    ))
                    .with_children(|sb| {
                        sb.spawn((
                            ImageNode::new(ui_assets.icon_shield_break.clone()),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                        ));
                        sb.spawn((
                            ShowroomFieldLabel(4),
                            Text::new("SHIELD BREAKER"),
                            TextFont {
                                font_size: FontSize::Px(10.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.42)),
                        ));
                    });
                });

                // 3 Stat Bars with painted PNG icons AND exact numeric values
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|stats_row| {
                    for (slot, icon, col, def_val) in [
                        (
                            0_u8,
                            ui_assets.icon_hp.clone(),
                            Color::srgb(0.28, 0.92, 0.56),
                            "HP 0",
                        ),
                        (
                            1_u8,
                            ui_assets.icon_atk.clone(),
                            Color::srgb(1.0, 0.42, 0.34),
                            "ATK 0",
                        ),
                        (
                            2_u8,
                            ui_assets.icon_spd.clone(),
                            Color::srgb(0.32, 0.86, 1.0),
                            "SPD 0.0",
                        ),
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
                                    ShowroomStatValText(slot),
                                    Text::new(def_val),
                                    TextFont {
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.92, 0.96, 1.0)),
                                    Node {
                                        min_width: Val::Px(54.0),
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

                // 2x2 Tactical Skill Grid: UNIQUE ATTACK | WEAKNESS | STRENGTH | COUNTERPLAY
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(7.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|grid| {
                    spawn_intel_box(
                        grid,
                        0,
                        "UNIQUE ATTACK",
                        Color::srgb(1.0, 0.62, 0.26),
                        ShowroomAttackText,
                    );
                    spawn_intel_box(
                        grid,
                        1,
                        "WEAKNESS",
                        Color::srgb(0.36, 0.96, 0.64),
                        ShowroomWeaknessText,
                    );
                    spawn_intel_box(
                        grid,
                        2,
                        "STRENGTH",
                        Color::srgb(1.0, 0.36, 0.44),
                        ShowroomStrengthText,
                    );
                    spawn_intel_box(
                        grid,
                        3,
                        "COUNTERPLAY",
                        Color::srgb(0.42, 0.88, 1.0),
                        ShowroomTipText,
                    );
                });

                // Dedicated LORE panel
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        border_radius: BorderRadius::all(Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.84)),
                    BorderColor::all(Color::srgba(0.42, 0.56, 0.78, 0.38)),
                ))
                .with_children(|lore| {
                    lore.spawn((
                        ShowroomFieldLabel(5),
                        Text::new("LORE"),
                        TextFont {
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.66, 0.78, 0.96)),
                    ));
                    lore.spawn((
                        ShowroomLoreText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(11.8),
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.93, 1.0)),
                    ));
                });

                // Compact scrollable 21-enemy selector strip with portraits (drag left/right or mouse wheel!)
                card.spawn((
                    ShowroomEnemyStrip,
                    ScrollPosition::default(),
                    bevy::picking::hover::Hovered::default(),
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        overflow: Overflow::scroll_x(),
                        column_gap: Val::Px(5.0),
                        padding: UiRect::bottom(Val::Px(3.0)),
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
                        With<ShowroomEnemyStrip>,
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
                .with_children(|chips| {
                    for (idx, kind) in crate::save::SHOWROOM_ENEMIES.iter().copied().enumerate() {
                        chips
                            .spawn((
                                ShowroomChip(idx),
                                Node {
                                    padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(9.0)),
                                    align_items: AlignItems::Center,
                                    flex_shrink: 0.0,
                                    column_gap: Val::Px(4.0),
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
                                    ImageNode::new(ui_assets.enemy_portrait(kind)),
                                    Node {
                                        width: Val::Px(22.0),
                                        height: Val::Px(22.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                c.spawn((
                                    ShowroomChipText(idx),
                                    Text::new(format!("{:02}", idx + 1)),
                                    TextFont {
                                        font_size: FontSize::Px(10.5),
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

fn spawn_intel_box<M: Component>(
    parent: &mut ChildSpawnerCommands,
    label_slot: u8,
    heading: &str,
    accent: Color,
    marker: M,
) {
    parent
        .spawn((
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
                ShowroomFieldLabel(label_slot),
                Text::new(heading),
                TextFont {
                    font_size: FontSize::Px(9.8),
                    ..default()
                },
                TextColor(accent),
            ));
            bx.spawn((
                marker,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(11.4),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.96, 1.0)),
            ));
        });
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowroomTextQueries<'w, 's> {
    pub count: Query<'w, 's, &'static mut Text, With<ShowroomCountText>>,
    pub name:
        Query<'w, 's, &'static mut Text, (With<ShowroomNameText>, Without<ShowroomCountText>)>,
    pub role: Query<
        'w,
        's,
        (&'static mut Text, &'static mut TextColor),
        (
            With<ShowroomRoleText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
        ),
    >,
    pub attack: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomAttackText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
        ),
    >,
    pub weakness: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomWeaknessText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
        ),
    >,
    pub strength: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomStrengthText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
        ),
    >,
    pub tip: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomTipText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
        ),
    >,
    pub lore: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomLoreText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
        ),
    >,
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowroomAuxQueries<'w, 's> {
    pub hint: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomDragHintText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
            Without<ShowroomChipText>,
            Without<ShowroomStatValText>,
            Without<ShowroomFieldLabel>,
        ),
    >,
    pub field_labels: Query<
        'w,
        's,
        (&'static ShowroomFieldLabel, &'static mut Text),
        (
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
            Without<ShowroomChipText>,
            Without<ShowroomStatValText>,
        ),
    >,
    pub stat_vals: Query<
        'w,
        's,
        (&'static ShowroomStatValText, &'static mut Text),
        (
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
            Without<ShowroomChipText>,
        ),
    >,
    pub chip_text: Query<
        'w,
        's,
        (
            &'static ShowroomChipText,
            &'static mut Text,
            &'static mut TextColor,
        ),
        (
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
        ),
    >,
}

#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct ShowroomModeQueries<'w, 's> {
    pub nav_chevrons: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ShowroomNavChevron>,
            Without<ShowroomOverlay>,
            Without<ShowroomStatFill>,
            Without<ShowroomShieldBreakerBadge>,
            Without<ShowroomEnemyStrip>,
            Without<ShowroomCountPill>,
        ),
    >,
    pub strip: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ShowroomEnemyStrip>,
            Without<ShowroomOverlay>,
            Without<ShowroomStatFill>,
            Without<ShowroomShieldBreakerBadge>,
            Without<ShowroomNavChevron>,
            Without<ShowroomCountPill>,
        ),
    >,
    pub count_pill: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ShowroomCountPill>,
            Without<ShowroomOverlay>,
            Without<ShowroomStatFill>,
            Without<ShowroomShieldBreakerBadge>,
            Without<ShowroomNavChevron>,
            Without<ShowroomEnemyStrip>,
        ),
    >,
    pub header_title: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomHeaderTitle>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
            Without<ShowroomChipText>,
            Without<ShowroomStatValText>,
            Without<ShowroomFieldLabel>,
            Without<ShowroomDragHintText>,
            Without<ShowroomCloseBtnText>,
        ),
    >,
    pub close_label: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ShowroomCloseBtnText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomAttackText>,
            Without<ShowroomWeaknessText>,
            Without<ShowroomStrengthText>,
            Without<ShowroomTipText>,
            Without<ShowroomLoreText>,
            Without<ShowroomChipText>,
            Without<ShowroomStatValText>,
            Without<ShowroomFieldLabel>,
            Without<ShowroomDragHintText>,
            Without<ShowroomHeaderTitle>,
        ),
    >,
}

/// Synchronizes the 3D Enemy Bestiary / Single-Enemy Showroom overlay, tactical 2x2 skill card,
/// Lore block, Shield Breaker badge, exact stat readouts, and all 21 selector chips.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showroom_ui(
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    showroom: Res<ShowroomModal>,
    mut overlay_q: Query<
        &mut Node,
        (
            With<ShowroomOverlay>,
            Without<ShowroomStatFill>,
            Without<ShowroomShieldBreakerBadge>,
            Without<ShowroomNavChevron>,
            Without<ShowroomEnemyStrip>,
            Without<ShowroomCountPill>,
        ),
    >,
    mut sb_badge_q: Query<
        &mut Node,
        (
            With<ShowroomShieldBreakerBadge>,
            Without<ShowroomOverlay>,
            Without<ShowroomStatFill>,
            Without<ShowroomNavChevron>,
            Without<ShowroomEnemyStrip>,
            Without<ShowroomCountPill>,
        ),
    >,
    mut role_pill_q: Query<&mut BorderColor, (With<ShowroomRolePill>, Without<ShowroomChip>)>,
    mut stat_bar_q: Query<
        (&ShowroomStatFill, &mut Node),
        (
            Without<ShowroomOverlay>,
            Without<ShowroomShieldBreakerBadge>,
            Without<ShowroomNavChevron>,
            Without<ShowroomEnemyStrip>,
            Without<ShowroomCountPill>,
        ),
    >,
    mut chip_q: Query<(&ShowroomChip, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: ShowroomTextQueries,
    mut aux: ShowroomAuxQueries,
    mut mode_q: ShowroomModeQueries,
) {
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
    let is_bestiary = matches!(showroom.mode, ShowroomMode::Bestiary);

    let chrome_disp = if is_bestiary {
        Display::Flex
    } else {
        Display::None
    };
    for mut n in &mut mode_q.nav_chevrons {
        n.display = chrome_disp;
    }
    if let Ok(mut s) = mode_q.strip.single_mut() {
        s.display = chrome_disp;
    }
    if let Ok(mut cp) = mode_q.count_pill.single_mut() {
        cp.display = chrome_disp;
    }
    if let Ok(mut ht) = mode_q.header_title.single_mut() {
        **ht = match (showroom.mode, is_de) {
            (ShowroomMode::WeaponShowcase(_), true) => "WAFFEN-DETAILS",
            (ShowroomMode::WeaponShowcase(_), false) => "WEAPON DETAILS",
            (ShowroomMode::SingleEnemy(_), true) => "GEGNER-DETAILS",
            (ShowroomMode::SingleEnemy(_), false) => "ENEMY DETAILS",
            (ShowroomMode::Bestiary, true) => "GEGNER",
            (ShowroomMode::Bestiary, false) => "ENEMIES",
        }
        .to_string();
    }
    if let Ok(mut cb) = mode_q.close_label.single_mut() {
        **cb = match (is_bestiary, is_de) {
            (false, true) => "ZURÜCK",
            (false, false) => "BACK",
            (true, true) => "SCHLIESSEN",
            (true, false) => "CLOSE",
        }
        .to_string();
    }

    if let Ok(mut hint) = aux.hint.single_mut() {
        **hint = match (is_bestiary, is_de) {
            (false, true) => "Ziehen: Drehen · Pinch: Zoom",
            (false, false) => "Drag to rotate · Pinch to zoom",
            (true, true) => "Ziehen: Drehen · Pinch: Zoom · Leiste wischen",
            (true, false) => "Drag to rotate · Pinch to zoom · Drag bar",
        }
        .to_string();
    }

    if let ShowroomMode::WeaponShowcase(weapon) = showroom.mode {
        let winfo = crate::save::weapon_showroom_info(weapon);
        for (lbl, mut text) in &mut aux.field_labels {
            **text = match (lbl.0, is_de) {
                (0, false) => "FIRE PATTERN",
                (0, true) => "FEUERMUSTER",
                (1, false) => "BEST AGAINST",
                (1, true) => "STARK GEGEN",
                (2, false) => "TRAITS",
                (2, true) => "EIGENSCHAFTEN",
                (3, false) => "TACTICAL TIP",
                (3, true) => "TAKTIK-TIPP",
                (4, _) => winfo.special_badge(is_de),
                (_, false) => "LORE",
                (_, true) => "HINTERGRUND",
            }
            .to_string();
        }
        if let Ok(mut t) = texts.name.single_mut() {
            **t = winfo.name(is_de).to_string();
        }
        if let Ok((mut t, mut col)) = texts.role.single_mut() {
            **t = winfo.role(is_de).to_string();
            col.0 = winfo.accent;
        }
        if let Ok(mut border) = role_pill_q.single_mut() {
            *border = BorderColor::all(winfo.accent.with_alpha(0.76));
        }
        if let Ok(mut sb_node) = sb_badge_q.single_mut() {
            sb_node.display = Display::Flex;
        }
        if let Ok(mut t) = texts.attack.single_mut() {
            **t = winfo.pattern(is_de).to_string();
        }
        if let Ok(mut t) = texts.weakness.single_mut() {
            **t = winfo.best_against(is_de).to_string();
        }
        if let Ok(mut t) = texts.strength.single_mut() {
            **t = winfo.traits(is_de).to_string();
        }
        if let Ok(mut t) = texts.tip.single_mut() {
            **t = winfo.tip(is_de).to_string();
        }
        if let Ok(mut t) = texts.lore.single_mut() {
            **t = winfo.lore(is_de).to_string();
        }
        for (bar, mut node) in &mut stat_bar_q {
            node.width = Val::Percent(
                match bar.0 {
                    0 => winfo.dmg_pct,
                    1 => winfo.rof_pct,
                    _ => winfo.spec_pct,
                }
                .clamp(6.0, 100.0),
            );
        }
        for (sv, mut t) in &mut aux.stat_vals {
            **t = match sv.0 {
                0 => format!("DMG {:.0}", winfo.dmg_pct),
                1 => format!("ROF {:.0}", winfo.rof_pct),
                _ => format!("SPEC {:.0}", winfo.spec_pct),
            };
        }
        return;
    }

    let single_enemy = match showroom.mode {
        ShowroomMode::SingleEnemy(k) => Some(k),
        _ => None,
    };
    for (lbl, mut text) in &mut aux.field_labels {
        **text = match (lbl.0, is_de) {
            (0, false) => "UNIQUE ATTACK",
            (0, true) => "SPEZIALANGRIFF",
            (1, false) => "WEAKNESS",
            (1, true) => "SCHWÄCHE",
            (2, false) => "STRENGTH",
            (2, true) => "STÄRKE",
            (3, false) => "COUNTERPLAY",
            (3, true) => "GEGENMITTEL",
            (4, false) => "SHIELD BREAKER",
            (4, true) => "SCHILDBRECHER",
            (_, false) => "LORE",
            (_, true) => "HINTERGRUND",
        }
        .to_string();
    }

    let total = crate::save::SHOWROOM_ENEMIES.len();
    let discovered = profile.discovered_enemy_count();
    let idx = showroom.selected_index.min(total.saturating_sub(1));
    let (kind, unlocked) = if let Some(k) = single_enemy {
        (k, true)
    } else {
        let k = crate::save::SHOWROOM_ENEMIES[idx];
        (k, profile.has_encountered_enemy(k))
    };
    let info = crate::save::enemy_showroom_info(kind);

    if let Ok(mut t) = texts.count.single_mut() {
        **t = if is_de {
            format!("{discovered} / {total} ENTDECKT")
        } else {
            format!("{discovered} / {total} DISCOVERED")
        };
    }

    if let Ok(mut t) = texts.name.single_mut() {
        **t = if unlocked {
            info.name(is_de).to_string()
        } else if is_de {
            format!("??? (Gegner #{:02})", idx + 1)
        } else {
            format!("??? (Enemy #{:02})", idx + 1)
        };
    }

    if let Ok((mut t, mut col)) = texts.role.single_mut() {
        if unlocked {
            **t = info.role(is_de).to_string();
            col.0 = info.accent;
        } else {
            **t = if is_de {
                "NOCH UNBEKANNT".to_string()
            } else {
                "UNDISCOVERED".to_string()
            };
            col.0 = Color::srgb(0.62, 0.68, 0.80);
        }
    }
    if let Ok(mut border) = role_pill_q.single_mut() {
        *border = BorderColor::all(if unlocked {
            info.accent.with_alpha(0.70)
        } else {
            Color::srgba(0.45, 0.52, 0.66, 0.45)
        });
    }

    if let Ok(mut sb_node) = sb_badge_q.single_mut() {
        sb_node.display = if unlocked && info.shield_breaker {
            Display::Flex
        } else {
            Display::None
        };
    }

    if let Ok(mut t) = texts.attack.single_mut() {
        **t = if unlocked {
            info.attack(is_de).to_string()
        } else {
            "???".to_string()
        };
    }
    if let Ok(mut t) = texts.weakness.single_mut() {
        **t = if unlocked {
            info.weakness(is_de).to_string()
        } else {
            "???".to_string()
        };
    }
    if let Ok(mut t) = texts.strength.single_mut() {
        **t = if unlocked {
            info.strength(is_de).to_string()
        } else {
            "???".to_string()
        };
    }
    if let Ok(mut t) = texts.tip.single_mut() {
        **t = if unlocked {
            info.tip(is_de).to_string()
        } else if is_de {
            "Begegne diesem Gegner im Kampf!".to_string()
        } else {
            "Fight this enemy in battle to unlock details!".to_string()
        };
    }
    if let Ok(mut t) = texts.lore.single_mut() {
        **t = if unlocked {
            info.lore(is_de).to_string()
        } else if is_de {
            "Triff diesen Gegner im Kampf, um seine Details freizuschalten.".to_string()
        } else {
            "Encounter this enemy in battle to unlock its details.".to_string()
        };
    }

    let stats = tuxfighter_sim::components::SwarmUnit::spawn_stats(
        tuxfighter_sim::components::Team::Enemy,
        kind,
        false,
        0.0,
    );
    let hp_pct = if unlocked {
        ((stats.max_hp.ln() / 2200.0_f32.ln()) * 100.0).clamp(14.0, 100.0)
    } else {
        6.0
    };
    let pow_pct = if unlocked {
        ((stats.dps / 72.0) * 100.0).clamp(16.0, 100.0)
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
    for (sv, mut t) in &mut aux.stat_vals {
        **t = if unlocked {
            match sv.0 {
                0 => format!("HP {:.0}", stats.max_hp),
                1 => format!("ATK {:.0}", stats.dps),
                _ => format!("SPD {:.1}", stats.speed),
            }
        } else {
            match sv.0 {
                0 => "HP ???".to_string(),
                1 => "ATK ???".to_string(),
                _ => "SPD ???".to_string(),
            }
        };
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

    for (chip, mut text, mut color) in &mut aux.chip_text {
        let c_kind = crate::save::SHOWROOM_ENEMIES[chip.0];
        let c_open = profile.has_encountered_enemy(c_kind);
        if c_open {
            let short = crate::save::enemy_showroom_info(c_kind)
                .name(is_de)
                .split_whitespace()
                .next()
                .unwrap_or("Foe");
            **text = format!("{:02} {short}", chip.0 + 1);
            color.0 = Color::WHITE;
        } else {
            **text = format!("{:02} ???", chip.0 + 1);
            color.0 = Color::srgb(0.50, 0.56, 0.68);
        }
    }
}
