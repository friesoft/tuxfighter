use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    DefenseGarrison, EditorPath, MatchState, MatchStats, RepositoryUpgrades, ShowcaseKind,
    ShowcasePause, SimFeedback, WaveDirector, WeaponKind,
};
use tuxfighter_sim::endless::EndlessRunState;

use super::{
    AchievementToastBox, AchievementToastText, DistroWheelGraphic, DistroWheelModal,
    DistroWheelOverlay, DistroWheelResultText, DraftModuleBtnText, DraftModuleRow,
    EditorPathBonusText, EditorPathBtn, IntroBodyText, IntroModalOpen, IntroOverlay,
    LocalizedLabel, MatchOverlay, MatchOverlayTitle, NextStageButton, NextStageButtonText,
    PerkCardDescText, PerkCardSlot, PerkCardTitleText, PerkDraftHeaderText, PerkDraftOverlay,
    RepositoryMenuOpen, ShowcaseBadgeText, ShowcaseCard, ShowcaseCountdownText, ShowcaseDescText,
    ShowcaseOverlay, ShowcaseTitleText, ShowcaseWaveIntelText, StageActionQueue, TitleNextGoalText,
    UiAssets, VictoryDebriefBox, VictoryDebriefText,
};
use crate::achievements::AchievementToastQueue;
use crate::i18n::{ActiveLanguage, UiKey, tr, tr_kernel_module_desc, tr_stage_debrief};
use crate::save::{SaveProfile, save_profile};
use crate::textures::update_countdown_ring_image;

pub(crate) fn spawn_perk_draft_overlay(commands: &mut Commands) {
    // Between-wave "Pick 1 of 3 Crazy Super-Perks!" modal (Vampire-Survivors style excitement!).
    commands
        .spawn((
            PerkDraftOverlay,
            GlobalZIndex(45),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(16.0),
                padding: UiRect::all(Val::Px(20.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.78)),
        ))
        .with_children(|root| {
            root.spawn((
                PerkDraftHeaderText,
                Text::new("WAVE CLEARED! PICK A SUPER PERK! (1 / 2 / 3)"),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.88, 0.30)),
            ));

            root.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(14.0),
                row_gap: Val::Px(14.0),
                max_width: Val::Px(780.0),
                ..default()
            })
            .with_children(|cards| {
                for slot in 0..3 {
                    cards
                        .spawn((
                            PerkCardSlot(slot),
                            Node {
                                width: Val::Px(225.0),
                                min_height: Val::Px(138.0),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::all(Val::Px(16.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(18.0)),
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
                                let kind = draft.choices[slot];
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
                                PerkCardTitleText(slot),
                                Text::new("SUPER PERK"),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            card.spawn((
                                PerkCardDescText(slot),
                                Text::new("Stackable power-up!"),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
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
    // Centered Coin-Flip Zoom-In Showcase Popup (pauses wave for 5s on new Weapon or Boss arrival!).
    commands
        .spawn((
            ShowcaseOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(22.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.68)),
        ))
        .observe(
            |_click: On<PointerClick>, mut showcase: ResMut<ShowcasePause>| {
                if showcase.active && showcase.age >= 0.35 {
                    showcase.dismiss();
                }
            },
        )
        .with_children(|overlay| {
            overlay
                .spawn((
                    ShowcaseCard,
                    UiTransform::default(),
                    Node {
                        width: Val::Percent(88.0),
                        max_width: Val::Px(430.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        border_radius: BorderRadius::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.11, 0.20, 0.96)),
                    BorderColor::all(Color::srgb(0.32, 0.88, 1.0)),
                ))
                .with_children(|card| {
                    // Top row: category badge + 5s circular countdown ring!
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn((
                            ShowcaseBadgeText,
                            Text::new("NEW WEAPON!"),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.86, 0.32)),
                        ));

                        // 56x56 circular countdown ring with centered numeric seconds!
                        top.spawn((
                            ImageNode::new(ui_assets.countdown_ring.clone()),
                            Node {
                                width: Val::Px(52.0),
                                height: Val::Px(52.0),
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
                                    font_size: FontSize::Px(20.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });

                    card.spawn((
                        ShowcaseTitleText,
                        Text::new("grep 3-Way"),
                        TextFont {
                            font_size: FontSize::Px(26.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.96, 1.0)),
                    ));

                    card.spawn((
                        ShowcaseDescText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.95, 1.0)),
                    ));

                    // Divider pill showing current/upcoming wave enemies & stage Boss!
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(12.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.11, 0.16, 0.28, 0.90)),
                    ))
                    .with_children(|intel| {
                        intel.spawn((
                            ShowcaseWaveIntelText,
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.84, 0.90, 0.98)),
                        ));
                    });

                    card.spawn((
                        LocalizedLabel(UiKey::TapToContinue),
                        Text::new("Tap card to skip countdown"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgba(0.65, 0.78, 0.92, 0.85)),
                    ));
                });
        });
}

pub(crate) fn spawn_match_overlay(commands: &mut Commands, ui_assets: &UiAssets) {
    // Victory / Kernel Panic / Pause overlay (with Endless Kernel Module draft cards).
    commands
        .spawn((
            MatchOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                padding: UiRect::all(Val::Px(24.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.82)),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                MatchOverlayTitle,
                Text::new("WAVES CLEARED!"),
                TextFont {
                    font_size: FontSize::Px(26.0),
                    ..default()
                },
                TextColor(Color::srgb(0.42, 1.0, 0.65)),
            ));

            // Post-stage Security Debrief / Linux Field Notes card (shown on Victory!).
            overlay
                .spawn((
                    VictoryDebriefBox,
                    Node {
                        width: Val::Percent(90.0),
                        max_width: Val::Px(540.0),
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
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.94, 1.0)),
                    ));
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
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.16, 0.34, 0.68)),
                        ))
                        .observe(
                            move |_click: On<PointerClick>, mut queue: ResMut<StageActionQueue>| {
                                queue.pick_draft_module = Some(idx);
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                DraftModuleBtnText(idx),
                                Text::new("MODULE"),
                                TextFont {
                                    font_size: FontSize::Px(14.0),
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

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_overlay_and_toasts(
    stats: Res<MatchStats>,
    state: Res<State<MatchState>>,
    profile: Res<SaveProfile>,
    endless: Res<EndlessRunState>,
    active_lang: Res<ActiveLanguage>,
    repo_open: Res<RepositoryMenuOpen>,
    toasts: Res<AchievementToastQueue>,
    mut toast_box_q: Query<
        &mut Node,
        (
            With<AchievementToastBox>,
            Without<MatchOverlay>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
        ),
    >,
    mut toast_text_q: Query<
        &mut Text,
        (
            With<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut overlay_q: Query<
        &mut Node,
        (
            With<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
            Without<DraftModuleRow>,
        ),
    >,
    mut next_stage_q: Query<
        &mut Node,
        (
            With<NextStageButton>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<DraftModuleRow>,
        ),
    >,
    mut draft_row_q: Query<
        &mut Node,
        (
            With<DraftModuleRow>,
            Without<MatchOverlay>,
            Without<AchievementToastBox>,
            Without<NextStageButton>,
        ),
    >,
    mut overlay_title_q: Query<
        &mut Text,
        (
            With<MatchOverlayTitle>,
            Without<AchievementToastText>,
            Without<NextStageButtonText>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut next_btn_text_q: Query<
        &mut Text,
        (
            With<NextStageButtonText>,
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<DraftModuleBtnText>,
        ),
    >,
    mut draft_btn_texts_q: Query<
        (&DraftModuleBtnText, &mut Text),
        (
            Without<AchievementToastText>,
            Without<MatchOverlayTitle>,
            Without<NextStageButtonText>,
        ),
    >,
) {
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();

    if let Ok(mut box_node) = toast_box_q.single_mut() {
        if let Some((ref title, reward, _)) = toasts.active {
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
        let show_overlay =
            !repo_open.0 && !matches!(*state.get(), MatchState::Playing | MatchState::Title);
        overlay_node.display = if show_overlay {
            Display::Flex
        } else {
            Display::None
        };

        let is_victory = *state.get() == MatchState::Victory;
        let show_draft = is_victory && endless.active && endless.pending_draft.is_some();

        if let Ok(mut draft_node) = draft_row_q.single_mut() {
            draft_node.display = if show_draft {
                Display::Flex
            } else {
                Display::None
            };
        }

        if let Some(picks) = endless.pending_draft {
            for (slot, mut text) in &mut draft_btn_texts_q {
                if let Some(&module) = picks.get(slot.0) {
                    **text = format!(
                        "{}\n{}",
                        module.display_name(),
                        tr_kernel_module_desc(lang, module)
                    );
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
            **next_text = if !endless.active && profile.current_stage >= 14 {
                tr(lang, UiKey::EnterEndless).to_string()
            } else {
                tr(lang, UiKey::NextStage).to_string()
            };
        }

        if show_overlay && let Ok(mut title) = overlay_title_q.single_mut() {
            match *state.get() {
                MatchState::Victory => {
                    if show_draft {
                        **title = if is_de {
                            format!(
                                "STAGE {} GESCHAFFT! (+{}c) — KERNEL MODULE:",
                                stats.level_index, stats.commits_earned
                            )
                        } else {
                            format!(
                                "STAGE {} CLEARED! (+{}c) — PICK A KERNEL MODULE:",
                                stats.level_index, stats.commits_earned
                            )
                        };
                    } else {
                        **title = if is_de {
                            format!(
                                "WELLEN GESCHAFFT — BOSS BESIEGT! (+{} Commits)",
                                stats.commits_earned
                            )
                        } else {
                            format!(
                                "WAVES CLEARED — BOSS DEFEATED! (+{} Commits)",
                                stats.commits_earned
                            )
                        };
                    }
                }
                MatchState::KernelPanic => {
                    if endless.active {
                        **title = if is_de {
                            format!("KERNEL PANIC! — Stage {} erreicht", stats.level_index)
                        } else {
                            format!("KERNEL PANIC! — Reached Stage {}", stats.level_index)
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
}

/// Triggers and animates the centered Coin-Flip Zoom-In Showcase Card for 5 seconds when
/// equipping a new mid-run weapon or facing an incoming Stage Boss — complete with live circular
/// countdown ring and current/upcoming enemy & Boss intel!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_showcase_popup(
    mut res: ShowcaseRes,
    mut feedback: MessageReader<SimFeedback>,
    mut overlay_q: Query<&mut Node, With<ShowcaseOverlay>>,
    mut card_q: Query<(&mut UiTransform, &mut BorderColor), With<ShowcaseCard>>,
    mut badge_q: Query<
        &mut Text,
        (
            With<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ShowcaseTitleText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut desc_q: Query<
        &mut Text,
        (
            With<ShowcaseDescText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseWaveIntelText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut intel_q: Query<
        &mut Text,
        (
            With<ShowcaseWaveIntelText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseCountdownText>,
        ),
    >,
    mut count_q: Query<
        &mut Text,
        (
            With<ShowcaseCountdownText>,
            Without<ShowcaseBadgeText>,
            Without<ShowcaseTitleText>,
            Without<ShowcaseDescText>,
            Without<ShowcaseWaveIntelText>,
        ),
    >,
) {
    // 1. Trigger a 5-second wave pause whenever a new Weapon is equipped or a Stage Boss arrives!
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
        if let Ok(mut node) = overlay_q.single_mut() {
            node.display = Display::None;
        }
        return;
    }

    let Ok(mut overlay_node) = overlay_q.single_mut() else {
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

    // 2. Coin-flip + Zoom-in entrance animation (first 0.58s spins & zooms in like a coin!).
    let t = (res.showcase.age / 0.58).clamp(0.0, 1.0);
    let zoom = if t < 1.0 {
        0.18 + 0.82 * (1.0 - (1.0 - t).powi(3)) + (t * std::f32::consts::PI).sin() * 0.12
    } else {
        1.0
    };
    let coin_flip_x = if t < 1.0 {
        (t * std::f32::consts::TAU * 1.5).cos().abs().max(0.08)
    } else {
        1.0
    };

    let (accent_rgba, accent_color) = match res.showcase.kind {
        Some(ShowcaseKind::Weapon(WeaponKind::RmRfPlasma)) => {
            ([255, 86, 152, 255], Color::srgb(1.0, 0.34, 0.60))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::SystemdMinigun)) => {
            ([205, 120, 255, 255], Color::srgb(0.80, 0.47, 1.0))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::GccRailgun)) => {
            ([255, 218, 72, 255], Color::srgb(1.0, 0.85, 0.28))
        }
        Some(ShowcaseKind::Weapon(WeaponKind::GrepTriSpread)) => {
            ([72, 255, 148, 255], Color::srgb(0.28, 1.0, 0.58))
        }
        Some(ShowcaseKind::Boss(_)) => ([255, 72, 92, 255], Color::srgb(1.0, 0.28, 0.36)),
        _ => ([72, 234, 255, 255], Color::srgb(0.28, 0.92, 1.0)),
    };

    if let Ok((mut tf, mut border)) = card_q.single_mut() {
        tf.scale = Vec2::new(zoom * coin_flip_x, zoom);
        *border = BorderColor::all(accent_color);
    }

    // 3. Update live 64x64 circular countdown ring image in-place!
    if let Some(mut img) = res.images.get_mut(&res.ui_assets.countdown_ring) {
        update_countdown_ring_image(&mut img, frac, accent_rgba);
    }
    if let Ok(mut text) = count_q.single_mut() {
        **text = format!("{secs_ceil}");
    }

    // 4. Populate Weapon/Boss showcase details + Current/Upcoming Enemies & Stage Boss intel!
    let wave = res.director.current_wave;
    let total = res.director.total_waves;
    let boss_name = res.director.boss_kind.display_name();
    let wave_enemies = if res.director.boss_spawned {
        if is_de {
            format!("AKTIV: {boss_name} + Drone & DRM-Lock Eskorte")
        } else {
            format!("ACTIVE: {boss_name} + Drone & DRM-Lock Escorts")
        }
    } else if wave >= 4 {
        if is_de {
            format!(
                "Welle {wave}/{total}: Kernel Ogre, Root2Shell, Mainframe-Tank\nStage Boss: {boss_name}"
            )
        } else {
            format!(
                "Wave {wave}/{total}: Kernel Ogre, Root2Shell, Mainframe Tank\nStage Boss: {boss_name}"
            )
        }
    } else if is_de {
        format!(
            "Welle {wave}/{total}: Cyber-Wasp, DRM-Lock, Kernel Ogre\nKommender Boss: {boss_name}"
        )
    } else {
        format!(
            "Wave {wave}/{total}: Cyber-Wasp, DRM-Lock, Kernel Ogre\nUpcoming Boss: {boss_name}"
        )
    };

    match res.showcase.kind {
        Some(ShowcaseKind::Weapon(weapon)) => {
            if let Ok(mut b) = badge_q.single_mut() {
                **b = if is_de {
                    format!("NEUE WAFFE  ·  TIER {}/5", weapon.tier())
                } else {
                    format!("NEW WEAPON  ·  TIER {}/5", weapon.tier())
                };
            }
            if let Ok((mut t, mut col)) = title_q.single_mut() {
                **t = weapon.hud_label().to_string();
                col.0 = accent_color;
            }
            if let Ok(mut d) = desc_q.single_mut() {
                **d = weapon.short_desc(is_de).to_string();
            }
            if let Ok(mut i) = intel_q.single_mut() {
                **i = wave_enemies;
            }
        }
        Some(ShowcaseKind::Boss(boss_kind)) => {
            if let Ok(mut b) = badge_q.single_mut() {
                **b = if is_de {
                    "WARNUNG: FINALER STAGE BOSS!".to_string()
                } else {
                    "WARNING: FINAL STAGE BOSS!".to_string()
                };
            }
            if let Ok((mut t, mut col)) = title_q.single_mut() {
                **t = boss_kind.display_name().to_string();
                col.0 = accent_color;
            }
            if let Ok(mut d) = desc_q.single_mut() {
                **d = if is_de {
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
            if let Ok(mut i) = intel_q.single_mut() {
                **i = wave_enemies;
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
             • Drücke Q (oder den Schild-Button) für 4 Sekunden Vollschutz!\n\
             • Mit zwei Fingern (Pinch) oder Mausrad kannst du leicht hinein- und herauszoomen."
        } else {
            "GOAL:\n\
             Lead your Tux squad through every stage and defeat the waves and boss!\n\n\
             CONTROLS:\n\
             • Drag (Touch/Mouse) or press A / D / Arrows to steer — your squad auto-fires.\n\
             • Pass through blue Gates (+N, x2) to grow your squad; avoid red Gates and traps!\n\
             • Shoot glowing blue Weapon Crates for stronger blasters and break walls for bonus blasts.\n\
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

/// Syncs the between-wave 3-card Perk Draft modal (clickable + keys 1/2/3), updates the Title
/// screen's live Next-Unlock Reward Goal pill, and auto-unlocks/equips 3D Tux Hats on milestones!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_perk_draft_and_fun_ui(
    keys: Res<ButtonInput<KeyCode>>,
    active_lang: Res<ActiveLanguage>,
    stats: Res<MatchStats>,
    mut profile: ResMut<SaveProfile>,
    mut draft: ResMut<tuxfighter_sim::components::WavePerkDraft>,
    mut perks: ResMut<tuxfighter_sim::components::RunPerks>,
    mut garrison: ResMut<DefenseGarrison>,
    mut toasts: ResMut<AchievementToastQueue>,
    mut feedback: MessageWriter<SimFeedback>,
    mut last_match_kills: Local<u32>,
    mut overlay_q: Query<&mut Node, With<PerkDraftOverlay>>,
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
    mut card_bg_q: Query<(&PerkCardSlot, &mut BackgroundColor)>,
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
    let is_de = active_lang.is_de();

    // 1. Track live enemy defeats into persistent lifetime_enemies_defeated & auto-unlock Tux Hats!
    if stats.enemies_defeated < *last_match_kills {
        *last_match_kills = stats.enemies_defeated;
    } else if stats.enemies_defeated > *last_match_kills {
        let delta = stats.enemies_defeated - *last_match_kills;
        *last_match_kills = stats.enemies_defeated;
        profile.lifetime_enemies_defeated = profile.lifetime_enemies_defeated.saturating_add(delta);
        let newly = profile.sync_hat_unlocks();
        if !newly.is_empty() {
            save_profile(&profile);
            for hat in newly {
                let title = if is_de {
                    format!("NEUER TUX-HUT: {}!", hat.display_name(true))
                } else {
                    format!("NEW TUX HAT: {}!", hat.display_name(false))
                };
                toasts.pending.push_back((title, 0));
                toasts.chime_requested = true;
            }
        }
    }

    // 2. Sync the motivating Next-Unlock Goal pill on the Title screen!
    if let Ok(mut goal_text) = goal_q.single_mut() {
        **goal_text = profile.next_unlock_goal(is_de);
    }

    // 3. Sync & handle the between-wave 3-card Perk Draft modal!
    if let Ok(mut node) = overlay_q.single_mut() {
        node.display = if draft.active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !draft.active {
        return;
    }

    // Keyboard shortcuts 1 / 2 / 3 for instant desktop/Steam Deck selection!
    let key_pick = if keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else {
        None
    };
    if let Some(slot) = key_pick {
        let kind = draft.choices[slot];
        perks.picked.push(kind);
        if kind == tuxfighter_sim::components::RunPerkKind::GiantTuxSquad {
            garrison.active_count = (garrison.active_count + 2).min(garrison.max_slots);
        }
        feedback.write(SimFeedback::PerkPicked { kind });
        draft.close();
        return;
    }

    if let Ok(mut hdr) = header_q.single_mut() {
        **hdr = if is_de {
            format!(
                "WELLE {} GESCHAFFT! WÄHLE EIN SUPER-PERK! (1 / 2 / 3)",
                draft.wave_completed
            )
        } else {
            format!(
                "WAVE {} CLEARED! PICK A SUPER PERK! (1 / 2 / 3)",
                draft.wave_completed
            )
        };
    }

    for (slot, mut bg) in &mut card_bg_q {
        let (r, g, b) = draft.choices[slot.0].card_rgb();
        bg.0 = Color::srgb(r, g, b);
    }
    for (slot, mut title) in &mut card_title_q {
        let kind = draft.choices[slot.0];
        let stacks = perks.count(kind);
        **title = if stacks > 0 {
            format!("{}. {} (Lv.{})", slot.0 + 1, kind.title(is_de), stacks + 1)
        } else {
            format!("{}. {}", slot.0 + 1, kind.title(is_de))
        };
    }
    for (slot, mut desc) in &mut card_desc_q {
        **desc = draft.choices[slot.0].desc(is_de).to_string();
    }
}
