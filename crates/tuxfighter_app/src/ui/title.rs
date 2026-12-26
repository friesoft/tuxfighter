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
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.56)),
        ))
        .with_children(|title| {
            title.spawn((
                Text::new("TUXFIGHTER"),
                TextFont {
                    font_size: FontSize::Px(46.0),
                    ..default()
                },
                TextColor(Color::srgb(0.46, 0.94, 1.0)),
            ));
            title.spawn((
                TitleStageText,
                Text::new("Stage 01"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.36)),
            ));
            title
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(0.92, 0.76, 0.28, 0.65)),
                    BackgroundColor(Color::srgba(0.08, 0.11, 0.18, 0.90)),
                ))
                .with_children(|goal| {
                    goal.spawn((
                        TitleNextGoalText,
                        Text::new("NEXT UNLOCK: Cool Shades Tux (0/15 enemies)"),
                        TextFont {
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.90, 0.44)),
                    ));
                });

            // Clean 4-row 276px action block: PLAY | SHOP & SQUAD + SHOWROOM | TROPHIES + SETTINGS | HOW TO PLAY
            title
                .spawn(Node {
                    margin: UiRect::top(Val::Px(8.0)),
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
                        super::sliced_chrome(ui_assets.chrome_btn_primary.clone(), 20.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(56.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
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

                    // Row 2: SHOP & SQUAD + SHOWROOM
                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            super::sliced_chrome(ui_assets.chrome_btn_secondary.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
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
                            super::sliced_chrome(ui_assets.chrome_btn_secondary.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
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
                            super::sliced_chrome(ui_assets.chrome_btn_gold.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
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
                            ));
                        });

                        row.spawn((
                            super::sliced_chrome(ui_assets.chrome_btn_secondary.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(46.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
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

                    // Row 4: Compact HOW TO PLAY button (Warm-Up now lives neatly inside How To Play)
                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(40.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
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
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.84, 0.90, 0.98)),
                        ));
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
                Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.14, 0.24, 0.94)),
                BorderColor::all(Color::srgb(0.32, 0.94, 1.0)),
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
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.28, 0.34, 0.48)),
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
