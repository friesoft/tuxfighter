use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{
    DistroWheelModal, IntroModalOpen, LocalizedLabel, RepoTab, RepositoryActiveTab,
    RepositoryMenuOpen, ShowroomModal, StageActionQueue, TitleBuildText, TitleNextGoalText,
    TitleOverlay, TitleStageText, TutorialBannerBox, TutorialBannerText, UiAssets,
};
use crate::i18n::UiKey;

pub(crate) fn spawn_title_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Live-background Title Screen overlay so the game never launches straight into combat!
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
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.11, 0.68)),
        ))
        .with_children(|title| {
            title.spawn((
                Text::new("TUXFIGHTER"),
                TextFont {
                    font_size: FontSize::Px(46.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 0.94, 1.0)),
            ));
            title.spawn((
                LocalizedLabel(UiKey::TitleSubtitle),
                Text::new("OPEN-SOURCE 3D SQUAD SHOOTER"),
                TextFont {
                    font_size: FontSize::Px(13.5),
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.90, 0.98)),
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
            title.spawn((
                TitleBuildText,
                Text::new("Nano (^X)  ·  Ubuntu"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.68, 0.94, 0.84)),
            ));
            title
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(999.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(1.0, 0.82, 0.28, 0.72)),
                    BackgroundColor(Color::srgba(0.10, 0.14, 0.24, 0.90)),
                ))
                .with_children(|goal| {
                    goal.spawn((
                        TitleNextGoalText,
                        Text::new("NEXT UNLOCK: Cool Shades Tux (0/15 enemies)"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.90, 0.42)),
                    ));
                });

            // Vertically aligned equal-size primary action buttons (crisp on phones & desktop).
            title
                .spawn(Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    width: Val::Px(280.0),
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_btn_primary.clone(), 20.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(52.0),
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
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        btn.spawn((
                            LocalizedLabel(UiKey::PlayTitleBtn),
                            Text::new("PLAY"),
                            TextFont {
                                font_size: FontSize::Px(19.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_btn_secondary.clone(), 20.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(52.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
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
                            ImageNode::new(ui_assets.icon_menu.clone()),
                            Node {
                                width: Val::Px(19.0),
                                height: Val::Px(19.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        btn.spawn((
                            LocalizedLabel(UiKey::MenuBtn),
                            Text::new("MENU"),
                            TextFont {
                                font_size: FontSize::Px(19.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_btn_gold.clone(), 20.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(52.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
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
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        btn.spawn((
                            LocalizedLabel(UiKey::TrophiesBtn),
                            Text::new("TROPHIES"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.16, 0.08, 0.02)),
                        ));
                    });

                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_btn_danger.clone(), 20.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(52.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut showroom: ResMut<ShowroomModal>| {
                            showroom.open = true;
                            showroom.auto_spin = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            ImageNode::new(ui_assets.icon_fortress.clone()),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        btn.spawn((
                            Text::new("SHOWROOM"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });

            // Secondary row aligned to exact same width (280px) with equal-height painted buttons.
            title
                .spawn(Node {
                    margin: UiRect::top(Val::Px(4.0)),
                    width: Val::Px(280.0),
                    max_width: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(42.0),
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .observe(
                        |_click: On<PointerClick>, mut wheel: ResMut<DistroWheelModal>| {
                            wheel.open = true;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            LocalizedLabel(UiKey::BuildWheelBtn),
                            Text::new("PATH & DISTRO"),
                            TextFont {
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.76, 0.94, 1.0)),
                        ));
                    });

                    col.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|pair| {
                        pair.spawn((
                            super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(42.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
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
                                TextColor(Color::WHITE),
                            ));
                        });

                        pair.spawn((
                            super::sliced_chrome(ui_assets.chrome_btn_primary.clone(), 16.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(42.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .observe(
                            |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                queue.start_tutorial = true;
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::PlayTutorialBtn),
                                Text::new("WARM-UP"),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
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
