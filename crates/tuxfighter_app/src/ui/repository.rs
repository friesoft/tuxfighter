use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::HeroId;

use super::{
    LocalizedLabel, PlayGamesUiButton, RepoCommitsText, RepoStarsText, RepoTab, RepoTabButton,
    RepoTabPanel, RepositoryActiveTab, RepositoryDrawer, RepositoryHeaderText, RepositoryMenuOpen,
    RepositoryTabInfoText, StageActionQueue, UiAssets, spawn_localized_btn,
};
use super::{tab_heroes, tab_scores, tab_settings, tab_stages, tab_trophies, tab_upgrades};
use crate::achievements::platform_achievements_available;
use crate::i18n::{ActiveLanguage, ResolvedLang, UiKey, tr};
use crate::save::{SaveProfile, TuxHatStyle};
use crate::settings::AppSettings;

pub(crate) fn hero_accent_color(hero: HeroId) -> Color {
    match hero {
        HeroId::CuteTux => Color::srgb(0.22, 0.78, 1.0),
        HeroId::Ferris => Color::srgb(0.96, 0.44, 0.16),
        HeroId::Konqi => Color::srgb(0.24, 0.84, 0.46),
        HeroId::Gopher => Color::srgb(0.32, 0.86, 0.96),
        HeroId::Beastie => Color::srgb(0.94, 0.24, 0.30),
        HeroId::Wilber => Color::srgb(0.96, 0.76, 0.20),
    }
}

pub(crate) fn hat_accent_color(hat: TuxHatStyle) -> Color {
    match hat {
        TuxHatStyle::None => Color::srgb(0.42, 0.50, 0.64),
        TuxHatStyle::Sunglasses => Color::srgb(0.20, 0.82, 1.0),
        TuxHatStyle::WizardHat => Color::srgb(0.64, 0.36, 0.98),
        TuxHatStyle::VikingHelmet => Color::srgb(0.92, 0.66, 0.22),
        TuxHatStyle::Jetpack => Color::srgb(0.98, 0.36, 0.22),
        TuxHatStyle::Crown => Color::srgb(1.0, 0.84, 0.18),
    }
}

pub(crate) fn spawn_repository_drawer(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            RepositoryDrawer,
            UiTransform::default(),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(12.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.09, 0.88)),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_panel_dark.clone(), 34.0, 32.0),
                    Node {
                        width: Val::Percent(96.0),
                        max_width: Val::Px(760.0),
                        max_height: Val::Vh(92.0),
                        padding: UiRect::axes(Val::Px(30.0), Val::Px(26.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|panel| {
                    // Header with Title + Commits/Stars Currency Pills + Start Menu & Resume buttons.
                    panel
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                align_items: AlignItems::Center,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    RepositoryHeaderText,
                                    Text::new("SETTINGS"),
                                    TextFont {
                                        font_size: FontSize::Px(19.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.48, 0.94, 1.0)),
                                ));
                                // Gold Coins Pill
                                left.spawn((
                                    super::sliced_chrome_axes(
                                        ui_assets.chrome_pill_badge.clone(),
                                        22.0,
                                        12.0,
                                    ),
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(5.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        ImageNode::new(ui_assets.icon_commit.clone()),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    pill.spawn((
                                        RepoCommitsText,
                                        Text::new("0c"),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(1.0, 0.90, 0.42)),
                                    ));
                                });
                                // Star Count Pill
                                left.spawn((
                                    super::sliced_chrome_axes(
                                        ui_assets.chrome_pill_badge.clone(),
                                        22.0,
                                        12.0,
                                    ),
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(5.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        ImageNode::new(ui_assets.icon_star.clone()),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    pill.spawn((
                                        RepoStarsText,
                                        Text::new("0/45"),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.95, 0.98, 1.0)),
                                    ));
                                });
                            });

                            hdr.spawn(Node {
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|btns| {
                                spawn_localized_btn(
                                    btns,
                                    UiKey::StartMenuBtn,
                                    ui_assets.chrome_btn_danger.clone(),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.return_to_title = true;
                                    },
                                );
                                spawn_localized_btn(
                                    btns,
                                    UiKey::ResumeBattle,
                                    ui_assets.chrome_btn_primary.clone(),
                                    |_click: On<PointerClick>,
                                     mut queue: ResMut<StageActionQueue>| {
                                        queue.toggle_repository = true;
                                    },
                                );
                            });
                        });

                    // Clean 5-tab navigation bar (plus opt-in Dev tab hidden unless enabled in Settings).
                    panel
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(6.0),
                            row_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for (tab, key, icon) in [
                                (
                                    RepoTab::Upgrades,
                                    UiKey::TabUpgrades,
                                    ui_assets.icon_bolt.clone(),
                                ),
                                (
                                    RepoTab::Heroes,
                                    UiKey::TabHeroes,
                                    ui_assets.icon_shield.clone(),
                                ),
                                (
                                    RepoTab::Stages,
                                    UiKey::TabStages,
                                    ui_assets.icon_fortress.clone(),
                                ),
                                (
                                    RepoTab::Trophies,
                                    UiKey::TrophiesBtn,
                                    ui_assets.icon_trophy.clone(),
                                ),
                                (
                                    RepoTab::Scores,
                                    UiKey::TabScores,
                                    ui_assets.icon_star.clone(),
                                ),
                                (
                                    RepoTab::Settings,
                                    UiKey::TabSettings,
                                    ui_assets.icon_gear.clone(),
                                ),
                                (RepoTab::Dev, UiKey::TabDev, ui_assets.icon_menu.clone()),
                            ] {
                                tabs.spawn((
                                    RepoTabButton(tab),
                                    super::sliced_chrome_axes(
                                        ui_assets.chrome_pill_badge.clone(),
                                        22.0,
                                        12.0,
                                    ),
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        display: if tab == RepoTab::Dev {
                                            Display::None
                                        } else {
                                            Display::Flex
                                        },
                                        ..default()
                                    },
                                ))
                                .observe(
                                    move |_click: On<PointerClick>,
                                          mut active: ResMut<RepositoryActiveTab>| {
                                        active.0 = tab;
                                    },
                                )
                                .with_children(|btn| {
                                    btn.spawn((
                                        ImageNode::new(icon),
                                        Node {
                                            width: Val::Px(15.0),
                                            height: Val::Px(15.0),
                                            ..default()
                                        },
                                    ));
                                    btn.spawn((
                                        LocalizedLabel(key),
                                        Text::new(tr(ResolvedLang::En, key)),
                                        TextFont {
                                            font_size: FontSize::Px(12.5),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            }
                        });

                    // Compact status subtitle for the active tab.
                    panel.spawn((
                        RepositoryTabInfoText,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.86, 0.90, 0.98)),
                    ));

                    // Scrollable tab content viewport (supports touch/mouse drag, mouse wheel, and keys).
                    panel
                        .spawn((
                            super::ScrollableMenuViewport,
                            ScrollPosition::default(),
                            Node {
                                width: Val::Percent(100.0),
                                flex_grow: 1.0,
                                min_height: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                overflow: Overflow::scroll_y(),
                                padding: UiRect::right(Val::Px(4.0)),
                                ..default()
                            },
                        ))
                        .observe(
                            |_start: On<bevy::picking::events::PointerDragStart>,
                             mut momentum: ResMut<super::MenuScrollMomentum>| {
                                momentum.dragging = true;
                                momentum.velocity_y = 0.0;
                            },
                        )
                        .observe(
                            |drag: On<bevy::picking::events::PointerDrag>,
                             mut scroll_q: Query<
                                (&mut ScrollPosition, &ComputedNode),
                                With<super::ScrollableMenuViewport>,
                            >,
                             mut momentum: ResMut<super::MenuScrollMomentum>| {
                                let entity = drag.event_target();
                                if let Ok((mut sp, computed)) = scroll_q.get_mut(entity) {
                                    let max_scroll = ((computed.content_size.y - computed.size.y)
                                        .max(0.0))
                                        * computed.inverse_scale_factor;
                                    sp.y = (sp.y - drag.delta.y).clamp(0.0, max_scroll);
                                    momentum.velocity_y = (-drag.delta.y * 28.0).clamp(-1400.0, 1400.0);
                                }
                            },
                        )
                        .observe(
                            |_end: On<bevy::picking::events::PointerDragEnd>,
                             mut momentum: ResMut<super::MenuScrollMomentum>| {
                                momentum.dragging = false;
                            },
                        )
                        .with_children(|scroll| {
                            tab_upgrades::spawn_tab_upgrades(scroll, ui_assets);
                            tab_heroes::spawn_tab_heroes(scroll, ui_assets);
                            tab_stages::spawn_tab_stages(scroll, ui_assets);
                            tab_trophies::spawn_tab_trophies(scroll, ui_assets);
                            tab_scores::spawn_tab_scores(scroll, ui_assets);
                            tab_settings::spawn_tab_settings(scroll, ui_assets);
                            tab_stages::spawn_tab_dev(scroll, ui_assets);
                        });
                });
        });
}

/// Handles mouse wheel, keyboard (`ArrowUp`/`ArrowDown`/`PageUp`/`PageDown`), inertial touch
/// scroll momentum, and tab-change scroll resets for all `ScrollableMenuViewport` containers!
#[allow(clippy::too_many_arguments)]
pub fn handle_menu_scrolling(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    name_input: Res<super::NameInputState>,
    mut momentum: ResMut<super::MenuScrollMomentum>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<super::ScrollableMenuViewport>>,
) {
    let dt = time.delta_secs();
    if active_tab.is_changed() || repo_open.is_changed() {
        momentum.velocity_y = 0.0;
        momentum.dragging = false;
        for (mut sp, _) in &mut scroll_q {
            sp.y = 0.0;
        }
        wheel.clear();
        return;
    }

    let mut wheel_delta_y = 0.0_f32;
    for ev in wheel.read() {
        wheel_delta_y += match ev.unit {
            bevy::input::mouse::MouseScrollUnit::Line => ev.y * 36.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => ev.y,
        };
    }

    let mut key_scroll = 0.0_f32;
    if !name_input.editing {
        if keys.pressed(KeyCode::ArrowDown) {
            key_scroll += 460.0 * dt;
        }
        if keys.pressed(KeyCode::ArrowUp) {
            key_scroll -= 460.0 * dt;
        }
        if keys.just_pressed(KeyCode::PageDown) {
            key_scroll += 320.0;
        }
        if keys.just_pressed(KeyCode::PageUp) {
            key_scroll -= 320.0;
        }
    }

    for (mut sp, computed) in &mut scroll_q {
        let max_scroll =
            ((computed.content_size.y - computed.size.y).max(0.0)) * computed.inverse_scale_factor;
        if max_scroll <= 0.5 {
            sp.y = 0.0;
            continue;
        }
        let mut dy = -wheel_delta_y + key_scroll;
        if !momentum.dragging && momentum.velocity_y.abs() > 2.0 {
            dy += momentum.velocity_y * dt;
        }
        sp.y = (sp.y + dy).clamp(0.0, max_scroll);
    }

    if !momentum.dragging {
        momentum.velocity_y *= (-7.0 * dt).exp();
        if momentum.velocity_y.abs() <= 2.0 {
            momentum.velocity_y = 0.0;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_repository_drawer(
    profile: Res<SaveProfile>,
    settings: Res<AppSettings>,
    active_lang: Res<ActiveLanguage>,
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    mut new_game_confirm: ResMut<super::NewGameConfirmState>,
    mut drawer_q: Query<
        &mut Node,
        (
            With<RepositoryDrawer>,
            Without<RepoTabPanel>,
            Without<PlayGamesUiButton>,
            Without<RepoTabButton>,
        ),
    >,
    mut tab_panels_q: Query<
        (&RepoTabPanel, &mut Node),
        (
            Without<RepositoryDrawer>,
            Without<PlayGamesUiButton>,
            Without<RepoTabButton>,
        ),
    >,
    mut tab_btns_q: Query<
        (&RepoTabButton, &mut Node, &mut ImageNode),
        (
            Without<RepositoryDrawer>,
            Without<RepoTabPanel>,
            Without<PlayGamesUiButton>,
        ),
    >,
    mut play_btn_q: Query<
        &mut Node,
        (
            With<PlayGamesUiButton>,
            Without<RepositoryDrawer>,
            Without<RepoTabPanel>,
            Without<RepoTabButton>,
        ),
    >,
    mut header_text_q: Query<
        &mut Text,
        (
            With<RepositoryHeaderText>,
            Without<RepoCommitsText>,
            Without<RepoStarsText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
    mut commits_text_q: Query<
        &mut Text,
        (
            With<RepoCommitsText>,
            Without<RepositoryHeaderText>,
            Without<RepoStarsText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
    mut stars_text_q: Query<
        &mut Text,
        (
            With<RepoStarsText>,
            Without<RepositoryHeaderText>,
            Without<RepoCommitsText>,
            Without<RepositoryTabInfoText>,
        ),
    >,
    mut info_text_q: Query<
        &mut Text,
        (
            With<RepositoryTabInfoText>,
            Without<RepositoryHeaderText>,
            Without<RepoCommitsText>,
            Without<RepoStarsText>,
        ),
    >,
) {
    if let Ok(mut drawer_node) = drawer_q.single_mut() {
        drawer_node.display = if repo_open.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !repo_open.0 {
        new_game_confirm.0 = false;
        return;
    }

    let is_de = active_lang.is_de();
    let lang = active_lang.lang;
    let current = if !settings.dev_mode && active_tab.0 == RepoTab::Dev {
        RepoTab::Settings
    } else {
        active_tab.0
    };
    if !matches!(current, RepoTab::Settings | RepoTab::Stages) {
        new_game_confirm.0 = false;
    }

    if let Ok(mut hdr) = header_text_q.single_mut() {
        let key = match current {
            RepoTab::Upgrades => UiKey::TabUpgrades,
            RepoTab::Heroes => UiKey::TabHeroes,
            RepoTab::Stages => UiKey::TabStages,
            RepoTab::Trophies => UiKey::TrophiesBtn,
            RepoTab::Scores => UiKey::TabScores,
            RepoTab::Settings => UiKey::TabSettings,
            RepoTab::Dev => UiKey::TabDev,
        };
        **hdr = tr(lang, key).to_string();
    }

    for (panel, mut node) in &mut tab_panels_q {
        node.display = if panel.0 == current {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (btn, mut node, mut img) in &mut tab_btns_q {
        if btn.0 == RepoTab::Dev {
            node.display = if settings.dev_mode {
                Display::Flex
            } else {
                Display::None
            };
        }
        img.color = if btn.0 == current {
            Color::srgb(1.0, 0.96, 0.78)
        } else {
            Color::srgb(0.68, 0.74, 0.84)
        };
    }
    if let Ok(mut pg_node) = play_btn_q.single_mut() {
        pg_node.display = if current == RepoTab::Trophies && platform_achievements_available() {
            Display::Flex
        } else {
            Display::None
        };
    }

    if let Ok(mut text) = commits_text_q.single_mut() {
        **text = format!("{}c", profile.total_commits);
    }
    if let Ok(mut text) = stars_text_q.single_mut() {
        **text = format!("{}/45", profile.total_stars());
    }

    if let Ok(mut text) = info_text_q.single_mut() {
        **text = match (current, is_de) {
            (RepoTab::Upgrades, true) => {
                "Tippe auf eine Karte, um deine Werte mit Münzen zu verbessern!".to_string()
            }
            (RepoTab::Upgrades, false) => {
                "Tap any card to spend Coins and upgrade your squad!".to_string()
            }
            (RepoTab::Heroes, true) => {
                "Wähle deinen Helden, Partner, Hüte, Schals & das Bonus-Rad!".to_string()
            }
            (RepoTab::Heroes, false) => {
                "Pick your Hero, Team-Up Partner, Hats, Scarves, and Bonus Wheel!".to_string()
            }
            (RepoTab::Stages, true) => format!(
                "Aktuell: Stage {:02}  ·  Sterne: {}/45  ·  Bestes Endless: S{:02}",
                profile.current_stage + 1,
                profile.total_stars(),
                profile.highest_endless_stage.max(15),
            ),
            (RepoTab::Stages, false) => format!(
                "Current: Stage {:02}  ·  Stars: {}/45  ·  Best Endless: S{:02}",
                profile.current_stage + 1,
                profile.total_stars(),
                profile.highest_endless_stage.max(15),
            ),
            (RepoTab::Trophies, true) => {
                "Sammle Erfolge für Bonus-Münzen & schalte neue Hüte für Tux frei!".to_string()
            }
            (RepoTab::Trophies, false) => {
                "Unlock Trophies to earn bonus Coins and new Hats for Tux!".to_string()
            }
            (RepoTab::Scores, true) => {
                "Bestenliste & Verlauf aller Siege/Niederlagen mit Datum, Uhrzeit & optionalem Namen."
                    .to_string()
            }
            (RepoTab::Scores, false) => {
                "Top scores and history of every win/loss with date, time & optional player name."
                    .to_string()
            }
            (RepoTab::Settings, true) => {
                "Tippe auf eine Kachel, um die Einstellung sofort zu ändern.".to_string()
            }
            (RepoTab::Settings, false) => {
                "Tap any tile below to change settings immediately.".to_string()
            }
            (RepoTab::Dev, true) => {
                "Entwickler-Werkzeuge: Stage-Sprung, Münzen, Gegner & Tutorial.".to_string()
            }
            (RepoTab::Dev, false) => {
                "Developer tools: stage jump, test Coins, unlock enemies & tutorial reset."
                    .to_string()
            }
        };
    }
}
