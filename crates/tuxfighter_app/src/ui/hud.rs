use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    DefenseGarrison, MatchState, MatchStats, PlayerInputState, PlayerLauncher, TutorialState,
    WaveDirector, WeaponKind,
};
use tuxfighter_sim::powerups::ActivePowerUps;

use super::{
    AchievementToastBox, AchievementToastText, AdvisoryText, CommitsPillText, DefenderBadgePill,
    DefenderBadgeText, DistroWheelModal, HudHpFill, HudTopBar, IntroModalOpen, LocalizedLabel,
    OptionalFpsPill, OptionalFpsText, RepositoryMenuOpen, ShowroomModal, ShowroomMode,
    StageActionQueue, StageBadgeText, StageNumberText, TitleOverlay, TitleStageText,
    TransientAdvisoryBox, TutorialBannerBox, TutorialBannerText, UI_FONT_BYTES, UiAssets,
    UltimateButton, UltimateButtonText, WeaponBadgeIcon, WeaponBadgePill, WeaponBadgeText,
};
use super::{modals, repository, showroom, title};
use crate::i18n::{ActiveLanguage, UiKey, tr};
use crate::settings::{AppSettings, DisplayLayoutInfo};
use crate::textures::{
    make_distro_wheel_texture, make_ui_icon_bolt, make_ui_icon_commit, make_ui_icon_fortress,
    make_ui_icon_gear, make_ui_icon_menu, make_ui_icon_shield, make_ui_icon_star,
    make_ui_icon_trophy,
};

pub fn spawn_hud(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    let ui_assets = UiAssets {
        font: fonts.add(Font::from_bytes(UI_FONT_BYTES.to_vec())),
        icon_menu: images.add(make_ui_icon_menu()),
        icon_shield: images.add(make_ui_icon_shield()),
        icon_fortress: images.add(make_ui_icon_fortress()),
        icon_commit: images.add(make_ui_icon_commit()),
        icon_bolt: images.add(make_ui_icon_bolt()),
        icon_trophy: images.add(make_ui_icon_trophy()),
        icon_star: images.add(make_ui_icon_star()),
        icon_gear: images.add(make_ui_icon_gear()),
        distro_wheel: images.add(make_distro_wheel_texture()),
        chrome_title_logo: asset_server.load("ui/chrome/title_logo.png"),
        chrome_panel_dark: asset_server.load("ui/chrome/panel_dark.png"),
        chrome_panel_accent: asset_server.load("ui/chrome/panel_accent.png"),
        chrome_btn_primary: asset_server.load("ui/chrome/btn_primary.png"),
        chrome_btn_secondary: asset_server.load("ui/chrome/btn_secondary.png"),
        chrome_btn_gold: asset_server.load("ui/chrome/btn_gold.png"),
        chrome_btn_danger: asset_server.load("ui/chrome/btn_danger.png"),
        chrome_stage_badge: asset_server.load("ui/chrome/stage_badge.png"),
        chrome_card_frame: asset_server.load("ui/chrome/card_frame.png"),
        chrome_pill_badge: asset_server.load("ui/chrome/pill_badge.png"),
        icon_chevron_left: asset_server.load("ui/icons/chevron_left.png"),
        icon_chevron_right: asset_server.load("ui/icons/chevron_right.png"),
        icon_arrow_forward: asset_server.load("ui/icons/arrow_forward.png"),
        icon_star_filled: asset_server.load("ui/icons/star_filled.png"),
        icon_star_empty: asset_server.load("ui/icons/star_empty.png"),
        icon_shield_break: asset_server.load("ui/icons/shield_break.png"),
        icon_hp: asset_server.load("ui/icons/icon_hp.png"),
        icon_atk: asset_server.load("ui/icons/icon_atk.png"),
        icon_spd: asset_server.load("ui/icons/icon_spd.png"),
        icon_bomb: asset_server.load("ui/icons/icon_bomb.png"),
        perk_ricochet: asset_server.load("ui/perks/perk_ricochet.png"),
        perk_cryo: asset_server.load("ui/perks/perk_cryo.png"),
        perk_orbit_drones: asset_server.load("ui/perks/perk_orbit_drones.png"),
        perk_explosive_crits: asset_server.load("ui/perks/perk_explosive_crits.png"),
        perk_giant_tux: asset_server.load("ui/perks/perk_giant_tux.png"),
        perk_chain_lightning: asset_server.load("ui/perks/perk_chain_lightning.png"),
        perk_rapid_overclock: asset_server.load("ui/perks/perk_rapid_overclock.png"),
        perk_vampire_shield: asset_server.load("ui/perks/perk_vampire_shield.png"),
        perk_fork_bomb: asset_server.load("ui/perks/perk_fork_bomb.png"),
        perk_piercing_optics: asset_server.load("ui/perks/perk_piercing_optics.png"),
        perk_aegis_shield: asset_server.load("ui/perks/perk_aegis_shield.png"),
        perk_overdrive_magnet: asset_server.load("ui/perks/perk_overdrive_magnet.png"),
        medal_locked: asset_server.load("ui/medallions/medal_locked.png"),
        medal_bronze: asset_server.load("ui/medallions/medal_bronze.png"),
        medal_silver: asset_server.load("ui/medallions/medal_silver.png"),
        medal_gold: asset_server.load("ui/medallions/medal_gold.png"),
        medal_platinum: asset_server.load("ui/medallions/medal_platinum.png"),
        portrait_tux: asset_server.load("ui/portraits/hero_tux.png"),
        portrait_ferris: asset_server.load("ui/portraits/hero_ferris.png"),
        portrait_konqi: asset_server.load("ui/portraits/hero_konqi.png"),
        portrait_gopher: asset_server.load("ui/portraits/hero_gopher.png"),
        portrait_wilber: asset_server.load("ui/portraits/hero_wilber.png"),
        portrait_beastie: asset_server.load("ui/portraits/hero_beastie.png"),
        portrait_drone: asset_server.load("ui/portraits/enemy_drone.png"),
        portrait_drm_lock: asset_server.load("ui/portraits/enemy_drm_lock.png"),
        portrait_bloatware: asset_server.load("ui/portraits/enemy_bloatware.png"),
        portrait_kernel_ogre: asset_server.load("ui/portraits/enemy_kernel_ogre.png"),
        portrait_dirty_unpriv: asset_server.load("ui/portraits/enemy_dirty_unpriv.png"),
        portrait_dirty_root: asset_server.load("ui/portraits/enemy_dirty_root.png"),
        portrait_root2shell: asset_server.load("ui/portraits/enemy_root2shell.png"),
        portrait_uaf_echo: asset_server.load("ui/portraits/enemy_uaf_echo.png"),
        portrait_fork_bomb: asset_server.load("ui/portraits/enemy_fork_bomb.png"),
        portrait_crypto_miner: asset_server.load("ui/portraits/enemy_crypto_miner.png"),
        portrait_ransomware: asset_server.load("ui/portraits/enemy_ransomware.png"),
        portrait_packet_siphon: asset_server.load("ui/portraits/enemy_packet_siphon.png"),
        portrait_zero_day: asset_server.load("ui/portraits/enemy_zero_day.png"),
        portrait_botnet_hive: asset_server.load("ui/portraits/enemy_botnet_hive.png"),
        portrait_buffer_ram: asset_server.load("ui/portraits/enemy_buffer_ram.png"),
        portrait_dns_spore: asset_server.load("ui/portraits/enemy_dns_spore.png"),
        portrait_boss_spider: asset_server.load("ui/portraits/boss_spider_mech.png"),
        portrait_boss_drm: asset_server.load("ui/portraits/boss_drm_titan.png"),
        portrait_boss_root2shell: asset_server.load("ui/portraits/boss_root2shell.png"),
        portrait_boss_kernel_vortex: asset_server.load("ui/portraits/boss_kernel_vortex.png"),
        portrait_boss_cloud_hydra: asset_server.load("ui/portraits/boss_cloud_hydra.png"),
        weapon_ping_pistol: asset_server.load("ui/weapons/weapon_ping_pistol.png"),
        weapon_sh_blaster: asset_server.load("ui/weapons/weapon_sh_blaster.png"),
        weapon_grep_spread: asset_server.load("ui/weapons/weapon_grep_spread.png"),
        weapon_gcc_railgun: asset_server.load("ui/weapons/weapon_gcc_railgun.png"),
        weapon_systemd_minigun: asset_server.load("ui/weapons/weapon_systemd_minigun.png"),
        weapon_rmrf_plasma: asset_server.load("ui/weapons/weapon_rmrf_plasma.png"),
    };

    // Minimal, uncluttered top HUD bar with sculpted painted chrome:
    // [Menu]  [Shield Squad]  [Stage Shield + S01 ████]  [Coin +0] (+ opt-in FPS pill).
    commands
        .spawn((
            HudTopBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(10.0),
                right: Val::Px(10.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            },
        ))
        .with_children(|top| {
            // Left group: Menu button + live Unified Tux Squad Shield counter.
            top.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    super::sliced_chrome_axes(ui_assets.chrome_btn_secondary.clone(), 24.0, 16.0),
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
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
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        super::HudMenuBtnLabel,
                        LocalizedLabel(UiKey::MenuBtn),
                        Text::new("MENU"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                // Live Unified Tux Squad size counter!
                left.spawn((
                    DefenderBadgePill,
                    super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                    Node {
                        padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .with_children(|pill| {
                    pill.spawn((
                        ImageNode::new(ui_assets.icon_shield.clone()),
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                    ));
                    pill.spawn((
                        DefenderBadgeText,
                        Text::new("4"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.92, 1.0)),
                    ));
                });
            });

            // Prominent top-middle sticking-out Stage Crest with ornate golden-navy shield + Wave/Boss bar.
            top.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_panel_accent.clone(), 36.0, 20.0),
                Node {
                    margin: UiRect::top(Val::Px(-6.0)),
                    padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(8.0), Val::Px(10.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    ..default()
                },
            ))
            .with_children(|crest| {
                // Ornate golden-navy Stage Shield medallion (unsliced emblem).
                crest
                    .spawn((
                        super::StageMedallionBox,
                        ImageNode::new(ui_assets.chrome_stage_badge.clone())
                            .with_visual_box(bevy::ui::VisualBox::BorderBox),
                        Node {
                            min_width: Val::Px(48.0),
                            min_height: Val::Px(48.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::new(
                                Val::Px(5.0),
                                Val::Px(5.0),
                                Val::Px(2.0),
                                Val::Px(5.0),
                            ),
                            ..default()
                        },
                    ))
                    .with_children(|medallion| {
                        medallion.spawn((
                            Text::new("STAGE"),
                            TextFont {
                                font_size: FontSize::Px(7.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.84, 0.94, 1.0)),
                        ));
                        medallion.spawn((
                            StageNumberText,
                            Text::new("01"),
                            TextFont {
                                font_size: FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.90, 0.42)),
                        ));
                    });

                // Wave / Boss indicator + sleek graphical progress/HP bar.
                crest
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexStart,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                ImageNode::new(ui_assets.icon_fortress.clone()),
                                Node {
                                    width: Val::Px(12.0),
                                    height: Val::Px(12.0),
                                    ..default()
                                },
                            ));
                            row.spawn((
                                StageBadgeText,
                                Text::new("W1/3"),
                                TextFont {
                                    font_size: FontSize::Px(11.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.76, 0.95, 1.0)),
                            ));
                        });
                        info.spawn((
                            super::StageHpBarTrack,
                            Node {
                                width: Val::Px(76.0),
                                height: Val::Px(8.0),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.10, 0.14, 0.22, 0.92)),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                HudHpFill,
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.98, 0.26, 0.36)),
                            ));
                        });
                    });
            });

            // Right group: compact Commits coin counter (+ opt-in FPS pill hidden by default).
            top.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|right| {
                right
                    .spawn((
                        OptionalFpsPill,
                        super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                            display: Display::None,
                            ..default()
                        },
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            OptionalFpsText,
                            Text::new("60 FPS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.45, 1.0, 0.65)),
                        ));
                    });

                right
                    .spawn((
                        super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                        Node {
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        },
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ImageNode::new(ui_assets.icon_commit.clone()),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                        ));
                        pill.spawn((
                            CommitsPillText,
                            Text::new("0"),
                            TextFont {
                                font_size: FontSize::Px(12.5),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.88, 0.38)),
                        ));
                    });
            });
        });

    // Transient event alert pill (hidden during normal play, Title, Tutorial, Showcase & Match End).
    commands
        .spawn((
            TransientAdvisoryBox,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(74.0),
                left: Val::Px(16.0),
                right: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_pill_badge.clone(), 22.0, 12.0),
                Node {
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                    ..default()
                },
            ))
            .with_children(|pill| {
                pill.spawn((
                    AdvisoryText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.5),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.90, 0.44)),
                ));
            });
        });

    // Achievement Unlocked Toast Banner (hidden unless unlocked).
    commands
        .spawn((
            AchievementToastBox,
            GlobalZIndex(55),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(78.0),
                left: Val::Px(16.0),
                right: Val::Px(16.0),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|wrap| {
            wrap.spawn((
                super::sliced_chrome_axes(ui_assets.chrome_btn_gold.clone(), 24.0, 16.0),
                Node {
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                    ..default()
                },
            ))
            .with_children(|pill| {
                pill.spawn((
                    AchievementToastText,
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.5),
                        ..default()
                    },
                    TextColor(Color::srgb(0.16, 0.08, 0.02)),
                ));
            });
        });

    // Bottom-left compact sculpted painted weapon icon badge (tap to inspect equipped weapon!).
    commands
        .spawn((
            WeaponBadgePill,
            super::sliced_chrome(ui_assets.chrome_card_frame.clone(), 16.0),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(18.0),
                left: Val::Px(12.0),
                width: Val::Px(58.0),
                height: Val::Px(58.0),
                padding: UiRect::all(Val::Px(6.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(1.0),
                display: Display::None,
                ..default()
            },
        ))
        .observe(
            |_click: On<PointerClick>,
             garrison: Res<DefenseGarrison>,
             mut showroom: ResMut<ShowroomModal>| {
                showroom.mode = ShowroomMode::WeaponShowcase(garrison.weapon);
                showroom.yaw = 0.35;
                showroom.pitch = 0.08;
                showroom.zoom = 1.0;
                showroom.yaw_velocity = 0.0;
                showroom.dragging = false;
                showroom.auto_spin = true;
                showroom.open = true;
            },
        )
        .with_children(|pill| {
            pill.spawn((
                WeaponBadgeIcon,
                ImageNode::new(ui_assets.weapon_sh_blaster.clone()),
                Node {
                    width: Val::Px(32.0),
                    height: Val::Px(32.0),
                    ..default()
                },
            ));
            pill.spawn((
                WeaponBadgeText,
                Text::new("T1"),
                TextFont {
                    font_size: FontSize::Px(9.5),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.96, 0.99)),
            ));
        });

    // Dedicated floating Rescue Car button positioned cleanly ABOVE the bottom-right action row
    // so it never clips off the left edge or collides with WeaponBadgePill on narrow phones!
    commands
        .spawn((
            super::RescueCarButton,
            super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 22.0, 14.0),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(74.0),
                right: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(15.0), Val::Px(9.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                display: Display::None,
                ..default()
            },
        ))
        .observe(
            |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                input.rescue_car = true;
            },
        )
        .with_children(|btn| {
            btn.spawn((
                ImageNode::new(ui_assets.icon_shield.clone()),
                Node {
                    width: Val::Px(15.0),
                    height: Val::Px(15.0),
                    ..default()
                },
            ));
            btn.spawn((
                super::RescueCarButtonText,
                Text::new("RESCUE"),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Bottom-right Active Fork-Bomb + Shield + Team-Up Ultimate sculpted controls (hinge-safe corner).
    commands
        .spawn((
            super::HudBottomActions,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(18.0),
                right: Val::Px(12.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|actions| {
            actions
                .spawn((
                    super::ForkBombButton,
                    super::sliced_chrome_axes(ui_assets.chrome_btn_gold.clone(), 22.0, 14.0),
                    Node {
                        padding: UiRect::axes(Val::Px(13.0), Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                        input.throw_bomb_auto = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(ui_assets.icon_bomb.clone()),
                        Node {
                            width: Val::Px(15.0),
                            height: Val::Px(15.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        super::ForkBombButtonText,
                        Text::new("BOMB"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.16, 0.08, 0.02)),
                    ));
                });

            actions
                .spawn((
                    super::ShieldButton,
                    super::sliced_chrome_axes(ui_assets.chrome_btn_secondary.clone(), 22.0, 14.0),
                    Node {
                        padding: UiRect::axes(Val::Px(13.0), Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                        input.trigger_shield = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(ui_assets.icon_shield.clone()),
                        Node {
                            width: Val::Px(15.0),
                            height: Val::Px(15.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        super::ShieldButtonText,
                        Text::new("SHIELD"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            actions
                .spawn((
                    UltimateButton,
                    super::sliced_chrome_axes(ui_assets.chrome_btn_primary.clone(), 22.0, 14.0),
                    Node {
                        padding: UiRect::axes(Val::Px(13.0), Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .observe(
                    |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                        input.trigger_ultimate = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        ImageNode::new(ui_assets.icon_bolt.clone()),
                        Node {
                            width: Val::Px(15.0),
                            height: Val::Px(15.0),
                            ..default()
                        },
                    ));
                    btn.spawn((
                        UltimateButtonText,
                        Text::new("ULT 0%"),
                        TextFont {
                            font_size: FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });

    title::spawn_title_overlay(&mut commands, &ui_assets);
    modals::spawn_perk_draft_overlay(&mut commands, &ui_assets);
    modals::spawn_showcase_overlay(&mut commands, &ui_assets);
    modals::spawn_match_overlay(&mut commands, &ui_assets);
    repository::spawn_repository_drawer(&mut commands, &ui_assets);
    modals::spawn_intro_modal(&mut commands, &ui_assets);
    modals::spawn_distro_wheel_modal(&mut commands, &ui_assets);
    showroom::spawn_enemy_showroom_overlay(&mut commands, &ui_assets);
    commands.insert_resource(ui_assets);
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct HudStatusRes<'w> {
    diagnostics: Res<'w, DiagnosticsStore>,
    settings: Res<'w, AppSettings>,
    layout: Res<'w, DisplayLayoutInfo>,
    stats: Res<'w, MatchStats>,
    director: Res<'w, WaveDirector>,
    state: Res<'w, State<MatchState>>,
    tutorial: Res<'w, TutorialState>,
    showcase: Res<'w, tuxfighter_sim::components::ShowcasePause>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_status(
    res: HudStatusRes,
    mut top_bar_q: Query<
        &mut Node,
        (
            With<HudTopBar>,
            Without<HudHpFill>,
            Without<OptionalFpsPill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut hp_fill_q: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<HudHpFill>,
            Without<HudTopBar>,
            Without<OptionalFpsPill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut fps_pill_q: Query<
        &mut Node,
        (
            With<OptionalFpsPill>,
            Without<HudTopBar>,
            Without<HudHpFill>,
            Without<TransientAdvisoryBox>,
        ),
    >,
    mut adv_box_q: Query<
        &mut Node,
        (
            With<TransientAdvisoryBox>,
            Without<HudTopBar>,
            Without<HudHpFill>,
            Without<OptionalFpsPill>,
        ),
    >,
    mut stage_num_q: Query<
        &mut Text,
        (
            With<StageNumberText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut stage_badge_q: Query<
        &mut Text,
        (
            With<StageBadgeText>,
            Without<StageNumberText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut commits_q: Query<
        &mut Text,
        (
            With<CommitsPillText>,
            Without<StageNumberText>,
            Without<StageBadgeText>,
            Without<OptionalFpsText>,
            Without<AdvisoryText>,
        ),
    >,
    mut fps_text_q: Query<
        &mut Text,
        (
            With<OptionalFpsText>,
            Without<StageNumberText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<AdvisoryText>,
        ),
    >,
    mut adv_text_q: Query<
        &mut Text,
        (
            With<AdvisoryText>,
            Without<StageNumberText>,
            Without<StageBadgeText>,
            Without<CommitsPillText>,
            Without<OptionalFpsText>,
        ),
    >,
) {
    if let Ok(mut top_node) = top_bar_q.single_mut() {
        top_node.top = Val::Px(10.0 + res.layout.safe_insets.top);
        top_node.left = Val::Px(10.0 + res.layout.safe_insets.left);
        top_node.right = Val::Px(10.0 + res.layout.safe_insets.right);
    }

    if let Ok(mut text) = stage_num_q.single_mut() {
        **text = format!("{:02}", res.stats.level_index);
    }

    if let Ok(mut text) = stage_badge_q.single_mut() {
        let lv = res.director.enemy_level;
        if res.director.boss_spawned {
            **text = if lv >= 2 {
                format!("BOSS · LV.{lv}")
            } else {
                "BOSS".to_string()
            };
        } else if lv >= 2 {
            **text = format!(
                "W{}/{} · LV.{lv}",
                res.director.current_wave, res.director.total_waves
            );
        } else {
            **text = format!(
                "W{}/{}",
                res.director.current_wave, res.director.total_waves
            );
        }
    }

    if let Ok((mut fill, mut bg)) = hp_fill_q.single_mut() {
        if res.director.boss_spawned {
            let pct = ((res.director.boss_hp / res.director.boss_max_hp.max(1.0)) * 100.0)
                .clamp(0.0, 100.0);
            fill.width = Val::Percent(pct);
            bg.0 = Color::srgb(0.98, 0.24, 0.34);
        } else {
            fill.width = Val::Percent((res.director.wave_progress() * 100.0).clamp(4.0, 100.0));
            bg.0 = Color::srgb(0.22, 0.86, 1.0);
        }
    }

    if let Ok(mut text) = commits_q.single_mut() {
        let mult = res.stats.flow_mult();
        if mult >= 2 {
            **text = format!("+{} x{mult}", res.stats.commits_earned);
        } else {
            **text = format!("+{}", res.stats.commits_earned);
        }
    }

    if let Ok(mut pill) = fps_pill_q.single_mut() {
        pill.display = if res.settings.show_fps {
            Display::Flex
        } else {
            Display::None
        };
    }
    if res.settings.show_fps
        && let Ok(mut text) = fps_text_q.single_mut()
    {
        let fps = res
            .diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        **text = format!("{fps:.0} FPS");
    }

    // Transient event alert: strictly during active combat (never over Title, Tutorial, Showcase, or Match End!).
    let allow_advisory = *res.state.get() == MatchState::Playing
        && !res.tutorial.active
        && !res.showcase.active
        && res.stats.advisory_timer > 0.0;
    if let Ok(mut box_node) = adv_box_q.single_mut() {
        box_node.top = Val::Px(74.0 + res.layout.safe_insets.top);
        if allow_advisory && let Some(ref msg) = res.stats.last_advisory {
            box_node.display = Display::Flex;
            if let Ok(mut text) = adv_text_q.single_mut() {
                **text = msg.clone();
            }
        } else {
            box_node.display = Display::None;
        }
    }
}

pub fn update_defender_badge(
    garrison: Res<DefenseGarrison>,
    mut def_pill_q: Query<&mut ImageNode, With<DefenderBadgePill>>,
    mut def_text_q: Query<&mut Text, With<DefenderBadgeText>>,
) {
    if let Ok(mut text) = def_text_q.single_mut() {
        **text = format!("{}", garrison.active_count);
    }
    if let Ok(mut img) = def_pill_q.single_mut() {
        img.color = if garrison.active_count <= 1 {
            Color::srgb(1.0, 0.56, 0.56)
        } else if garrison.hardened_timer > 0.0 {
            Color::srgb(1.0, 0.90, 0.54)
        } else {
            Color::WHITE
        };
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct HudTitleRes<'w> {
    state: Res<'w, State<MatchState>>,
    repo_open: Res<'w, RepositoryMenuOpen>,
    intro_open: Res<'w, IntroModalOpen>,
    wheel: Res<'w, DistroWheelModal>,
    showroom: Res<'w, ShowroomModal>,
    active_lang: Res<'w, ActiveLanguage>,
    profile: Res<'w, crate::save::SaveProfile>,
    stats: Res<'w, MatchStats>,
    garrison: Res<'w, DefenseGarrison>,
    powerups: Res<'w, ActivePowerUps>,
    ui_assets: Res<'w, UiAssets>,
}

/// Manages Title Screen overlay visibility, hides battle HUD while on Title or full 3D Showroom
/// (stays visible behind the compact showcase card!), and syncs the bottom-left weapon icon badge.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_weapon_and_title_ui(
    res: HudTitleRes,
    mut title_overlay_q: Query<
        &mut Node,
        (
            With<TitleOverlay>,
            Without<HudTopBar>,
            Without<super::HudBottomActions>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut title_stage_q: Query<&mut Text, (With<TitleStageText>, Without<WeaponBadgeText>)>,
    mut top_bar_q: Query<
        &mut Node,
        (
            With<HudTopBar>,
            Without<TitleOverlay>,
            Without<super::HudBottomActions>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut ult_node_q: Query<
        &mut Node,
        (
            With<super::HudBottomActions>,
            Without<TitleOverlay>,
            Without<HudTopBar>,
            Without<WeaponBadgePill>,
        ),
    >,
    mut weapon_pill_q: Query<
        (&mut Node, &mut ImageNode),
        (
            With<WeaponBadgePill>,
            Without<WeaponBadgeIcon>,
            Without<TitleOverlay>,
            Without<HudTopBar>,
            Without<super::HudBottomActions>,
        ),
    >,
    mut weapon_icon_q: Query<&mut ImageNode, (With<WeaponBadgeIcon>, Without<WeaponBadgePill>)>,
    mut weapon_text_q: Query<&mut Text, (With<WeaponBadgeText>, Without<TitleStageText>)>,
) {
    let is_title = *res.state.get() == MatchState::Title;
    let battle_display = if *res.state.get() != MatchState::Playing || res.showroom.open {
        Display::None
    } else {
        Display::Flex
    };

    if let Ok(mut title_node) = title_overlay_q.single_mut() {
        title_node.display = if is_title
            && !res.repo_open.0
            && !res.intro_open.0
            && !res.wheel.open
            && !res.showroom.open
        {
            Display::Flex
        } else {
            Display::None
        };
    }
    if is_title && let Ok(mut t) = title_stage_q.single_mut() {
        let stage_1 = res.stats.level_index.max(1);
        let liberated = res.profile.nodes_liberated();
        let is_de = res.active_lang.is_de();
        if liberated >= 15 {
            **t = if is_de {
                format!("SYSTEM FREI · Stage {stage_1:02}")
            } else {
                format!("SYSTEM FREE · Stage {stage_1:02}")
            };
        } else {
            let act = tuxfighter_sim::level::campaign_act_for_stage(stage_1);
            let act_word = if is_de { "AKT" } else { "ACT" };
            let trimmed = res.stats.stage_name.trim();
            let stage_label = if trimmed.starts_with("Stage ") || trimmed.starts_with("Endless") {
                trimmed.to_string()
            } else {
                format!("Stage {stage_1:02} · {trimmed}")
            };
            **t = format!("{act_word} {} · {stage_label}", act.roman);
        }
    }

    if let Ok(mut top) = top_bar_q.single_mut() {
        top.display = battle_display;
    }
    if let Ok(mut actions) = ult_node_q.single_mut() {
        actions.display = battle_display;
    }

    if let Ok((mut pill_node, mut pill_img)) = weapon_pill_q.single_mut() {
        pill_node.display = battle_display;
        pill_img.color = if res.powerups.has_debuff() {
            Color::srgb(1.0, 0.56, 0.56)
        } else {
            match res.garrison.weapon {
                WeaponKind::PingPistol => Color::srgb(0.90, 0.96, 1.0),
                WeaponKind::ShPeaShooter => Color::srgb(0.86, 1.0, 0.92),
                WeaponKind::GrepTriSpread => Color::srgb(1.0, 0.90, 0.72),
                WeaponKind::GccRailgun => Color::srgb(0.82, 0.94, 1.0),
                WeaponKind::SystemdMinigun => Color::srgb(1.0, 0.82, 0.74),
                WeaponKind::RmRfPlasma => Color::srgb(1.0, 0.80, 0.98),
            }
        };
    }

    if let Ok(mut img) = weapon_icon_q.single_mut() {
        img.image = res.ui_assets.weapon_portrait(res.garrison.weapon);
    }

    if let Ok(mut text) = weapon_text_q.single_mut() {
        **text = if res.powerups.has_debuff() {
            if res.active_lang.is_de() {
                "LANGSAM".to_string()
            } else {
                "SLOW".to_string()
            }
        } else {
            format!("T{}", res.garrison.weapon.tier())
        };
    }
}

pub fn update_ultimate_button(
    active_lang: Res<ActiveLanguage>,
    layout: Res<DisplayLayoutInfo>,
    stats: Res<MatchStats>,
    launcher_q: Query<&PlayerLauncher>,
    mut ult_btn_q: Query<&mut ImageNode, With<UltimateButton>>,
    mut ult_text_q: Query<&mut Text, With<UltimateButtonText>>,
) {
    let lang = active_lang.lang;
    let is_de = active_lang.is_de();
    let compact = layout.width < 520.0;
    let dmg = stats.teamup_damage_dealt.round() as u32;
    if let Ok(launcher) = launcher_q.single() {
        let pct = ((launcher.ultimate_charge / launcher.ultimate_max) * 100.0).clamp(0.0, 100.0);
        let ready = launcher.ultimate_charge >= launcher.ultimate_max;
        if let Ok(mut text) = ult_text_q.single_mut() {
            **text = if compact {
                if ready {
                    if is_de { "BEREIT!" } else { "READY!" }.to_string()
                } else {
                    format!("ULT {pct:.0}%")
                }
            } else if ready {
                if dmg > 0 {
                    format!("{} · {dmg} DMG", tr(lang, UiKey::TeamUpReady))
                } else {
                    tr(lang, UiKey::TeamUpReady).to_string()
                }
            } else if dmg > 0 {
                format!("{} {pct:.0}% · {dmg} DMG", tr(lang, UiKey::TeamUpCharging))
            } else {
                format!("{} {pct:.0}%", tr(lang, UiKey::TeamUpCharging))
            };
        }
        if let Ok(mut img) = ult_btn_q.single_mut() {
            img.color = if ready {
                Color::srgb(1.0, 0.96, 0.72)
            } else {
                Color::srgb(0.60, 0.66, 0.74)
            };
        }
    }
}

/// Updates the player-triggerable Active Energy Shield button readout and painted chrome tint.
pub fn update_shield_button(
    active_lang: Res<ActiveLanguage>,
    garrison: Res<DefenseGarrison>,
    mut btn_q: Query<&mut ImageNode, With<super::ShieldButton>>,
    mut text_q: Query<&mut Text, With<super::ShieldButtonText>>,
) {
    let label = tr(active_lang.lang, UiKey::ShieldBtn);
    if let Ok(mut text) = text_q.single_mut() {
        **text = if garrison.is_shield_active() {
            format!("{label} {:.1}s", garrison.shield_active_timer)
        } else if garrison.shield_cooldown > 0.0 {
            format!("{}s", garrison.shield_cooldown.ceil() as u32)
        } else {
            label.to_string()
        };
    }
    if let Ok(mut img) = btn_q.single_mut() {
        img.color = if garrison.is_shield_active() {
            Color::srgb(0.76, 1.0, 1.0)
        } else if garrison.can_activate_shield() {
            Color::WHITE
        } else {
            Color::srgb(0.56, 0.62, 0.70)
        };
    }
}

/// Updates the player-throwable Fork-Bomb button readout and painted chrome tint.
pub fn update_fork_bomb_button(
    active_lang: Res<ActiveLanguage>,
    garrison: Res<DefenseGarrison>,
    mut btn_q: Query<&mut ImageNode, With<super::ForkBombButton>>,
    mut text_q: Query<&mut Text, With<super::ForkBombButtonText>>,
) {
    let label = if active_lang.is_de() { "BOMBE" } else { "BOMB" };
    if let Ok(mut text) = text_q.single_mut() {
        **text = if garrison.fork_bomb_cooldown > 0.0 {
            format!("{}s", garrison.fork_bomb_cooldown.ceil() as u32)
        } else {
            label.to_string()
        };
    }
    if let Ok(mut img) = btn_q.single_mut() {
        img.color = if garrison.can_throw_fork_bomb() {
            Color::WHITE
        } else {
            Color::srgb(0.56, 0.60, 0.68)
        };
    }
}

/// Shows the dedicated Rescue button whenever an un-rescued civilian car is driving in a lane,
/// highlighting the passenger count and pulsing subtly so players know to sideline it.
pub fn update_rescue_button(
    time: Res<Time>,
    state: Res<State<MatchState>>,
    showroom: Res<ShowroomModal>,
    active_lang: Res<ActiveLanguage>,
    cars_q: Query<&tuxfighter_sim::components::CivilianCar>,
    mut btn_q: Query<(&mut Node, &mut ImageNode), With<super::RescueCarButton>>,
    mut text_q: Query<&mut Text, With<super::RescueCarButtonText>>,
) {
    let allow = *state.get() == MatchState::Playing && !showroom.open;
    let mut passengers_waiting: Option<u8> = None;
    if allow {
        for car in &cars_q {
            if !car.rescuing {
                passengers_waiting =
                    Some(passengers_waiting.map_or(car.passengers, |p| p.max(car.passengers)));
            }
        }
    }

    if let Ok((mut node, mut img)) = btn_q.single_mut() {
        if passengers_waiting.is_some() {
            node.display = Display::Flex;
            let pulse = 0.88 + (time.elapsed_secs() * 7.0).sin().abs() * 0.12;
            img.color = Color::srgb(0.35 * pulse, 1.0 * pulse, 0.68 * pulse);
        } else {
            node.display = Display::None;
        }
    }

    if let Some(count) = passengers_waiting
        && let Ok(mut text) = text_q.single_mut()
    {
        let label = tr(active_lang.lang, UiKey::RescueBtn);
        **text = format!("{label} ({count})");
    }
}

/// Shows crisp, friendly single-line interactive instructions during the Stage 0 playable Warm-Up!
pub fn update_tutorial_banner(
    state: Res<State<MatchState>>,
    tutorial: Res<TutorialState>,
    active_lang: Res<ActiveLanguage>,
    mut box_q: Query<&mut Node, With<TutorialBannerBox>>,
    mut text_q: Query<&mut Text, With<TutorialBannerText>>,
) {
    let show = *state.get() == MatchState::Playing && tutorial.active;
    if let Ok(mut node) = box_q.single_mut() {
        node.display = if show { Display::Flex } else { Display::None };
    }
    if !show {
        return;
    }
    let is_de = active_lang.is_de();
    if let Ok(mut t) = text_q.single_mut() {
        **t = match (tutorial.step, is_de) {
            (0, true) => "SCHRITT 1/4: Ziehe links/rechts (oder A/D), um Tux zu steuern!",
            (0, false) => "STEP 1/4: Drag left/right (or press A/D) to steer Tux!",
            (1, true) => "SCHRITT 2/4: Laufe durch das blaue +3 Gate für mehr Tux-Helfer!",
            (1, false) => "STEP 2/4: Pass through the blue +3 Gate to grow your squad!",
            (2, true) => "SCHRITT 3/4: Schieße/berühre die blaue Waffen-Kiste (3-Fach Laser)!",
            (2, false) => "STEP 3/4: Shoot or grab the blue 3-Way Laser Weapon Crate!",
            (3, true) => "SCHRITT 4/4: Zerstöre die orangene Wand — sie sprengt die Bots dahinter!",
            (3, false) => "STEP 4/4: Blast the orange Shield Wall to clear the bots behind it!",
            (_, true) => "BEREIT! Starte Stage 01...",
            (_, false) => "MISSION READY! Launching Stage 01...",
        }
        .to_string();
    }
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct SafeAreaHudQueries<'w, 's> {
    pub top_bar: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub advisory: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<TransientAdvisoryBox>,
            Without<HudTopBar>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub toast: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<AchievementToastBox>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub tutorial: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<TutorialBannerBox>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub weapon_pill: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<WeaponBadgePill>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub bottom_actions: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::HudBottomActions>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub rescue_btn: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::RescueCarButton>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub menu_label: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::HudMenuBtnLabel>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::StageMedallionBox>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub medallion: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::StageMedallionBox>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageHpBarTrack>,
        ),
    >,
    pub hp_track: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::StageHpBarTrack>,
            Without<HudTopBar>,
            Without<TransientAdvisoryBox>,
            Without<AchievementToastBox>,
            Without<TutorialBannerBox>,
            Without<WeaponBadgePill>,
            Without<super::HudBottomActions>,
            Without<super::RescueCarButton>,
            Without<super::HudMenuBtnLabel>,
            Without<super::StageMedallionBox>,
        ),
    >,
}

type WithoutHudA = (
    Without<HudTopBar>,
    Without<TransientAdvisoryBox>,
    Without<AchievementToastBox>,
    Without<TutorialBannerBox>,
    Without<WeaponBadgePill>,
    Without<super::HudBottomActions>,
);

type WithoutHudB = (
    Without<super::RescueCarButton>,
    Without<super::HudMenuBtnLabel>,
    Without<super::StageMedallionBox>,
    Without<super::StageHpBarTrack>,
);

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct SafeAreaOverlayQueries<'w, 's> {
    pub title: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<TitleOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub showroom: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::ShowroomOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub match_ov: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::MatchOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub repo: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::RepositoryDrawer>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub perk_draft: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::PerkDraftOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub showcase: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::ShowcaseOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::IntroOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub intro: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::IntroOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::DistroWheelOverlay>,
        ),
    >,
    pub distro: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<super::DistroWheelOverlay>,
            WithoutHudA,
            WithoutHudB,
            Without<TitleOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::MatchOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::PerkDraftOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::IntroOverlay>,
        ),
    >,
}

/// Applies live Android display-cutout / camera-notch / system-bar safe-area insets and
/// compact narrow-mobile sizing so zero HUD bars, buttons, or modals ever clip or collide.
pub fn apply_safe_area_insets(
    state: Res<State<MatchState>>,
    layout: Res<DisplayLayoutInfo>,
    mut hud: SafeAreaHudQueries,
    mut overlays: SafeAreaOverlayQueries,
) {
    let ins = layout.safe_insets;
    let narrow = layout.width < 560.0;
    let is_match_end = matches!(*state.get(), MatchState::Victory | MatchState::KernelPanic);

    if let Ok(mut n) = hud.top_bar.single_mut() {
        n.top = Val::Px(10.0 + ins.top);
        n.left = Val::Px((if narrow { 6.0 } else { 10.0 }) + ins.left);
        n.right = Val::Px((if narrow { 6.0 } else { 10.0 }) + ins.right);
    }
    if let Ok(mut n) = hud.menu_label.single_mut() {
        n.display = if narrow { Display::None } else { Display::Flex };
    }
    if let Ok(mut n) = hud.medallion.single_mut() {
        let sz = if narrow { 40.0 } else { 50.0 };
        n.min_width = Val::Px(sz);
        n.min_height = Val::Px(sz);
    }
    if let Ok(mut n) = hud.hp_track.single_mut() {
        n.width = Val::Px(if narrow { 56.0 } else { 82.0 });
    }
    if let Ok(mut n) = hud.advisory.single_mut() {
        n.top = Val::Px(74.0 + ins.top);
        n.left = Val::Px(16.0 + ins.left);
        n.right = Val::Px(16.0 + ins.right);
    }
    if let Ok(mut n) = hud.toast.single_mut() {
        n.top = Val::Px((if is_match_end { 8.0 } else { 78.0 }) + ins.top);
        n.left = Val::Px(16.0 + ins.left);
        n.right = Val::Px(16.0 + ins.right);
    }
    if let Ok(mut n) = hud.tutorial.single_mut() {
        n.top = Val::Px(74.0 + ins.top);
        n.left = Val::Px(16.0 + ins.left);
        n.right = Val::Px(16.0 + ins.right);
    }
    if let Ok(mut n) = hud.weapon_pill.single_mut() {
        let sz = if narrow { 54.0 } else { 62.0 };
        n.width = Val::Px(sz);
        n.height = Val::Px(sz);
        n.bottom = Val::Px(18.0 + ins.bottom);
        n.left = Val::Px((if narrow { 8.0 } else { 12.0 }) + ins.left);
    }
    if let Ok(mut n) = hud.bottom_actions.single_mut() {
        n.bottom = Val::Px(18.0 + ins.bottom);
        n.right = Val::Px((if narrow { 8.0 } else { 12.0 }) + ins.right);
        n.column_gap = Val::Px(if narrow { 4.0 } else { 6.0 });
    }
    if let Ok(mut n) = hud.rescue_btn.single_mut() {
        n.bottom = Val::Px((if narrow { 72.0 } else { 74.0 }) + ins.bottom);
        n.right = Val::Px((if narrow { 8.0 } else { 12.0 }) + ins.right);
    }

    let pad = |bx: f32, by: f32| {
        UiRect::new(
            Val::Px(bx + ins.left),
            Val::Px(bx + ins.right),
            Val::Px(by + ins.top),
            Val::Px(by + ins.bottom),
        )
    };
    if let Ok(mut n) = overlays.title.single_mut() {
        n.padding = pad(20.0, 20.0);
    }
    if let Ok(mut n) = overlays.showroom.single_mut() {
        n.padding = pad(12.0, 12.0);
    }
    if let Ok(mut n) = overlays.match_ov.single_mut() {
        n.padding = pad(18.0, 48.0);
    }
    if let Ok(mut n) = overlays.repo.single_mut() {
        n.padding = pad(10.0, 10.0);
    }
    if let Ok(mut n) = overlays.perk_draft.single_mut() {
        n.padding = pad(18.0, 18.0);
    }
    if let Ok(mut n) = overlays.showcase.single_mut() {
        n.padding = pad(14.0, 14.0);
    }
    if let Ok(mut n) = overlays.intro.single_mut() {
        n.padding = pad(20.0, 20.0);
    }
    if let Ok(mut n) = overlays.distro.single_mut() {
        n.padding = pad(18.0, 18.0);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct PredictiveBackQueries<'w, 's> {
    pub showroom: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::ShowroomOverlay>,
            Without<super::DistroWheelOverlay>,
            Without<super::IntroOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::MatchOverlay>,
        ),
    >,
    pub distro: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::DistroWheelOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::IntroOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::MatchOverlay>,
        ),
    >,
    pub intro: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::IntroOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::DistroWheelOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::MatchOverlay>,
        ),
    >,
    pub showcase: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::ShowcaseOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::DistroWheelOverlay>,
            Without<super::IntroOverlay>,
            Without<super::RepositoryDrawer>,
            Without<super::MatchOverlay>,
        ),
    >,
    pub repo: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::RepositoryDrawer>,
            Without<super::ShowroomOverlay>,
            Without<super::DistroWheelOverlay>,
            Without<super::IntroOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::MatchOverlay>,
        ),
    >,
    pub match_ov: Query<
        'w,
        's,
        &'static mut UiTransform,
        (
            With<super::MatchOverlay>,
            Without<super::ShowroomOverlay>,
            Without<super::DistroWheelOverlay>,
            Without<super::IntroOverlay>,
            Without<super::ShowcaseOverlay>,
            Without<super::RepositoryDrawer>,
        ),
    >,
}

/// Animates the topmost active modal with subtle scale + horizontal slide matching Android's
/// native Predictive Back gesture progress (`0.0..=1.0`).
#[allow(clippy::too_many_arguments)]
pub fn apply_predictive_back_visuals(
    state: Res<State<MatchState>>,
    showroom: Res<ShowroomModal>,
    wheel: Res<DistroWheelModal>,
    intro_open: Res<IntroModalOpen>,
    showcase: Res<tuxfighter_sim::components::ShowcasePause>,
    repo_open: Res<RepositoryMenuOpen>,
    mut tfs: PredictiveBackQueries,
) {
    let (progress, swipe_edge) = crate::settings::get_back_gesture_progress();
    let p = progress.clamp(0.0, 1.0);
    let dir = if swipe_edge == 1 { -1.0 } else { 1.0 };
    let active_tf = if p > 0.001 {
        UiTransform {
            translation: Val2::px(dir * p * 24.0, 0.0),
            scale: Vec2::splat(1.0 - p * 0.07),
            ..default()
        }
    } else {
        UiTransform::IDENTITY
    };

    let target = if showroom.open {
        0
    } else if wheel.open {
        1
    } else if intro_open.0 {
        2
    } else if showcase.active {
        3
    } else if repo_open.0 {
        4
    } else if matches!(*state.get(), MatchState::Victory | MatchState::KernelPanic) {
        5
    } else {
        255
    };

    if let Ok(mut tf) = tfs.showroom.single_mut() {
        *tf = if target == 0 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
    if let Ok(mut tf) = tfs.distro.single_mut() {
        *tf = if target == 1 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
    if let Ok(mut tf) = tfs.intro.single_mut() {
        *tf = if target == 2 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
    if let Ok(mut tf) = tfs.showcase.single_mut() {
        *tf = if target == 3 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
    if let Ok(mut tf) = tfs.repo.single_mut() {
        *tf = if target == 4 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
    if let Ok(mut tf) = tfs.match_ov.single_mut() {
        *tf = if target == 5 {
            active_tf
        } else {
            UiTransform::IDENTITY
        };
    }
}
