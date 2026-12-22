use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::FontSize;
use tuxfighter_sim::components::{
    EnemyBase, MatchState, MatchStats, PlayerInputState, PlayerLauncher,
};
use tuxfighter_sim::heroes::{HeroLoadout, TeamUpKind};
use tuxfighter_sim::powerups::ActivePowerUps;

use crate::settings::{AppSettings, DisplayLayoutInfo, FoldPosture};

#[derive(Resource, Default)]
pub struct RetryRequested(pub bool);

#[derive(Component)]
pub struct HudTopBar;

#[derive(Component)]
pub struct BaseHpText;

#[derive(Component)]
pub struct PerfText;

#[derive(Component)]
pub struct LoadoutText;

#[derive(Component)]
pub struct AdvisoryText;

#[derive(Component)]
pub struct UltimateButton;

#[derive(Component)]
pub struct UltimateButtonText;

#[derive(Component)]
pub struct MatchOverlay;

#[derive(Component)]
pub struct MatchOverlayTitle;

pub fn spawn_hud(mut commands: Commands) {
    // Top adaptive HUD bar (respects foldable cutouts/safe-area insets).
    commands
        .spawn((
            HudTopBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|top| {
            // Monolith HP & Stage status pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    BaseHpText,
                    Text::new("MONOLITH HP: 900 / 900"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.98, 1.0)),
                ));
            });

            // Hero & Team-Up Loadout pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.10, 0.16, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    LoadoutText,
                    Text::new("Cute Tux + Ferris | Rust in the Kernel"),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.45, 0.92, 1.0)),
                ));
            });

            // Live FPS & PresentMode pill.
            top.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.14, 0.84)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    PerfText,
                    Text::new("FPS: -- | VSync"),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.45, 1.0, 0.65)),
                ));
            });
        });

    // Center-top CVSS Advisory / Power-Up / Team-Up Banner.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(64.0),
            left: Val::Px(16.0),
            right: Val::Px(16.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|wrap| {
            wrap.spawn((
                AdvisoryText,
                Text::new(
                    "Drag or A/D + Space to Fire | [H]/[T] Heroes | [E] Team-Up | [F] FPS Mode",
                ),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.35)),
            ));
        });

    // Bottom-right Team-Up / sudo Champion tap button (hinge-safe corner placement).
    commands
        .spawn((
            UltimateButton,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(22.0),
                right: Val::Px(22.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.12, 0.20, 0.32, 0.90)),
        ))
        .observe(
            |_click: On<PointerClick>, mut input: ResMut<PlayerInputState>| {
                input.trigger_ultimate = true;
            },
        )
        .with_children(|btn| {
            btn.spawn((
                UltimateButtonText,
                Text::new("SUDO TEAM-UP: 0%"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Victory / Kernel Panic overlay (hidden while Playing).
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
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.78)),
        ))
        .with_children(|overlay| {
            overlay.spawn((
                MatchOverlayTitle,
                Text::new("MONOLITH OVERTHROWN!"),
                TextFont {
                    font_size: FontSize::Px(40.0),
                    ..default()
                },
                TextColor(Color::srgb(0.4, 1.0, 0.6)),
            ));
            overlay
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.14, 0.62, 0.96)),
                ))
                .observe(
                    |_click: On<PointerClick>, mut retry: ResMut<RetryRequested>| {
                        retry.0 = true;
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("PLAY AGAIN"),
                        TextFont {
                            font_size: FontSize::Px(20.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_status(
    diagnostics: Res<DiagnosticsStore>,
    settings: Res<AppSettings>,
    layout: Res<DisplayLayoutInfo>,
    loadout: Res<HeroLoadout>,
    stats: Res<MatchStats>,
    powerups: Res<ActivePowerUps>,
    base_q: Query<&EnemyBase>,
    mut top_bar_q: Query<&mut Node, With<HudTopBar>>,
    mut base_hp_q: Query<
        &mut Text,
        (
            With<BaseHpText>,
            Without<PerfText>,
            Without<LoadoutText>,
            Without<AdvisoryText>,
        ),
    >,
    mut perf_q: Query<
        &mut Text,
        (
            With<PerfText>,
            Without<BaseHpText>,
            Without<LoadoutText>,
            Without<AdvisoryText>,
        ),
    >,
    mut loadout_q: Query<
        &mut Text,
        (
            With<LoadoutText>,
            Without<BaseHpText>,
            Without<PerfText>,
            Without<AdvisoryText>,
        ),
    >,
    mut adv_q: Query<
        &mut Text,
        (
            With<AdvisoryText>,
            Without<BaseHpText>,
            Without<PerfText>,
            Without<LoadoutText>,
        ),
    >,
) {
    // Respect safe-area insets on notched & foldable displays.
    if let Ok(mut top_node) = top_bar_q.single_mut() {
        top_node.top = Val::Px(12.0 + layout.safe_insets.top);
        top_node.left = Val::Px(14.0 + layout.safe_insets.left);
        top_node.right = Val::Px(14.0 + layout.safe_insets.right);
    }

    if let Ok(base) = base_q.single()
        && let Ok(mut text) = base_hp_q.single_mut()
    {
        **text = format!(
            "{}  HP: {:.0} / {:.0}  |  Commits: {}",
            base.name, base.hp, base.max_hp, stats.commits_earned
        );
    }

    if let Ok(mut text) = loadout_q.single_mut() {
        let partner = loadout
            .partner
            .map(tuxfighter_sim::components::HeroId::display_name)
            .unwrap_or("Solo");
        let combo = TeamUpKind::for_pair(loadout.primary, loadout.partner)
            .map(TeamUpKind::display_name)
            .unwrap_or("Solo");
        **text = format!(
            "{} + {} ({})",
            loadout.primary.display_name(),
            partner,
            combo
        );
    }

    if let Ok(mut text) = perf_q.single_mut() {
        let fps = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        let posture_tag = match layout.posture {
            FoldPosture::Flat => "",
            FoldPosture::Tabletop => " | Tabletop",
            FoldPosture::Book => " | Book",
        };
        **text = format!(
            "{fps:.0} FPS | {}{posture_tag}",
            settings.frame_rate_mode.label()
        );
    }

    if let Ok(mut text) = adv_q.single_mut() {
        if stats.advisory_timer > 0.0
            && let Some(ref msg) = stats.last_advisory
        {
            **text = msg.clone();
        } else if powerups.overclock_secs > 0.0
            || powerups.twin_stream_secs > 0.0
            || powerups.enemy_freeze_secs > 0.0
        {
            **text = format!(
                "ACTIVE BUFFS: Overclock {:.1}s | Twin {:.1}s | Freeze {:.1}s",
                powerups.overclock_secs, powerups.twin_stream_secs, powerups.enemy_freeze_secs
            );
        } else {
            **text =
                "Drag or A/D + Space to Fire | [H]/[T] Heroes & Team-Ups | [E] Ultimate | [F] FPS"
                    .to_string();
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn update_hud_controls(
    stats: Res<MatchStats>,
    state: Res<State<MatchState>>,
    launcher_q: Query<&PlayerLauncher>,
    mut ult_btn_q: Query<&mut BackgroundColor, With<UltimateButton>>,
    mut ult_text_q: Query<&mut Text, (With<UltimateButtonText>, Without<MatchOverlayTitle>)>,
    mut overlay_q: Query<&mut Node, With<MatchOverlay>>,
    mut overlay_title_q: Query<&mut Text, (With<MatchOverlayTitle>, Without<UltimateButtonText>)>,
) {
    if let Ok(launcher) = launcher_q.single() {
        let pct = ((launcher.ultimate_charge / launcher.ultimate_max) * 100.0).clamp(0.0, 100.0);
        let ready = launcher.ultimate_charge >= launcher.ultimate_max;
        if let Ok(mut text) = ult_text_q.single_mut() {
            **text = if ready {
                "LAUNCH TEAM-UP! [E]".to_string()
            } else {
                format!("TEAM-UP: {pct:.0}%")
            };
        }
        if let Ok(mut bg) = ult_btn_q.single_mut() {
            bg.0 = if ready {
                Color::srgb(0.98, 0.62, 0.10)
            } else {
                Color::srgba(0.12, 0.20, 0.32, 0.88)
            };
        }
    }

    if let Ok(mut overlay_node) = overlay_q.single_mut() {
        match *state.get() {
            MatchState::Victory => {
                overlay_node.display = Display::Flex;
                if let Ok(mut title) = overlay_title_q.single_mut() {
                    **title = format!(
                        "MONOLITH OVERTHROWN!  (+{} Commits, {} CVEs Patched)",
                        stats.commits_earned, stats.cves_neutralized
                    );
                }
            }
            MatchState::KernelPanic => {
                overlay_node.display = Display::Flex;
                if let Ok(mut title) = overlay_title_q.single_mut() {
                    **title = "KERNEL PANIC! — Defense Breached".to_string();
                }
            }
            MatchState::Paused => {
                overlay_node.display = Display::Flex;
                if let Ok(mut title) = overlay_title_q.single_mut() {
                    **title = "PAUSED [ESC / P]".to_string();
                }
            }
            MatchState::Playing => {
                overlay_node.display = Display::None;
            }
        }
    }
}
