use std::sync::OnceLock;

use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::prelude::*;
use bevy::window::WindowFocused;
use tuxfighter_sim::components::{
    DefenseGarrison, MatchState, ShowcasePause, SimFeedback, WaveDirector, WeaponKind,
};

use crate::achievements::AchievementToastQueue;
use crate::settings::AppSettings;
use crate::ui::DistroWheelModal;

/// Tactile haptic impulse strength for Android devices (safe no-op on Desktop/Web).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapticKind {
    LightTick,
    MediumThump,
    HeavyImpact,
}

pub trait PlatformHapticSink: Send + Sync + 'static {
    fn vibrate(&self, duration_ms: u32, amplitude: u8);
}

static HAPTIC_SINK: OnceLock<Box<dyn PlatformHapticSink>> = OnceLock::new();

pub fn register_platform_haptic_sink(sink: impl PlatformHapticSink) {
    let _ = HAPTIC_SINK.set(Box::new(sink));
}

pub fn trigger_haptic(kind: HapticKind, enabled: bool) {
    if !enabled {
        return;
    }
    if let Some(sink) = HAPTIC_SINK.get() {
        let (ms, amp) = match kind {
            HapticKind::LightTick => (14, 70),
            HapticKind::MediumThump => (28, 155),
            HapticKind::HeavyImpact => (52, 235),
        };
        sink.vibrate(ms, amp);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicMood {
    Title,
    Battle,
    Boss,
}

#[derive(Component)]
pub struct AdaptiveMusicTrack {
    pub mood: MusicMood,
}

/// Procedural FOSS WAV sound effects & adaptive multi-mood soundtrack synthesized in pure Rust
/// at startup — works identically on Linux, Windows, WebGPU (Web Audio), and Android (Oboe).
#[derive(Resource)]
pub struct ProceduralSfx {
    pub fire_ping: Handle<AudioSource>,
    pub fire_sh: Handle<AudioSource>,
    pub fire_grep: Handle<AudioSource>,
    pub fire_gcc: Handle<AudioSource>,
    pub fire_systemd: Handle<AudioSource>,
    pub fire_rmrf: Handle<AudioSource>,
    pub gate_good: Handle<AudioSource>,
    pub gate_bad: Handle<AudioSource>,
    pub tux_chirp: Handle<AudioSource>,
    pub wheel_tick: Handle<AudioSource>,
    pub wall_shatter: Handle<AudioSource>,
    pub powerup_chime: Handle<AudioSource>,
    pub teamup_boom: Handle<AudioSource>,
    pub cve_alarm: Handle<AudioSource>,
    pub victory_fanfare: Handle<AudioSource>,
    pub kernel_panic: Handle<AudioSource>,
    pub music_title: Handle<AudioSource>,
    pub music_battle: Handle<AudioSource>,
    pub music_boss: Handle<AudioSource>,
    pub fire_throttle: f32,
    pub gate_throttle: f32,
    pub enemy_fire_throttle: f32,
    pub defeat_throttle: f32,
    pub pitch_seq: u32,
    pub last_wheel_slice: i32,
    pub window_focused: bool,
}

pub fn setup_procedural_audio(
    mut commands: Commands,
    mut audio_assets: ResMut<Assets<AudioSource>>,
) {
    let sfx = ProceduralSfx {
        fire_ping: audio_assets.add(make_wav_source(&synth_tone(
            880.0, 1280.0, 0.048, 0.14, false,
        ))),
        fire_sh: audio_assets.add(make_wav_source(&synth_tone(
            480.0, 740.0, 0.055, 0.16, false,
        ))),
        fire_grep: audio_assets.add(make_wav_source(&synth_chime(&[520.0, 780.0], 0.032, 0.16))),
        fire_gcc: audio_assets.add(make_wav_source(&synth_tone(
            980.0, 210.0, 0.095, 0.24, true,
        ))),
        fire_systemd: audio_assets.add(make_wav_source(&synth_tone(
            360.0, 540.0, 0.040, 0.15, true,
        ))),
        fire_rmrf: audio_assets.add(make_wav_source(&synth_explosion(0.16, 0.28))),
        gate_good: audio_assets.add(make_wav_source(&synth_chime(
            &[523.25, 659.25, 783.99],
            0.055,
            0.22,
        ))),
        gate_bad: audio_assets.add(make_wav_source(&synth_tone(240.0, 110.0, 0.14, 0.25, true))),
        tux_chirp: audio_assets.add(make_wav_source(&synth_tux_chirp())),
        wheel_tick: audio_assets.add(make_wav_source(&synth_tone(
            1350.0, 820.0, 0.022, 0.18, true,
        ))),
        wall_shatter: audio_assets.add(make_wav_source(&synth_explosion(0.26, 0.34))),
        powerup_chime: audio_assets.add(make_wav_source(&synth_chime(
            &[587.33, 739.99, 880.0, 1174.66],
            0.06,
            0.26,
        ))),
        teamup_boom: audio_assets.add(make_wav_source(&synth_chime(
            &[261.63, 392.0, 523.25, 783.99],
            0.09,
            0.32,
        ))),
        cve_alarm: audio_assets.add(make_wav_source(&synth_chime(
            &[620.0, 440.0, 620.0],
            0.07,
            0.24,
        ))),
        victory_fanfare: audio_assets.add(make_wav_source(&synth_chime(
            &[523.25, 659.25, 783.99, 1046.5],
            0.11,
            0.30,
        ))),
        kernel_panic: audio_assets.add(make_wav_source(&synth_chime(
            &[320.0, 240.0, 180.0, 110.0],
            0.12,
            0.30,
        ))),
        music_title: audio_assets.add(make_wav_source(&synth_music_loop(MusicMood::Title))),
        music_battle: audio_assets.add(make_wav_source(&synth_music_loop(MusicMood::Battle))),
        music_boss: audio_assets.add(make_wav_source(&synth_music_loop(MusicMood::Boss))),
        fire_throttle: 0.0,
        gate_throttle: 0.0,
        enemy_fire_throttle: 0.0,
        defeat_throttle: 0.0,
        pitch_seq: 0,
        last_wheel_slice: 0,
        window_focused: true,
    };
    commands.insert_resource(sfx);
}

pub fn track_audio_focus(
    mut focus_events: MessageReader<WindowFocused>,
    mut sfx: ResMut<ProceduralSfx>,
) {
    for ev in focus_events.read() {
        sfx.window_focused = ev.focused;
    }
}

/// Manages the looping adaptive soundtrack (Title -> Battle -> Boss) with smooth audio ducking
/// during Showcase popups & pauses, plus tactile Distro Wheel peg clicks!
#[allow(clippy::too_many_arguments)]
pub fn update_adaptive_music_and_wheel_audio(
    mut commands: Commands,
    state: Res<State<MatchState>>,
    director: Res<WaveDirector>,
    showcase: Res<ShowcasePause>,
    powerups: Res<tuxfighter_sim::powerups::ActivePowerUps>,
    settings: Res<AppSettings>,
    wheel: Res<DistroWheelModal>,
    mut sfx: ResMut<ProceduralSfx>,
    mut music_q: Query<(Entity, &AdaptiveMusicTrack, Option<&mut AudioSink>)>,
) {
    let can_play = sfx.window_focused && settings.master_volume > 0.01;

    // 1. Tactile Distro Wheel peg tick every 60-degree slice crossing while spinning!
    let slice_idx = (wheel.angle / (std::f32::consts::TAU / 6.0)).floor() as i32;
    if wheel.spinning && slice_idx != sfx.last_wheel_slice {
        sfx.last_wheel_slice = slice_idx;
        if can_play {
            let vol = settings.master_volume.clamp(0.0, 1.0) * 0.65;
            spawn_sfx_pitched(&mut commands, sfx.wheel_tick.clone(), vol, 1.0);
        }
        trigger_haptic(HapticKind::LightTick, settings.haptics_enabled);
    } else if !wheel.spinning {
        sfx.last_wheel_slice = slice_idx;
    }

    // 2. Adaptive looping background music mood selection + smooth ducking + Overdrive tempo boost!
    let should_play_music = can_play
        && settings.music_enabled
        && !matches!(*state.get(), MatchState::Victory | MatchState::KernelPanic);

    if !should_play_music {
        for (ent, _, _) in &music_q {
            commands.entity(ent).despawn();
        }
        return;
    }

    let desired_mood = match *state.get() {
        MatchState::Title => MusicMood::Title,
        _ if director.active && director.boss_spawned && !director.boss_defeated => MusicMood::Boss,
        _ => MusicMood::Battle,
    };

    let duck_mult = if showcase.active || *state.get() == MatchState::Paused {
        0.38
    } else {
        1.0
    };
    let target_vol = settings.master_volume.clamp(0.0, 1.0) * 0.26 * duck_mult;
    let target_speed = if powerups.is_overdrive() { 1.16 } else { 1.0 };

    let mut matched = false;
    for (ent, track, sink) in &mut music_q {
        if track.mood == desired_mood && !matched {
            matched = true;
            if let Some(mut sink) = sink {
                sink.set_volume(Volume::Linear(target_vol));
                sink.set_speed(target_speed);
            }
        } else {
            commands.entity(ent).despawn();
        }
    }

    if !matched {
        let handle = match desired_mood {
            MusicMood::Title => sfx.music_title.clone(),
            MusicMood::Battle => sfx.music_battle.clone(),
            MusicMood::Boss => sfx.music_boss.clone(),
        };
        commands.spawn((
            AdaptiveMusicTrack { mood: desired_mood },
            AudioPlayer::new(handle),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(target_vol)),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn play_sim_feedback_audio(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<AppSettings>,
    garrison: Res<DefenseGarrison>,
    mut sfx: ResMut<ProceduralSfx>,
    mut toasts: ResMut<AchievementToastQueue>,
    active_sfx_q: Query<(), (With<AudioPlayer>, Without<AdaptiveMusicTrack>)>,
    mut feedback: MessageReader<SimFeedback>,
) {
    let dt = time.delta_secs();
    sfx.fire_throttle = (sfx.fire_throttle - dt).max(0.0);
    sfx.gate_throttle = (sfx.gate_throttle - dt).max(0.0);
    sfx.enemy_fire_throttle = (sfx.enemy_fire_throttle - dt).max(0.0);
    sfx.defeat_throttle = (sfx.defeat_throttle - dt).max(0.0);

    if !sfx.window_focused || settings.master_volume <= 0.01 {
        toasts.chime_requested = false;
        feedback.clear();
        return;
    }

    let vol = settings.master_volume.clamp(0.0, 1.0);
    let haptics = settings.haptics_enabled;
    const IS_WASM: bool = cfg!(target_arch = "wasm32");
    const MAX_CONCURRENT_SFX: usize = if IS_WASM { 6 } else { 18 };
    let mut active_sfx = active_sfx_q.iter().len();

    if toasts.chime_requested {
        toasts.chime_requested = false;
        spawn_sfx_pitched(&mut commands, sfx.powerup_chime.clone(), vol * 0.9, 1.0);
        active_sfx += 1;
        trigger_haptic(HapticKind::MediumThump, haptics);
    }

    for ev in feedback.read() {
        sfx.pitch_seq = sfx.pitch_seq.wrapping_add(1);
        let jitter = 0.93 + ((sfx.pitch_seq % 9) as f32) * 0.0175;
        match ev {
            SimFeedback::UnitFired { .. } => {
                if sfx.fire_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    sfx.fire_throttle = if IS_WASM {
                        0.13
                    } else {
                        match garrison.weapon {
                            WeaponKind::SystemdMinigun => 0.06,
                            WeaponKind::RmRfPlasma => 0.14,
                            _ => 0.09,
                        }
                    };
                    let handle = match garrison.weapon {
                        WeaponKind::PingPistol => sfx.fire_ping.clone(),
                        WeaponKind::ShPeaShooter => sfx.fire_sh.clone(),
                        WeaponKind::GrepTriSpread => sfx.fire_grep.clone(),
                        WeaponKind::GccRailgun => sfx.fire_gcc.clone(),
                        WeaponKind::SystemdMinigun => sfx.fire_systemd.clone(),
                        WeaponKind::RmRfPlasma => sfx.fire_rmrf.clone(),
                    };
                    spawn_sfx_pitched(&mut commands, handle, vol * 0.44, jitter);
                    active_sfx += 1;
                }
            }
            SimFeedback::EnemyFired { kind, .. } => {
                if sfx.enemy_fire_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    sfx.enemy_fire_throttle = if IS_WASM { 0.20 } else { 0.14 };
                    let (handle, pitch, gain) = match kind {
                        tuxfighter_sim::components::EnemyAttackKind::DroneLaser => {
                            (sfx.fire_grep.clone(), 0.62 * jitter, 0.24)
                        }
                        tuxfighter_sim::components::EnemyAttackKind::GlitchSpear => {
                            (sfx.fire_ping.clone(), 0.58 * jitter, 0.26)
                        }
                        tuxfighter_sim::components::EnemyAttackKind::BossPlasma => {
                            (sfx.fire_rmrf.clone(), 0.56 * jitter, 0.34)
                        }
                        tuxfighter_sim::components::EnemyAttackKind::ShieldBreaker => {
                            (sfx.fire_gcc.clone(), 0.68 * jitter, 0.34)
                        }
                    };
                    spawn_sfx_pitched(&mut commands, handle, vol * gain, pitch);
                    active_sfx += 1;
                }
            }
            SimFeedback::GateTriggered { positive, .. } => {
                if sfx.gate_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    sfx.gate_throttle = if IS_WASM { 0.10 } else { 0.07 };
                    if *positive {
                        spawn_sfx_pitched(&mut commands, sfx.gate_good.clone(), vol * 0.65, jitter);
                        active_sfx += 1;
                        if active_sfx < MAX_CONCURRENT_SFX {
                            spawn_sfx_pitched(
                                &mut commands,
                                sfx.tux_chirp.clone(),
                                vol * 0.42,
                                jitter,
                            );
                            active_sfx += 1;
                        }
                        trigger_haptic(HapticKind::LightTick, haptics);
                    } else {
                        spawn_sfx_pitched(&mut commands, sfx.gate_bad.clone(), vol * 0.65, 1.0);
                        active_sfx += 1;
                        trigger_haptic(HapticKind::MediumThump, haptics);
                    }
                }
            }
            SimFeedback::DefenderDeployed { .. } => {
                if active_sfx < MAX_CONCURRENT_SFX {
                    spawn_sfx_pitched(&mut commands, sfx.tux_chirp.clone(), vol * 0.65, jitter);
                    active_sfx += 1;
                }
                trigger_haptic(HapticKind::LightTick, haptics);
            }
            SimFeedback::PowerUpActivated { .. }
            | SimFeedback::WeaponEquipped { .. }
            | SimFeedback::RelayCaptured { .. }
            | SimFeedback::CveNeutralized { .. }
            | SimFeedback::ShieldActivated { .. }
            | SimFeedback::CivilianCarRescued { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.powerup_chime.clone(), vol * 0.85, 1.0);
                active_sfx += 1;
                trigger_haptic(HapticKind::MediumThump, haptics);
            }
            SimFeedback::RelayTurretFired { .. } => {
                if sfx.fire_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    sfx.fire_throttle = if IS_WASM { 0.13 } else { 0.09 };
                    spawn_sfx_pitched(
                        &mut commands,
                        sfx.fire_ping.clone(),
                        vol * 0.26,
                        1.45 * jitter,
                    );
                    active_sfx += 1;
                }
            }
            SimFeedback::RelaySupplyDrop { .. } => {
                if active_sfx < MAX_CONCURRENT_SFX {
                    spawn_sfx_pitched(&mut commands, sfx.gate_good.clone(), vol * 0.72, 1.22);
                    active_sfx += 1;
                }
                trigger_haptic(HapticKind::LightTick, haptics);
            }
            SimFeedback::PowerDownHit { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.gate_bad.clone(), vol * 0.90, 0.92);
                active_sfx += 1;
                trigger_haptic(HapticKind::MediumThump, haptics);
            }
            SimFeedback::BossSpawned { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.cve_alarm.clone(), vol, 0.92);
                active_sfx += 1;
                trigger_haptic(HapticKind::HeavyImpact, haptics);
            }
            SimFeedback::DefenderClash { defender_fell, .. } => {
                if active_sfx < MAX_CONCURRENT_SFX {
                    let handle = if *defender_fell {
                        sfx.cve_alarm.clone()
                    } else {
                        sfx.gate_bad.clone()
                    };
                    spawn_sfx_pitched(&mut commands, handle, vol * 0.78, jitter);
                    active_sfx += 1;
                }
                trigger_haptic(HapticKind::MediumThump, haptics);
            }
            SimFeedback::ObstacleDestroyed { .. } | SimFeedback::BarrelExploded { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.wall_shatter.clone(), vol * 0.95, jitter);
                active_sfx += 1;
                trigger_haptic(HapticKind::HeavyImpact, haptics);
            }
            SimFeedback::ForkBombDetonated { secondary, .. } => {
                if *secondary {
                    if active_sfx < MAX_CONCURRENT_SFX {
                        spawn_sfx_pitched(
                            &mut commands,
                            sfx.wall_shatter.clone(),
                            vol * 0.62,
                            1.22 * jitter,
                        );
                        active_sfx += 1;
                    }
                } else {
                    spawn_sfx_pitched(&mut commands, sfx.wall_shatter.clone(), vol * 0.95, jitter);
                    active_sfx += 1;
                    trigger_haptic(HapticKind::HeavyImpact, haptics);
                }
            }
            SimFeedback::BoltOverclocked { .. } => {
                if sfx.gate_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    sfx.gate_throttle = if IS_WASM { 0.12 } else { 0.06 };
                    spawn_sfx_pitched(
                        &mut commands,
                        sfx.fire_ping.clone(),
                        vol * 0.24,
                        1.38 * jitter,
                    );
                    active_sfx += 1;
                }
            }
            SimFeedback::LootBugCaught { .. }
            | SimFeedback::OverdriveTriggered
            | SimFeedback::BossShieldBroken { .. }
            | SimFeedback::PerkPicked { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.powerup_chime.clone(), vol * 0.95, 1.12);
                spawn_sfx_pitched(&mut commands, sfx.tux_chirp.clone(), vol * 0.65, 1.18);
                active_sfx += 2;
                trigger_haptic(HapticKind::HeavyImpact, haptics);
            }
            SimFeedback::GateUpgraded { .. } => {
                if active_sfx < MAX_CONCURRENT_SFX {
                    let pitch = 1.05 + ((sfx.pitch_seq % 5) as f32) * 0.08;
                    spawn_sfx_pitched(&mut commands, sfx.gate_good.clone(), vol * 0.72, pitch);
                    active_sfx += 1;
                }
                trigger_haptic(HapticKind::LightTick, haptics);
            }
            SimFeedback::TeamUpUnleashed { .. } | SimFeedback::BossDefeatedSlowMo { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.teamup_boom.clone(), vol, 1.0);
                spawn_sfx_pitched(&mut commands, sfx.tux_chirp.clone(), vol * 0.55, 1.12);
                active_sfx += 2;
                trigger_haptic(HapticKind::HeavyImpact, haptics);
            }
            SimFeedback::CveAdvisory { .. } => {
                spawn_sfx_pitched(&mut commands, sfx.cve_alarm.clone(), vol * 0.75, 1.0);
                active_sfx += 1;
            }
            SimFeedback::UnitDefeated {
                team, kind, weapon, ..
            } => {
                if sfx.defeat_throttle <= 0.0 && active_sfx < MAX_CONCURRENT_SFX {
                    use tuxfighter_sim::components::{Team, UnitKind};
                    sfx.defeat_throttle = if IS_WASM { 0.11 } else { 0.065 };
                    if *team == Team::Friendly {
                        spawn_sfx_pitched(
                            &mut commands,
                            sfx.tux_chirp.clone(),
                            vol * 0.26,
                            0.68 * jitter,
                        );
                        active_sfx += 1;
                    } else {
                        let (handle, pitch, gain) = match kind {
                            UnitKind::Boss(_) => (sfx.wall_shatter.clone(), 0.72, 0.72),
                            UnitKind::TelemetryDrone
                            | UnitKind::DrmLock
                            | UnitKind::BloatwareCube
                            | UnitKind::CompiledTank
                            | UnitKind::CryptoMinerRig
                            | UnitKind::RansomwareWarden
                            | UnitKind::BotnetHiveNode
                            | UnitKind::BufferOverflowRam => {
                                let p = if matches!(weapon, Some(WeaponKind::GccRailgun)) {
                                    1.42
                                } else {
                                    1.12
                                };
                                (sfx.wall_shatter.clone(), p * jitter, 0.30)
                            }
                            UnitKind::KernelOgre
                            | UnitKind::DirtyWrapRoot
                            | UnitKind::DirtyWrapUnpriv
                            | UnitKind::ForkBombImp
                            | UnitKind::DnsPoisonSpore => {
                                let h = if matches!(weapon, Some(WeaponKind::RmRfPlasma)) {
                                    sfx.fire_rmrf.clone()
                                } else {
                                    sfx.gate_bad.clone()
                                };
                                (h, 0.84 * jitter, 0.30)
                            }
                            _ => (sfx.fire_ping.clone(), 1.24 * jitter, 0.26),
                        };
                        spawn_sfx_pitched(&mut commands, handle, vol * gain, pitch);
                        active_sfx += 1;
                    }
                }
            }
            SimFeedback::BaseDamaged { .. } | SimFeedback::ProjectileHit { .. } => {}
        }
    }
}

pub fn play_match_end_audio(
    mut commands: Commands,
    settings: Res<AppSettings>,
    sfx: Res<ProceduralSfx>,
    state: Res<State<MatchState>>,
) {
    if !sfx.window_focused || settings.master_volume <= 0.01 {
        return;
    }
    let vol = settings.master_volume.clamp(0.0, 1.0);
    match *state.get() {
        MatchState::Victory => {
            spawn_sfx_pitched(&mut commands, sfx.victory_fanfare.clone(), vol, 1.0);
            trigger_haptic(HapticKind::HeavyImpact, settings.haptics_enabled);
        }
        MatchState::KernelPanic => {
            spawn_sfx_pitched(&mut commands, sfx.kernel_panic.clone(), vol, 1.0);
            trigger_haptic(HapticKind::HeavyImpact, settings.haptics_enabled);
        }
        _ => {}
    }
}

fn spawn_sfx_pitched(
    commands: &mut Commands,
    source: Handle<AudioSource>,
    volume: f32,
    speed: f32,
) {
    commands.spawn((
        AudioPlayer::new(source),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(volume))
            .with_speed(speed),
    ));
}

fn synth_tone(f0: f32, f1: f32, duration_secs: f32, amp: f32, square: bool) -> Vec<i16> {
    let sample_rate = 22_050_usize;
    let total = ((duration_secs * sample_rate as f32) as usize).max(1);
    let mut out = Vec::with_capacity(total);
    let mut phase = 0.0_f32;
    for i in 0..total {
        let t = i as f32 / total as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / sample_rate as f32;
        let env = (1.0 - t).powf(1.4) * (t * 24.0).min(1.0);
        let raw = if square {
            phase.sin().signum() * 0.5 + phase.sin() * 0.5
        } else {
            phase.sin()
        };
        let sample = (raw * amp * env * i16::MAX as f32).clamp(-32767.0, 32767.0) as i16;
        out.push(sample);
    }
    out
}

/// Cheerful rising double-chirp penguin vocalization for Cute Tux celebrations!
fn synth_tux_chirp() -> Vec<i16> {
    let mut out = synth_tone(920.0, 1480.0, 0.055, 0.22, false);
    out.extend(std::iter::repeat_n(0_i16, 550));
    out.extend(synth_tone(1160.0, 1780.0, 0.070, 0.24, false));
    out
}

/// Layered punchy explosion (sub-bass thump + deterministic filtered noise crunch) for wall shatters
/// and `rm -rf` Plasma impacts.
fn synth_explosion(duration_secs: f32, amp: f32) -> Vec<i16> {
    let sample_rate = 22_050_usize;
    let total = ((duration_secs * sample_rate as f32) as usize).max(1);
    let mut out = Vec::with_capacity(total);
    let mut phase = 0.0_f32;
    let mut lcg: u32 = 0x1357_9BDF;
    let mut lp = 0.0_f32;
    for i in 0..total {
        let t = i as f32 / total as f32;
        let sub_freq = 125.0 * (1.0 - t * 0.72);
        phase += std::f32::consts::TAU * sub_freq / sample_rate as f32;
        lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let white = ((lcg >> 16) as f32 / 32768.0) - 1.0;
        lp = lp * 0.76 + white * 0.24;
        let env = (1.0 - t).powf(1.6) * (t * 40.0).min(1.0);
        let raw = phase.sin() * 0.62 + lp * 0.65;
        let sample = (raw * amp * env * i16::MAX as f32).clamp(-32767.0, 32767.0) as i16;
        out.push(sample);
    }
    out
}

fn synth_chime(notes: &[f32], note_secs: f32, amp: f32) -> Vec<i16> {
    let mut all = Vec::new();
    for &freq in notes {
        all.extend(synth_tone(freq, freq * 1.02, note_secs, amp, false));
    }
    all
}

/// Synthesizes a seamlessly loopable 32-step (16-beat, ~6.4s) musical soundtrack loop tailored to
/// the current game mood (`Title` cozy major melody, `Battle` bouncy electro-groove, `Boss` intense).
fn synth_music_loop(mood: MusicMood) -> Vec<i16> {
    let sample_rate = 22_050_usize;
    let steps = 32_usize;
    let step_secs = match mood {
        MusicMood::Title => 0.22,
        MusicMood::Battle => 0.18,
        MusicMood::Boss => 0.155,
    };
    let step_samples = (step_secs * sample_rate as f32) as usize;
    let total = steps * step_samples;
    let mut out = vec![0_i16; total];

    let (bass_seq, lead_seq): ([f32; 8], [f32; 16]) = match mood {
        MusicMood::Title => (
            [
                130.81, 130.81, 174.61, 174.61, 196.00, 196.00, 164.81, 196.00,
            ],
            [
                523.25, 659.25, 783.99, 659.25, 698.46, 880.00, 783.99, 659.25, 587.33, 783.99,
                987.77, 783.99, 659.25, 783.99, 1046.5, 783.99,
            ],
        ),
        MusicMood::Battle => (
            [
                110.00, 110.00, 130.81, 146.83, 164.81, 164.81, 146.83, 130.81,
            ],
            [
                440.00, 523.25, 659.25, 523.25, 587.33, 659.25, 783.99, 659.25, 523.25, 659.25,
                880.00, 783.99, 659.25, 587.33, 523.25, 493.88,
            ],
        ),
        MusicMood::Boss => (
            [82.41, 82.41, 98.00, 82.41, 110.00, 98.00, 92.50, 73.42],
            [
                329.63, 392.00, 493.88, 392.00, 466.16, 440.00, 392.00, 329.63, 329.63, 493.88,
                587.33, 493.88, 466.16, 392.00, 369.99, 329.63,
            ],
        ),
    };

    let mut lcg: u32 = 0x5A3C_91E7;
    for step in 0..steps {
        let bass_f = bass_seq[(step / 4) % 8];
        let lead_f = lead_seq[step % 16];
        let is_kick = step % 4 == 0 || (mood == MusicMood::Boss && step % 4 == 2);
        let is_hat = mood != MusicMood::Title && step % 2 == 1;
        let mut bp = 0.0_f32;
        let mut lp = 0.0_f32;
        let mut kp = 0.0_f32;

        for j in 0..step_samples {
            let t = j as f32 / step_samples as f32;
            bp += std::f32::consts::TAU * bass_f / sample_rate as f32;
            lp += std::f32::consts::TAU * lead_f / sample_rate as f32;

            // Warm triangle-sine bass.
            let bass_env = (1.0 - t * 0.55).max(0.25) * (t * 25.0).min(1.0);
            let bass = (bp.sin() * 0.72 + (bp * 2.0).sin() * 0.22) * bass_env * 0.22;

            // Plucky melodic lead.
            let lead_env = (1.0 - t).powf(1.5) * (t * 35.0).min(1.0);
            let lead_wave = if mood == MusicMood::Boss {
                lp.sin() * 0.6 + lp.sin().signum() * 0.25
            } else {
                lp.sin() * 0.78 + (lp * 2.0).sin() * 0.16
            };
            let lead = lead_wave * lead_env * 0.15;

            // Soft arcade kick + crisp hi-hat.
            let kick = if is_kick && t < 0.45 {
                let kt = t / 0.45;
                kp += std::f32::consts::TAU * (115.0 * (1.0 - kt * 0.70)) / sample_rate as f32;
                kp.sin() * (1.0 - kt).powf(2.0) * 0.24
            } else {
                0.0
            };
            let hat = if is_hat && t < 0.18 {
                lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let n = ((lcg >> 16) as f32 / 32768.0) - 1.0;
                n * (1.0 - t / 0.18).powf(2.0) * 0.06
            } else {
                0.0
            };

            let mix = (bass + lead + kick + hat).clamp(-0.92, 0.92);
            out[step * step_samples + j] = (mix * i16::MAX as f32) as i16;
        }
    }
    out
}

fn make_wav_source(samples: &[i16]) -> AudioSource {
    let sample_rate: u32 = 22_050;
    let data_bytes = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    buf.extend_from_slice(&1u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // Byte rate
    buf.extend_from_slice(&2u16.to_le_bytes()); // Block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: buf.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::Decodable;

    #[test]
    fn procedural_wav_sources_decode_cleanly_without_panic() {
        let tone = make_wav_source(&synth_tone(420.0, 620.0, 0.055, 0.16, false));
        let mut decoder = tone.decoder();
        assert!(decoder.next().is_some(), "tone WAV must yield PCM samples");

        let chime = make_wav_source(&synth_chime(&[523.25, 659.25, 783.99], 0.055, 0.22));
        let mut chime_dec = chime.decoder();
        assert!(
            chime_dec.next().is_some(),
            "chime WAV must yield PCM samples"
        );

        let chirp = make_wav_source(&synth_tux_chirp());
        assert!(chirp.decoder().next().is_some());

        let boom = make_wav_source(&synth_explosion(0.18, 0.30));
        assert!(boom.decoder().next().is_some());

        let music = make_wav_source(&synth_music_loop(MusicMood::Battle));
        assert!(music.decoder().next().is_some());
    }
}
