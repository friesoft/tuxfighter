use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{RepoTab, RepoTabPanel, StageActionQueue, UiAssets};
use crate::save::SaveProfile;

pub(crate) fn spawn_tab_stages(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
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
                    let (biome_tag, bg_col, border_col) = biomes[stage_idx / 2];
                    grid.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(120.0),
                            min_width: Val::Px(108.0),
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(10.0)),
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
                        move |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                            queue.load_stage = Some(stage_idx);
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
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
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
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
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
