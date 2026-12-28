use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{
    IntroModalOpen, LocalizedLabel, RepoTab, RepositoryActiveTab, RepositoryMenuOpen,
    ShowroomModal, ShowroomMode, StageActionQueue, TitleNextGoalText, TitleOverlay, TitleStageText,
    TutorialBannerBox, TutorialBannerText, UiAssets,
};
use crate::i18n::UiKey;

pub(crate) fn spawn_title_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Clean, approachable live-background Start Page (zero technical jargon).
    commands
        .spawn((
            TitleOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.34)),
        ))
        .with_children(|title| {
            title.spawn((
                ImageNode::new(ui_assets.chrome_title_logo.clone()),
                Node {
                    width: Val::Px(244.0),
                    height: Val::Px(92.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            title.spawn((
                TitleStageText,
                Text::new("Stage 01"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.88, 0.38)),
            ));
            title
                .spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|goal| {
                    goal.spawn((
                        super::TitleNextGoalIcon,
                        ImageNode::new(ui_assets.icon_atk.clone()),
                        Node {
                            width: Val::Px(16.0),
                            height: Val::Px(16.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    goal.spawn((
                        TitleNextGoalText,
                        Text::new("NEXT UNLOCK: Cool Shades Tux (0/15)"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.90, 0.44)),
                    ));
                });

            // Clean 4-row 276px action block: PLAY | SHOP & SQUAD + ENEMIES | TROPHIES + SETTINGS | HOW TO PLAY
            // Bottom margin offsets the top logo/stage/goal block so PLAY sits dead-center at y = 0.48 on 1280x720.
            title
                .spawn(Node {
                    margin: UiRect::new(Val::Px(0.0), Val::Px(0.0), Val::Px(4.0), Val::Px(24.0)),
                    width: Val::Px(276.0),
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|col| {
                    // Row 1: Primary PLAY button
                    col.spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 28.0, 18.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(56.0),
                            padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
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
                                width: Val::Px(22.0),
                                height: Val::Px(22.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        btn.spawn((
                            LocalizedLabel(UiKey::PlayTitleBtn),
                            Text::new("PLAY"),
                            TextFont {
                                font_size: FontSize::Px(21.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    // Row 2: SHOP & SQUAD + ENEMIES
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_secondary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(48.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             mut active_tab: ResMut<RepositoryActiveTab>,
                             mut repo_open: ResMut<RepositoryMenuOpen>| {
                                active_tab.0 = RepoTab::Upgrades;
                                repo_open.0 = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::new(ui_assets.icon_shield.clone()),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                LocalizedLabel(UiKey::ShopSquadBtn),
                                Text::new("SHOP & SQUAD"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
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
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(48.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                                showroom.mode = ShowroomMode::Bestiary;
                                showroom.open = true;
                                showroom.auto_spin = true;
                                showroom.zoom = 1.0;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::new(ui_assets.icon_fortress.clone()),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                LocalizedLabel(UiKey::EnemiesBtn),
                                Text::new("ENEMIES"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                    // Row 3: TROPHIES + SETTINGS
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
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
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(48.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             mut active_tab: ResMut<RepositoryActiveTab>,
                             mut repo_open: ResMut<RepositoryMenuOpen>| {
                                active_tab.0 = RepoTab::Trophies;
                                repo_open.0 = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::new(ui_assets.icon_trophy.clone()),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                LocalizedLabel(UiKey::TrophiesBtn),
                                Text::new("TROPHIES"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.16, 0.08, 0.02)),
                                // Dark ink reads sharply on warm gold button chrome.
                            ));
                        });

                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_secondary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(48.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             mut active_tab: ResMut<RepositoryActiveTab>,
                             mut repo_open: ResMut<RepositoryMenuOpen>| {
                                active_tab.0 = RepoTab::Settings;
                                repo_open.0 = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::new(ui_assets.icon_gear.clone()),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                LocalizedLabel(UiKey::TabSettings),
                                Text::new("SETTINGS"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                    // Row 4: Unified RANKING + HOW TO PLAY buttons (preserves PLAY dead-center at y = 0.48)
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_secondary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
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
                                    width: Val::Px(15.0),
                                    height: Val::Px(15.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                LocalizedLabel(UiKey::TabScores),
                                Text::new("RANKING"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.90, 0.44)),
                            ));
                        });

                        row.spawn((
                            super::sliced_chrome_axes(
                                ui_assets.chrome_btn_secondary.clone(),
                                24.0,
                                16.0,
                            ),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut intro: ResMut<IntroModalOpen>| {
                                intro.0 = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::HowToPlayBtn),
                                Text::new("HOW TO PLAY"),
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

    // Interactive Playable Stage 0 Warm-Up Banner (clean single-line prompt + SKIP button).
    commands
        .spawn((
            TutorialBannerBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(56.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_panel_accent.clone(), 36.0, 20.0),
                Node {
                    padding: UiRect::axes(Val::Px(28.0), Val::Px(16.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
            ))
            .with_children(|pill| {
                pill.spawn((
                    TutorialBannerText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.98, 1.0)),
                ));
                pill.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_secondary.clone(), 22.0, 14.0),
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                        queue.skip_tutorial = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("SKIP"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });
        });
}
