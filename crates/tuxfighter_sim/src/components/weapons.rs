use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Mid-run weapons obtainable from scrolling Weapon Crates — from weak starter/ping drops
/// to devastating heavy Linux weaponry!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum WeaponKind {
    /// Weak rapid ping blaster — light per-bolt damage.
    PingPistol,
    /// Balanced default starter blaster.
    #[default]
    ShPeaShooter,
    /// Mid-tier 3-way fan shotgun (`grep -E`).
    GrepTriSpread,
    /// Mid-high piercing railgun (`gcc -O3`) punching through 3 enemies in a line!
    GccRailgun,
    /// Strong high-cadence twin rotary cannon (`systemd`).
    SystemdMinigun,
    /// Rare devastating explosive plasma cannon (`rm -rf`) with AoE splash damage!
    RmRfPlasma,
}

impl WeaponKind {
    pub fn tier(self) -> u8 {
        match self {
            WeaponKind::PingPistol => 0,
            WeaponKind::ShPeaShooter => 1,
            WeaponKind::GrepTriSpread => 2,
            WeaponKind::GccRailgun => 3,
            WeaponKind::SystemdMinigun => 4,
            WeaponKind::RmRfPlasma => 5,
        }
    }

    pub fn downgrade(self) -> Self {
        match self {
            WeaponKind::PingPistol => WeaponKind::PingPistol,
            WeaponKind::ShPeaShooter => WeaponKind::PingPistol,
            WeaponKind::GrepTriSpread => WeaponKind::ShPeaShooter,
            WeaponKind::GccRailgun => WeaponKind::GrepTriSpread,
            WeaponKind::SystemdMinigun => WeaponKind::GccRailgun,
            WeaponKind::RmRfPlasma => WeaponKind::SystemdMinigun,
        }
    }

    pub fn damage_mult(self) -> f32 {
        match self {
            WeaponKind::PingPistol => 0.62,
            WeaponKind::ShPeaShooter => 0.92,
            WeaponKind::GrepTriSpread => 0.85,
            WeaponKind::GccRailgun => 1.65,
            WeaponKind::SystemdMinigun => 1.08,
            WeaponKind::RmRfPlasma => 2.55,
        }
    }

    pub fn fire_rate_mult(self) -> f32 {
        match self {
            WeaponKind::PingPistol => 1.12,
            WeaponKind::ShPeaShooter => 1.0,
            WeaponKind::GrepTriSpread => 0.84,
            WeaponKind::GccRailgun => 0.68,
            WeaponKind::SystemdMinigun => 1.62,
            WeaponKind::RmRfPlasma => 0.52,
        }
    }

    /// Relative X velocity angles (units/sec sideways drift) for spread shots.
    pub fn spread_vx(self) -> &'static [f32] {
        match self {
            WeaponKind::GrepTriSpread => &[-6.8, 0.0, 6.8],
            WeaponKind::SystemdMinigun => &[-1.6, 1.6],
            _ => &[0.0],
        }
    }

    /// Number of extra enemies each bolt can pierce through after the first hit.
    pub fn pierce_count(self) -> u8 {
        match self {
            WeaponKind::GccRailgun => 2,
            _ => 0,
        }
    }

    /// Splash AoE damage radius on impact (> 0 for `rm -rf` Plasma Cannon).
    pub fn splash_radius(self) -> f32 {
        match self {
            WeaponKind::RmRfPlasma => 2.55,
            _ => 0.0,
        }
    }

    /// Short uppercase label rendered onto 3D overhead crate signboards.
    pub fn sign_label(self) -> &'static str {
        match self {
            WeaponKind::PingPistol => "PING PISTOL",
            WeaponKind::ShPeaShooter => "SH BLASTER",
            WeaponKind::GrepTriSpread => "GREP 3-WAY",
            WeaponKind::GccRailgun => "GCC -O3 RAIL",
            WeaponKind::SystemdMinigun => "SYSTEMD GUN",
            WeaponKind::RmRfPlasma => "RM-RF CANNON",
        }
    }

    /// Compact label displayed in the bottom HUD weapon pill (Hacker / Linux CLI mode).
    pub fn hud_label(self) -> &'static str {
        match self {
            WeaponKind::PingPistol => "ping Pistol (Weak)",
            WeaponKind::ShPeaShooter => "sh Blaster",
            WeaponKind::GrepTriSpread => "grep 3-Way",
            WeaponKind::GccRailgun => "gcc -O3 Railgun",
            WeaponKind::SystemdMinigun => "systemd Minigun",
            WeaponKind::RmRfPlasma => "rm -rf Plasma",
        }
    }

    /// Plain-language action label for Friendly Mode (approachable for non-technical players).
    pub fn friendly_hud_label(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (WeaponKind::PingPistol, true) => "Leicht-Blaster (ping)",
            (WeaponKind::PingPistol, false) => "Light Blaster (ping)",
            (WeaponKind::ShPeaShooter, true) => "Puls-Blaster (sh)",
            (WeaponKind::ShPeaShooter, false) => "Pulse Blaster (sh)",
            (WeaponKind::GrepTriSpread, true) => "3-Fach Laser (grep)",
            (WeaponKind::GrepTriSpread, false) => "3-Way Laser (grep)",
            (WeaponKind::GccRailgun, true) => "Durchschlag-Strahl (gcc)",
            (WeaponKind::GccRailgun, false) => "Pierce Beam (gcc)",
            (WeaponKind::SystemdMinigun, true) => "Schnellfeuer-MG (systemd)",
            (WeaponKind::SystemdMinigun, false) => "Rapid Minigun (systemd)",
            (WeaponKind::RmRfPlasma, true) => "Plasma-Bombe (rm -rf)",
            (WeaponKind::RmRfPlasma, false) => "Plasma Bomb (rm -rf)",
        }
    }

    pub const ALL: [WeaponKind; 6] = [
        WeaponKind::PingPistol,
        WeaponKind::ShPeaShooter,
        WeaponKind::GrepTriSpread,
        WeaponKind::GccRailgun,
        WeaponKind::SystemdMinigun,
        WeaponKind::RmRfPlasma,
    ];

    pub fn short_desc(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (WeaponKind::PingPistol, true) => "SCHWACH · Schnelle leichte Schüsse",
            (WeaponKind::PingPistol, false) => "WEAK · Rapid light energy shots",
            (WeaponKind::ShPeaShooter, true) => "STANDARD · Ausgewogener Starter-Blaster",
            (WeaponKind::ShPeaShooter, false) => "STARTER · Balanced energy blaster",
            (WeaponKind::GrepTriSpread, true) => "MITTEL · 3-Fach Fächer-Schuss gegen Schwärme",
            (WeaponKind::GrepTriSpread, false) => "MID-TIER · 3-way fan spread vs swarms",
            (WeaponKind::GccRailgun, true) => "STARK · Durchschlägt 3 Gegner in einer Linie!",
            (WeaponKind::GccRailgun, false) => "STRONG · Pierces 3 enemies in a line!",
            (WeaponKind::SystemdMinigun, true) => "SEHR STARK · Extrem hohe Feuerrate (Twin)",
            (WeaponKind::SystemdMinigun, false) => "VERY STRONG · Extreme twin fire rate",
            (WeaponKind::RmRfPlasma, true) => "EPISCH · Explosiver AoE-Plasma-Flächenschaden!",
            (WeaponKind::RmRfPlasma, false) => "EPIC · Explosive AoE plasma splash damage!",
        }
    }
}

/// Cursed Power-Down hazards scrolling down the lane — dodge them or shoot them down before contact!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerDownKind {
    /// -40% fire rate for 7 seconds.
    MemoryLeak,
    /// Downgrades active weapon by 1 tier (e.g. `gcc -O3` -> `grep 3-Way`, `sh` -> `ping`).
    DowngradeWeapon,
    /// -38% horizontal squad movement speed for 6.5 seconds.
    KernelLag,
    /// Instantly kills 3 Tuxes in the squad (`kill -15`).
    ForkShrink,
}

impl PowerDownKind {
    pub fn sign_label(self) -> &'static str {
        match self {
            PowerDownKind::MemoryLeak => "MEM LEAK!",
            PowerDownKind::DowngradeWeapon => "DOWNGRADE!",
            PowerDownKind::KernelLag => "SWAP LAG!",
            PowerDownKind::ForkShrink => "KILL -15!",
        }
    }

    pub fn friendly_sign_label(self, is_de: bool) -> &'static str {
        match (self, is_de) {
            (PowerDownKind::MemoryLeak, true) => "FEUER-STOPP!",
            (PowerDownKind::MemoryLeak, false) => "SLOW FIRE!",
            (PowerDownKind::DowngradeWeapon, true) => "WAFFE -1!",
            (PowerDownKind::DowngradeWeapon, false) => "WEAPON -1!",
            (PowerDownKind::KernelLag, true) => "BREMSE!",
            (PowerDownKind::KernelLag, false) => "SLOW TRAP!",
            (PowerDownKind::ForkShrink, true) => "-3 TUX!",
            (PowerDownKind::ForkShrink, false) => "-3 TUX!",
        }
    }

    pub fn advisory_label(self) -> &'static str {
        match self {
            PowerDownKind::MemoryLeak => "POWER-DOWN: Memory Leak (-40% Fire Rate!)",
            PowerDownKind::DowngradeWeapon => "POWER-DOWN: Weapon Downgraded!",
            PowerDownKind::KernelLag => "POWER-DOWN: Swap Thrash (-38% Move Speed!)",
            PowerDownKind::ForkShrink => "POWER-DOWN: SIGTERM (-3 Tuxes!)",
        }
    }
}

/// Glowing energy/packet munition bolt fired upward (-Z) by the player's Tux Squad.
#[derive(Component, Debug, Clone)]
pub struct Projectile {
    pub weapon: WeaponKind,
    pub damage: f32,
    pub radius: f32,
    pub speed: f32,
    pub hardened: bool,
    pub memory_safe: bool,
    pub giant: bool,
    pub ferris_bolt: bool,
    pub pierce_left: u8,
    pub splash_radius: f32,
    pub hit_entities: Vec<Entity>,
    pub lifetime: f32,
    pub from_teamup: bool,
    pub bounces_left: u8,
    pub cryo: bool,
    pub chain_lightning: bool,
    pub overdrive_rainbow: bool,
    pub overclocked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerUpKind {
    NiceOverclock,
    TeeTwinStream,
    ChmodGiant,
    LivepatchDrop,
    IptablesFreeze,
    KillallPing,
}

impl PowerUpKind {
    pub fn label(self) -> &'static str {
        match self {
            PowerUpKind::NiceOverclock => "nice -n -20 (2x Fire)",
            PowerUpKind::TeeTwinStream => "| tee (Twin Stream)",
            PowerUpKind::ChmodGiant => "chmod +x (Giant Swarm)",
            PowerUpKind::LivepatchDrop => "Livepatch (All Shielded)",
            PowerUpKind::IptablesFreeze => "iptables DROP (Freeze)",
            PowerUpKind::KillallPing => "killall -9 (Orbital Strike)",
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct PowerUpCrate {
    pub kind: PowerUpKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}

/// Scrolling Weapon Crate — collect by touching or shooting to equip a new mid-run weapon!
#[derive(Component, Debug, Clone)]
pub struct WeaponCrate {
    pub kind: WeaponKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}

/// Scrolling Cursed Power-Down Crate — shoot it down cleanly for bonus Commits, or touching it
/// inflicts a nasty Linux debuff!
#[derive(Component, Debug, Clone)]
pub struct CursedCrate {
    pub kind: PowerDownKind,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
}
