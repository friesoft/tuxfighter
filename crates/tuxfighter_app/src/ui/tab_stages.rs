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
            // Primary button to jump right into the active campaign stage
            col.spawn((
                super::sliced_chrome(ui_assets.chrome_btn_primary.clone(), 16.0),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(46.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                },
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
                        Color::srgb(0.11, 0.24, 0.38),
                        Color::srgb(0.28, 0.62, 0.84),
                    ),
                    (
                        "CLOUD",
                        Color::srgb(0.32, 0.22, 0.12),
                        Color::srgb(0.84, 0.64, 0.28),
                    ),
                    (
                        "FOUNDRY",
                        Color::srgb(0.34, 0.16, 0.14),
                        Color::srgb(0.86, 0.42, 0.30),
                    ),
                    (
                        "ABYSS",
                        Color::srgb(0.10, 0.26, 0.24),
                        Color::srgb(0.26, 0.78, 0.64),
                    ),
                    (
                        "CITADEL",
                        Color::srgb(0.22, 0.18, 0.36),
                        Color::srgb(0.62, 0.48, 0.88),
                    ),
                ];
                for stage_idx in 0..10 {
                    let (biome_tag, bg_col, border_col) = biomes[stage_idx / 2];
                    grid.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(120.0),
                            min_width: Val::Px(108.0),
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderColor::all(border_col),
                        BackgroundColor(bg_col),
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
                            Text::new(format!("S{:02} {biome_tag}\n[---]", stage_idx + 1)),
                            TextFont {
                                font_size: FontSize::Px(12.5),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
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
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(220.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(11.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.84, 0.42, 0.78)),
                        BackgroundColor(Color::srgb(0.32, 0.14, 0.30)),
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
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(220.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(11.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.90, 0.74, 0.28)),
                        BackgroundColor(Color::srgb(0.36, 0.25, 0.09)),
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
                            TextColor(Color::WHITE),
                        ));
                    });
            });
        });
}

/// Opt-in Developer Tools tab (visible only when `settings.dev_mode` is toggled ON in Settings).
pub(crate) fn spawn_tab_dev(scroll: &mut ChildSpawnerCommands) {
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
                TextColor(Color::srgb(0.76, 0.86, 0.96)),
            ));
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                for stage_idx in 0..10 {
                    grid.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(64.0),
                            min_width: Val::Px(60.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.42, 0.56, 0.74)),
                        BackgroundColor(Color::srgb(0.14, 0.20, 0.30)),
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
                TextColor(Color::srgb(0.76, 0.86, 0.96)),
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
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(170.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.88, 0.72, 0.26)),
                    BackgroundColor(Color::srgb(0.32, 0.24, 0.08)),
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
                        TextColor(Color::WHITE),
                    ));
                });

                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(190.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.36, 0.76, 0.94)),
                    BackgroundColor(Color::srgb(0.10, 0.24, 0.36)),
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
                        Text::new("Unlock All Showroom Enemies"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(170.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.84, 0.42, 0.46)),
                    BackgroundColor(Color::srgb(0.34, 0.14, 0.18)),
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
pub struct CurrentStagePlayBtnText;

#[derive(Component, Clone, Copy)]
pub struct StageStarLabel(pub usize);

/// Keeps every 5-Biome World Map stage button updated with its persistent 3-Star medal rating!
pub fn sync_world_map_stars(
    profile: Res<SaveProfile>,
    mut q: Query<(&StageStarLabel, &mut Text), Without<CurrentStagePlayBtnText>>,
    mut play_q: Query<&mut Text, (With<CurrentStagePlayBtnText>, Without<StageStarLabel>)>,
) {
    if !profile.is_changed() {
        return;
    }
    if let Ok(mut t) = play_q.single_mut() {
        **t = format!("PLAY STAGE {:02}", profile.current_stage + 1);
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
