use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;
use bevy::window::WindowFocused;
use tuxfighter_sim::components::{MatchState, SimFeedback};

use crate::achievements::AchievementToastQueue;
use crate::settings::AppSettings;

/// Procedural FOSS WAV sound effects synthesized in pure Rust at startup so audio works
/// identically on Linux, Windows, WebGPU (Web Audio), and Android (Oboe) with zero binary assets.
#[derive(Resource)]
pub struct ProceduralSfx {
    pub pop_fire: Handle<AudioSource>,
    pub gate_good: Handle<AudioSource>,
    pub gate_bad: Handle<AudioSource>,
    pub powerup_chime: Handle<AudioSource>,
    pub teamup_boom: Handle<AudioSource>,
    pub cve_alarm: Handle<AudioSource>,
    pub victory_fanfare: Handle<AudioSource>,
    pub kernel_panic: Handle<AudioSource>,
    pub fire_throttle: f32,
    pub gate_throttle: f32,
    pub window_focused: bool,
}

pub fn setup_procedural_audio(
    mut commands: Commands,
    mut audio_assets: ResMut<Assets<AudioSource>>,
) {
    let sfx = ProceduralSfx {
        pop_fire: audio_assets.add(make_wav_source(&synth_tone(
            420.0, 620.0, 0.055, 0.16, false,
        ))),
        gate_good: audio_assets.add(make_wav_source(&synth_chime(
            &[523.25, 659.25, 783.99],
            0.055,
            0.22,
        ))),
        gate_bad: audio_assets.add(make_wav_source(&synth_tone(240.0, 110.0, 0.14, 0.25, true))),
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
        fire_throttle: 0.0,
        gate_throttle: 0.0,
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

pub fn play_sim_feedback_audio(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<AppSettings>,
    mut sfx: ResMut<ProceduralSfx>,
    mut toasts: ResMut<AchievementToastQueue>,
    mut feedback: MessageReader<SimFeedback>,
) {
    let dt = time.delta_secs();
    sfx.fire_throttle = (sfx.fire_throttle - dt).max(0.0);
    sfx.gate_throttle = (sfx.gate_throttle - dt).max(0.0);

    if !sfx.window_focused || settings.master_volume <= 0.01 {
        toasts.chime_requested = false;
        feedback.clear();
        return;
    }

    let vol = settings.master_volume.clamp(0.0, 1.0);
    if toasts.chime_requested {
        toasts.chime_requested = false;
        spawn_sfx(&mut commands, sfx.powerup_chime.clone(), vol * 0.9);
    }

    for ev in feedback.read() {
        match ev {
            SimFeedback::UnitFired { .. } => {
                if sfx.fire_throttle <= 0.0 {
                    sfx.fire_throttle = 0.09;
                    spawn_sfx(&mut commands, sfx.pop_fire.clone(), vol * 0.45);
                }
            }
            SimFeedback::GateTriggered { positive, .. } => {
                if sfx.gate_throttle <= 0.0 {
                    sfx.gate_throttle = 0.07;
                    let handle = if *positive {
                        sfx.gate_good.clone()
                    } else {
                        sfx.gate_bad.clone()
                    };
                    spawn_sfx(&mut commands, handle, vol * 0.65);
                }
            }
            SimFeedback::PowerUpActivated { .. }
            | SimFeedback::WeaponEquipped { .. }
            | SimFeedback::RelayCaptured { .. }
            | SimFeedback::CveNeutralized { .. }
            | SimFeedback::DefenderDeployed { .. } => {
                spawn_sfx(&mut commands, sfx.powerup_chime.clone(), vol * 0.85);
            }
            SimFeedback::PowerDownHit { .. } => {
                spawn_sfx(&mut commands, sfx.gate_bad.clone(), vol * 0.90);
            }
            SimFeedback::BossSpawned { .. } => {
                spawn_sfx(&mut commands, sfx.cve_alarm.clone(), vol);
            }
            SimFeedback::DefenderClash { defender_fell, .. } => {
                let handle = if *defender_fell {
                    sfx.cve_alarm.clone()
                } else {
                    sfx.gate_bad.clone()
                };
                spawn_sfx(&mut commands, handle, vol * 0.78);
            }
            SimFeedback::TeamUpUnleashed { .. }
            | SimFeedback::ObstacleDestroyed { .. }
            | SimFeedback::BossDefeatedSlowMo { .. } => {
                spawn_sfx(&mut commands, sfx.teamup_boom.clone(), vol);
            }
            SimFeedback::CveAdvisory { .. } => {
                spawn_sfx(&mut commands, sfx.cve_alarm.clone(), vol * 0.75);
            }
            SimFeedback::UnitDefeated { .. }
            | SimFeedback::BaseDamaged { .. }
            | SimFeedback::ProjectileHit { .. } => {}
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
        MatchState::Victory => spawn_sfx(&mut commands, sfx.victory_fanfare.clone(), vol),
        MatchState::KernelPanic => spawn_sfx(&mut commands, sfx.kernel_panic.clone(), vol),
        _ => {}
    }
}

fn spawn_sfx(commands: &mut Commands, source: Handle<AudioSource>, volume: f32) {
    commands.spawn((
        AudioPlayer::new(source),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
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

fn synth_chime(notes: &[f32], note_secs: f32, amp: f32) -> Vec<i16> {
    let mut all = Vec::new();
    for &freq in notes {
        all.extend(synth_tone(freq, freq * 1.02, note_secs, amp, false));
    }
    all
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
    }
}
