use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::RepositoryUpgrades;

use super::{
    LocalizedLabel, RepoTab, RepoTabPanel, UiAssets, UpgradeBarFill, UpgradeCard,
    UpgradeCardMetaText, UpgradeCostText,
};
use crate::i18n::{ResolvedLang, UiKey, tr};
use crate::save::{SaveProfile, save_profile};

pub(crate) fn spawn_tab_upgrades(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 1: UPGRADES (4 Visual Cards with Progress Bars & Cost Badges)
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Upgrades),
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(10.0),
                row_gap: Val::Px(10.0),
                ..default()
            },
        ))
        .with_children(|grid| {
            let specs: [(u8, UiKey, Handle<Image>, Color); 4] = [
                (
                    0,
                    UiKey::UpgradeFireRate,
                    ui_assets.icon_bolt.clone(),
                    Color::srgb(0.20, 0.72, 1.0),
                ),
                (
                    1,
                    UiKey::UpgradeSwarmHp,
                    ui_assets.icon_shield.clone(),
                    Color::srgb(0.22, 0.84, 0.56),
                ),
                (
                    2,
                    UiKey::UpgradePowerUps,
                    ui_assets.icon_star.clone(),
                    Color::srgb(1.0, 0.74, 0.22),
                ),
                (
                    3,
                    UiKey::UpgradeGarrison,
                    ui_assets.icon_fortress.clone(),
                    Color::srgb(0.56, 0.66, 1.0),
                ),
            ];
            for (slot, key, icon, accent) in specs {
                grid.spawn((
                    UpgradeCard(slot),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(280.0),
                        min_width: Val::Px(230.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(14.0)),
                        ..default()
                    },
                    BorderColor::all(accent),
                    BackgroundColor(Color::srgb(0.09, 0.15, 0.26)),
                ))
                .observe(
                    move |_click: On<PointerClick>,
                          mut profile: ResMut<SaveProfile>,
                          mut upgrades: ResMut<RepositoryUpgrades>| {
                        match slot {
                            0 => {
                                let cost =
                                    RepositoryUpgrades::upgrade_cost(upgrades.fire_rate_level);
                                if profile.total_commits >= cost && upgrades.fire_rate_level < 10 {
                                    profile.total_commits -= cost;
                                    upgrades.fire_rate_level += 1;
                                    profile.upgrades = upgrades.clone();
                                    save_profile(&profile);
                                }
                            }
                            1 => {
                                let cost = RepositoryUpgrades::upgrade_cost(upgrades.unit_hp_level);
                                if profile.total_commits >= cost && upgrades.unit_hp_level < 10 {
                                    profile.total_commits -= cost;
                                    upgrades.unit_hp_level += 1;
                                    profile.upgrades = upgrades.clone();
                                    save_profile(&profile);
                                }
                            }
                            2 => {
                                let cost = RepositoryUpgrades::upgrade_cost(
                                    upgrades.powerup_duration_level,
                                );
                                if profile.total_commits >= cost
                                    && upgrades.powerup_duration_level < 10
                                {
                                    profile.total_commits -= cost;
                                    upgrades.powerup_duration_level += 1;
                                    profile.upgrades = upgrades.clone();
                                    save_profile(&profile);
                                }
                            }
                            _ => {
                                let cost =
                                    RepositoryUpgrades::upgrade_cost(upgrades.garrison_level);
                                if profile.total_commits >= cost && upgrades.garrison_level < 5 {
                                    profile.total_commits -= cost;
                                    upgrades.garrison_level += 1;
                                    profile.upgrades = upgrades.clone();
                                    save_profile(&profile);
                                }
                            }
                        }
                    },
                )
                .with_children(|card| {
                    // Top row: Icon + Title + Cost Pill
                    card.spawn(Node {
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
                                ImageNode::new(icon),
                                Node {
                                    width: Val::Px(22.0),
                                    height: Val::Px(22.0),
                                    ..default()
                                },
                            ));
                            left.spawn((
                                LocalizedLabel(key),
                                Text::new(tr(ResolvedLang::En, key)),
                                TextFont {
                                    font_size: FontSize::Px(14.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                        top.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.84, 0.58, 0.12)),
                        ))
                        .with_children(|pill| {
                            pill.spawn((
                                UpgradeCostText(slot),
                                Text::new("50c"),
                                TextFont {
                                    font_size: FontSize::Px(12.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                    });
                    // Level / Stat line
                    card.spawn((
                        UpgradeCardMetaText(slot),
                        Text::new("Lv. 0 / 10"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.80, 0.90, 1.0)),
                    ));
                    // Graphical level progress bar
                    card.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(10.0),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.05, 0.08, 0.15)),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            UpgradeBarFill(slot),
                            Node {
                                width: Val::Percent(10.0),
                                height: Val::Percent(100.0),
                                border_radius: BorderRadius::all(Val::Px(5.0)),
                                ..default()
                            },
                            BackgroundColor(accent),
                        ));
                    });
                });
            }
        });
}
