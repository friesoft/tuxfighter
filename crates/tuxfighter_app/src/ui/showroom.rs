use bevy::picking::events::{PointerClick, PointerDrag, PointerDragEnd, PointerDragStart};
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{
    LocalizedLabel, ShowroomChip, ShowroomChipText, ShowroomCountText, ShowroomDescText,
    ShowroomDragHintText, ShowroomDragZone, ShowroomModal, ShowroomNameText, ShowroomOverlay,
    ShowroomRoleText, ShowroomStatFill, ShowroomTipText, UiAssets,
};
use crate::i18n::{ActiveLanguage, UiKey};
use crate::save::SaveProfile;

pub(crate) fn spawn_enemy_showroom_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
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
                super::sliced_chrome(ui_assets.chrome_panel_accent.clone(), 20.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(760.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(11.0)),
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
                                showroom.dragging = false;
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

            // Transparent full-middle interactive drag viewport with minimal floating edge chevrons
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|mid| {
                // Floating left edge chevron
                mid.spawn((
                    Node {
                        width: Val::Px(42.0),
                        height: Val::Px(42.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(21.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.09, 0.14, 0.72)),
                    BorderColor::all(Color::srgba(0.45, 0.62, 0.80, 0.55)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                        let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                        showroom.selected_index =
                            (showroom.selected_index as isize - 1).rem_euclid(len) as usize;
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        Text::new("<"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                mid.spawn((
                    ShowroomDragZone,
                    Node {
                        flex_grow: 1.0,
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexEnd,
                        padding: UiRect::bottom(Val::Px(8.0)),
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
                        BackgroundColor(Color::srgba(0.05, 0.08, 0.13, 0.68)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ShowroomDragHintText,
                            Text::new("Drag to rotate · Pinch to zoom · Swipe card"),
                            TextFont {
                                font_size: FontSize::Px(11.0),
                                ..default()
                            },
                            TextColor(Color::srgba(0.84, 0.92, 1.0, 0.88)),
                        ));
                    });
                });

                // Floating right edge chevron
                mid.spawn((
                    Node {
                        width: Val::Px(42.0),
                        height: Val::Px(42.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(21.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        margin: UiRect::right(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.09, 0.14, 0.72)),
                    BorderColor::all(Color::srgba(0.45, 0.62, 0.80, 0.55)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                        let len = crate::save::SHOWROOM_ENEMIES.len() as isize;
                        showroom.selected_index =
                            (showroom.selected_index as isize + 1).rem_euclid(len) as usize;
                    },
                )
                .with_children(|b| {
                    b.spawn((
                        Text::new(">"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });

            // Bottom Inspector Card (Swipe left/right to browse enemies!)
            root.spawn((
                super::sliced_chrome(ui_assets.chrome_panel_dark.clone(), 22.0),
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(760.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(9.0),
                    ..default()
                },
            ))
            .observe(
                |_start: On<PointerDragStart>, mut showroom: ResMut<ShowroomModal>| {
                    showroom.swipe_accum_x = 0.0;
                },
            )
            .observe(
                |drag: On<PointerDrag>, mut showroom: ResMut<ShowroomModal>| {
                    showroom.swipe_accum_x += drag.delta.x;
                },
            )
            .observe(
                |_end: On<PointerDragEnd>, mut showroom: ResMut<ShowroomModal>| {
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
                    showroom.swipe_accum_x = 0.0;
                },
            )
            .with_children(|card| {
                // Row 1: Name + Threat Role Badge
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

                // Row 4: 11 Enemy Selector Chips with rendered portrait thumbnails!
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(5.0),
                    row_gap: Val::Px(5.0),
                    ..default()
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
                                    column_gap: Val::Px(5.0),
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
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    showroom: Res<ShowroomModal>,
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
    mut hint_q: Query<
        &mut Text,
        (
            With<ShowroomDragHintText>,
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
            Without<ShowroomChipText>,
        ),
    >,
    mut chip_text_q: Query<
        (&ShowroomChipText, &mut Text, &mut TextColor),
        (
            Without<ShowroomCountText>,
            Without<ShowroomNameText>,
            Without<ShowroomRoleText>,
            Without<ShowroomDescText>,
            Without<ShowroomTipText>,
            Without<ShowroomDragHintText>,
        ),
    >,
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
    if let Ok(mut hint) = hint_q.single_mut() {
        **hint = if is_de {
            "Ziehen: Drehen · Pinch: Zoom · Karte wischen".to_string()
        } else {
            "Drag to rotate · Pinch to zoom · Swipe card".to_string()
        };
    }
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
