use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::achievements::{ACHIEVEMENT_CATALOG, AchievementProgress};

use super::{
    AchievementCard, AchievementCardBadge, AchievementCardBarFill, AchievementCardDescText,
    AchievementCardProgText, AchievementMedalImage, LocalizedLabel, PlayGamesUiButton, RepoTab,
    RepoTabPanel, RepositoryActiveTab, RepositoryMenuOpen, TrophyOverallBarFill, TrophySummaryText,
    UiAssets,
};
use crate::achievements::open_platform_achievements_ui;
use crate::i18n::{ActiveLanguage, ResolvedLang, UiKey, tr_achievement_desc};
use crate::save::SaveProfile;

pub(crate) fn spawn_tab_trophies(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 5: VISUAL ACHIEVEMENTS / TROPHY HALL
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Trophies),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|ach| {
            // Top Golden Trophy Progress Banner
            ach.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(1.0, 0.82, 0.28, 0.82)),
                BackgroundColor(Color::srgba(0.20, 0.15, 0.06, 0.90)),
            ))
            .with_children(|banner| {
                banner
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                ImageNode::new(ui_assets.icon_trophy.clone()),
                                Node {
                                    width: Val::Px(24.0),
                                    height: Val::Px(24.0),
                                    ..default()
                                },
                            ));
                            left.spawn((
                                TrophySummaryText,
                                Text::new("TROPHY HALL: 0 / 21 UNLOCKED"),
                                TextFont {
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.92, 0.50)),
                            ));
                        });
                        top.spawn((
                            PlayGamesUiButton,
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.12, 0.62, 0.34)),
                        ))
                        .observe(|_click: On<PointerClick>| {
                            open_platform_achievements_ui();
                        })
                        .with_children(|btn| {
                            btn.spawn((
                                LocalizedLabel(UiKey::OpenPlayGames),
                                Text::new("GOOGLE PLAY"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });
                // Overall golden progress bar
                banner
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(11.0),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.08, 0.08, 0.12)),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            TrophyOverallBarFill,
                            Node {
                                width: Val::Percent(4.0),
                                height: Val::Percent(100.0),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.82, 0.22)),
                        ));
                    });
            });

            // 21 Visual Achievement Cards Grid
            ach.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                for (idx, def) in ACHIEVEMENT_CATALOG.iter().enumerate() {
                    grid.spawn((
                        AchievementCard(idx),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(295.0),
                            min_width: Val::Px(235.0),
                            padding: UiRect::all(Val::Px(11.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(1.8)),
                            border_radius: BorderRadius::all(Val::Px(13.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgba(0.30, 0.42, 0.62, 0.60)),
                        BackgroundColor(Color::srgb(0.09, 0.13, 0.22)),
                    ))
                    .with_children(|card| {
                        // Top row: Trophy Icon + Title + Reward/Done Badge
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    AchievementMedalImage(idx),
                                    ImageNode::new(ui_assets.medal_locked.clone()),
                                    Node {
                                        width: Val::Px(38.0),
                                        height: Val::Px(38.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                left.spawn((
                                    Text::new(def.title),
                                    TextFont {
                                        font_size: FontSize::Px(13.5),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                            top.spawn((
                                AchievementCardBadge(idx),
                                Text::new(format!("+{}c", def.reward_commits)),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.86, 0.32)),
                            ));
                        });

                        // Description
                        card.spawn((
                            AchievementCardDescText(idx),
                            Text::new(tr_achievement_desc(ResolvedLang::En, def.id)),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.78, 0.86, 0.96)),
                        ));

                        // Graphical Progress Bar + Counter
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|prog| {
                            prog.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    height: Val::Px(8.0),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.05, 0.08, 0.14)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    AchievementCardBarFill(idx),
                                    Node {
                                        width: Val::Percent(0.0),
                                        height: Val::Percent(100.0),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.26, 0.82, 1.0)),
                                ));
                            });
                            prog.spawn((
                                AchievementCardProgText(idx),
                                Text::new(format!("0/{}", def.target)),
                                TextFont {
                                    font_size: FontSize::Px(11.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.74, 0.86, 0.98)),
                            ));
                        });
                    });
                }
            });
        });
}

/// visual Trophy Cards (glowing gold/emerald when unlocked, graphical progress bars when active)
/// live-synced!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
/// Keeps the Visual Achievements Trophy Hall banner, overall golden progress bar, and all 21
pub fn sync_visual_achievements_hall(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    active_lang: Res<ActiveLanguage>,
    ui_assets: Res<UiAssets>,
    mut medal_q: Query<(&AchievementMedalImage, &mut ImageNode)>,
    mut summary_q: Query<
        &mut Text,
        (
            With<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardDescText>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut overall_bar_q: Query<
        &mut Node,
        (With<TrophyOverallBarFill>, Without<AchievementCardBarFill>),
    >,
    mut card_q: Query<(&AchievementCard, &mut BackgroundColor, &mut BorderColor)>,
    mut badge_q: Query<
        (&AchievementCardBadge, &mut Text, &mut TextColor),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardDescText>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut desc_q: Query<
        (&AchievementCardDescText, &mut Text),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardProgText>,
        ),
    >,
    mut bar_q: Query<
        (&AchievementCardBarFill, &mut Node, &mut BackgroundColor),
        (Without<TrophyOverallBarFill>, Without<AchievementCard>),
    >,
    mut prog_q: Query<
        (&AchievementCardProgText, &mut Text),
        (
            Without<TrophySummaryText>,
            Without<AchievementCardBadge>,
            Without<AchievementCardDescText>,
        ),
    >,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Trophies {
        return;
    }
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();
    let unlocked = profile.achievements.unlocked_count();
    let total = AchievementProgress::total_count().max(1);

    for (medal, mut img) in &mut medal_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(medal.0) {
            let done = profile.achievements.is_unlocked(def.id);
            img.image = ui_assets.medal_for_reward(done, def.reward_commits);
        }
    }

    if let Ok(mut text) = summary_q.single_mut() {
        **text = if is_de {
            format!("TROPHÄEN-HALLE: {unlocked} / {total} FREIGESCHALTET")
        } else {
            format!("TROPHY HALL: {unlocked} / {total} UNLOCKED")
        };
    }
    if let Ok(mut bar) = overall_bar_q.single_mut() {
        let pct = ((unlocked as f32 / total as f32) * 100.0).clamp(3.0, 100.0);
        bar.width = Val::Percent(pct);
    }

    for (card, mut bg, mut border) in &mut card_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(card.0) {
            let done = profile.achievements.is_unlocked(def.id);
            if done {
                bg.0 = Color::srgb(0.14, 0.24, 0.14);
                *border = BorderColor::all(Color::srgb(1.0, 0.84, 0.28));
            } else {
                bg.0 = Color::srgb(0.09, 0.13, 0.22);
                *border = BorderColor::all(Color::srgba(0.30, 0.44, 0.66, 0.58));
            }
        }
    }

    for (badge, mut text, mut color) in &mut badge_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(badge.0) {
            let done = profile.achievements.is_unlocked(def.id);
            if done {
                **text = if is_de {
                    "FERTIG!".to_string()
                } else {
                    "UNLOCKED!".to_string()
                };
                color.0 = Color::srgb(0.45, 1.0, 0.58);
            } else {
                **text = format!("+{}c", def.reward_commits);
                color.0 = Color::srgb(1.0, 0.86, 0.30);
            }
        }
    }

    for (desc, mut text) in &mut desc_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(desc.0) {
            **text = tr_achievement_desc(lang, def.id).to_string();
        }
    }

    for (bar, mut node, mut bg) in &mut bar_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(bar.0) {
            let done = profile.achievements.is_unlocked(def.id);
            let count = profile.achievements.count(def.id).min(def.target);
            let pct = if done {
                100.0
            } else {
                ((count as f32 / def.target.max(1) as f32) * 100.0).clamp(0.0, 100.0)
            };
            node.width = Val::Percent(pct);
            bg.0 = if done {
                Color::srgb(0.32, 0.96, 0.54)
            } else {
                Color::srgb(0.28, 0.82, 1.0)
            };
        }
    }

    for (prog, mut text) in &mut prog_q {
        if let Some(def) = ACHIEVEMENT_CATALOG.get(prog.0) {
            let done = profile.achievements.is_unlocked(def.id);
            let count = if done {
                def.target
            } else {
                profile.achievements.count(def.id).min(def.target)
            };
            **text = format!("{count}/{}", def.target);
        }
    }
}
