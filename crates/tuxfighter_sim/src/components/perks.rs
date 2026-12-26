use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Stackable between-wave visual perk cards so every run feels wildly different!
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
    ForkBombCluster,
    PiercingOptics,
    AegisCapacitor,
    OverdriveMagnet,
}

impl RunPerkKind {
    pub const ALL: [RunPerkKind; 12] = [
        RunPerkKind::RicochetShots,
        RunPerkKind::CryoRounds,
        RunPerkKind::OrbitDrones,
        RunPerkKind::ExplosiveCrits,
        RunPerkKind::GiantTuxSquad,
        RunPerkKind::ChainLightning,
        RunPerkKind::RapidOverclock,
        RunPerkKind::VampireShield,
        RunPerkKind::ForkBombCluster,
        RunPerkKind::PiercingOptics,
        RunPerkKind::AegisCapacitor,
        RunPerkKind::OverdriveMagnet,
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
            (RunPerkKind::ForkBombCluster, true) => "FORK-CLUSTER",
            (RunPerkKind::ForkBombCluster, false) => "FORK CLUSTER",
            (RunPerkKind::PiercingOptics, true) => "DURCHSCHLAG",
            (RunPerkKind::PiercingOptics, false) => "PIERCING OPTICS",
            (RunPerkKind::AegisCapacitor, true) => "AEGIS-KONDENSATOR",
            (RunPerkKind::AegisCapacitor, false) => "AEGIS CAPACITOR",
            (RunPerkKind::OverdriveMagnet, true) => "OVERDRIVE-MAGNET",
            (RunPerkKind::OverdriveMagnet, false) => "OVERDRIVE MAGNET",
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
            (RunPerkKind::GiantTuxSquad, true) => "+2 Tuxe, +25% Größe & +22% Schaden!",
            (RunPerkKind::GiantTuxSquad, false) => "+2 Tuxes, +25% size & +22% damage!",
            (RunPerkKind::ChainLightning, true) => "Blitze springen auf Nachbar-Gegner!",
            (RunPerkKind::ChainLightning, false) => "Hits arc lightning to a nearby foe!",
            (RunPerkKind::RapidOverclock, true) => "+22% schnelleres Dauerfeuer!",
            (RunPerkKind::RapidOverclock, false) => "+22% faster rapid-fire speed!",
            (RunPerkKind::VampireShield, true) => "Alle 6 Kills: +1 Tux & 4s Schild!",
            (RunPerkKind::VampireShield, false) => "Every 6 kills: +1 Tux & 4s shield!",
            (RunPerkKind::ForkBombCluster, true) => "4 Cluster-Bomben & -28% Bomb-Cooldown!",
            (RunPerkKind::ForkBombCluster, false) => "4 cluster sub-bombs & -28% bomb CD!",
            (RunPerkKind::PiercingOptics, true) => "+1 Pierce & +25% Schuss-Tempo!",
            (RunPerkKind::PiercingOptics, false) => "+1 Pierce & +25% projectile speed!",
            (RunPerkKind::AegisCapacitor, true) => "-28% Schild-CD & +1.5s Schilddauer!",
            (RunPerkKind::AegisCapacitor, false) => "-28% Shield CD & +1.5s duration!",
            (RunPerkKind::OverdriveMagnet, true) => "+35% Team-Up Charge & +25% Commits!",
            (RunPerkKind::OverdriveMagnet, false) => "+35% Team-Up Charge & +25% Commits!",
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
            RunPerkKind::ForkBombCluster => (0.86, 0.38, 0.12),
            RunPerkKind::PiercingOptics => (0.20, 0.44, 0.82),
            RunPerkKind::AegisCapacitor => (0.12, 0.48, 0.82),
            RunPerkKind::OverdriveMagnet => (0.78, 0.50, 0.12),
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
        1.0 + (self.count(RunPerkKind::RapidOverclock) as f32) * 0.22
    }

    pub fn damage_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::GiantTuxSquad) as f32) * 0.22
    }

    pub fn drone_count(&self) -> usize {
        (self.count(RunPerkKind::OrbitDrones) * 2).min(6)
    }

    pub fn extra_pierce(&self) -> u8 {
        (self.count(RunPerkKind::PiercingOptics) as u8).min(4)
    }

    pub fn bolt_speed_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::PiercingOptics) as f32) * 0.25
    }

    pub fn shield_cooldown_mult(&self) -> f32 {
        0.72_f32
            .powi(self.count(RunPerkKind::AegisCapacitor) as i32)
            .max(0.35)
    }

    pub fn shield_duration_bonus(&self) -> f32 {
        (self.count(RunPerkKind::AegisCapacitor) as f32) * 1.5
    }

    pub fn fork_bomb_cooldown_mult(&self) -> f32 {
        0.72_f32
            .powi(self.count(RunPerkKind::ForkBombCluster) as i32)
            .max(0.32)
    }

    pub fn fork_bomb_split_count(&self) -> u8 {
        if self.count(RunPerkKind::ForkBombCluster) > 0 {
            4
        } else {
            2
        }
    }

    pub fn ultimate_charge_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::OverdriveMagnet) as f32) * 0.35
    }

    pub fn commit_bonus_mult(&self) -> f32 {
        1.0 + (self.count(RunPerkKind::OverdriveMagnet) as f32) * 0.25
    }
}

/// Pauses the simulation between waves to present 3 to 5 visual perk cards scaling with stage!
#[derive(Resource, Debug, Clone)]
pub struct WavePerkDraft {
    pub active: bool,
    pub choices: Vec<RunPerkKind>,
    pub wave_completed: u16,
}

impl Default for WavePerkDraft {
    fn default() -> Self {
        Self {
            active: false,
            choices: vec![
                RunPerkKind::RicochetShots,
                RunPerkKind::OrbitDrones,
                RunPerkKind::ExplosiveCrits,
            ],
            wave_completed: 0,
        }
    }
}

impl WavePerkDraft {
    /// Scales offered perk choices upward as the campaign progresses (3 -> 4 -> 5 cards).
    pub fn option_count_for_stage(stage_index: usize, endless_active: bool) -> usize {
        if endless_active || stage_index >= 7 {
            5
        } else if stage_index >= 3 {
            4
        } else {
            3
        }
    }

    pub fn open(&mut self, wave_completed: u16, choices: Vec<RunPerkKind>) {
        self.active = true;
        self.wave_completed = wave_completed;
        self.choices = choices;
    }

    pub fn close(&mut self) {
        self.active = false;
    }
}
