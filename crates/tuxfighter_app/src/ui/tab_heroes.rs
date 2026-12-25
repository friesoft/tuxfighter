use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::HeroId;
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};

use super::repository::{hat_accent_color, hero_accent_color};
use super::{
    HatCard, HatCardStatusText, HeroRosterBadgeText, HeroRosterCard, HeroSynergyBannerText,
    RepoTab, RepoTabPanel, RepositoryActiveTab, RepositoryMenuOpen, ScarfCard, ScarfCardStatusText,
    UiAssets, spawn_localized_btn,
};
use crate::i18n::{ActiveLanguage, UiKey};
use crate::save::{SaveProfile, TuxHatStyle, TuxScarfStyle, save_profile};

pub(crate) fn spawn_tab_heroes(scroll: &mut ChildSpawnerCommands, ui_assets: &UiAssets) {
    // TAB 2: HEROES, TEAM-UPS & 3D TUX COSMETICS (HATS + SCARVES)
    scroll
        .spawn((
            RepoTabPanel(RepoTab::Heroes),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|col| {
            // Active Team-Up Synergy Banner + Quick Partner Cycle button.
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(1.0, 0.72, 0.24, 0.78)),
                BackgroundColor(Color::srgba(0.18, 0.14, 0.08, 0.85)),
            ))
            .with_children(|banner| {
                banner.spawn((
                    HeroSynergyBannerText,
                    Text::new("TEAM-UP: TUX + FERRIS -> RUST IN KERNEL"),
                    TextFont {
                        font_size: FontSize::Px(13.5),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.90, 0.46)),
                ));
                banner
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|btns| {
                        spawn_localized_btn(
                            btns,
                            UiKey::CyclePartner,
                            Color::srgb(0.76, 0.42, 0.14),
                            |_click: On<PointerClick>,
                             mut profile: ResMut<SaveProfile>,
                             mut loadout: ResMut<HeroLoadout>| {
                                let unlocked = &loadout.unlocked_heroes;
                                if unlocked.len() <= 1 {
                                    return;
                                }
                                let cur = loadout.partner.unwrap_or(loadout.primary);
                                let idx = unlocked.iter().position(|&h| h == cur).unwrap_or(0);
                                for step in 1..=unlocked.len() {
                                    let cand = unlocked[(idx + step) % unlocked.len()];
                                    if cand != loadout.primary {
                                        loadout.partner = Some(cand);
                                        break;
                                    }
                                }
                                profile.partner_hero = loadout.partner;
                                save_profile(&profile);
                            },
                        );
                        spawn_localized_btn(
                        btns,
                        UiKey::BuildWheelBtn,
                        Color::srgb(0.18, 0.42, 0.66),
                        |_click: On<PointerClick>,
                         mut wheel: ResMut<super::DistroWheelModal>| {
                            wheel.open = true;
                        },
                    );
                    });
            });

            // 6 Visual Hero Roster Cards (Click to Unlock or Equip Primary!)
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|roster| {
                for hero in HeroId::ALL {
                    let accent = hero_accent_color(hero);
                    roster
                        .spawn((
                            HeroRosterCard(hero),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(185.0),
                                min_width: Val::Px(150.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                ..default()
                            },
                            BorderColor::all(accent),
                            BackgroundColor(Color::srgb(0.09, 0.14, 0.24)),
                        ))
                        .observe(
                            move |_click: On<PointerClick>,
                                  mut profile: ResMut<SaveProfile>,
                                  mut loadout: ResMut<HeroLoadout>| {
                                if loadout.unlocked_heroes.contains(&hero) {
                                    loadout.primary = hero;
                                } else if profile.total_commits >= hero.unlock_cost() {
                                    profile.total_commits -= hero.unlock_cost();
                                    loadout.unlocked_heroes.push(hero);
                                    loadout.primary = hero;
                                } else {
                                    return;
                                }
                                if loadout.partner == Some(loadout.primary) {
                                    loadout.partner = loadout
                                        .unlocked_heroes
                                        .iter()
                                        .copied()
                                        .find(|&h| h != loadout.primary);
                                }
                                profile.primary_hero = loadout.primary;
                                profile.partner_hero = loadout.partner;
                                profile.unlocked_heroes = loadout.unlocked_heroes.clone();
                                save_profile(&profile);
                            },
                        )
                        .with_children(|card| {
                            card.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn((
                                    ImageNode::new(ui_assets.hero_portrait(hero)),
                                    Node {
                                        width: Val::Px(46.0),
                                        height: Val::Px(46.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                top.spawn((
                                    Text::new(hero.display_name()),
                                    TextFont {
                                        font_size: FontSize::Px(14.5),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                            card.spawn((
                                HeroRosterBadgeText(hero),
                                Text::new("UNLOCKED"),
                                TextFont {
                                    font_size: FontSize::Px(11.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.84, 0.92, 1.0)),
                            ));
                        });
                }
            });

            // 3D Tux Hats Visual Selector Grid!
            col.spawn((
                Text::new("3D TUX HATS & GEAR"),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.88, 0.42)),
            ));
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(7.0),
                row_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|hats| {
                for hat in TuxHatStyle::ALL {
                    let accent = hat_accent_color(hat);
                    hats.spawn((
                        HatCard(hat),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(155.0),
                            min_width: Val::Px(135.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            border: UiRect::all(Val::Px(1.8)),
                            border_radius: BorderRadius::all(Val::Px(11.0)),
                            ..default()
                        },
                        BorderColor::all(accent),
                        BackgroundColor(Color::srgb(0.09, 0.13, 0.22)),
                    ))
                    .observe(
                        move |_click: On<PointerClick>, mut profile: ResMut<SaveProfile>| {
                            if hat.is_unlocked(&profile) {
                                profile.active_hat = hat;
                                save_profile(&profile);
                            }
                        },
                    )
                    .with_children(|card| {
                        card.spawn((
                            HatCardStatusText(hat),
                            Text::new(hat.display_name(false)),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                }
            });

            // Tux Scarf Swatch Visual Selector!
            col.spawn((
                Text::new("TUX SCARF COLORS"),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.92, 1.0)),
            ));
            col.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(7.0),
                row_gap: Val::Px(7.0),
                ..default()
            })
            .with_children(|scarves| {
                for scarf in TuxScarfStyle::ALL {
                    let (swatch_col, _) = scarf.colors();
                    scarves
                        .spawn((
                            ScarfCard(scarf),
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                border: UiRect::all(Val::Px(1.8)),
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                ..default()
                            },
                            BorderColor::all(swatch_col),
                            BackgroundColor(Color::srgb(0.09, 0.14, 0.23)),
                        ))
                        .observe(
                            move |_click: On<PointerClick>, mut profile: ResMut<SaveProfile>| {
                                if profile.total_stars() >= scarf.required_stars() {
                                    profile.active_scarf = scarf;
                                    save_profile(&profile);
                                }
                            },
                        )
                        .with_children(|pill| {
                            pill.spawn((
                                Node {
                                    width: Val::Px(14.0),
                                    height: Val::Px(14.0),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(swatch_col),
                            ));
                            pill.spawn((
                                ScarfCardStatusText(scarf),
                                Text::new(scarf.display_name()),
                                TextFont {
                                    font_size: FontSize::Px(11.5),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                }
            });
        });
}

/// Tux Scarf swatches visually synchronized!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
/// Keeps the Heroes Roster cards, active Team-Up Synergy Banner, 3D Tux Hat selector cards, and
pub fn sync_visual_heroes_and_cosmetics(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    loadout: Res<HeroLoadout>,
    active_lang: Res<ActiveLanguage>,
    mut synergy_q: Query<
        &mut Text,
        (
            With<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hero_card_q: Query<
        (&HeroRosterCard, &mut BackgroundColor),
        (Without<HatCard>, Without<ScarfCard>),
    >,
    mut hero_badge_q: Query<
        (&HeroRosterBadgeText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hat_card_q: Query<
        (&HatCard, &mut BackgroundColor),
        (Without<HeroRosterCard>, Without<ScarfCard>),
    >,
    mut hat_text_q: Query<
        (&HatCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut scarf_card_q: Query<
        (&ScarfCard, &mut BackgroundColor),
        (Without<HeroRosterCard>, Without<HatCard>),
    >,
    mut scarf_text_q: Query<
        (&ScarfCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardStatusText>,
        ),
    >,
) {
    if !repo_open.0 || active_tab.0 != RepoTab::Heroes {
        return;
    }
    let is_de = active_lang.is_de();
    let stars = profile.total_stars();

    if let Ok(mut text) = synergy_q.single_mut() {
        let partner = loadout.partner.map(HeroId::display_name).unwrap_or("Solo");
        let combo = TeamUpKind::for_pair(loadout.primary, loadout.partner)
            .map(TeamUpKind::display_name)
            .unwrap_or("Solo");
        **text = format!(
            "TEAM-UP: {} + {}  ->  {}",
            loadout.primary.display_name(),
            partner,
            combo
        );
    }

    for (card, mut bg) in &mut hero_card_q {
        let hero = card.0;
        bg.0 = if loadout.primary == hero {
            Color::srgb(0.14, 0.34, 0.52)
        } else if loadout.partner == Some(hero) {
            Color::srgb(0.34, 0.20, 0.10)
        } else if loadout.unlocked_heroes.contains(&hero) {
            Color::srgb(0.10, 0.18, 0.28)
        } else {
            Color::srgb(0.07, 0.09, 0.15)
        };
    }
    for (badge, mut text, mut color) in &mut hero_badge_q {
        let hero = badge.0;
        if loadout.primary == hero {
            **text = if is_de {
                "[AKTIV - HELD]".to_string()
            } else {
                "[ACTIVE HERO]".to_string()
            };
            color.0 = Color::srgb(0.45, 0.96, 1.0);
        } else if loadout.partner == Some(hero) {
            **text = "[TEAM-UP PARTNER]".to_string();
            color.0 = Color::srgb(1.0, 0.78, 0.32);
        } else if loadout.unlocked_heroes.contains(&hero) {
            **text = if is_de {
                "Tippen zum Wählen".to_string()
            } else {
                "Tap to Equip".to_string()
            };
            color.0 = Color::srgb(0.56, 0.96, 0.68);
        } else {
            let cost = hero.unlock_cost();
            **text = if is_de {
                format!("Freischalten: {cost}c")
            } else {
                format!("Unlock: {cost}c")
            };
            color.0 = if profile.total_commits >= cost {
                Color::srgb(1.0, 0.88, 0.34)
            } else {
                Color::srgb(0.58, 0.64, 0.76)
            };
        }
    }

    for (card, mut bg) in &mut hat_card_q {
        let hat = card.0;
        let unlocked = hat.is_unlocked(&profile);
        bg.0 = if profile.active_hat == hat {
            Color::srgb(0.24, 0.34, 0.14)
        } else if unlocked {
            Color::srgb(0.10, 0.16, 0.26)
        } else {
            Color::srgb(0.06, 0.09, 0.14)
        };
    }
    for (lbl, mut text, mut color) in &mut hat_text_q {
        let hat = lbl.0;
        let name = hat.display_name(is_de);
        if profile.active_hat == hat {
            **text = format!("{name}\n[EQUIPPED]");
            color.0 = Color::srgb(0.60, 1.0, 0.52);
        } else if hat.is_unlocked(&profile) {
            **text = if is_de {
                format!("{name}\nTippen zum Tragen")
            } else {
                format!("{name}\nTap to Wear")
            };
            color.0 = Color::WHITE;
        } else {
            let req = match hat {
                TuxHatStyle::None => "".to_string(),
                TuxHatStyle::Sunglasses => {
                    format!("{}/15 Kills", profile.lifetime_enemies_defeated)
                }
                TuxHatStyle::WizardHat => format!("{stars}/1 Star"),
                TuxHatStyle::VikingHelmet => {
                    format!("{}/50 Kills", profile.lifetime_enemies_defeated)
                }
                TuxHatStyle::Jetpack => format!("{stars}/3 Stars"),
                TuxHatStyle::Crown => format!("{stars}/6 Stars"),
            };
            **text = format!("{name}\n[{req}]");
            color.0 = Color::srgb(0.58, 0.64, 0.76);
        }
    }

    for (card, mut bg) in &mut scarf_card_q {
        let scarf = card.0;
        bg.0 = if profile.active_scarf == scarf {
            Color::srgb(0.16, 0.30, 0.44)
        } else if stars >= scarf.required_stars() {
            Color::srgb(0.10, 0.15, 0.24)
        } else {
            Color::srgb(0.06, 0.08, 0.13)
        };
    }
    for (lbl, mut text, mut color) in &mut scarf_text_q {
        let scarf = lbl.0;
        let req = scarf.required_stars();
        if profile.active_scarf == scarf {
            **text = format!("{} [ON]", scarf.display_name());
            color.0 = Color::srgb(0.58, 1.0, 0.72);
        } else if stars >= req {
            **text = scarf.display_name().to_string();
            color.0 = Color::WHITE;
        } else {
            **text = format!("{} ({req}*)", scarf.display_name());
            color.0 = Color::srgb(0.58, 0.64, 0.76);
        }
    }
}
