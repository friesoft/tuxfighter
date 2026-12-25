use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;

use super::{
    CodexCard, CodexCardBodyText, RepoTab, RepoTabPanel, RepositoryActiveTab, RepositoryMenuOpen,
    ShowroomModal, UiAssets,
};
use crate::i18n::{ActiveLanguage, tr_stage_debrief};
use crate::save::SaveProfile;

pub(crate) fn spawn_tab_codex(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 4: COLLECTIBLE SECURITY FIELD GUIDE (10 Visual Codex Cards)
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Codex),
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|codex| {
            // Prominent 3D Enemy Showroom launch card!
            codex
                .spawn((
                    super::sliced_chrome(ui_assets.chrome_btn_danger.clone(), 20.0),
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>,
                     mut repo_open: ResMut<RepositoryMenuOpen>,
                     mut showroom: ResMut<ShowroomModal>| {
                        repo_open.0 = false;
                        showroom.open = true;
                        showroom.auto_spin = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(ui_assets.icon_fortress.clone()),
                        Node {
                            width: Val::Px(19.0),
                            height: Val::Px(19.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        Text::new("OPEN 3D ENEMY SHOWROOM"),
                        TextFont {
                            font_size: FontSize::Px(14.5),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            for stage_idx in 0..10 {
                let featured_enemy =
                    crate::save::SHOWROOM_ENEMIES[stage_idx % crate::save::SHOWROOM_ENEMIES.len()];
                codex
                    .spawn((
                        CodexCard(stage_idx),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(300.0),
                            min_width: Val::Px(240.0),
                            padding: UiRect::all(Val::Px(11.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            border: UiRect::all(Val::Px(1.8)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgba(0.30, 0.65, 0.95, 0.60)),
                        BackgroundColor(Color::srgb(0.09, 0.14, 0.24)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            ImageNode::new(ui_assets.enemy_portrait(featured_enemy)),
                            Node {
                                width: Val::Px(48.0),
                                height: Val::Px(48.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        card.spawn((
                            CodexCardBodyText(stage_idx),
                            Text::new(format!("S{:02}", stage_idx + 1)),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.88, 0.94, 1.0)),
                        ));
                    });
            }
        });
}

#[allow(clippy::type_complexity)]
/// Populates the 10 collectible Security Field Guide (Codex) visual cards with plain-language
/// Linux/CVE stories unlocked as the player clears Stages 1-10!
pub fn sync_codex_panel(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    mut card_q: Query<(&CodexCard, &mut BackgroundColor, &mut BorderColor)>,
    mut text_q: Query<(&CodexCardBodyText, &mut Text, &mut TextColor)>,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Codex {
        return;
    }
    let unlocked = profile.highest_unlocked_stage.min(10);
    let is_de = active_lang.is_de();
    for (card, mut bg, mut border) in &mut card_q {
        let stage = card.0 + 1;
        let is_open = stage <= unlocked || stage == 1;
        if is_open {
            bg.0 = Color::srgb(0.10, 0.17, 0.28);
            *border = BorderColor::all(Color::srgb(0.32, 0.80, 1.0));
        } else {
            bg.0 = Color::srgb(0.07, 0.10, 0.16);
            *border = BorderColor::all(Color::srgba(0.28, 0.34, 0.46, 0.55));
        }
    }
    for (body, mut text, mut color) in &mut text_q {
        let stage = body.0 + 1;
        let is_open = stage <= unlocked || stage == 1;
        if is_open {
            let note = tr_stage_debrief(active_lang.lang, stage);
            let first_line = note.lines().next().unwrap_or(note);
            let second_line = note.lines().nth(1).unwrap_or("");
            **text = format!("STAGE {stage:02}\n{first_line}\n{second_line}");
            color.0 = Color::srgb(0.92, 0.96, 1.0);
        } else {
            **text = if is_de {
                format!("STAGE {stage:02}\n[GESPERRT] Schließe Stage {stage:02} ab.")
            } else {
                format!("STAGE {stage:02}\n[LOCKED] Clear Stage {stage:02} to unlock.")
            };
            color.0 = Color::srgb(0.54, 0.62, 0.74);
        }
    }
}
