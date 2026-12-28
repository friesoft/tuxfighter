use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::state::SimConfig;
use super::weapons::WeaponKind;

/// 2D XZ simulation position with previous-tick snapshot for smooth >60 FPS interpolation.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SimPosition {
    pub current: Vec2,
    pub previous: Vec2,
}

impl SimPosition {
    pub fn new(pos: Vec2) -> Self {
        Self {
            current: pos,
            previous: pos,
        }
    }

    pub fn snapshot(&mut self) {
        self.previous = self.current;
    }

    pub fn interpolated(&self, alpha: f32) -> Vec2 {
        self.previous.lerp(self.current, alpha.clamp(0.0, 1.0))
    }
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SimVelocity(pub Vec2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Friendly,
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeroId {
    CuteTux,
    Ferris,
    Konqi,
    Gopher,
    Wilber,
    Beastie,
}

impl HeroId {
    pub const ALL: [HeroId; 6] = [
        HeroId::CuteTux,
        HeroId::Ferris,
        HeroId::Konqi,
        HeroId::Gopher,
        HeroId::Wilber,
        HeroId::Beastie,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            HeroId::CuteTux => "Cute Tux",
            HeroId::Ferris => "Ferris",
            HeroId::Konqi => "Konqi",
            HeroId::Gopher => "Gopher",
            HeroId::Wilber => "Wilber",
            HeroId::Beastie => "Beastie",
        }
    }

    pub fn unlock_cost(self) -> u32 {
        match self {
            HeroId::CuteTux | HeroId::Ferris => 0,
            HeroId::Konqi => 180,
            HeroId::Gopher => 240,
            HeroId::Wilber => 300,
            HeroId::Beastie => 420,
        }
    }
}

/// Distinct animated 3D mobile final-wave Boss archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum BossKind {
    #[default]
    SpiderMech,
    DrmTitan,
    Root2ShellOverlord,
    KernelVortex,
    CloudHydra,
}

impl BossKind {
    pub fn display_name(self) -> &'static str {
        match self {
            BossKind::SpiderMech => "Crimson Spider-Mech",
            BossKind::DrmTitan => "DRM Padlock Titan",
            BossKind::Root2ShellOverlord => "Root2Shell Overlord",
            BossKind::KernelVortex => "Kernel Panic Vortex",
            BossKind::CloudHydra => "Proprietary Cloud Hydra",
        }
    }

    pub fn for_stage(stage_1based: usize) -> Self {
        match stage_1based.saturating_sub(1) % 5 {
            0 => BossKind::SpiderMech,
            1 => BossKind::DrmTitan,
            2 => BossKind::Root2ShellOverlord,
            3 => BossKind::KernelVortex,
            _ => BossKind::CloudHydra,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitKind {
    MiniTux,
    RollingTux,
    MiniFerris,
    CompiledTank,
    Champion(HeroId),
    TelemetryDrone,
    DrmLock,
    BloatwareCube,
    /// Towering mid-wave armored juggernaut that pushes relentlessly down the lane.
    KernelOgre,
    /// Animated mobile 3D Boss spawned on the final wave of every stage.
    Boss(BossKind),
    /// CVE-2026-145930: unprivileged `uid=1000` unit that escalates on gate/unhardened contact.
    DirtyWrapUnpriv,
    /// CVE-2026-145930: escalated `uid=0` armored brute.
    DirtyWrapRoot,
    /// CVE-2025-55182 / *2Shell family RCE hijacker elite.
    Root2ShellElite,
    /// CVE-2026-98432: fragile TCP Use-After-Free glitch echo.
    UafEcho,
    /// Splits into 2 fast `UafEcho` forks on defeat unless killed by Plasma or Cryo!
    ForkBombImp,
    /// Quadrupedal GPU rig that fires Shield Breaker bolts.
    CryptoMinerRig,
    /// Tall armored warden carrying a cipher-wheel halo and Shield Breaker halberd.
    RansomwareWarden,
    /// Hovering fiber-optic leech that continuously regenerates HP.
    PacketSiphonLeech,
    /// Fractured phantom assassin that phase-blinks laterally and fires Glitch Spears.
    ZeroDaySpecter,
    /// Hexagonal C2 saucer that periodically spawns Telemetry Drone flankers.
    BotnetHiveNode,
    /// Heavy battering bull-ram that accelerates dramatically at close range and cracks shields.
    BufferOverflowRam,
    /// Fungal satellite orb that drops telegraphed hazard pools on the player's path.
    DnsPoisonSpore,
}

impl UnitKind {
    /// Returns `true` if this enemy cracks player shields and hardened buffers on contact/volleys.
    pub fn is_shield_breaker(self) -> bool {
        matches!(
            self,
            UnitKind::CryptoMinerRig
                | UnitKind::RansomwareWarden
                | UnitKind::BufferOverflowRam
                | UnitKind::Boss(BossKind::KernelVortex | BossKind::CloudHydra)
        )
    }

    /// Tactical weakness (`>1.0`) and strength (`<1.0`) damage multipliers per weapon/damage trait.
    pub fn weapon_damage_multiplier(
        self,
        weapon: WeaponKind,
        memory_safe: bool,
        cryo: bool,
    ) -> f32 {
        match self {
            UnitKind::DrmLock => match weapon {
                WeaponKind::GccRailgun => 1.40,
                WeaponKind::PingPistol | WeaponKind::ShPeaShooter => 0.80,
                _ => 1.0,
            },
            UnitKind::BloatwareCube => match weapon {
                WeaponKind::RmRfPlasma => 1.40,
                WeaponKind::SystemdMinigun => 0.82,
                _ => 1.0,
            },
            UnitKind::KernelOgre => match weapon {
                WeaponKind::GccRailgun => 1.35,
                WeaponKind::PingPistol => 0.78,
                _ => 1.0,
            },
            UnitKind::ForkBombImp => {
                if weapon == WeaponKind::RmRfPlasma || cryo {
                    1.50
                } else if weapon == WeaponKind::ShPeaShooter {
                    0.82
                } else {
                    1.0
                }
            }
            UnitKind::CryptoMinerRig => {
                if cryo {
                    1.45
                } else if weapon == WeaponKind::GccRailgun {
                    1.35
                } else if weapon == WeaponKind::PingPistol || weapon == WeaponKind::ShPeaShooter {
                    0.75
                } else {
                    1.0
                }
            }
            UnitKind::RansomwareWarden => {
                if weapon == WeaponKind::GccRailgun {
                    1.40
                } else if memory_safe {
                    1.25
                } else if weapon == WeaponKind::GrepTriSpread {
                    0.78
                } else {
                    1.0
                }
            }
            UnitKind::PacketSiphonLeech => match weapon {
                WeaponKind::SystemdMinigun => 1.45,
                WeaponKind::PingPistol => 1.30,
                WeaponKind::RmRfPlasma => 0.78,
                _ => 1.0,
            },
            UnitKind::ZeroDaySpecter => {
                if memory_safe {
                    1.45
                } else if weapon == WeaponKind::GrepTriSpread {
                    1.35
                } else if weapon == WeaponKind::RmRfPlasma {
                    0.72
                } else {
                    1.0
                }
            }
            UnitKind::BotnetHiveNode => match weapon {
                WeaponKind::RmRfPlasma => 1.45,
                WeaponKind::GccRailgun => 1.25,
                WeaponKind::ShPeaShooter => 0.78,
                _ => 1.0,
            },
            UnitKind::BufferOverflowRam => {
                if memory_safe || cryo {
                    1.45
                } else if weapon == WeaponKind::GccRailgun {
                    1.30
                } else if weapon == WeaponKind::SystemdMinigun {
                    0.72
                } else {
                    1.0
                }
            }
            UnitKind::DnsPoisonSpore => match weapon {
                WeaponKind::RmRfPlasma => 1.45,
                WeaponKind::GrepTriSpread => 1.30,
                WeaponKind::PingPistol => 0.76,
                _ => 1.0,
            },
            UnitKind::Boss(BossKind::KernelVortex) => {
                if memory_safe || weapon == WeaponKind::GccRailgun {
                    1.25
                } else if weapon == WeaponKind::ShPeaShooter {
                    0.82
                } else {
                    1.0
                }
            }
            UnitKind::Boss(BossKind::CloudHydra) => {
                if weapon == WeaponKind::RmRfPlasma || cryo {
                    1.25
                } else if weapon == WeaponKind::PingPistol {
                    0.82
                } else {
                    1.0
                }
            }
            _ => 1.0,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct SwarmUnit {
    pub team: Team,
    pub kind: UnitKind,
    pub hp: f32,
    pub max_hp: f32,
    pub dps: f32,
    pub speed: f32,
    pub radius: f32,
    /// Merged stack count when swarm cap compression kicks in.
    pub strength: u16,
    /// Granted by Livepatch/AppArmor gates, power-ups, or Rust-in-the-Kernel synergy.
    pub hardened: bool,
    /// Bitmask of gate IDs already crossed to guarantee idempotent multiplication.
    pub passed_gates: u64,
    /// Cooldown timer for elite CVE special attacks (e.g., Root2Shell hijack pulse).
    pub special_cooldown: f32,
    /// Remaining `-O3` speed pad boost duration in seconds.
    pub speed_boost_timer: f32,
    /// Visual bounce phase seed for smooth procedural waddle.
    pub anim_phase: f32,
    /// > 0.0 right after a Team-Up Champion fires or lunges, driving 3D attack animations.
    pub attack_anim_timer: f32,
    /// Optional active duration in seconds (> 0.0 for Team-Up Mates; 0.0 = unlimited).
    pub lifetime: f32,
    /// > 0.0 while chilled by Cryo Rounds perk (-50% movement speed).
    pub chill_timer: f32,
    /// Weapon that most recently damaged this unit (used for weapon-specific kill animations).
    pub last_hit_weapon: Option<WeaponKind>,
    /// > 0.0 right after taking projectile damage (triggers hit-squash & micro-shake).
    pub hit_flash_timer: f32,
    /// Escalating enemy rank level (1 = base, 2..=5+ gain blast-resistant armor shields & stronger attacks).
    pub level: u8,
    /// Remaining blast-resistant armor shield HP on leveled enemies.
    pub armor_shield: f32,
    /// Maximum blast-resistant armor shield HP on leveled enemies.
    pub max_armor_shield: f32,
}

/// Visual/mechanical class for telegraphed enemy counter-fire projectiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EnemyAttackKind {
    #[default]
    DroneLaser,
    GlitchSpear,
    BossPlasma,
    ShieldBreaker,
}

/// Tactical AI archetype assigned to spawned enemies & formations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EnemyAiRole {
    #[default]
    Vanguard,
    Flanker,
    Skirmisher,
    Artillery,
}

/// Per-enemy AI state controlling evasive weaving, counter-fire cooldowns, and Boss phase splits.
#[derive(Component, Debug, Clone)]
pub struct EnemyAiState {
    pub role: EnemyAiRole,
    pub fire_cooldown: f32,
    pub strafe_phase: f32,
    pub boss_phase: u8,
}

impl Default for EnemyAiState {
    fn default() -> Self {
        Self {
            role: EnemyAiRole::Vanguard,
            fire_cooldown: 3.5,
            strafe_phase: 0.0,
            boss_phase: 0,
        }
    }
}

/// Telegraphed enemy counter-fire projectile traveling `+Z` toward the player's Tux Squad.
#[derive(Component, Debug, Clone)]
pub struct EnemyProjectile {
    pub radius: f32,
    pub lifetime: f32,
    pub is_boss_shot: bool,
    pub attack_kind: EnemyAttackKind,
    pub shield_breaker: bool,
}

/// Civilian car driving through an active road lane that shields BOTH enemies from player shots
/// and heroes from enemy shots until the player sidelines/rescues it via the dedicated button.
#[derive(Component, Debug, Clone)]
pub struct CivilianCar {
    pub half_extents: Vec2,
    pub speed_z: f32,
    pub rescuing: bool,
    pub sideline_side: f32,
    pub steer_progress: f32,
    pub passengers: u8,
    pub blocked_shots: u32,
    pub hit_flash: f32,
}

/// Controls periodic civilian car rescue mini-missions during active combat stages.
#[derive(Resource, Debug, Clone)]
pub struct CivilianCarDirector {
    pub spawn_timer: f32,
    pub last_elapsed: f32,
}

impl Default for CivilianCarDirector {
    fn default() -> Self {
        Self {
            spawn_timer: 10.0,
            last_elapsed: 0.0,
        }
    }
}

impl SwarmUnit {
    pub fn spawn_stats(team: Team, kind: UnitKind, hardened: bool, anim_phase: f32) -> Self {
        let (hp, dps, speed, radius) = match kind {
            UnitKind::MiniTux => (24.0, 14.0, 5.4, 0.36),
            UnitKind::RollingTux => (18.0, 15.0, 6.8, 0.32),
            UnitKind::MiniFerris => (28.0, 22.0, 5.8, 0.38),
            UnitKind::CompiledTank => (70.0, 20.0, 4.0, 0.50),
            UnitKind::Champion(_) => (320.0, 38.0, 5.4, 0.88),
            UnitKind::TelemetryDrone => (58.0, 16.0, 5.0, 0.35),
            UnitKind::DrmLock => (105.0, 20.0, 4.3, 0.42),
            UnitKind::BloatwareCube => (240.0, 28.0, 3.25, 0.58),
            UnitKind::KernelOgre => (480.0, 44.0, 2.45, 0.92),
            UnitKind::Boss(BossKind::KernelVortex) => (3300.0, 86.0, 1.15, 1.95),
            UnitKind::Boss(BossKind::CloudHydra) => (3800.0, 94.0, 0.95, 2.10),
            UnitKind::Boss(_) => (2800.0, 76.0, 1.05, 1.85),
            UnitKind::DirtyWrapUnpriv => (54.0, 14.0, 5.1, 0.32),
            UnitKind::DirtyWrapRoot => (380.0, 50.0, 3.6, 0.70),
            UnitKind::Root2ShellElite => (420.0, 40.0, 3.4, 0.74),
            UnitKind::UafEcho => (36.0, 16.0, 6.0, 0.28),
            UnitKind::ForkBombImp => (88.0, 19.0, 4.8, 0.40),
            UnitKind::CryptoMinerRig => (310.0, 36.0, 2.6, 0.72),
            UnitKind::RansomwareWarden => (390.0, 42.0, 2.8, 0.74),
            UnitKind::PacketSiphonLeech => (135.0, 24.0, 4.4, 0.48),
            UnitKind::ZeroDaySpecter => (165.0, 34.0, 4.7, 0.46),
            UnitKind::BotnetHiveNode => (340.0, 26.0, 2.2, 0.78),
            UnitKind::BufferOverflowRam => (520.0, 58.0, 3.0, 0.90),
            UnitKind::DnsPoisonSpore => (210.0, 28.0, 2.9, 0.56),
        };
        Self {
            team,
            kind,
            hp,
            max_hp: hp,
            dps,
            speed,
            radius,
            strength: 1,
            hardened,
            passed_gates: 0,
            special_cooldown: if matches!(kind, UnitKind::Champion(_)) {
                0.25
            } else {
                2.5
            },
            speed_boost_timer: 0.0,
            anim_phase,
            attack_anim_timer: 0.0,
            lifetime: if team == Team::Friendly && matches!(kind, UnitKind::Champion(_)) {
                14.0
            } else {
                0.0
            },
            chill_timer: 0.0,
            last_hit_weapon: None,
            hit_flash_timer: 0.0,
            level: 1,
            armor_shield: 0.0,
            max_armor_shield: 0.0,
        }
    }

    /// Computes baseline enemy rank level (1..=12) for a 1-based stage index.
    pub fn base_enemy_level_for_stage(stage_1based: usize) -> u8 {
        match stage_1based {
            0..=2 => 1,
            3..=4 => 2,
            5..=7 => 3,
            8..=11 => 4,
            12..=15 => 5,
            n => (5 + (n - 15) / 2).min(12) as u8,
        }
    }

    /// Applies enemy rank scaling (HP, speed, DPS, and blast-resistant armor shields starting at LV.2).
    pub fn apply_enemy_level(&mut self, level: u8, hp_scale: f32) {
        let lv = level.max(1);
        self.level = lv;
        let lv_extra = (lv - 1) as f32;
        let hp_mult = hp_scale * (1.0 + 0.22 * lv_extra);
        self.hp *= hp_mult;
        self.max_hp *= hp_mult;
        self.speed *= (1.0 + 0.045 * lv_extra).min(1.24);
        self.dps *= 1.0 + 0.14 * lv_extra;
        if self.team == Team::Enemy && lv >= 2 && !matches!(self.kind, UnitKind::Boss(_)) {
            let shield_ratio = (0.16 + 0.06 * (lv - 2) as f32).min(0.42);
            self.max_armor_shield = self.max_hp * shield_ratio;
            self.armor_shield = self.max_armor_shield;
        }
    }

    /// Splash and chain damage multiplier against an enemy with active armor shield.
    pub fn blast_damage_multiplier(&self) -> f32 {
        if self.armor_shield <= 0.0 {
            1.0
        } else {
            (0.62 - 0.07 * (self.level.saturating_sub(2) as f32)).clamp(0.35, 0.62)
        }
    }

    /// Direct-hit armor shred multiplier; precision weapons and `-O3` overclocked bolts crack armor fastest.
    pub fn armor_shred_multiplier(&self, weapon: WeaponKind, overclocked: bool) -> f32 {
        if self.armor_shield <= 0.0 {
            return 1.0;
        }
        let base = match weapon {
            WeaponKind::GccRailgun => 1.35,
            WeaponKind::ShPeaShooter | WeaponKind::PingPistol => 1.15,
            WeaponKind::GrepTriSpread => 1.0,
            WeaponKind::RmRfPlasma => 0.92,
            WeaponKind::SystemdMinigun => 0.85,
        };
        if overclocked { base * 1.22 } else { base }
    }

    /// Applies incoming damage respecting blast-resistant armor shields.
    /// Returns `(total_effective_damage_dealt, shield_just_shattered)`.
    pub fn apply_incoming_damage(
        &mut self,
        raw_dmg: f32,
        weapon: WeaponKind,
        overclocked: bool,
        is_blast_or_chain: bool,
    ) -> (f32, bool) {
        if self.armor_shield > 0.0 {
            let mult = if is_blast_or_chain {
                self.blast_damage_multiplier()
            } else {
                self.armor_shred_multiplier(weapon, overclocked)
            };
            let dmg = (raw_dmg * mult).max(0.0);
            let applied = if is_blast_or_chain {
                let absorbed = self.armor_shield.min(dmg);
                self.armor_shield -= absorbed;
                let overflow = (dmg - absorbed).max(0.0);
                let hp_hit = self.hp.min(overflow).max(0.0);
                self.hp -= overflow;
                absorbed + hp_hit
            } else {
                let shield_part = dmg * 0.75;
                let bleed_part = dmg * 0.25;
                let absorbed = self.armor_shield.min(shield_part);
                self.armor_shield -= absorbed;
                let overflow = (shield_part - absorbed).max(0.0) + bleed_part;
                let hp_hit = self.hp.min(overflow).max(0.0);
                self.hp -= overflow;
                absorbed + hp_hit
            };
            let shattered = self.armor_shield <= 0.0;
            (applied, shattered)
        } else {
            let dmg = raw_dmg.max(0.0);
            let applied = self.hp.min(dmg).max(0.0);
            self.hp -= dmg;
            (applied, false)
        }
    }

    pub fn effective_dps(&self) -> f32 {
        self.dps * self.strength as f32
    }

    pub fn merge_power(&mut self, extra_strength: u16) {
        let add = extra_strength.max(1);
        let new_strength = self.strength.saturating_add(add).min(64);
        let delta = new_strength - self.strength;
        if delta > 0 {
            let per_unit_hp = self.max_hp / self.strength.max(1) as f32;
            self.strength = new_strength;
            self.max_hp += per_unit_hp * delta as f32;
            self.hp += per_unit_hp * delta as f32;
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct PlayerLauncher {
    pub x: f32,
    pub previous_x: f32,
    pub move_speed: f32,
    pub fire_cooldown: f32,
    pub base_fire_rate: f32,
    pub ultimate_charge: f32,
    pub ultimate_max: f32,
    pub recoil: f32,
}

impl Default for PlayerLauncher {
    fn default() -> Self {
        Self {
            x: 0.0,
            previous_x: 0.0,
            move_speed: 14.0,
            fire_cooldown: 0.0,
            base_fire_rate: 7.5,
            ultimate_charge: 0.0,
            ultimate_max: 100.0,
            recoil: 0.0,
        }
    }
}

/// Frontline Tux Defender Sentinel standing guard along the player's defense line.
/// Intercepts breaching enemies so a single leak takes down defenders instead of instant Game Over.
#[derive(Component, Debug, Clone)]
pub struct DefenderSentinel {
    pub slot_index: usize,
    pub hp: f32,
    pub max_hp: f32,
    /// > 0.0 while lunging forward to intercept an enemy.
    pub lunge_timer: f32,
    pub lunge_target: Vec2,
    /// > 0.0 right after deploying onto the defense line (triggers drop-in bounce anim).
    pub deploy_timer: f32,
    /// > 0.0 right after absorbing an enemy clash (triggers hit-recoil & spark flash).
    pub hit_timer: f32,
    /// > 0.0 right after this specific hero fires a shot (triggers individual kickback & pitch).
    pub fire_recoil: f32,
}

impl DefenderSentinel {
    pub fn new(slot_index: usize, deploy_anim: bool) -> Self {
        Self {
            slot_index,
            hp: 2.0,
            max_hp: 2.0,
            lunge_timer: 0.0,
            lunge_target: Vec2::ZERO,
            deploy_timer: if deploy_anim { 0.55 } else { 0.0 },
            hit_timer: 0.0,
            fire_recoil: 0.0,
        }
    }
}

/// Tracks the player's unified Cute Tux Squad (both fighters firing plasma bolts AND defenders
/// absorbing enemy attacks — growing from blue gates/power-ups and shrinking from enemies/red gates).
#[derive(Resource, Debug, Clone)]
pub struct DefenseGarrison {
    pub active_count: usize,
    pub max_slots: usize,
    pub max_visible_squad: usize,
    /// Currently equipped mid-run weapon fired by the Tux Squad.
    pub weapon: WeaponKind,
    /// > 0.0 when the entire Tux Squad is Livepatch-shielded (halves clash losses & blocks Root2Shell).
    pub hardened_timer: f32,
    /// > 0.0 when the player-triggered Active Energy Shield dome is active (blocks all squad damage).
    pub shield_active_timer: f32,
    /// > 0.0 while the Active Energy Shield is recharging.
    pub shield_cooldown: f32,
    /// > 0.0 while the tactical Fork-Bomb throw is recharging.
    pub fork_bomb_cooldown: f32,
    pub reinforce_progress: u32,
    pub reinforce_threshold: u32,
    /// Periodic scrolling supply drop timer for rarer mid-match power-up crates.
    pub supply_drop_timer: f32,
    /// Periodic scrolling Weapon Crate timer for mid-run weapon drops (weak & strong).
    pub weapon_drop_timer: f32,
    /// Periodic scrolling Cursed Power-Down Crate timer.
    pub cursed_drop_timer: f32,
    /// Periodic scrolling gate wave timer (clean spacing, no barrier clutter).
    pub gate_wave_timer: f32,
    pub gate_wave_seq: u32,
}

impl Default for DefenseGarrison {
    fn default() -> Self {
        Self {
            active_count: 4,
            max_slots: 99,
            max_visible_squad: 24,
            weapon: WeaponKind::ShPeaShooter,
            hardened_timer: 0.0,
            shield_active_timer: 0.0,
            shield_cooldown: 0.0,
            fork_bomb_cooldown: 0.0,
            reinforce_progress: 0,
            reinforce_threshold: 16,
            supply_drop_timer: 22.0,
            weapon_drop_timer: 13.0,
            cursed_drop_timer: 11.5,
            gate_wave_timer: 9.0,
            gate_wave_seq: 10,
        }
    }
}

impl DefenseGarrison {
    pub const SHIELD_DURATION_SECS: f32 = 4.0;
    pub const SHIELD_COOLDOWN_SECS: f32 = 18.0;
    pub const FORK_BOMB_COOLDOWN_SECS: f32 = 7.5;

    pub fn is_shield_active(&self) -> bool {
        self.shield_active_timer > 0.0
    }

    pub fn can_activate_shield(&self) -> bool {
        self.shield_cooldown <= 0.0 && self.shield_active_timer <= 0.0
    }

    pub fn can_throw_fork_bomb(&self) -> bool {
        self.fork_bomb_cooldown <= 0.0
    }

    /// Computes the world XZ offset for a Tux Squad member in a tight organic circular/hex phalanx
    /// moving smoothly with the player's steered squad center.
    pub fn formation_offset(member_index: usize, total_visible: usize) -> Vec2 {
        if member_index == 0 {
            return Vec2::ZERO;
        }
        // Golden-angle Vogel spiral keeps any squad size (2..24) tightly & evenly packed!
        let n = member_index as f32;
        let max_n = total_visible.max(2) as f32;
        let spacing = if max_n > 14.0 { 0.78 } else { 0.88 };
        let radius = spacing * n.sqrt();
        let angle = n * 2.399_963_1; // golden angle in radians
        Vec2::new(angle.cos() * radius, angle.sin() * radius * 0.72)
    }

    /// Approximate outer collision radius of the unified Tux Squad for gate/enemy/crate contact.
    pub fn squad_collision_radius(&self) -> f32 {
        let vis = self.active_count.clamp(1, self.max_visible_squad) as f32;
        0.72 + (vis - 1.0).sqrt() * 0.36
    }

    /// Backwards-compatible guard slot position centered around `x = 0.0`.
    pub fn slot_position(slot_index: usize, max_slots: usize, config: &SimConfig) -> Vec2 {
        let offset = Self::formation_offset(slot_index, max_slots.min(24));
        Vec2::new(
            offset.x.clamp(
                -(config.lane_half_width - 1.0),
                config.lane_half_width - 1.0,
            ),
            config.player_z - 0.85 + offset.y,
        )
    }

    /// Picks the open slot index closest to the center of the formation.
    pub fn pick_open_slot(occupied: &[bool], max_slots: usize) -> Option<usize> {
        (0..max_slots).find(|&i| !occupied.get(i).copied().unwrap_or(false))
    }
}
