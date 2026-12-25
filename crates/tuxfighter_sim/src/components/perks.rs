use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Stackable between-wave visual perk cards ("Pick 1 of 3") so every run feels wildly different!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RunPerkKind {
    RicochetShots,
    CryoRounds,
    OrbitDrones,
    ExplosiveCrits,
    GiantTuxSquad,
    ChainLightning,
    RapidOverclock,
    VampireShield,
}

impl RunPerkKind {
    pub const ALL: [RunPerkKind; 8] = [
        RunPerkKind::RicochetShots,
        RunPerkKind::CryoRounds,
        RunPerkKind::OrbitDrones,
        RunPerkKind::ExplosiveCrits,
        RunPerkKind::GiantTuxSquad,
        RunPerkKind::ChainLightning,
        RunPerkKind::RapidOverclock,
        RunPerkKind::VampireShield,
    ];

    pub fn title(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (RunPerkKind::RicochetShots, true) => "QUERSCHLÄGER",
            (RunPerkKind::RicochetShots, false) => "BOUNCING SHOTS",
            (RunPerkKind::CryoRounds, true) => "EIS-KUGELN",
            (RunPerkKind::CryoRounds, false) => "FREEZE BULLETS",
            (RunPerkKind::OrbitDrones, true) => "MINI-DROHNEN",
            (RunPerkKind::OrbitDrones, false) => "ORBIT DRONES",
            (RunPerkKind::ExplosiveCrits, true) => "BOOM-KRITS",
            (RunPerkKind::ExplosiveCrits, false) => "EXPLOSIVE CRITS",
            (RunPerkKind::GiantTuxSquad, true) => "MEGA-TUXE",
            (RunPerkKind::GiantTuxSquad, false) => "GIANT TUXES",
            (RunPerkKind::ChainLightning, true) => "KETTENBLITZ",
            (RunPerkKind::ChainLightning, false) => "TESLA ARC",
            (RunPerkKind::RapidOverclock, true) => "TURBO-FEUER",
            (RunPerkKind::RapidOverclock, false) => "TURBO TRIGGER",
            (RunPerkKind::VampireShield, true) => "SCHILD-VAMPIR",
            (RunPerkKind::VampireShield, false) => "VAMPIRE SHIELD",
        }
    }

    pub fn desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (RunPerkKind::RicochetShots, true) => "Schüsse prallen zum nächsten Gegner ab!",
            (RunPerkKind::RicochetShots, false) => "Shots bounce straight to another enemy!",
            (RunPerkKind::CryoRounds, true) => "Gegner werden 50% langsamer!",
            (RunPerkKind::CryoRounds, false) => "Chills & slows hit enemies by 50%!",
            (RunPerkKind::OrbitDrones, true) => "+2 kreisende Drohnen zappen Gegner!",
            (RunPerkKind::OrbitDrones, false) => "+2 orbiting mini-drones zap nearby foes!",
            (RunPerkKind::ExplosiveCrits, true) => "Jeder 4. Schuss explodiert riesig!",
            (RunPerkKind::ExplosiveCrits, false) => "Every 4th shot explodes in a big blast!",
            (RunPerkKind::GiantTuxSquad, true) => "+2 Tuxe, +25% Größe & +30% Schaden!",
            (RunPerkKind::GiantTuxSquad, false) => "+2 Tuxes, +25% size & +30% damage!",
            (RunPerkKind::ChainLightning, true) => "Blitze springen auf Nachbar-Gegner!",
            (RunPerkKind::ChainLightning, false) => "Hits arc lightning to a nearby foe!",
            (RunPerkKind::RapidOverclock, true) => "+32% schnelleres Dauerfeuer!",
            (RunPerkKind::RapidOverclock, false) => "+32% faster rapid-fire speed!",
            (RunPerkKind::VampireShield, true) => "Alle 6 Kills: +1 Tux & 4s Schild!",
            (RunPerkKind::VampireShield, false) => "Every 6 kills: +1 Tux & 4s shield!",
        }
    }

    pub fn card_rgb(self) -> (f32, f32, f32) {
        match self {
            RunPerkKind::RicochetShots => (0.14, 0.56, 0.88),
            RunPerkKind::CryoRounds => (0.12, 0.72, 0.86),
            RunPerkKind::OrbitDrones => (0.48, 0.28, 0.86),
            RunPerkKind::ExplosiveCrits => (0.88, 0.28, 0.16),
            RunPerkKind::GiantTuxSquad => (0.16, 0.68, 0.36),
            RunPerkKind::ChainLightning => (0.86, 0.64, 0.10),
            RunPerkKind::RapidOverclock => (0.82, 0.20, 0.56),
            RunPerkKind::VampireShield => (0.18, 0.54, 0.64),
        }
    }
}

/// Active stackable perks picked between waves during the current stage run.
#[derive(Resource, Debug, Clone)]
pub struct RunPerks {
    pub picked: Vec<RunPerkKind>,
    pub shot_counter: u32,
    pub orbit_angle: f32,
    pub drone_zap_timer: f32,
    pub vampire_kill_counter: u32,
    pub next_overdrive_streak: u32,
}

impl Default for RunPerks {
    fn default() -> Self {
        Self {
            picked: Vec::new(),
            shot_counter: 0,
            orbit_angle: 0.0,
            drone_zap_timer: 0.0,
            vampire_kill_counter: 0,
            next_overdrive_streak: 20,
        }
    }
}

impl RunPerks {
    pub fn reset(&mut self) {
        self.picked.clear();
        self.shot_counter = 0;
        self.orbit_angle = 0.0;
        self.drone_zap_timer = 0.0;
        self.vampire_kill_counter = 0;
        self.next_overdrive_streak = 20;
    }

    pub fn count(&self, kind: RunPerkKind) -> usize {
        self.picked.iter().filter(|&&k| k == kind).count()
    }

    pub fn fire_rate_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::RapidOverclock) as f32) * 0.32
    }

    pub fn damage_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::GiantTuxSquad) as f32) * 0.30
    }

    pub fn drone_count(&self) -> usize {
        (self.count(RunPerkKind::OrbitDrones) * 2).min(6)
    }
}

/// Pauses the simulation between waves to present 3 big visual perk cards!
#[derive(Resource, Debug, Clone)]
pub struct WavePerkDraft {
    pub active: bool,
    pub choices: [RunPerkKind; 3],
    pub wave_completed: u16,
}

impl Default for WavePerkDraft {
    fn default() -> Self {
        Self {
            active: false,
            choices: [
                RunPerkKind::RicochetShots,
                RunPerkKind::OrbitDrones,
                RunPerkKind::ExplosiveCrits,
            ],
            wave_completed: 0,
        }
    }
}

impl WavePerkDraft {
    pub fn open(&mut self, wave_completed: u16, choices: [RunPerkKind; 3]) {
        self.active = true;
        self.wave_completed = wave_completed;
        self.choices = choices;
    }

    pub fn close(&mut self) {
        self.active = false;
    }
}
