use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::HeroId;
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};

use super::repository::{hat_accent_color, hero_accent_color};
use super::{
    HatCard, HatCardNameText, HatCardReqIcon, HatCardStatusText, HeroRosterBadgeText,
    HeroRosterCard, HeroSynergyBannerText, RepoTab, RepoTabPanel, RepositoryActiveTab,
    RepositoryMenuOpen, ScarfCard, ScarfCardStarIcon, ScarfCardStatusText, UiAssets,
    spawn_localized_btn,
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
                super::sliced_chrome_axes(ui_assets.chrome_panel_accent.clone(), 36.0, 20.0),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(26.0), Val::Px(16.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|banner| {
                banner.spawn((
                    HeroSynergyBannerText,
                    Text::new("TEAM-UP: TUX + FERRIS · RUST IN KERNEL"),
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
                            ui_assets.chrome_btn_primary.clone(),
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
                            ui_assets.chrome_btn_secondary.clone(),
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
                            super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 22.0),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(185.0),
                                min_width: Val::Px(150.0),
                                padding: UiRect::all(Val::Px(18.0)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                ..default()
                            },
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
                                        width: Val::Px(48.0),
                                        height: Val::Px(48.0),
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
                                    TextColor(accent.mix(&Color::WHITE, 0.55)),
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
                Text::new("TUX HATS & GEAR"),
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
                    let _accent = hat_accent_color(hat);
                    hats.spawn((
                        HatCard(hat),
                        super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(155.0),
                            min_width: Val::Px(135.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },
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
                            HatCardNameText(hat),
                            Text::new(hat.display_name(false)),
                            TextFont {
                                font_size: FontSize::Px(12.5),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        card.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                HatCardReqIcon(hat),
                                ImageNode::new(ui_assets.icon_star_filled.clone()),
                                Node {
                                    width: Val::Px(14.0),
                                    height: Val::Px(14.0),
                                    flex_shrink: 0.0,
                                    display: Display::None,
                                    ..default()
                                },
                            ));
                            row.spawn((
                                HatCardStatusText(hat),
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(11.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.84, 0.92, 1.0)),
                            ));
                        });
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
                            super::sliced_chrome_axes(
                                ui_assets.chrome_pill_badge.clone(),
                                22.0,
                                12.0,
                            ),
                            Node {
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                ..default()
                            },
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
                                ScarfCardStarIcon(scarf),
                                ImageNode::new(ui_assets.icon_star_filled.clone()),
                                Node {
                                    width: Val::Px(13.0),
                                    height: Val::Px(13.0),
                                    flex_shrink: 0.0,
                                    display: Display::None,
                                    ..default()
                                },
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

/// Keeps the Heroes Roster cards, active Team-Up Synergy Banner, 3D Tux Hat selector cards, and
/// Tux Scarf swatches visually synchronized!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_visual_heroes_and_cosmetics(
    repo_open: Res<RepositoryMenuOpen>,
    active_tab: Res<RepositoryActiveTab>,
    profile: Res<SaveProfile>,
    loadout: Res<HeroLoadout>,
    active_lang: Res<ActiveLanguage>,
    ui_assets: Res<UiAssets>,
    mut synergy_q: Query<
        &mut Text,
        (
            With<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardNameText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hero_card_q: Query<
        (&HeroRosterCard, &mut ImageNode),
        (
            Without<HatCard>,
            Without<ScarfCard>,
            Without<HatCardReqIcon>,
            Without<ScarfCardStarIcon>,
        ),
    >,
    mut hero_badge_q: Query<
        (&HeroRosterBadgeText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HatCardNameText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hat_card_q: Query<
        (&HatCard, &mut ImageNode),
        (
            Without<HeroRosterCard>,
            Without<ScarfCard>,
            Without<HatCardReqIcon>,
            Without<ScarfCardStarIcon>,
        ),
    >,
    mut hat_name_q: Query<
        (&HatCardNameText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardStatusText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut hat_req_icon_q: Query<
        (&HatCardReqIcon, &mut Node, &mut ImageNode),
        (
            Without<HeroRosterCard>,
            Without<HatCard>,
            Without<ScarfCard>,
            Without<ScarfCardStarIcon>,
        ),
    >,
    mut hat_text_q: Query<
        (&HatCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardNameText>,
            Without<ScarfCardStatusText>,
        ),
    >,
    mut scarf_card_q: Query<
        (&ScarfCard, &mut ImageNode),
        (
            Without<HeroRosterCard>,
            Without<HatCard>,
            Without<HatCardReqIcon>,
            Without<ScarfCardStarIcon>,
        ),
    >,
    mut scarf_star_icon_q: Query<
        (&ScarfCardStarIcon, &mut Node),
        (Without<HatCardReqIcon>, Without<HeroRosterCard>),
    >,
    mut scarf_text_q: Query<
        (&ScarfCardStatusText, &mut Text, &mut TextColor),
        (
            Without<HeroSynergyBannerText>,
            Without<HeroRosterBadgeText>,
            Without<HatCardNameText>,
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
            "TEAM-UP: {} + {} · {}",
            loadout.primary.display_name(),
            partner,
            combo
        );
    }

    for (card, mut img) in &mut hero_card_q {
        let hero = card.0;
        img.color = if loadout.primary == hero {
            Color::srgb(0.84, 0.98, 1.0)
        } else if loadout.partner == Some(hero) {
            Color::srgb(1.0, 0.90, 0.72)
        } else if loadout.unlocked_heroes.contains(&hero) {
            Color::WHITE
        } else {
            Color::srgb(0.64, 0.68, 0.76)
        };
    }
    for (badge, mut text, mut color) in &mut hero_badge_q {
        let hero = badge.0;
        if loadout.primary == hero {
            **text = if is_de {
                "AKTIVER HELD".to_string()
            } else {
                "ACTIVE HERO".to_string()
            };
            color.0 = Color::srgb(0.45, 0.96, 1.0);
        } else if loadout.partner == Some(hero) {
            **text = "TEAM-UP PARTNER".to_string();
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

    for (card, mut img) in &mut hat_card_q {
        let hat = card.0;
        let unlocked = hat.is_unlocked(&profile);
        img.color = if profile.active_hat == hat {
            Color::srgb(0.86, 1.0, 0.82)
        } else if unlocked {
            Color::WHITE
        } else {
            Color::srgb(0.62, 0.66, 0.74)
        };
    }
    for (lbl, mut text, mut color) in &mut hat_name_q {
        let hat = lbl.0;
        **text = hat.display_name(is_de).to_string();
        color.0 = if profile.active_hat == hat {
            Color::srgb(0.60, 1.0, 0.52)
        } else if hat.is_unlocked(&profile) {
            Color::WHITE
        } else {
            Color::srgb(0.76, 0.82, 0.92)
        };
    }
    for (icon_tag, mut node, mut img) in &mut hat_req_icon_q {
        let hat = icon_tag.0;
        if hat.is_unlocked(&profile) {
            node.display = Display::None;
        } else {
            node.display = Display::Flex;
            img.image = match hat {
                TuxHatStyle::Sunglasses | TuxHatStyle::VikingHelmet => ui_assets.icon_atk.clone(),
                _ => ui_assets.icon_star_filled.clone(),
            };
        }
    }
    for (lbl, mut text, mut color) in &mut hat_text_q {
        let hat = lbl.0;
        if profile.active_hat == hat {
            **text = if is_de { "AKTIV" } else { "EQUIPPED" }.to_string();
            color.0 = Color::srgb(0.60, 1.0, 0.52);
        } else if hat.is_unlocked(&profile) {
            **text = if is_de {
                "Tippen zum Tragen"
            } else {
                "Tap to Wear"
            }
            .to_string();
            color.0 = Color::srgb(0.82, 0.92, 1.0);
        } else {
            let req = match hat {
                TuxHatStyle::None => "".to_string(),
                TuxHatStyle::Sunglasses => format!("{}/15", profile.lifetime_enemies_defeated),
                TuxHatStyle::WizardHat => format!("{stars}/1"),
                TuxHatStyle::VikingHelmet => format!("{}/50", profile.lifetime_enemies_defeated),
                TuxHatStyle::Jetpack => format!("{stars}/3"),
                TuxHatStyle::Crown => format!("{stars}/6"),
            };
            **text = req;
            color.0 = Color::srgb(0.86, 0.90, 0.98);
        }
    }

    for (card, mut img) in &mut scarf_card_q {
        let scarf = card.0;
        img.color = if profile.active_scarf == scarf {
            Color::srgb(0.86, 1.0, 0.88)
        } else if stars >= scarf.required_stars() {
            Color::WHITE
        } else {
            Color::srgb(0.62, 0.66, 0.74)
        };
    }
    for (icon_tag, mut node) in &mut scarf_star_icon_q {
        let scarf = icon_tag.0;
        node.display = if stars >= scarf.required_stars() {
            Display::None
        } else {
            Display::Flex
        };
    }
    for (lbl, mut text, mut color) in &mut scarf_text_q {
        let scarf = lbl.0;
        let req = scarf.required_stars();
        if profile.active_scarf == scarf {
            **text = format!("{} · ON", scarf.display_name());
            color.0 = Color::srgb(0.58, 1.0, 0.72);
        } else if stars >= req {
            **text = scarf.display_name().to_string();
            color.0 = Color::WHITE;
        } else {
            **text = format!("{} · {req}", scarf.display_name());
            color.0 = Color::srgb(0.76, 0.82, 0.92);
        }
    }
}
