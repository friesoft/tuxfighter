use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::window::{Ime, PrimaryWindow};
use tuxfighter_sim::components::MatchState;

use super::{
    LastRecordedRun, LocalizedLabel, NameInputState, PlayerNameFieldBox, PlayerNameFieldText,
    RepoTab, RepoTabPanel, RepositoryActiveTab, RepositoryMenuOpen, ScoreBoardView, ScoreEmptyText,
    ScoreRowCard, ScoreRowMainText, ScoreRowMetaText, ScoreRowRankText, ScoreViewBtn, UiAssets,
};
use crate::i18n::{ActiveLanguage, ResolvedLang, UiKey, tr};
use crate::save::{MAX_PLAYER_NAME_LEN, SaveProfile, save_profile};

const MAX_VISIBLE_SCORE_ROWS: usize = 15;

pub(crate) fn spawn_tab_scores(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Scores),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|col| {
            // Optional Player Name Bar
            col.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_panel_accent.clone(), 34.0, 20.0),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(8.0),
                    ..default()
                },
            ))
            .with_children(|bar| {
                bar.spawn((
                    PlayerNameFieldBox,
                    super::sliced_chrome_axes(ui_assets.chrome_card_frame.clone(), 20.0, 14.0),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(240.0),
                        min_height: Val::Px(42.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut name_input: ResMut<NameInputState>| {
                        if crate::settings::has_platform_text_input_prompt() {
                            name_input.editing = true;
                            name_input.prompt_requested = true;
                        } else if name_input.editing {
                            name_input.editing = false;
                            name_input.prompt_requested = false;
                        } else {
                            name_input.editing = true;
                            name_input.prompt_requested = true;
                        }
                    },
                )
                .with_children(|field| {
                    field.spawn((
                        PlayerNameFieldText,
                        Text::new("Name (optional): tap to edit"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.96, 1.0)),
                    ));
                });

                bar.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_secondary.clone(), 22.0, 14.0),
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>,
                     mut profile: ResMut<SaveProfile>,
                     last_run: Res<LastRecordedRun>,
                     mut name_input: ResMut<NameInputState>| {
                        profile.set_player_name("", last_run.0);
                        name_input.editing = false;
                        name_input.prompt_requested = false;
                        save_profile(&profile);
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        LocalizedLabel(UiKey::ClearNameBtn),
                        Text::new(tr(ResolvedLang::En, UiKey::ClearNameBtn)),
                        TextFont {
                            font_size: FontSize::Px(12.5),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            });

            // View toggle row: TOP SCORES | ALL GAMES
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                for (view, label) in [
                    (ScoreBoardView::TopScores, "TOP SCORES"),
                    (ScoreBoardView::History, "ALL GAMES"),
                ] {
                    row.spawn((
                        ScoreViewBtn(view),
                        super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(150.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .observe(
                        move |_click: On<PointerClick>, mut board: ResMut<ScoreBoardView>| {
                            *board = view;
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            ScoreViewBtnText(view),
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Px(12.5),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                }
            });

            // Empty state message
            col.spawn((
                ScoreEmptyText,
                Text::new("No finished games yet — play a stage to record your first run!"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.76, 0.84, 0.96)),
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(18.0)),
                    ..default()
                },
            ));

            // Fixed pool of 15 Score / History cards
            for idx in 0..MAX_VISIBLE_SCORE_ROWS {
                col.spawn((
                    ScoreRowCard(idx),
                    super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 20.0),
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(13.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|card| {
                    card.spawn((
                        ScoreRowRankText(idx),
                        Text::new("#1"),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.86, 0.30)),
                        Node {
                            min_width: Val::Px(50.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    card.spawn(Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn((
                            ScoreRowMainText(idx),
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(13.5),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        info.spawn((
                            ScoreRowMetaText(idx),
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.76, 0.86, 0.98)),
                        ));
                    });
                });
            }
        });
}

#[derive(Component, Clone, Copy)]
pub struct ScoreViewBtnText(pub ScoreBoardView);

/// Handles optional player-name text entry across Desktop Keyboard/IME and mobile/web native prompts.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_player_name_input(
    state: Res<State<MatchState>>,
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    active_lang: Res<ActiveLanguage>,
    mut name_input: ResMut<NameInputState>,
    mut profile: ResMut<SaveProfile>,
    last_run: Res<LastRecordedRun>,
    mut key_events: MessageReader<KeyboardInput>,
    mut ime_events: MessageReader<Ime>,
    mut window_q: Query<&mut Window, With<PrimaryWindow>>,
    name_field_q: Query<
        (&ComputedNode, &UiGlobalTransform, &InheritedVisibility),
        With<PlayerNameFieldBox>,
    >,
    mut last_web_hitbox: Local<Option<(i32, i32, i32, i32, String, bool)>>,
) {
    // Step A: Poll platform prompt results even when `name_input.editing` is false (e.g. iOS Safari
    // synchronous DOM `touchend` opens & submits the native `<dialog>` directly).
    if let Some(result) = crate::settings::take_platform_text_input_result() {
        match result {
            crate::settings::PlatformTextInputResult::Submitted(new_name) => {
                profile.set_player_name(&new_name, last_run.0);
                save_profile(&profile);
                name_input.editing = false;
                name_input.prompt_requested = false;
            }
            crate::settings::PlatformTextInputResult::Cancelled => {
                name_input.editing = false;
                name_input.prompt_requested = false;
            }
        }
    }

    // Step B: Cancel editing when leaving Ranking tab / Match End screens.
    let can_edit = (repo_open.0 && active_tab.0 == RepoTab::Scores)
        || matches!(*state.get(), MatchState::Victory | MatchState::KernelPanic);
    if !can_edit && name_input.editing {
        name_input.editing = false;
        name_input.prompt_requested = false;
    }

    // Step C: Sync active player-name field hitbox (CSS px) to web host for first-tap iOS Safari `<dialog>`.
    let is_de = active_lang.is_de();
    let visible_rect = if can_edit {
        name_field_q.iter().find_map(|(computed, global_tf, vis)| {
            if !vis.get() || computed.size.x <= 1.0 || computed.size.y <= 1.0 {
                return None;
            }
            let inv = computed.inverse_scale_factor;
            let size = computed.size * inv;
            let center = global_tf.translation * inv;
            Some((
                center.x - size.x * 0.5,
                center.y - size.y * 0.5,
                size.x,
                size.y,
            ))
        })
    } else {
        None
    };
    if let Some((x, y, w, h)) = visible_rect {
        let key = (
            x.round() as i32,
            y.round() as i32,
            w.round() as i32,
            h.round() as i32,
            profile.player_name.clone(),
            is_de,
        );
        if last_web_hitbox.as_ref() != Some(&key) {
            *last_web_hitbox = Some(key);
            crate::settings::sync_web_name_field_hitbox(Some((
                x,
                y,
                w,
                h,
                &profile.player_name,
                MAX_PLAYER_NAME_LEN,
                is_de,
            )));
        }
    } else if last_web_hitbox.is_some() {
        *last_web_hitbox = None;
        crate::settings::sync_web_name_field_hitbox(None);
    }

    // Step D: Open platform-native keyboard prompt when requested by a Bevy UI click.
    if name_input.prompt_requested {
        name_input.prompt_requested = false;
        crate::settings::request_platform_player_name_prompt(
            &profile.player_name,
            MAX_PLAYER_NAME_LEN,
            is_de,
        );
    }

    let has_native_prompt = crate::settings::has_platform_text_input_prompt();
    let desired_ime = name_input.editing && !has_native_prompt;
    if let Ok(mut window) = window_q.single_mut()
        && window.ime_enabled != desired_ime
    {
        window.ime_enabled = desired_ime;
    }

    if !name_input.editing || has_native_prompt {
        key_events.clear();
        ime_events.clear();
        return;
    }

    let mut changed = false;
    let mut name = profile.player_name.clone();

    for ev in key_events.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        match &ev.logical_key {
            Key::Enter | Key::Escape => {
                name_input.editing = false;
            }
            Key::Backspace => {
                if name.pop().is_some() {
                    changed = true;
                }
            }
            Key::Space => {
                if name.chars().count() < MAX_PLAYER_NAME_LEN && !name.is_empty() {
                    name.push(' ');
                    changed = true;
                }
            }
            _ => {
                if let Some(txt) = &ev.text {
                    for ch in txt.chars() {
                        if !ch.is_control() && name.chars().count() < MAX_PLAYER_NAME_LEN {
                            name.push(ch);
                            changed = true;
                        }
                    }
                }
            }
        }
    }

    for ev in ime_events.read() {
        if let Ime::Commit { value, .. } = ev {
            for ch in value.chars() {
                if !ch.is_control() && name.chars().count() < MAX_PLAYER_NAME_LEN {
                    name.push(ch);
                    changed = true;
                }
            }
        }
    }

    if changed {
        profile.set_player_name(&name, last_run.0);
        save_profile(&profile);
    }
}

/// Syncs shared Player Name input fields (Ranking tab + Match End screen) and all 15 Scoreboard rows.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_visual_scores_tab(
    time: Res<Time>,
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    board_view: Res<ScoreBoardView>,
    name_input: Res<NameInputState>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    mut name_box_q: Query<
        &mut ImageNode,
        (
            With<PlayerNameFieldBox>,
            Without<ScoreViewBtn>,
            Without<ScoreRowCard>,
        ),
    >,
    mut name_text_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<PlayerNameFieldText>,
            Without<ScoreViewBtnText>,
            Without<ScoreEmptyText>,
            Without<ScoreRowRankText>,
            Without<ScoreRowMainText>,
            Without<ScoreRowMetaText>,
        ),
    >,
    mut view_btn_q: Query<(&ScoreViewBtn, &mut ImageNode), Without<PlayerNameFieldBox>>,
    mut view_btn_text_q: Query<
        (&ScoreViewBtnText, &mut Text),
        (
            Without<PlayerNameFieldText>,
            Without<ScoreEmptyText>,
            Without<ScoreRowRankText>,
            Without<ScoreRowMainText>,
            Without<ScoreRowMetaText>,
        ),
    >,
    mut empty_q: Query<
        (&mut Node, &mut Text),
        (
            With<ScoreEmptyText>,
            Without<ScoreRowCard>,
            Without<PlayerNameFieldText>,
            Without<ScoreViewBtnText>,
            Without<ScoreRowRankText>,
            Without<ScoreRowMainText>,
            Without<ScoreRowMetaText>,
        ),
    >,
    mut row_card_q: Query<(&ScoreRowCard, &mut Node), Without<ScoreEmptyText>>,
    mut row_rank_q: Query<
        (&ScoreRowRankText, &mut Text, &mut TextColor),
        (
            Without<PlayerNameFieldText>,
            Without<ScoreViewBtnText>,
            Without<ScoreEmptyText>,
            Without<ScoreRowMainText>,
            Without<ScoreRowMetaText>,
        ),
    >,
    mut row_main_q: Query<
        (&ScoreRowMainText, &mut Text),
        (
            Without<PlayerNameFieldText>,
            Without<ScoreViewBtnText>,
            Without<ScoreEmptyText>,
            Without<ScoreRowRankText>,
            Without<ScoreRowMetaText>,
        ),
    >,
    mut row_meta_q: Query<
        (&ScoreRowMetaText, &mut Text),
        (
            Without<PlayerNameFieldText>,
            Without<ScoreViewBtnText>,
            Without<ScoreEmptyText>,
            Without<ScoreRowRankText>,
            Without<ScoreRowMainText>,
        ),
    >,
) {
    let is_de = active_lang.is_de();
    let cursor = if name_input.editing && ((time.elapsed_secs() * 2.5) as u32).is_multiple_of(2) {
        "_"
    } else {
        ""
    };
    let display_name = if name_input.editing {
        if profile.player_name.is_empty() {
            format!("Name: {cursor}")
        } else {
            format!("Name: {}{cursor}", profile.player_name)
        }
    } else if profile.player_name.is_empty() {
        if is_de {
            "Name (optional): tippen".to_string()
        } else {
            "Name (optional): tap to edit".to_string()
        }
    } else {
        format!("Name: {}", profile.player_name)
    };

    for mut img in &mut name_box_q {
        img.color = if name_input.editing {
            Color::srgb(0.84, 0.98, 1.0)
        } else {
            Color::WHITE
        };
    }
    for (mut text, mut color) in &mut name_text_q {
        **text = display_name.clone();
        color.0 = if name_input.editing {
            Color::srgb(0.46, 0.95, 1.0)
        } else if profile.player_name.is_empty() {
            Color::srgb(0.74, 0.82, 0.94)
        } else {
            Color::WHITE
        };
    }

    if !repo_open.0 || active_tab.0 != RepoTab::Scores {
        return;
    }

    for (btn, mut img) in &mut view_btn_q {
        img.color = if btn.0 == *board_view {
            Color::srgb(1.0, 0.96, 0.72)
        } else {
            Color::srgb(0.68, 0.74, 0.84)
        };
    }
    for (btn, mut text) in &mut view_btn_text_q {
        **text = match (btn.0, is_de) {
            (ScoreBoardView::TopScores, true) => "BESTENLISTE".to_string(),
            (ScoreBoardView::TopScores, false) => "TOP SCORES".to_string(),
            (ScoreBoardView::History, true) => "ALLE SPIELE".to_string(),
            (ScoreBoardView::History, false) => "ALL GAMES".to_string(),
        };
    }

    let entries = match *board_view {
        ScoreBoardView::TopScores => profile.ranked_runs(MAX_VISIBLE_SCORE_ROWS),
        ScoreBoardView::History => profile.recent_runs(MAX_VISIBLE_SCORE_ROWS),
    };

    if let Ok((mut node, mut text)) = empty_q.single_mut() {
        node.display = if entries.is_empty() {
            Display::Flex
        } else {
            Display::None
        };
        **text = if is_de {
            "Noch keine beendeten Spiele — spiele eine Stage für deinen ersten Eintrag!".to_string()
        } else {
            "No finished games yet — play a stage to record your first run!".to_string()
        };
    }

    for (card, mut node) in &mut row_card_q {
        node.display = if card.0 < entries.len() {
            Display::Flex
        } else {
            Display::None
        };
    }

    let anon = if is_de { "Anonym" } else { "Anonymous" };
    for (slot, mut text, mut color) in &mut row_rank_q {
        let Some(entry) = entries.get(slot.0) else {
            continue;
        };
        match *board_view {
            ScoreBoardView::TopScores => {
                **text = format!("#{}", slot.0 + 1);
                color.0 = match slot.0 {
                    0 => Color::srgb(1.0, 0.86, 0.24),
                    1 => Color::srgb(0.84, 0.90, 0.98),
                    2 => Color::srgb(0.92, 0.62, 0.34),
                    _ => Color::srgb(0.56, 0.80, 1.0),
                };
            }
            ScoreBoardView::History => {
                **text = if entry.victory {
                    if is_de {
                        "SIEG".to_string()
                    } else {
                        "WIN".to_string()
                    }
                } else if is_de {
                    "NIED.".to_string()
                } else {
                    "LOSS".to_string()
                };
                color.0 = if entry.victory {
                    Color::srgb(0.42, 0.98, 0.64)
                } else {
                    Color::srgb(1.0, 0.42, 0.46)
                };
            }
        }
    }

    for (slot, mut text) in &mut row_main_q {
        let Some(entry) = entries.get(slot.0) else {
            continue;
        };
        let who = if entry.player_name.trim().is_empty() {
            anon
        } else {
            entry.player_name.trim()
        };
        let mode_tag = if entry.daily {
            " · Daily"
        } else if entry.endless {
            " · Endless"
        } else {
            ""
        };
        let outcome = if entry.victory {
            if is_de { "Sieg" } else { "Win" }
        } else if is_de {
            "Verloren"
        } else {
            "Loss"
        };
        let score_lbl = if is_de { "Pkt" } else { "Score" };
        **text = format!(
            "{who}  ·  Stage {:02}{mode_tag} ({outcome})  ·  {score_lbl} {}",
            entry.stage_index, entry.score
        );
    }

    for (slot, mut text) in &mut row_meta_q {
        let Some(entry) = entries.get(slot.0) else {
            continue;
        };
        let stars_lbl = if entry.victory {
            if is_de {
                format!("{} Sterne", entry.stars)
            } else {
                format!("{}★", entry.stars)
            }
        } else if is_de {
            "0 Sterne".to_string()
        } else {
            "0★".to_string()
        };
        let kills_lbl = if is_de { "Besiegt" } else { "Kills" };
        **text = format!(
            "{}  ·  {stars_lbl}  ·  {} {kills_lbl}  ·  +{}c  ·  {}s",
            entry.timestamp, entry.enemies_defeated, entry.commits_earned, entry.duration_secs
        );
    }
}
